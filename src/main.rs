mod audit;
mod config;
mod event;
mod format;
mod health;
mod monitor;
mod nginx;
mod ssh;
mod telegram;

use anyhow::{Context, Result};
use config::Config;
use event::{Event, EventStore, Level};
use telegram::{IncomingCommand, Telegram};
use tokio::time::{interval, Duration};

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::from_env().context("invalid SENTINEL configuration")?;
    let event_store = match config.storage.backend.as_str() {
        "postgres" => {
            EventStore::new_postgres(
                config
                    .storage
                    .database_url
                    .as_deref()
                    .context("DATABASE_URL is required for PostgreSQL storage")?,
            )
            .await?
        }
        "jsonl" => EventStore::new(&config.event_log_path)?,
        _ => unreachable!("event storage backend was validated"),
    };
    event_store.purge_older_than(config.retention_days).await?;
    event_store
        .append(&Event::new(
            Level::Info,
            "COLLECTOR",
            "LOCAL",
            "SENTINEL collector started",
        ))
        .await?;
    let mut telegram = Telegram::new(config.bot.clone(), config.host.clone());
    telegram
        .send(&format!(
            "{}\n\nCollector started.\nType /help.",
            config.brand_name
        ))
        .await?;

    let mut monitor_interval = interval(Duration::from_secs(config.monitor_interval_seconds));
    monitor_interval.tick().await;

    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                telegram.send(&format!("{}\n\nCollector stopped.", config.brand_name)).await?;
                break;
            }
            command = telegram.next_command() => {
                match command {
                    Ok(Some(command)) => handle_command(&mut telegram, &config, &event_store, command).await?,
                    Ok(None) => {}
                    Err(error) => {
                        telegram.send(&format!("{}\n\nTelegram polling error:\n{error}", config.brand_name)).await?;
                    }
                }
            }
            _ = monitor_interval.tick() => {
                check_alerts(&telegram, &config, &event_store).await?;
            }
        }
    }
    Ok(())
}

async fn handle_command(
    telegram: &mut Telegram,
    config: &Config,
    event_store: &EventStore,
    command: IncomingCommand,
) -> Result<()> {
    if !command.authorized {
        event_store
            .append(&Event::new(
                Level::Warning,
                "TELEGRAM",
                "HOST",
                &format!(
                    "Unauthorized Telegram command from user {:?}",
                    command.user_id
                ),
            ))
            .await?;
        return telegram
            .send(&format!(
                "{}\n\nUnauthorized Telegram user.",
                config.brand_name
            ))
            .await;
    }

    let command_text = command.text;
    let command = command_text
        .split_whitespace()
        .next()
        .unwrap_or(&command_text);
    let command = command.split('@').next().unwrap_or(command);
    event_store
        .append(&Event::new(
            Level::Notice,
            "TELEGRAM",
            "HOST",
            &format!("Command received: {command}"),
        ))
        .await?;
    let response = match command {
        "/start" | "/help" | "/menu" => {
            telegram.send(&help_text(&config.brand_name)).await?;
            telegram
                .send_main_menu(config.dashboard_url.as_deref(), &config.brand_name)
                .await?;
            return Ok(());
        }
        "/dashboard" => {
            telegram
                .send_dashboard_menu(config.dashboard_url.as_deref(), &config.brand_name)
                .await?;
            return Ok(());
        }
        "/status" | "/server" | "/cpu" | "/ram" | "/disk" | "/network" | "/process"
        | "/services" | "/uptime" => {
            let snapshot = monitor::collect().await?;
            format::format_snapshot(&snapshot, &config.brand_name)
        }
        "/alerts" => {
            let snapshot = monitor::collect().await?;
            let alerts = snapshot.alert_summary(&config.alerts);
            if alerts.is_empty() {
                format!("{}\n\nNo active resource alerts.", config.brand_name)
            } else {
                format::format_alerts(&alerts, &config.brand_name)
            }
        }
        "/healthcheck" => {
            let snapshot = monitor::collect().await?;
            format!(
                "{}\n\nHEALTHCHECK: OK\nCPU: {:.1}%\nRAM: {:.1}%\nDISK: {:.1}%\nPROCESSES: {}",
                config.brand_name,
                snapshot.cpu_percent,
                snapshot.ram_percent(),
                snapshot.disk_percent(),
                snapshot.process_count
            )
        }
        "/website" => {
            let probes = health::check_websites(&config.health).await;
            if probes.is_empty() {
                format!("{}\n\nNo WEBSITE_URLS configured.", config.brand_name)
            } else {
                format!(
                    "{}\n\nWEBSITE HEALTH\n\n{}",
                    config.brand_name,
                    health::format_probes(&probes)
                )
            }
        }
        "/visitors" | "/traffic" => {
            let events = nginx::collect_from_file(
                std::path::Path::new(&config.health.nginx_log_path),
                &config.health.trusted_proxy_cidrs,
            )?;
            format!(
                "{}\n\nWEBSITE TRAFFIC\n\n{}",
                config.brand_name,
                nginx::format_summary(&events)
            )
        }
        "/api" => match health::check_url("API", config.health.api_health_url.as_deref()).await {
            Some(probe) => format!(
                "{}\n\nAPI HEALTH\n\n{}",
                config.brand_name,
                health::format_probes(&[probe])
            ),
            None => format!("{}\n\nAPI_HEALTH_URL is not configured.", config.brand_name),
        },
        "/ai" => {
            let response =
                match health::check_url("AI", config.health.ai_health_url.as_deref()).await {
                    Some(probe) => format!(
                        "{}\n\nAI HEALTH\n\n{}",
                        config.brand_name,
                        health::format_probes(&[probe])
                    ),
                    None => format!("{}\n\nAI_HEALTH_URL is not configured.", config.brand_name),
                };
            telegram.send(&response).await?;
            telegram
                .send_ai_menu(config.dashboard_url.as_deref(), &config.brand_name)
                .await?;
            return Ok(());
        }
        "/database" => {
            let probe = health::check_database(&config.health).await;
            format!(
                "{}\n\nDATABASE HEALTH\n\n{}",
                config.brand_name,
                health::format_probes(&[probe])
            )
        }
        "/events" => {
            let events = event_store.recent(10).await?;
            if events.is_empty() {
                format!("{}\n\nNo events recorded.", config.brand_name)
            } else {
                format!(
                    "{}\n\nRECENT EVENTS\n\n{}",
                    config.brand_name,
                    events
                        .iter()
                        .map(|event| format!(
                            "{} | {:?} | {} | {}",
                            event.timestamp.to_rfc3339(),
                            event.severity,
                            event.category,
                            event.description()
                        ))
                        .collect::<Vec<_>>()
                        .join("\n")
                )
            }
        }
        "/report" => {
            let snapshot = monitor::collect().await?;
            let websites = health::check_websites(&config.health).await;
            let api = health::check_url("API", config.health.api_health_url.as_deref()).await;
            let ai = health::check_url("AI", config.health.ai_health_url.as_deref()).await;
            let database = health::check_database(&config.health).await;
            let mut probes = websites;
            if let Some(probe) = api {
                probes.push(probe);
            }
            if let Some(probe) = ai {
                probes.push(probe);
            }
            probes.push(database);
            format!(
                "{}\n\nHEALTH PROBES\n{}",
                format::format_snapshot(&snapshot, &config.brand_name),
                health::format_probes(&probes)
            )
        }
        "/security" => {
            let snapshot = monitor::collect().await?;
            let alerts = snapshot.alert_summary(&config.alerts);
            format!(
                "{}\n\nSECURITY SUMMARY\n\nSERVICES\n{}\n\nRESOURCE ALERTS\n{}",
                config.brand_name,
                snapshot
                    .services
                    .iter()
                    .map(|(name, status)| format!("{name}: {status}"))
                    .collect::<Vec<_>>()
                    .join("\n"),
                if alerts.is_empty() {
                    "None".to_string()
                } else {
                    alerts.join("\n")
                }
            )
        }
        "/ssh" => {
            let events = ssh::collect_journal().await?;
            format!(
                "{}\n\nSSH ACTIVITY\n\n{}",
                config.brand_name,
                ssh::format_events(&events)
            )
        }
        "/audit" => {
            let events = audit::collect_journal().await?;
            format!(
                "{}\n\nSYSTEM AUDIT\n\n{}",
                config.brand_name,
                audit::format_events(&events)
            )
        }
        _ => "Unknown command. Type /help.".to_string(),
    };
    telegram.send(&response).await
}

async fn check_alerts(
    telegram: &Telegram,
    config: &Config,
    event_store: &EventStore,
) -> Result<()> {
    let snapshot = monitor::collect().await?;
    let alerts = snapshot.alert_summary(&config.alerts);
    if !alerts.is_empty() {
        event_store
            .append(&Event::new(
                Level::Warning,
                "RESOURCE",
                "LOCAL",
                &alerts.join("; "),
            ))
            .await?;
        telegram
            .send(&format::format_alerts(&alerts, &config.brand_name))
            .await?;
    }

    Ok(())
}

fn help_text(brand_name: &str) -> String {
    format!(
        "{brand_name}\n\n\
     /status - complete server snapshot\n\
     /server - server information\n\
     /cpu - CPU and load\n\
     /ram - memory usage\n\
     /disk - disk usage\n\
     /network - network counters\n\
     /process - top active processes\n\
     /services - systemd service status\n\
     /website - website health probes\n\
     /visitors - visitor and traffic summary\n\
     /traffic - website traffic summary\n\
     /api - API health probe\n\
     /ai - AI health probe\n\
     /database - PostgreSQL readiness\n\
     /events - recent local events\n\
     /report - complete status report\n\
     /security - security/resource summary\n\
     /ssh - recent SSH journal\n\
     /audit - administrative system activity\n\
     /uptime - server uptime\n\
     /alerts - active resource alerts\n\
     /healthcheck - collector health check\n\
     /dashboard - open dashboard and monitoring actions\n\
     /menu - full control center menu\n\
     /dashboard - open dashboard options\n\
     /help - command list"
    )
}
