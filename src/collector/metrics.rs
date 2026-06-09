use chrono::{DateTime,Utc};
#[derive(Debug,Clone)]
pub struct ProcessSnapshot{
    pub timestamp: DateTime<Utc>,
    pub pid:u32,
    pub name:String,
    pub cpu_usage:f32,
    pub memory_usage:u64,
}