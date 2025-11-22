#[derive(Debug, serde::Serialize)]
pub struct PricePoint {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub coin_id: String,
    pub currency: String,
    pub price: f64,
}
