use crate::monitor::Snapshot;

pub fn format_snapshot(snapshot: &Snapshot, brand_name: &str) -> String {
    format!(
        "{brand_name}\n\n\
         CPU: {:.1}%\n\
         LOAD: {:.2} / {:.2} / {:.2}\n\
         RAM: {} / {} ({:.1}%)\n\
         SWAP: {} / {}\n\
         DISK: {} / {} ({:.1}%)\n\
         NETWORK RX: {}\n\
         NETWORK TX: {}\n\
         UPTIME: {}\n\
         PROCESSES: {}\n\n\
         TOP PROCESSES\n{}\n\n\
         SERVICES\n{}",
        snapshot.cpu_percent,
        snapshot.load_average[0],
        snapshot.load_average[1],
        snapshot.load_average[2],
        human_bytes(snapshot.ram_used_bytes),
        human_bytes(snapshot.ram_total_bytes),
        snapshot.ram_percent(),
        human_bytes(snapshot.swap_used_bytes),
        human_bytes(snapshot.swap_total_bytes),
        human_bytes(snapshot.disk_used_bytes),
        human_bytes(snapshot.disk_total_bytes),
        snapshot.disk_percent(),
        human_bytes(snapshot.network_received_bytes),
        human_bytes(snapshot.network_transmitted_bytes),
        human_duration(snapshot.uptime_seconds),
        snapshot.process_count,
        snapshot
            .processes
            .iter()
            .map(|process| format!(
                "{} | {} | CPU {:.1}% | RAM {}",
                process.pid,
                process.name,
                process.cpu_percent,
                human_bytes(process.memory_bytes)
            ))
            .collect::<Vec<_>>()
            .join("\n"),
        snapshot
            .services
            .iter()
            .map(|(name, status)| format!("{name}: {status}"))
            .collect::<Vec<_>>()
            .join("\n")
    )
}

pub fn format_alerts(alerts: &[String], brand_name: &str) -> String {
    format!("{brand_name}\n\nWARNING\n\n{}", alerts.join("\n"))
}

pub fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

fn human_duration(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    format!("{days}d {hours}h {minutes}m")
}
