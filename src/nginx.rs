use crate::event::{Actor, Event, Level};
use anyhow::{Context, Result};
use chrono::DateTime;
use ipnet::IpNet;
use serde_json::Value;
use std::{
    fs::File,
    io::{BufRead, BufReader},
    net::IpAddr,
    path::Path,
};

pub fn parse_json_line(line: &str, trusted_proxy_cidrs: &[String]) -> Result<Event> {
    let json: Value = serde_json::from_str(line).context("invalid Nginx JSON log line")?;
    let remote_addr = json
        .get("remote_addr")
        .and_then(Value::as_str)
        .context("Nginx log missing remote_addr")?;
    let cf_connecting_ip = json.get("cf_connecting_ip").and_then(Value::as_str);
    let source_ip = if is_trusted_proxy(remote_addr, trusted_proxy_cidrs) {
        cf_connecting_ip.unwrap_or(remote_addr)
    } else {
        remote_addr
    };
    let request_method = json
        .get("request_method")
        .and_then(Value::as_str)
        .unwrap_or("UNKNOWN");
    let request_uri = json
        .get("request_uri")
        .and_then(Value::as_str)
        .unwrap_or("/");
    let status = json.get("status").and_then(Value::as_u64).unwrap_or(0);
    let severity = match status {
        500..=599 => Level::High,
        400..=499 => Level::Warning,
        _ => Level::Info,
    };
    let result = if (200..=399).contains(&status) {
        "success"
    } else {
        "failure"
    };
    let host = json
        .get("host")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let mut event = Event::with_details(
        severity,
        "website",
        "nginx",
        "http_request",
        &format!("{host}{request_uri}"),
        result,
        serde_json::json!({
            "message": format!("{request_method} {request_uri} -> HTTP {status}"),
            "request_method": request_method,
            "request_uri": request_uri,
            "http_status": status,
            "user_agent": json.get("http_user_agent").and_then(Value::as_str),
            "referrer": json.get("http_referer").and_then(Value::as_str),
            "response_time": json.get("request_time"),
            "cf_connecting_ip": cf_connecting_ip,
        }),
    );
    event.source_ip = Some(source_ip.to_string());
    event.actor = Actor {
        actor_type: "anonymous".to_string(),
        id: None,
    };
    if let Some(timestamp) = json
        .get("time_iso8601")
        .and_then(Value::as_str)
        .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
    {
        event.timestamp = timestamp.with_timezone(&chrono::Utc);
    }
    Ok(event)
}

pub fn collect_from_file(path: &Path, trusted_proxy_cidrs: &[String]) -> Result<Vec<Event>> {
    let file =
        File::open(path).with_context(|| format!("failed to open Nginx log {}", path.display()))?;
    let mut events = Vec::new();
    for line in BufReader::new(file).lines() {
        let line = line.context("failed to read Nginx log")?;
        if line.trim().is_empty() {
            continue;
        }
        events.push(parse_json_line(&line, trusted_proxy_cidrs)?);
    }
    Ok(events)
}

pub fn format_summary(events: &[Event]) -> String {
    let mut source_ips = std::collections::HashMap::new();
    let mut statuses = std::collections::HashMap::new();
    for event in events {
        if let Some(source_ip) = &event.source_ip {
            *source_ips.entry(source_ip.as_str()).or_insert(0_usize) += 1;
        }
        if let Some(status) = event.metadata.get("http_status").and_then(Value::as_u64) {
            *statuses.entry(status).or_insert(0_usize) += 1;
        }
    }
    let unique_ips = source_ips.len();
    let top_ip = source_ips
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(ip, count)| format!("{ip}: {count}"))
        .unwrap_or_else(|| "No IPs".to_string());
    let status_summary = statuses
        .into_iter()
        .map(|(status, count)| format!("HTTP {status}: {count}"))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "REQUESTS: {}\nUNIQUE IPS: {}\nTOP IP: {}\n{}",
        events.len(),
        unique_ips,
        top_ip,
        if status_summary.is_empty() {
            "No HTTP statuses".to_string()
        } else {
            status_summary
        }
    )
}

fn is_trusted_proxy(remote_addr: &str, trusted_proxy_cidrs: &[String]) -> bool {
    let Ok(remote_ip) = remote_addr.parse::<IpAddr>() else {
        return false;
    };
    trusted_proxy_cidrs.iter().any(|cidr| {
        cidr.parse::<IpNet>()
            .is_ok_and(|network| network.contains(&remote_ip))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG_LINE: &str = r#"{"remote_addr":"173.245.48.10","cf_connecting_ip":"203.0.113.10","host":"smcyber.my.id","request_method":"GET","request_uri":"/","status":200,"http_user_agent":"test","http_referer":"-","request_time":0.12,"time_iso8601":"2026-12-17T16:30:00+07:00"}"#;

    #[test]
    fn uses_cloudflare_ip_only_from_trusted_proxy() {
        let trusted = vec!["173.245.48.0/20".to_string()];
        let event = parse_json_line(LOG_LINE, &trusted).unwrap();
        assert_eq!(event.source_ip.as_deref(), Some("203.0.113.10"));

        let event = parse_json_line(LOG_LINE, &[]).unwrap();
        assert_eq!(event.source_ip.as_deref(), Some("173.245.48.10"));
    }

    #[test]
    fn parses_nginx_json_file() {
        let path = std::env::temp_dir().join(format!("nginx-{}.jsonl", uuid::Uuid::new_v4()));
        std::fs::write(&path, format!("{LOG_LINE}\n")).unwrap();
        let events = collect_from_file(&path, &[]).unwrap();
        assert_eq!(events.len(), 1);
        std::fs::remove_file(path).unwrap();
    }
}
