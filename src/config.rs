use serde::Deserialize;
use std::fs;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Failed to read config file: {0}")]
    Io(#[from] std::io::Error),
    #[error("Failed to parse TOML: {0}")]
    Toml(#[from] toml::de::Error),
}

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub wallet: WalletConfig,
    pub pools: PoolsConfig,
    pub hardware: HardwareConfig,
    pub anti_freeze: AntiFreezeConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct WalletConfig {
    pub address: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct PoolsConfig {
    pub nodes: Vec<PoolNodeConfig>,
    #[serde(default)]
    pub split: Option<SplitConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct PoolNodeConfig {
    pub name: String,
    pub url: String,
    pub tls: bool,
    pub priority: u8,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SplitConfig {
    pub enabled: bool,
    pub primary_ratio: f64,
    pub secondary_ratio: f64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct HardwareConfig {
    pub auto_profile: bool,
    pub leave_cores_free: usize,
    pub max_cpu_percent: f32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AntiFreezeConfig {
    pub enabled: bool,
    pub check_interval_ms: u64,
    pub critical_ram_mb: u64,
    pub thermal_limit_c: f32,
}

pub fn load(path: &str) -> Result<Config, ConfigError> {
    let content = fs::read_to_string(path)?;
    let cfg: Config = toml::from_str(&content)?;
    Ok(cfg)
}
