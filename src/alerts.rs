use crate::collector::metrics::ProcessSnapshot;
use crate::config::{self, Thresholds};
#[derive(Debug,Clone)]
pub struct Alert{
    pid:u32,
    name:String,
    kind:AlertKind,
    value:f32,
    threshold:f32,
}
#[derive(Debug,Clone)]
enum AlertKind{
    HighCpu,
    HighMemory
}
pub fn check_process(snapshot: &ProcessSnapshot, thresholds: &Thresholds) -> Vec<Alert> {
    let mut alerts = Vec::new();
    if snapshot.cpu_usage > thresholds.cpu_percent {
        alerts.push(Alert{
            pid:snapshot.pid,
            name:snapshot.name.clone(),
            kind:AlertKind::HighCpu,
            value:snapshot.cpu_usage,
            threshold:thresholds.cpu_percent,
        });
    }
    if snapshot.memory_usage > thresholds.memory_bytes {
        alerts.push(Alert {
            pid:snapshot.pid,
            name:snapshot.name.clone(),
            kind:AlertKind::HighMemory,
            value:snapshot.memory_usage as f32,
            threshold:thresholds.memory_bytes as f32,
        });
    }
    alerts  // <- no semicolon here! This is the return value.
}