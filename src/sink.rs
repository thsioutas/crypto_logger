use chrono::{DateTime, Utc};
use csv::{ReaderBuilder, WriterBuilder};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::path::PathBuf;
use thiserror::Error;

use crate::types::PricePoint;

#[derive(Error, Debug)]
pub enum CsvSinkError {
    #[error("failed to open csv file: {0}")]
    OpenFile(String),
    #[error("failed to seriliaze input data: {0}")]
    DataSerialization(String),
    #[error("failed to flush data: {0}")]
    Flush(String),
}

pub struct CsvSink {
    output_dir: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct PriceRow {
    timestamp: DateTime<Utc>,
    price: f64,
}

impl CsvSink {
    pub fn new(output_dir: PathBuf) -> Self {
        Self { output_dir }
    }

    fn filename(&self, coin_id: &str, currency: &str) -> String {
        format!(
            "{}/{}_{}.csv",
            self.output_dir.display(),
            coin_id.to_lowercase(),
            currency.to_lowercase()
        )
    }

    pub fn file_exists_for(&self, coin_id: &str, vs_currency: &str) -> bool {
        let filename = self.filename(coin_id, vs_currency);

        std::path::Path::new(&filename).exists()
    }

    pub fn write_batch(&self, data: &[PricePoint]) -> Result<(), CsvSinkError> {
        for point in data {
            let filename = self.filename(&point.coin_id, &point.currency);

            let file_exists = std::path::Path::new(&filename).exists();

            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&filename)
                .map_err(|err| CsvSinkError::OpenFile(err.to_string()))?;

            let mut writer = WriterBuilder::new()
                .has_headers(!file_exists)
                .from_writer(file);

            writer
                .serialize(&PriceRow {
                    timestamp: point.timestamp,
                    price: point.price,
                })
                .map_err(|err| CsvSinkError::DataSerialization(err.to_string()))?;

            writer
                .flush()
                .map_err(|err| CsvSinkError::Flush(err.to_string()))?;
        }

        Ok(())
    }

    pub fn write_historical(
        &self,
        coin_id: &str,
        vs_currency: &str,
        data: &[PricePoint],
    ) -> Result<(), CsvSinkError> {
        let filename = self.filename(coin_id, vs_currency);

        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&filename)
            .map_err(|err| CsvSinkError::OpenFile(err.to_string()))?;

        let mut writer = WriterBuilder::new()
            .has_headers(true) // should be executed only for new files
            .from_writer(file);
        for point in data {
            writer
                .serialize(&PriceRow {
                    timestamp: point.timestamp,
                    price: point.price,
                })
                .map_err(|err| CsvSinkError::DataSerialization(err.to_string()))?;
        }
        writer
            .flush()
            .map_err(|err| CsvSinkError::Flush(err.to_string()))?;

        Ok(())
    }

    pub fn last_timestamp_for(
        &self,
        coin_id: &str,
        vs_currency: &str,
    ) -> Result<Option<DateTime<Utc>>, CsvSinkError> {
        let filename = self.filename(coin_id, vs_currency);
        if !std::path::Path::new(&filename).exists() {
            return Ok(None);
        }

        let file = File::open(&filename).map_err(|e| CsvSinkError::OpenFile(e.to_string()))?;
        let mut rdr = ReaderBuilder::new().has_headers(true).from_reader(file);

        let mut last_ts: Option<DateTime<Utc>> = None;
        for result in rdr.deserialize::<PriceRow>() {
            let row = result.map_err(|e| CsvSinkError::DataSerialization(e.to_string()))?;
            last_ts = Some(row.timestamp);
        }

        Ok(last_ts)
    }
}
