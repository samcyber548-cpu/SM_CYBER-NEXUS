use crate::event::{Event, Level};
use anyhow::{Context, Result};
use tokio::process::Command;

pub fn parse_line(line: &str) -> Option<Event> {
    let (action, severity, category) = if line.contains("sudo") || line.contains("COMMAND=") {
        ("sudo_command", Level::Notice, "vps_activity")
    } else if line.contains("apt") || line.contains("dpkg") {
        ("package_change", Level::Notice, "vps_activity")
    } else if line.contains("systemctl") || line.contains("systemd") {
        ("service_change", Level::Notice, "vps_activity")
    } else if line.contains("reboot") || line.contains("shutdown") {
        ("reboot_shutdown", Level::Warning, "security")
    } else {
        return None;
    };
    Some(Event::with_details(
        severity,
        category,
        "journald",
        action,
        "linux_host",
        "recorded",
        serde_json::json!({ "message": line.trim() }),
    ))
}

pub async fn collect_journal() -> Result<Vec<Event>> {
    let output = Command::new("journalctl")
        .args(["--since", "1 hour ago", "-n", "300", "--no-pager"])
        .output()
        .await
        .context("failed to read system journal")?;
    if !output.status.success() {
        anyhow::bail!("journalctl failed for system audit source");
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text.lines().filter_map(parse_line).collect())
}

pub fn format_events(events: &[Event]) -> String {
    if events.is_empty() {
        return "No administrative system activity found.".to_string();
    }
    events
        .iter()
        .map(|event| {
            format!(
                "{} | {} | {}",
                event.timestamp.to_rfc3339(),
                event.action,
                event.description()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sudo_activity() {
        let event = parse_line("sudo: ubuntu : TTY=pts/0 ; COMMAND=/usr/bin/apt update").unwrap();
        assert_eq!(event.action, "sudo_command");
        assert_eq!(event.category, "vps_activity");
    }

    #[test]
    fn ignores_unrelated_journal_lines() {
        assert!(parse_line("kernel: network interface is up").is_none());
    }
}
