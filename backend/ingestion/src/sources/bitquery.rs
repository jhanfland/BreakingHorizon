/// Kalshi source — regulated US prediction market contracts.
///
/// Free account required at https://kalshi.com (no credit card).
/// Authentication: email + password → session token (auto-refreshed on 401).
///
/// Env vars:
///   KALSHI_EMAIL    — required
///   KALSHI_PASSWORD — required
///
/// Prices are in cents (0–99); converted to implied probability [0, 1].

use anyhow::{Context, Result};
use redis::aio::MultiplexedConnection;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{error, info, warn};

use crate::canonical::OddsEvent;

const BASE_URL: &str = "https://trading-api.kalshi.com/trade-api/v2";
const POLL_SECS: u64 = 30;

#[derive(Serialize)]
struct LoginRequest<'a> {
    email: &'a str,
    password: &'a str,
}

#[derive(Deserialize)]
struct LoginResponse {
    token: String,
}

#[derive(Debug, Deserialize)]
struct MarketsResponse {
    markets: Vec<KalshiMarket>,
}

#[derive(Debug, Deserialize)]
struct KalshiMarket {
    ticker: String,
    title: String,
    /// Best bid price for "Yes" contract, in cents (0–99)
    yes_bid: Option<i32>,
    /// Last traded price, in cents — fallback when bid is absent
    last_price: Option<i32>,
    open_interest: Option<i64>,
    status: String,
}

pub async fn run(mut con: MultiplexedConnection) -> Result<()> {
    let email = std::env::var("KALSHI_EMAIL").unwrap_or_default();
    let password = std::env::var("KALSHI_PASSWORD").unwrap_or_default();

    if email.is_empty() || password.is_empty() {
        warn!(
            "Kalshi source disabled — KALSHI_EMAIL / KALSHI_PASSWORD not set. \
             Sign up free at https://kalshi.com and add credentials to .env to enable."
        );
        // Park the task so tokio::try_join! doesn't resolve early
        std::future::pending::<()>().await;
        return Ok(());
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()?;

    info!("Kalshi source starting — authenticating");
    let mut token = login(&client, &email, &password).await?;
    info!("Kalshi source authenticated");

    loop {
        match fetch_markets(&client, &token).await {
            Ok(markets) => {
                let count = markets.len();
                let ts = now_ms();
                for market in &markets {
                    for ev in to_odds_events(market, ts) {
                        if let Err(e) = publish(&mut con, &ev).await {
                            error!("kalshi publish error: {e}");
                        }
                    }
                }
                info!("kalshi: ingested {count} markets");
            }
            Err(e) => {
                warn!("kalshi fetch error: {e} — re-authenticating");
                match login(&client, &email, &password).await {
                    Ok(t) => token = t,
                    Err(auth_err) => error!("kalshi re-auth failed: {auth_err}"),
                }
            }
        }
        tokio::time::sleep(tokio::time::Duration::from_secs(POLL_SECS)).await;
    }
}

async fn login(client: &reqwest::Client, email: &str, password: &str) -> Result<String> {
    let resp = client
        .post(format!("{BASE_URL}/login"))
        .json(&LoginRequest { email, password })
        .send()
        .await
        .context("kalshi login request failed")?;

    if !resp.status().is_success() {
        anyhow::bail!("kalshi login failed: status {}", resp.status());
    }
    let body: LoginResponse = resp.json().await?;
    Ok(body.token)
}

async fn fetch_markets(client: &reqwest::Client, token: &str) -> Result<Vec<KalshiMarket>> {
    let resp = client
        .get(format!("{BASE_URL}/markets?status=open&limit=200"))
        .header("Authorization", token)
        .send()
        .await
        .context("kalshi markets request failed")?;

    if resp.status() == 401 {
        anyhow::bail!("kalshi token expired");
    }
    if !resp.status().is_success() {
        anyhow::bail!("kalshi markets status {}", resp.status());
    }
    Ok(resp.json::<MarketsResponse>().await?.markets)
}

/// Convert a Kalshi market to two `OddsEvent`s (Yes / No).
/// Returns empty vec for non-open markets or markets without a usable price.
fn to_odds_events(market: &KalshiMarket, ts: u64) -> Vec<OddsEvent> {
    if market.status != "open" {
        return vec![];
    }
    // Prefer bid; fall back to last traded price
    let yes_cents = match market.yes_bid.or(market.last_price) {
        Some(c) if c > 0 && c < 100 => c,
        _ => return vec![],
    };

    let yes_prob = yes_cents as f64 / 100.0;
    let no_prob = 1.0 - yes_prob;
    let liquidity = market.open_interest.map(|oi| oi as f64);

    vec![
        OddsEvent {
            ingested_at_ms: ts,
            source: "kalshi".to_string(),
            market_id: format!("kalshi:{}:yes", market.ticker),
            label: format!("{} — Yes", market.title),
            implied_prob: yes_prob,
            decimal_odds: 1.0 / yes_prob,
            liquidity_usd: liquidity,
            is_prediction_market: true,
        },
        OddsEvent {
            ingested_at_ms: ts,
            source: "kalshi".to_string(),
            market_id: format!("kalshi:{}:no", market.ticker),
            label: format!("{} — No", market.title),
            implied_prob: no_prob,
            decimal_odds: 1.0 / no_prob,
            liquidity_usd: liquidity,
            is_prediction_market: true,
        },
    ]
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

    fn make_market(ticker: &str, status: &str, yes_bid: Option<i32>, last: Option<i32>) -> KalshiMarket {
        KalshiMarket {
            ticker: ticker.to_string(),
            title: format!("Test market {ticker}"),
            yes_bid,
            last_price: last,
            open_interest: Some(1000),
            status: status.to_string(),
        }
    }

    #[test]
    fn produces_yes_no_pair_from_bid() {
        let mkt = make_market("TEST-1", "open", Some(65), None);
        let events = to_odds_events(&mkt, 0);
        assert_eq!(events.len(), 2);
        let yes = &events[0];
        let no = &events[1];
        assert!((yes.implied_prob - 0.65).abs() < 1e-9);
        assert!((no.implied_prob - 0.35).abs() < 1e-9);
        // Probabilities must sum to 1.0
        assert!((yes.implied_prob + no.implied_prob - 1.0).abs() < 1e-9);
    }

    #[test]
    fn falls_back_to_last_price_when_no_bid() {
        let mkt = make_market("TEST-2", "open", None, Some(40));
        let events = to_odds_events(&mkt, 0);
        assert_eq!(events.len(), 2);
        assert!((events[0].implied_prob - 0.40).abs() < 1e-9);
    }

    #[test]
    fn skips_non_open_market() {
        let mkt = make_market("TEST-3", "settled", Some(65), None);
        assert!(to_odds_events(&mkt, 0).is_empty());
    }

    #[test]
    fn skips_boundary_prices() {
        // 0 and 100 cents are invalid (certain outcome, no trade)
        assert!(to_odds_events(&make_market("T0", "open", Some(0), None), 0).is_empty());
        assert!(to_odds_events(&make_market("T100", "open", Some(100), None), 0).is_empty());
    }
}
