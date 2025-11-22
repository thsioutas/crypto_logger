use std::{collections::HashSet, time::Duration};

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
    interval: Duration,
    historical_days: Option<u32>,
}

impl Logger {
    pub fn from_config(config: crate::config::Config) -> Result<Self, LoggerError> {
        // TODO: match feeder
        let feeder = CoinGeckoFeeder::new(
            config.feeder.base_url,
            config.pairs.coins.clone(),
            config.pairs.vs_currency.clone(),
        );
        // TODO: match output
        let sink = CsvSink::new(config.output.path);

        Ok(Self {
            feeder,
            sink,
            coins: config.pairs.coins,
            vs_currency: config.pairs.vs_currency,
            interval: Duration::from_secs(config.interval.seconds),
            historical_days: config.historical.map(|v| v.days),
        })
    }

    pub async fn run(self) -> Result<(), LoggerError> {
        for coin in self.coins {
            if !self.sink.file_exists_for(&coin, &self.vs_currency)
                && self.historical_days.is_some()
            {
                let data = self
                    .feeder
                    .fetch_historical(&coin, &self.vs_currency, self.historical_days.unwrap())
                    .await?;
                self.sink
                    .write_historical(&coin, &self.vs_currency, &data)?;
            }
        }
        let mut ticker = tokio::time::interval(self.interval);
        loop {
            ticker.tick().await;

            let data = self.feeder.fetch_prices().await?;
            self.sink.write_batch(&data)?;
        }
    }
}
