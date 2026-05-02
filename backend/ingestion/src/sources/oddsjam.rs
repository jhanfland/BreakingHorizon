/// The Odds API source — live odds across 70+ sports and 40+ bookmakers.
///
/// Free tier: 500 credits/month (sign up at https://the-odds-api.com — no credit card).
/// Credits are consumed per response row (bookmaker × market × outcome).
///
/// Credit budgeting:
///   - Default: 2 sports, h2h only = ~40 credits/call
///   - Default poll interval: 3600s (1 hr) — fits free tier indefinitely
///   - For paid tiers set ODDS_API_POLL_SECS=30 and expand SPORTS/MARKETS
///
/// Env vars:
///   THE_ODDS_API_KEY   — required
///   ODDS_API_POLL_SECS — optional, default 3600

use anyhow::{Context, Result};
use redis::aio::MultiplexedConnection;
use serde::Deserialize;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{error, info, warn};

use crate::canonical::OddsEvent;

/// Sports polled each cycle. Keep this short on the free tier.
const SPORTS: &[&str] = &["basketball_nba", "americanfootball_nfl"];

/// Markets requested. "h2h" only = fewest credits; add "spreads,totals" on paid tier.
const MARKETS: &str = "h2h";

#[derive(Debug, Deserialize)]
struct ApiEvent {
    id: String,
    sport_key: String,
    home_team: String,
    away_team: String,
    bookmakers: Vec<Bookmaker>,
}

#[derive(Debug, Deserialize)]
struct Bookmaker {
    key: String,
    markets: Vec<Market>,
}

#[derive(Debug, Deserialize)]
struct Market {
    key: String,
    outcomes: Vec<Outcome>,
}

#[derive(Debug, Deserialize)]
struct Outcome {
    name: String,
    price: f64,
}

pub async fn run(mut con: MultiplexedConnection) -> Result<()> {
    let api_key = std::env::var("THE_ODDS_API_KEY")
        .expect("THE_ODDS_API_KEY required — free at https://the-odds-api.com");

    let poll_secs: u64 = std::env::var("ODDS_API_POLL_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3600); // 1-hour default preserves 500 free credits/month

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()?;

    info!(
        "The Odds API source started (sports: {:?}, interval: {}s)",
        SPORTS, poll_secs
    );

    loop {
        let mut total = 0usize;
        for sport in SPORTS {
            match fetch_sport(&client, &api_key, sport).await {
                Ok(events) => {
                    let ts = now_ms();
                    let event_count = events.len();
                    for event in &events {
                        for bm in &event.bookmakers {
                            for mkt in &bm.markets {
                                for outcome in &mkt.outcomes {
                                    let ev = normalise(event, bm, mkt, outcome, ts);
                                    publish(&mut con, &ev).await?;
                                    total += 1;
                                }
                            }
                        }
                    }
                    info!("the_odds_api: {} events for {sport}", event_count);
                }
                Err(e) => error!("the_odds_api error ({sport}): {e}"),
            }
            // Brief gap between sport requests
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
        }
        info!("the_odds_api: published {total} outcomes this cycle");
        tokio::time::sleep(tokio::time::Duration::from_secs(poll_secs)).await;
    }
}

async fn fetch_sport(
    client: &reqwest::Client,
    api_key: &str,
    sport: &str,
) -> Result<Vec<ApiEvent>> {
    // NOTE: api_key is a query param per The Odds API spec — avoid logging the full URL.
    let url = format!(
        "https://api.the-odds-api.com/v4/sports/{sport}/odds\
         ?apiKey={api_key}&regions=us,us2,uk&markets={MARKETS}&oddsFormat=decimal"
    );

    let resp = client
        .get(&url)
        .send()
        .await
        .context("the_odds_api request failed")?;

    match resp.status().as_u16() {
        200 => Ok(resp.json::<Vec<ApiEvent>>().await?),
        401 => anyhow::bail!("invalid THE_ODDS_API_KEY"),
        429 => {
            warn!("the_odds_api rate-limited — backing off 120s");
            tokio::time::sleep(tokio::time::Duration::from_secs(120)).await;
            anyhow::bail!("rate limited");
        }
        code => anyhow::bail!("unexpected status {code}"),
    }
}

fn normalise(
    event: &ApiEvent,
    bm: &Bookmaker,
    mkt: &Market,
    outcome: &Outcome,
    ts: u64,
) -> OddsEvent {
    OddsEvent {
        ingested_at_ms: ts,
        source: format!("the_odds_api:{}", bm.key),
        market_id: format!("{}:{}:{}:{}", event.sport_key, event.id, mkt.key, outcome.name),
        label: format!(
            "{} vs {} — {} ({})",
            event.home_team, event.away_team, outcome.name, mkt.key
        ),
        implied_prob: (1.0 / outcome.price).min(1.0),
        decimal_odds: outcome.price,
        liquidity_usd: None,
        is_prediction_market: false,
    }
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

    fn make_outcome(price: f64) -> Outcome {
        Outcome { name: "Team A".to_string(), price }
    }

    #[test]
    fn implied_prob_from_decimal_odds() {
        let ev = make_outcome(2.0);
        let bm = Bookmaker { key: "fanduel".to_string(), markets: vec![] };
        let mkt = Market { key: "h2h".to_string(), outcomes: vec![] };
        let event = ApiEvent {
            id: "abc".to_string(),
            sport_key: "basketball_nba".to_string(),
            home_team: "Lakers".to_string(),
            away_team: "Celtics".to_string(),
            bookmakers: vec![],
        };
        let result = normalise(&event, &bm, &mkt, &ev, 0);
        assert!((result.implied_prob - 0.5).abs() < 1e-9);
        assert_eq!(result.decimal_odds, 2.0);
        assert!(!result.is_prediction_market);
    }

    #[test]
    fn very_short_odds_capped_at_one() {
        // A negative favourite with tiny decimal odds should not exceed 1.0 implied prob
        let ev = make_outcome(1.01);
        let bm = Bookmaker { key: "draftkings".to_string(), markets: vec![] };
        let mkt = Market { key: "h2h".to_string(), outcomes: vec![] };
        let event = ApiEvent {
            id: "xyz".to_string(),
            sport_key: "americanfootball_nfl".to_string(),
            home_team: "Chiefs".to_string(),
            away_team: "Raiders".to_string(),
            bookmakers: vec![],
        };
        let result = normalise(&event, &bm, &mkt, &ev, 0);
        assert!(result.implied_prob <= 1.0);
    }
}
