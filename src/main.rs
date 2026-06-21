mod alerts;
mod collector;
mod config;
use alerts::check_process;
use collector::process::collect_processes;
use config::Config;

fn main() {
    let cfg = Config::load("config.toml");
    println!("===Process Monitor===");
    println!("CPU Threshold :{}%", cfg.thresholds.cpu_percent);
    println!("Memory Threshold :{} KB", cfg.thresholds.memory_bytes);
    println!("Collecting...\n");
    let mut snapshots = collect_processes();
    println!("Found {} processes\n", snapshots.len());
    snapshots.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap());
    let top10: Vec<_> = snapshots.into_iter().take(10).collect();
    let mut alert_count = 0;
    for snapshot in &top10 {
        let alerts = check_process(snapshot, &cfg.thresholds);
        if !alerts.is_empty() {
            println!("{:?}", snapshot);
            for alert in alerts {
                println!(" {:?}", alert);
                alert_count += 1;
            }
        }
    }
    if alert_count == 0 {
        println!(" No alerts. All processes within thresholds.");
    } else {
        println!("\n {} alerts() triggered", alert_count);
    }
}
