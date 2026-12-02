//! Configuration management

use serde::{Deserialize, Serialize};
use figment::{Figment, providers::{Toml, Env, Format}};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub ml: MlConfig,
    pub gateway: GatewayConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: usize,
    pub request_timeout_secs: u64,
    pub max_body_size_mb: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub acquire_timeout_secs: u64,
    pub idle_timeout_secs: u64,
    pub max_lifetime_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisConfig {
    pub url: String,
    pub pool_size: u32,
    pub connection_timeout_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MlConfig {
    pub model_dir: PathBuf,
    pub default_model: String,
    pub inference_batch_size: usize,
    pub use_gpu: bool,
    pub model_cache_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayConfig {
    pub url: String,
    pub timeout_secs: u64,
    pub sync_interval_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub format: String, // "json" or "pretty"
    pub file_path: Option<PathBuf>,
    pub max_file_size_mb: u64,
    pub max_files: u32,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let config: Config = Figment::new()
            .merge(Toml::file("config.toml"))
            .merge(Env::prefixed("TRAFFIC_").map(|key| {
                key.as_str().replace("__", "_").replacen('_', ".", 1).into()
            }))
            .extract()?;
        
        Ok(config)
    }
    
    pub fn database_url(&self) -> &str {
        &self.database.url
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "0.0.0.0".into(),
                port: 8080,
                workers: num_cpus::get(),
                request_timeout_secs: 30,
                max_body_size_mb: 10,
            },
            database: DatabaseConfig {
                url: "mysql://traffic_user:traffic_pass@localhost:3306/traffic_data".into(),
                max_connections: 20,
                min_connections: 5,
                acquire_timeout_secs: 10,
                idle_timeout_secs: 600,
                max_lifetime_secs: 1800,
            },
            redis: RedisConfig {
                url: "redis://localhost:6379".into(),
                pool_size: 10,
                connection_timeout_secs: 5,
            },
            ml: MlConfig::default(),
            gateway: GatewayConfig {
                url: "http://localhost:3000".into(),
                timeout_secs: 10,
                sync_interval_secs: 300,
            },
            logging: LoggingConfig {
                level: "info".into(),
                format: "pretty".into(),
                file_path: None,
                max_file_size_mb: 100,
                max_files: 10,
            },
        }
    }
}
impl Default for MlConfig {
    fn default() -> Self {
        Self {
            model_dir: PathBuf::from("./models"),
            default_model: "arima_v1".into(),
            inference_batch_size: 32,
            use_gpu: false,
            model_cache_size: 5,
        }
    }
}
