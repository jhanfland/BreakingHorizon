/// Canonical data model (the "Canonical Spine").
///
/// Every data source is normalised into `OddsEvent` before being written
/// to Redis. This ensures downstream services (inference, api) never need
/// to know which source produced the data.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OddsEvent {
    /// Unix timestamp in milliseconds at the moment of ingestion.
    pub ingested_at_ms: u64,
    /// Source identifier, e.g. "oddsjam", "opticopdds", "bitquery".
    pub source: String,
    /// Market identifier shared across sources for the same outcome.
    pub market_id: String,
    /// Human-readable label, e.g. "Lakers ML" or "Polymarket: BTC > 100k".
    pub label: String,
    /// Implied probability as a decimal in [0, 1].
    pub implied_prob: f64,
    /// Raw decimal odds (e.g. 2.10).
    pub decimal_odds: f64,
    /// Liquidity available at this price, in USD.
    pub liquidity_usd: Option<f64>,
    /// Whether this event originates from a decentralised prediction market.
    pub is_prediction_market: bool,
}
