use crate::config::AlertThresholds;
use anyhow::Result;
use sysinfo::{Disks, Networks, System};
use tokio::process::Command;

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub cpu_percent: f32,
    pub load_average: [f64; 3],
    pub ram_used_bytes: u64,
    pub ram_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
    pub disk_used_bytes: u64,
    pub disk_total_bytes: u64,
    pub network_received_bytes: u64,
    pub network_transmitted_bytes: u64,
    pub uptime_seconds: u64,
    pub process_count: usize,
    pub processes: Vec<ProcessInfo>,
    pub services: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
}

impl Snapshot {
    pub fn ram_percent(&self) -> f32 {
        percent(self.ram_used_bytes, self.ram_total_bytes)
    }

    pub fn disk_percent(&self) -> f32 {
        percent(self.disk_used_bytes, self.disk_total_bytes)
    }

    pub fn alert_summary(&self, thresholds: &AlertThresholds) -> Vec<String> {
        let mut alerts = Vec::new();
        if self.cpu_percent >= thresholds.cpu_percent {
            alerts.push(format!(
                "CPU usage is {:.1}% (limit {:.1}%)",
                self.cpu_percent, thresholds.cpu_percent
            ));
        }
        if self.ram_percent() >= thresholds.ram_percent {
            alerts.push(format!(
                "RAM usage is {:.1}% (limit {:.1}%)",
                self.ram_percent(),
                thresholds.ram_percent
            ));
        }
        if self.disk_percent() >= thresholds.disk_percent {
            alerts.push(format!(
                "Disk usage is {:.1}% (limit {:.1}%)",
                self.disk_percent(),
                thresholds.disk_percent
            ));
        }
        alerts
    }
}

pub async fn collect() -> Result<Snapshot> {
    let mut system = System::new_all();
    system.refresh_all();
    std::thread::sleep(std::time::Duration::from_millis(250));
    system.refresh_cpu();

    let mut disks = Disks::new_with_refreshed_list();
    disks.refresh();
    let disk_total_bytes = disks.iter().map(|disk| disk.total_space()).sum();
    let disk_used_bytes = disks
        .iter()
        .map(|disk| disk.total_space().saturating_sub(disk.available_space()))
        .sum();

    let mut networks = Networks::new_with_refreshed_list();
    networks.refresh();
    let network_received_bytes = networks.values().map(|data| data.received()).sum();
    let network_transmitted_bytes = networks.values().map(|data| data.transmitted()).sum();

    let load = System::load_average();
    let services = collect_services().await;
    let mut processes = system
        .processes()
        .iter()
        .map(|(pid, process)| ProcessInfo {
            pid: pid.as_u32(),
            name: process.name().to_string(),
            cpu_percent: process.cpu_usage(),
            memory_bytes: process.memory(),
        })
        .collect::<Vec<_>>();
    processes.sort_by(|left, right| {
        right
            .cpu_percent
            .total_cmp(&left.cpu_percent)
            .then_with(|| right.memory_bytes.cmp(&left.memory_bytes))
    });
    processes.truncate(10);

    Ok(Snapshot {
        cpu_percent: system.global_cpu_info().cpu_usage(),
        load_average: [load.one, load.five, load.fifteen],
        ram_used_bytes: system.used_memory(),
        ram_total_bytes: system.total_memory(),
        swap_used_bytes: system.used_swap(),
        swap_total_bytes: system.total_swap(),
        disk_used_bytes,
        disk_total_bytes,
        network_received_bytes,
        network_transmitted_bytes,
        uptime_seconds: System::uptime(),
        process_count: system.processes().len(),
        processes,
        services,
    })
}

async fn collect_services() -> Vec<(String, String)> {
    let mut statuses = Vec::new();
    for service in ["nginx", "ssh", "postgresql", "redis-server"] {
        let status = match Command::new("systemctl")
            .args(["is-active", "--quiet", service])
            .status()
            .await
        {
            Ok(status) if status.success() => "ACTIVE",
            Ok(_) => "INACTIVE",
            Err(_) => "UNAVAILABLE",
        };
        statuses.push((service.to_string(), status.to_string()));
    }
    statuses
}

fn percent(used: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        used as f32 * 100.0 / total as f32
    }
}
