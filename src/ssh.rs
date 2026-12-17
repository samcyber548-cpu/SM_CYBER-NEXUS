use crate::event::{Actor, Event, Level};
use anyhow::{Context, Result};
use tokio::process::Command;

pub fn parse_line(line: &str) -> Option<Event> {
    let success = line.contains("Accepted password")
        || line.contains("Accepted publickey")
        || line.contains("Accepted keyboard-interactive");
    let failure = line.contains("Failed password")
        || line.contains("Failed publickey")
        || line.contains("Failed keyboard-interactive");
    if !success && !failure {
        return None;
    }

    let source_ip = extract_after(line, "from ")
        .and_then(|value| value.split_whitespace().next())
        .map(ToOwned::to_owned);
    let user = extract_after(line, "for ")
        .and_then(|value| {
            let mut words = value.split_whitespace();
            if words.next() == Some("invalid") && words.next() == Some("user") {
                words.next()
            } else {
                value.split_whitespace().next()
            }
        })
        .map(ToOwned::to_owned);
    let mut event = Event::with_details(
        if success { Level::Info } else { Level::Warning },
        "vps_activity",
        "ssh",
        "ssh_login",
        "linux_host",
        if success { "success" } else { "failure" },
        serde_json::json!({
            "message": line.trim(),
            "authentication": if success { "accepted" } else { "failed" },
        }),
    );
    event.source_ip = source_ip;
    event.actor = Actor {
        actor_type: "linux_user".to_string(),
        id: user,
    };
    Some(event)
}

pub async fn collect_journal() -> Result<Vec<Event>> {
    let output = Command::new("journalctl")
        .args([
            "-u",
            "ssh",
            "--since",
            "1 hour ago",
            "-n",
            "200",
            "--no-pager",
        ])
        .output()
        .await
        .context("failed to read SSH journal")?;
    if !output.status.success() {
        anyhow::bail!("journalctl failed for SSH source");
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text.lines().filter_map(parse_line).collect())
}

pub fn format_events(events: &[Event]) -> String {
    if events.is_empty() {
        return "No SSH authentication events found.".to_string();
    }
    events
        .iter()
        .map(|event| {
            format!(
                "{} | {} | {} | {}",
                event.timestamp.to_rfc3339(),
                event.result,
                event.source_ip.as_deref().unwrap_or("unknown IP"),
                event.actor.id.as_deref().unwrap_or("unknown user")
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn extract_after<'a>(line: &'a str, marker: &str) -> Option<&'a str> {
    line.split(marker).nth(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_successful_ssh_login() {
        let event =
            parse_line("Dec 17 sshd[1]: Accepted publickey for ubuntu from 203.0.113.10 port 22")
                .unwrap();
        assert_eq!(event.result, "success");
        assert_eq!(event.source_ip.as_deref(), Some("203.0.113.10"));
        assert_eq!(event.actor.id.as_deref(), Some("ubuntu"));
    }

    #[test]
    fn parses_failed_ssh_login_with_invalid_user() {
        let event = parse_line(
            "Dec 17 sshd[1]: Failed password for invalid user admin from 198.51.100.20 port 22",
        )
        .unwrap();
        assert_eq!(event.result, "failure");
        assert_eq!(event.source_ip.as_deref(), Some("198.51.100.20"));
        assert_eq!(event.actor.id.as_deref(), Some("admin"));
    }
}
