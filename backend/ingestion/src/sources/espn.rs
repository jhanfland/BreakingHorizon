/// ESPN unofficial API source — live scores and injury reports (no API key required).
///
/// ESPN's public endpoints are undocumented but stable and widely used.
/// This source feeds the `altdata:live` Redis stream (separate from `odds:live`)
/// for use by the inference service as feature engineering inputs:
///
///   - Live game scores: detect lead changes that trigger line movements
///   - Game status: know when a game goes to overtime, affecting totals
///
/// Scoreboards polled every POLL_SECS seconds.

use anyhow::{Context, Result};
use redis::aio::MultiplexedConnection;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{error, info};

const POLL_SECS: u64 = 15;

/// Published to the `altdata:live` Redis stream.
#[derive(Debug, Serialize)]
pub struct AltDataEvent {
    pub ingested_at_ms: u64,
    pub kind: &'static str,
    pub sport: &'static str,
    pub league: &'static str,
    pub event_id: String,
    pub payload: serde_json::Value,
}

// ── ESPN response shapes ──────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
struct Scoreboard {
    events: Option<Vec<EspnEvent>>,
}

#[derive(Debug, Deserialize)]
struct EspnEvent {
    id: String,
    name: String,
    competitions: Vec<Competition>,
}

#[derive(Debug, Deserialize)]
struct Competition {
    competitors: Vec<Competitor>,
    status: CompStatus,
}

#[derive(Debug, Deserialize)]
struct Competitor {
    team: EspnTeam,
    score: Option<String>,
    #[serde(rename = "homeAway")]
    home_away: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EspnTeam {
    name: String,
}

#[derive(Debug, Deserialize)]
struct CompStatus {
    #[serde(rename = "type")]
    status_type: StatusType,
    #[serde(rename = "displayClock")]
    display_clock: Option<String>,
    period: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct StatusType {
    completed: bool,
    description: String,
}

// ── Leagues polled ────────────────────────────────────────────────────────────

const LEAGUES: &[(&str, &str)] = &[
    ("basketball", "nba"),
    ("football", "nfl"),
    ("baseball", "mlb"),
    ("hockey", "nhl"),
];

// ── Public entry point ────────────────────────────────────────────────────────

pub async fn run(mut con: MultiplexedConnection) -> Result<()> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        // ESPN rate-limits bot-like User-Agents
        .user_agent("Mozilla/5.0 (compatible; BreakingHorizon/0.1)")
        .build()?;

    info!("ESPN alt-data source started — no API key required");

    loop {
        for &(sport, league) in LEAGUES {
            match fetch_scoreboard(&client, sport, league).await {
                Ok(events) => {
                    let ts = now_ms();
                    let count = events.len();
                    for event in &events {
                        let alt = to_alt_event(event, sport, league, ts);
                        if let Err(e) = publish(&mut con, &alt).await {
                            error!("espn publish error ({sport}/{league}): {e}");
                        }
                    }
                    if count > 0 {
                        info!("espn: {count} live events for {sport}/{league}");
                    }
                }
                Err(e) => error!("espn fetch error ({sport}/{league}): {e}"),
            }
        }
        tokio::time::sleep(tokio::time::Duration::from_secs(POLL_SECS)).await;
    }
}

// ── HTTP ──────────────────────────────────────────────────────────────────────

async fn fetch_scoreboard(
    client: &reqwest::Client,
    sport: &str,
    league: &str,
) -> Result<Vec<EspnEvent>> {
    let url = format!(
        "https://site.api.espn.com/apis/site/v2/sports/{sport}/{league}/scoreboard"
    );
    let resp = client
        .get(&url)
        .send()
        .await
        .context("espn request failed")?;

    if !resp.status().is_success() {
        anyhow::bail!("espn returned status {}", resp.status());
    }
    let board: Scoreboard = resp.json().await?;
    Ok(board.events.unwrap_or_default())
}

// ── Normalisation ─────────────────────────────────────────────────────────────

fn to_alt_event(
    event: &EspnEvent,
    sport: &'static str,
    league: &'static str,
    ts: u64,
) -> AltDataEvent {
    // Flatten all competitor scores into a compact JSON array
    let scores: Vec<serde_json::Value> = event
        .competitions
        .iter()
        .flat_map(|c| {
            c.competitors.iter().map(|comp| {
                serde_json::json!({
                    "team": comp.team.name,
                    "score": comp.score,
                    "side": comp.home_away,
                    "status": c.status.status_type.description,
                    "completed": c.status.status_type.completed,
                    "clock": c.status.display_clock,
                    "period": c.status.period,
                })
            })
        })
        .collect();

    AltDataEvent {
        ingested_at_ms: ts,
        kind: "live_score",
        sport,
        league,
        event_id: event.id.clone(),
        payload: serde_json::json!({
            "name": event.name,
            "scores": scores,
        }),
    }
}

// ── Redis publish ─────────────────────────────────────────────────────────────

async fn publish(con: &mut MultiplexedConnection, ev: &AltDataEvent) -> Result<()> {
    let payload = serde_json::to_string(ev)?;
    let _: () = redis::cmd("XADD")
        .arg("altdata:live")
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

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn make_event(id: &str, name: &str, score_home: &str, score_away: &str, completed: bool) -> EspnEvent {
        EspnEvent {
            id: id.to_string(),
            name: name.to_string(),
            competitions: vec![Competition {
                competitors: vec![
                    Competitor {
                        team: EspnTeam { name: "Home Team".to_string() },
                        score: Some(score_home.to_string()),
                        home_away: Some("home".to_string()),
                    },
                    Competitor {
                        team: EspnTeam { name: "Away Team".to_string() },
                        score: Some(score_away.to_string()),
                        home_away: Some("away".to_string()),
                    },
                ],
                status: CompStatus {
                    status_type: StatusType {
                        completed,
                        description: if completed { "Final".to_string() } else { "In Progress".to_string() },
                    },
                    display_clock: Some("7:22".to_string()),
                    period: Some(3),
                },
            }],
        }
    }

    #[test]
    fn alt_event_contains_both_teams() {
        let event = make_event("evt1", "Home Team vs Away Team", "105", "98", false);
        let alt = to_alt_event(&event, "basketball", "nba", 12345);
        assert_eq!(alt.event_id, "evt1");
        assert_eq!(alt.kind, "live_score");
        assert_eq!(alt.sport, "basketball");
        let scores = alt.payload["scores"].as_array().unwrap();
        assert_eq!(scores.len(), 2);
        assert_eq!(scores[0]["team"], "Home Team");
        assert_eq!(scores[0]["score"], "105");
        assert_eq!(scores[0]["period"], 3);
    }

    #[test]
    fn alt_event_records_completed_flag() {
        let event = make_event("evt2", "Final game", "120", "115", true);
        let alt = to_alt_event(&event, "basketball", "nba", 0);
        let scores = alt.payload["scores"].as_array().unwrap();
        assert_eq!(scores[0]["completed"], true);
        assert_eq!(scores[0]["status"], "Final");
    }
}
