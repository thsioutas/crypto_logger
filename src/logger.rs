use std::{collections::HashSet, time::Duration};

use chrono::Utc;
use thiserror::Error;

use crate::{
    coin_gecko::{CoinGeckoFeeder, CoinGeckoFeederError},
    sink::{CsvSink, CsvSinkError},
};

#[derive(Error, Debug)]
pub enum LoggerError {
    #[error("failed to initialize csv sink: {0}")]
    CsvSinkInit(#[from] CsvSinkError),
    #[error("failed to fetch data: {0}")]
    CoinGeckoFeeder(#[from] CoinGeckoFeederError),
}

pub struct Logger {
    // TODO: dyn or enum
    feeder: CoinGeckoFeeder,
    // TODO: dyn or enum
    sink: CsvSink,
    coins: HashSet<String>,
    vs_currency: String,
    live_interval: Option<Duration>,
    historical_days: Option<u32>,
}

impl Logger {
    pub fn from_config(config: crate::config::Config) -> Result<Self, LoggerError> {
        // TODO: match feeder
        let feeder = CoinGeckoFeeder::new(
            config.feeder.base_url,
            config.pairs.coins.clone(),
            config.pairs.vs_currency.clone(),
        )?;
        // TODO: match output
        let sink = CsvSink::new(config.output.path);

        Ok(Self {
            feeder,
            sink,
            coins: config.pairs.coins,
            vs_currency: config.pairs.vs_currency,
            live_interval: config.live.map(|live| Duration::from_secs(live.seconds)),
            historical_days: config.historical.map(|v| v.days),
        })
    }

    pub async fn run(self) -> Result<(), LoggerError> {
        for coin in self.coins {
            let last_ts_opt = self.sink.last_timestamp_for(&coin, &self.vs_currency)?;
            match last_ts_opt {
                None => {
                    // No file yet -> full bootstrap
                    if let Some(historical_days) = self.historical_days {
                        let data = self
                            .feeder
                            .fetch_historical(&coin, &self.vs_currency, historical_days)
                            .await?;
                        self.sink
                            .write_historical(&coin, &self.vs_currency, &data)?;
                    }
                }
                Some(last_ts) => {
                    let now = Utc::now();
                    // File exists -> get only missing data
                    if last_ts < now {
                        let fetched = self
                            .feeder
                            .fetch_historical_range(&coin, &self.vs_currency, last_ts, now)
                            .await?;

                        // Drop any point that is <= last_ts to avoid duplicates
                        let new_points: Vec<_> = fetched
                            .into_iter()
                            .filter(|p| p.timestamp > last_ts)
                            .collect();

                        if !new_points.is_empty() {
                            self.sink.write_batch(&new_points)?;
                        }
                    }
                }
            }
        }

        if let Some(interval) = self.live_interval {
            let mut ticker = tokio::time::interval(interval);
            loop {
                ticker.tick().await;

                let data = self.feeder.fetch_prices().await?;
                self.sink.write_batch(&data)?;
            }
        } else {
            let data = self.feeder.fetch_prices().await?;
            self.sink.write_batch(&data)?;
            Ok(())
        }
    }
}
