use anyhow::Result;
use tracing::info;

mod canonical;
mod sources;

/// Entry point for the ingestion firehose.
///
/// Spawns four independent async tasks:
///   oddsjam    → The Odds API   (live sportsbook odds, requires free key)
///   opticopdds → Polymarket     (decentralised prediction markets, no key)
///   bitquery   → Kalshi         (regulated US contracts, requires free account)
///   espn       → ESPN           (live scores / alt-data, no key)
///
/// `odds:live`   stream: normalised OddsEvent structs from all odds sources
/// `altdata:live` stream: AltDataEvent structs from ESPN for feature engineering
#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let redis_url = std::env::var("REDIS_URL").expect("REDIS_URL must be set");
    let client = redis::Client::open(redis_url)?;
    let con = client.get_multiplexed_tokio_connection().await?;

    info!("Ingestion service starting — sources: the_odds_api, polymarket, kalshi, espn");

    let h_odds     = tokio::spawn(sources::oddsjam::run(con.clone()));
    let h_poly     = tokio::spawn(sources::opticopdds::run(con.clone()));
    let h_kalshi   = tokio::spawn(sources::bitquery::run(con.clone()));
    let h_espn     = tokio::spawn(sources::espn::run(con.clone()));

    tokio::try_join!(h_odds, h_poly, h_kalshi, h_espn)?;

    Ok(())
}
