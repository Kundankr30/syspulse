use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thresholds {
    pub cpu_percent: f32,
    pub memory_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collection {
    pub interval_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub thresholds: Thresholds,
    pub collection: Collection,
}
impl Default for Config {
    fn default() -> Self {
        Config {
            thresholds: Thresholds {
                cpu_percent: 80.0,
                memory_bytes: 500 * 1024 * 1024,
            },
            collection: Collection { interval_secs: 5 },
        }
    }
}
impl Config {
    pub fn load(path: &str) -> Config {
        if Path::new(path).exists() {
            match fs::read_to_string(path) {
                Ok(contents) => match toml::from_str(&contents) {
                    Ok(cfg) => cfg,
                    Err(e) => {
                        eprintln!("Failed to parse {}: {}. Using defaults.", path, e);
                        Config::default()
                    }
                },
                Err(e) => {
                    eprintln!("Failed to read {}: {}. Using defaults.", path, e);
                    Config::default()
                }
            }
        } else {
            eprintln!("{} not found. Using defaults.", path);
            Config::default()
        }
    }
    pub fn save(&self, path: &str) -> std::io::Result<()> {
        let toml_str = toml::to_string_pretty(self).expect("serialize config");
        fs::write(path, toml_str)
    }
}