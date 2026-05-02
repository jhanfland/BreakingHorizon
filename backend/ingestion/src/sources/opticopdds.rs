/// Polymarket source — decentralised prediction market prices.
///
/// No API key required. Uses the public Gamma REST API:
///   https://gamma-api.polymarket.com/markets
///
/// Provides real-time implied probabilities and liquidity for all active
/// markets. Publishes to the `odds:live` Redis stream alongside sportsbook odds
/// to enable cross-platform arbitrage detection.

use anyhow::{Context, Result};
use redis::aio::MultiplexedConnection;
use serde::Deserialize;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{error, info};

use crate::canonical::OddsEvent;

const BASE_URL: &str = "https://gamma-api.polymarket.com";
const POLL_SECS: u64 = 30;
const PAGE_SIZE: u32 = 100;

/// Gamma API market shape.
/// `outcome_prices` and `outcomes` are JSON-encoded string arrays,
/// e.g. `"[\"0.65\",\"0.35\"]"` — Polymarket's own quirk.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PolyMarket {
    id: String,
    question: String,
    outcome_prices: Option<String>,
    outcomes: Option<String>,
    liquidity: Option<String>,
    active: Option<bool>,
    closed: Option<bool>,
}

pub async fn run(mut con: MultiplexedConnection) -> Result<()> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()?;

    info!("Polymarket source started — no API key required");

    loop {
        match fetch_markets(&client).await {
            Ok(markets) => {
                let count = markets.len();
                let ts = now_ms();
                for market in &markets {
                    if let Some(events) = to_odds_events(market, ts) {
                        for ev in events {
                            if let Err(e) = publish(&mut con, &ev).await {
                                error!("polymarket publish error: {e}");
                            }
                        }
                    }
                }
                info!("polymarket: ingested {count} markets");
            }
            Err(e) => error!("polymarket fetch error: {e}"),
        }
        tokio::time::sleep(tokio::time::Duration::from_secs(POLL_SECS)).await;
    }
}

async fn fetch_markets(client: &reqwest::Client) -> Result<Vec<PolyMarket>> {
    let url = format!("{BASE_URL}/markets?closed=false&active=true&limit={PAGE_SIZE}");
    let resp = client
        .get(&url)
        .send()
        .await
        .context("polymarket request failed")?;

    if !resp.status().is_success() {
        anyhow::bail!("polymarket returned status {}", resp.status());
    }
    Ok(resp.json::<Vec<PolyMarket>>().await?)
}

/// Convert a raw Polymarket entry into one `OddsEvent` per outcome.
/// Prices are already implied probabilities in [0, 1].
fn to_odds_events(market: &PolyMarket, ts: u64) -> Option<Vec<OddsEvent>> {
    if market.closed.unwrap_or(false) || !market.active.unwrap_or(true) {
        return None;
    }

    let prices: Vec<String> =
        serde_json::from_str(market.outcome_prices.as_deref().unwrap_or("[]")).ok()?;
    let outcomes: Vec<String> =
        serde_json::from_str(market.outcomes.as_deref().unwrap_or("[\"Yes\",\"No\"]")).ok()?;

    let liquidity: Option<f64> = market.liquidity.as_deref().and_then(|s| s.parse().ok());

    let events: Vec<OddsEvent> = prices
        .iter()
        .zip(outcomes.iter())
        .filter_map(|(price_str, outcome)| {
            let p: f64 = price_str.parse().ok()?;
            if p <= 0.0 {
                return None;
            }
            Some(OddsEvent {
                ingested_at_ms: ts,
                source: "polymarket".to_string(),
                market_id: format!("polymarket:{}:{}", market.id, outcome),
                label: format!("{} — {}", market.question, outcome),
                implied_prob: p,
                decimal_odds: 1.0 / p,
                liquidity_usd: liquidity,
                is_prediction_market: true,
            })
        })
        .collect();

    if events.is_empty() { None } else { Some(events) }
}

async fn publish(con: &mut MultiplexedConnection, ev: &OddsEvent) -> Result<()> {
    let payload = serde_json::to_string(ev)?;
    let _: () = redis::cmd("XADD")
        .arg("odds:live")
        .arg("*")
        .arg("data")
        .arg(&payload)
        .query_async(con)
        .await?;
    Ok(())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_market(prices: &str, outcomes: &str, active: bool, closed: bool) -> PolyMarket {
        PolyMarket {
            id: "mkt1".to_string(),
            question: "Will X happen?".to_string(),
            outcome_prices: Some(prices.to_string()),
            outcomes: Some(outcomes.to_string()),
            liquidity: Some("5000.00".to_string()),
            active: Some(active),
            closed: Some(closed),
        }
    }

    #[test]
    fn parses_yes_no_market() {
        let mkt = make_market(r#"["0.65","0.35"]"#, r#"["Yes","No"]"#, true, false);
        let events = to_odds_events(&mkt, 0).expect("should produce events");
        assert_eq!(events.len(), 2);
        let yes = &events[0];
        assert!((yes.implied_prob - 0.65).abs() < 1e-9);
        assert!((yes.decimal_odds - 1.0 / 0.65).abs() < 1e-6);
        assert!(yes.is_prediction_market);
        assert_eq!(yes.liquidity_usd, Some(5000.0));
    }

    #[test]
    fn skips_closed_market() {
        let mkt = make_market(r#"["0.5","0.5"]"#, r#"["Yes","No"]"#, true, true);
        assert!(to_odds_events(&mkt, 0).is_none());
    }

    #[test]
    fn skips_zero_price_outcome() {
        // A zero-price outcome (delisted) should be filtered out
        let mkt = make_market(r#"["0.0","1.0"]"#, r#"["Yes","No"]"#, true, false);
        let events = to_odds_events(&mkt, 0).expect("should produce events");
        assert_eq!(events.len(), 1); // only the "No" at 1.0 survives
    }
}
