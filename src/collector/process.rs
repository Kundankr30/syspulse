use chrono::Utc;
use sysinfo::System;
use super::metrics::ProcessSnapshot;
pub fn collect_processes()->Vec<ProcessSnapshot>{
    let mut system = System::new_all();
    system.refresh_all();
    std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    system.refresh_all();
    let mut snapshots= Vec::new();
    for (pid,process) in system.processes(){
        snapshots.push(ProcessSnapshot{
            timestamp: Utc::now(),
            pid:pid.as_u32(),
            name:process.name().to_string_lossy().to_string(),
            cpu_usage:process.cpu_usage(),
            memory_usage:process.memory(),
        });
    }
    snapshots
}