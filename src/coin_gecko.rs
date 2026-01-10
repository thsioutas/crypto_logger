use chrono::{DateTime, Utc};
use reqwest::{header, Client};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use thiserror::Error;

use crate::types::PricePoint;

#[derive(Error, Debug)]
pub enum CoinGeckoFeederError {
    #[error("failed to build HTTP client: {0}")]
    ClientBuild(String),
    #[error("failed to send GET request: {0}")]
    SendGetRequest(String),
    #[error("unexpected status code: {0}")]
    UnexpectedStatusCode(String),
    #[error("unexpected body format: {0}")]
    UnexpectedBodyFormat(String),
    #[error("failed to translate timestamp")]
    TimestampTranslation,
}

pub struct CoinGeckoFeeder {
    client: Client,
    base_url: String,
    coins: HashSet<String>,
    vs_currency: String,
}

// Response structure is dynamic; we can deserialize into a nested map:
// { "<coin>": { "<currency>": <price> } }
type PriceResponse = HashMap<String, HashMap<String, f64>>;

#[derive(Deserialize)]
struct MarketChartResponse {
    prices: Vec<(f64, f64)>, // (timestamp_ms, price)
}

impl CoinGeckoFeeder {
    pub fn new(base_url: String, coins: HashSet<String>, vs_currency: String) -> Result<Self, CoinGeckoFeederError> {
        let mut headers = header::HeaderMap::new();
        headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static("application/json"),
        );

        let client = Client::builder()
            .user_agent("crypto_logger/1.0")
            .default_headers(headers)
            .build()
            .map_err(|e| CoinGeckoFeederError::ClientBuild(e.to_string()))?;

        Ok(Self {
            client,
            base_url,
            coins,
            vs_currency,
        })
    }

    pub async fn fetch_prices(&self) -> Result<Vec<PricePoint>, CoinGeckoFeederError> {
        if self.coins.is_empty() {
            return Ok(vec![]);
        }

        let ids = self.coins.clone().into_iter().collect::<Vec<_>>().join(",");
        let url = format!(
            "{}/simple/price?ids={}&vs_currencies={}",
            self.base_url, ids, self.vs_currency
        );

        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|err| CoinGeckoFeederError::SendGetRequest(err.to_string()))?
            .error_for_status()
            .map_err(|err| CoinGeckoFeederError::UnexpectedStatusCode(err.to_string()))?
            .json::<PriceResponse>()
            .await
            .map_err(|err| CoinGeckoFeederError::UnexpectedBodyFormat(err.to_string()))?;

        let now = Utc::now();
        let mut points = Vec::new();

        for (coin_id, map) in resp {
            if let Some(price) = map.get(&self.vs_currency) {
                points.push(PricePoint {
                    timestamp: now,
                    coin_id,
                    currency: self.vs_currency.clone(),
                    price: *price,
                });
            }
        }

        Ok(points)
    }

    async fn fetch_data(
        &self,
        url: String,
        coin_id: &str,
        vs_currency: &str,
    ) -> Result<Vec<PricePoint>, CoinGeckoFeederError> {
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|err| CoinGeckoFeederError::SendGetRequest(err.to_string()))?
            .error_for_status()
            .map_err(|err| CoinGeckoFeederError::UnexpectedStatusCode(err.to_string()))?
            .json::<MarketChartResponse>()
            .await
            .map_err(|err| CoinGeckoFeederError::UnexpectedBodyFormat(err.to_string()))?;

        let data: Vec<PricePoint> = resp
            .prices
            .into_iter()
            .map(|(timestamp_ms, price)| {
                let millis = timestamp_ms.round() as i64;
                let timestamp = DateTime::<Utc>::from_timestamp_millis(millis)
                    .ok_or(CoinGeckoFeederError::TimestampTranslation)?;

                Ok(PricePoint {
                    timestamp,
                    coin_id: coin_id.to_string(),
                    currency: vs_currency.to_string(),
                    price,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(data)
    }

    /// Fetch N days of historical price data for a given coin
    pub async fn fetch_historical(
        &self,
        coin_id: &str,
        vs_currency: &str,
        days: u32,
    ) -> Result<Vec<PricePoint>, CoinGeckoFeederError> {
        let url = format!(
            "{}/coins/{}/market_chart?vs_currency={}&days={}",
            self.base_url, coin_id, vs_currency, days
        );

        self.fetch_data(url, coin_id, vs_currency).await
    }

    /// Fetch historical price data for a given coin for a given range
    pub async fn fetch_historical_range(
        &self,
        coin_id: &str,
        vs_currency: &str,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<PricePoint>, CoinGeckoFeederError> {
        let from_secs = from.timestamp();
        let to_secs = to.timestamp();

        let url = format!(
            "{}/coins/{}/market_chart/range?vs_currency={}&from={}&to={}",
            self.base_url, coin_id, vs_currency, from_secs, to_secs
        );

        self.fetch_data(url, coin_id, vs_currency).await
    }
}
