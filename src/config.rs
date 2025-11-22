use serde::Deserialize;
use std::{collections::HashSet, path::PathBuf};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("failed to translate file path into string")]
    FilePathIntoString,
    #[error("failed to translate settings: {0}")]
    SettingsInit(String),
    #[error("failed to deserialize the given config: {0}")]
    Deserialize(String),
}

#[derive(Deserialize, Debug)]
pub struct Config {
    pub feeder: FeederConfig,
    pub pairs: PairsConfig,
    pub interval: IntervalConfig,
    pub output: OutputConfig,
    pub historical: Option<HistoricalConfig>,
}

#[derive(Debug, Deserialize)]
pub struct FeederConfig {
    pub kind: String,     // "coingecko", "binance", ...
    pub base_url: String, // e.g. https://api.coingecko.com/api/v3
}

#[derive(Debug, Deserialize)]
pub struct PairsConfig {
    pub coins: HashSet<String>, // ["solana", "cardano"]
    pub vs_currency: String,    // "eur", "usd", ...
}

#[derive(Debug, Deserialize)]
pub struct IntervalConfig {
    pub seconds: u64,
}

#[derive(Debug, Deserialize)]
pub struct HistoricalConfig {
    pub days: u32,
}

#[derive(Debug, Deserialize)]
pub struct OutputConfig {
    pub format: String, // "csv" | "sqlite"
    pub path: PathBuf,  // directory for CSV, file for sqlite
}

impl Config {
    pub fn load(path: PathBuf) -> Result<Self, ConfigError> {
        let filename = path
            .into_os_string()
            .into_string()
            .map_err(|_| ConfigError::FilePathIntoString)?;
        let config = config::Config::builder()
            .add_source(config::File::with_name(&filename))
            .build()
            .map_err(|err| ConfigError::SettingsInit(err.to_string()))?
            .try_deserialize()
            .map_err(|err| ConfigError::Deserialize(err.to_string()))?;
        Ok(config)
    }
}
