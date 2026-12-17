use crate::config::HealthConfig;
use reqwest::Client;
use std::time::{Duration, Instant};
use tokio::process::Command;

#[derive(Clone, Debug)]
pub struct Probe {
    pub name: String,
    pub status: String,
    pub latency_ms: u128,
}

pub async fn check_websites(config: &HealthConfig) -> Vec<Probe> {
    let client = Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .expect("valid reqwest client");
    let mut probes = Vec::new();
    for url in &config.website_urls {
        probes.push(probe_url(&client, "WEBSITE", url).await);
    }
    probes
}

pub async fn check_url(name: &str, url: Option<&str>) -> Option<Probe> {
    let url = url?;
    let client = Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .expect("valid reqwest client");
    Some(probe_url(&client, name, url).await)
}

pub async fn check_database(config: &HealthConfig) -> Probe {
    let started = Instant::now();
    let output = Command::new("pg_isready")
        .args([
            "-h",
            &config.database_host,
            "-p",
            &config.database_port.to_string(),
            "-q",
        ])
        .output()
        .await;
    let status = match output {
        Ok(output) if output.status.success() => "AVAILABLE",
        Ok(_) => "UNAVAILABLE",
        Err(_) => "PG_ISREADY_NOT_FOUND",
    };
    Probe {
        name: "DATABASE".to_string(),
        status: status.to_string(),
        latency_ms: started.elapsed().as_millis(),
    }
}

async fn probe_url(client: &Client, name: &str, url: &str) -> Probe {
    let started = Instant::now();
    let status = match client.get(url).send().await {
        Ok(response) => format!("HTTP {}", response.status().as_u16()),
        Err(error) => format!("ERROR: {error}"),
    };
    Probe {
        name: name.to_string(),
        status,
        latency_ms: started.elapsed().as_millis(),
    }
}

pub fn format_probes(probes: &[Probe]) -> String {
    probes
        .iter()
        .map(|probe| format!("{}: {} ({} ms)", probe.name, probe.status, probe.latency_ms))
        .collect::<Vec<_>>()
        .join("\n")
}
