use anyhow::{Context, Result};
use ipnet::IpNet;
use std::{env, path::Path};

#[derive(Clone)]
pub struct TelegramBotConnection {
    pub token: String,
}

impl std::fmt::Debug for TelegramBotConnection {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("TelegramBotConnection { token: [REDACTED] }")
    }
}

#[derive(Clone, Debug)]
pub struct TelegramHostConnection {
    pub chat_id: i64,
    pub admin_ids: Vec<i64>,
}

#[derive(Clone, Debug)]
pub struct AlertThresholds {
    pub cpu_percent: f32,
    pub ram_percent: f32,
    pub disk_percent: f32,
}

#[derive(Clone, Debug)]
pub struct HealthConfig {
    pub website_urls: Vec<String>,
    pub api_health_url: Option<String>,
    pub ai_health_url: Option<String>,
    pub database_host: String,
    pub database_port: u16,
    pub trusted_proxy_cidrs: Vec<String>,
    pub nginx_log_path: String,
}

#[derive(Clone, Debug)]
pub struct EventStorageConfig {
    pub backend: String,
    pub database_url: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub bot: TelegramBotConnection,
    pub host: TelegramHostConnection,
    pub monitor_interval_seconds: u64,
    pub alerts: AlertThresholds,
    pub event_log_path: String,
    pub retention_days: u64,
    pub health: HealthConfig,
    pub storage: EventStorageConfig,
    pub dashboard_url: Option<String>,
    pub brand_name: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        load_optional_env_file("config/telegram-bot.env")?;
        load_optional_env_file("config/telegram-host.env")?;
        load_optional_env_file("config/sentinel.env")?;
        load_optional_env_file(".env")?;

        let bot_token = env::var("TELEGRAM_BOT_TOKEN").context("TELEGRAM_BOT_TOKEN is required")?;
        let host_id = env::var("TELEGRAM_HOST_ID")
            .context("TELEGRAM_HOST_ID is required")?
            .parse::<i64>()
            .context("TELEGRAM_HOST_ID must be a numeric Telegram chat ID")?;
        let admin_ids = env::var("TELEGRAM_ADMIN_IDS")
            .context("TELEGRAM_ADMIN_IDS is required")?
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| {
                value
                    .parse::<i64>()
                    .context("TELEGRAM_ADMIN_IDS must contain numeric user IDs")
            })
            .collect::<Result<Vec<_>>>()?;

        if bot_token.trim().is_empty() {
            anyhow::bail!("TELEGRAM_BOT_TOKEN cannot be empty");
        }

        let website_urls = env::var("WEBSITE_URLS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|url| !url.is_empty())
            .map(ToOwned::to_owned)
            .collect();
        let trusted_proxy_cidrs = env::var("TRUSTED_PROXY_CIDRS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
            .collect();

        let config = Self {
            bot: TelegramBotConnection { token: bot_token },
            host: TelegramHostConnection {
                chat_id: host_id,
                admin_ids,
            },
            monitor_interval_seconds: env_u64("MONITOR_INTERVAL_SECONDS", 60)?,
            alerts: AlertThresholds {
                cpu_percent: env_f32("CPU_ALERT_PERCENT", 85.0)?,
                ram_percent: env_f32("RAM_ALERT_PERCENT", 90.0)?,
                disk_percent: env_f32("DISK_ALERT_PERCENT", 90.0)?,
            },
            event_log_path: env::var("EVENT_LOG_PATH")
                .unwrap_or_else(|_| "/var/log/sm-cyber-sentinel/events.jsonl".to_string()),
            retention_days: env_u64("RETENTION_DAYS", 7)?,
            health: HealthConfig {
                website_urls,
                api_health_url: env_optional("API_HEALTH_URL"),
                ai_health_url: env_optional("AI_HEALTH_URL"),
                database_host: env::var("DATABASE_HOST")
                    .unwrap_or_else(|_| "127.0.0.1".to_string()),
                database_port: env_u16("DATABASE_PORT", 5432)?,
                trusted_proxy_cidrs,
                nginx_log_path: env::var("NGINX_LOG_PATH")
                    .unwrap_or_else(|_| "/var/log/nginx/access.json".to_string()),
            },
            storage: EventStorageConfig {
                backend: env::var("EVENT_STORAGE")
                    .unwrap_or_else(|_| "jsonl".to_string())
                    .to_lowercase(),
                database_url: env_optional("DATABASE_URL"),
            },
            dashboard_url: env_optional("DASHBOARD_URL"),
            brand_name: env::var("BRAND_NAME")
                .unwrap_or_else(|_| "SMCYBER AI".to_string())
                .trim()
                .to_string(),
        };
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        if self.monitor_interval_seconds == 0 {
            anyhow::bail!("MONITOR_INTERVAL_SECONDS must be greater than zero");
        }
        if self.retention_days == 0 {
            anyhow::bail!("RETENTION_DAYS must be greater than zero");
        }
        if self.host.admin_ids.is_empty() {
            anyhow::bail!("TELEGRAM_ADMIN_IDS must contain at least one user ID");
        }
        if self.brand_name.is_empty() {
            anyhow::bail!("BRAND_NAME cannot be empty");
        }
        if let Some(cidr) = self
            .health
            .trusted_proxy_cidrs
            .iter()
            .find(|cidr| cidr.parse::<IpNet>().is_err())
        {
            anyhow::bail!("TRUSTED_PROXY_CIDRS contains invalid CIDR: {cidr}");
        }
        if !["jsonl", "postgres"].contains(&self.storage.backend.as_str()) {
            anyhow::bail!("EVENT_STORAGE must be jsonl or postgres");
        }
        if self.storage.backend == "postgres" && self.storage.database_url.is_none() {
            anyhow::bail!("DATABASE_URL is required when EVENT_STORAGE=postgres");
        }
        if let Some(url) = &self.dashboard_url {
            if !url.starts_with("https://") && !url.starts_with("http://127.0.0.1") {
                anyhow::bail!("DASHBOARD_URL must use HTTPS or localhost HTTP");
            }
        }
        for (name, value) in [
            ("CPU_ALERT_PERCENT", self.alerts.cpu_percent),
            ("RAM_ALERT_PERCENT", self.alerts.ram_percent),
            ("DISK_ALERT_PERCENT", self.alerts.disk_percent),
        ] {
            if !(0.0..=100.0).contains(&value) {
                anyhow::bail!("{name} must be between 0 and 100");
            }
        }
        Ok(())
    }
}

fn load_optional_env_file(path: &str) -> Result<()> {
    match dotenvy::from_path(Path::new(path)) {
        Ok(()) => Ok(()),
        Err(error) if error.not_found() => Ok(()),
        Err(error) => Err(error).with_context(|| format!("failed to load {path}")),
    }
}

fn env_u64(name: &str, default: u64) -> Result<u64> {
    match env::var(name) {
        Ok(value) => value
            .parse()
            .with_context(|| format!("{name} must be a positive integer")),
        Err(env::VarError::NotPresent) => Ok(default),
        Err(error) => Err(error).with_context(|| format!("failed to read {name}")),
    }
}

fn env_u16(name: &str, default: u16) -> Result<u16> {
    match env::var(name) {
        Ok(value) => value
            .parse()
            .with_context(|| format!("{name} must be a valid port")),
        Err(env::VarError::NotPresent) => Ok(default),
        Err(error) => Err(error).with_context(|| format!("failed to read {name}")),
    }
}

fn env_optional(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn env_f32(name: &str, default: f32) -> Result<f32> {
    match env::var(name) {
        Ok(value) => value
            .parse()
            .with_context(|| format!("{name} must be a number")),
        Err(env::VarError::NotPresent) => Ok(default),
        Err(error) => Err(error).with_context(|| format!("failed to read {name}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_thresholds() {
        let config = Config {
            bot: TelegramBotConnection {
                token: "test".to_string(),
            },
            host: TelegramHostConnection {
                chat_id: 1,
                admin_ids: vec![1],
            },
            monitor_interval_seconds: 60,
            alerts: AlertThresholds {
                cpu_percent: 101.0,
                ram_percent: 90.0,
                disk_percent: 90.0,
            },
            event_log_path: "/tmp/events.jsonl".to_string(),
            retention_days: 7,
            health: HealthConfig {
                website_urls: Vec::new(),
                api_health_url: None,
                ai_health_url: None,
                database_host: "127.0.0.1".to_string(),
                database_port: 5432,
                trusted_proxy_cidrs: Vec::new(),
                nginx_log_path: "/var/log/nginx/access.json".to_string(),
            },
            storage: EventStorageConfig {
                backend: "jsonl".to_string(),
                database_url: None,
            },
            dashboard_url: None,
            brand_name: "SMCYBER AI".to_string(),
        };
        assert!(config.validate().is_err());
    }
}
