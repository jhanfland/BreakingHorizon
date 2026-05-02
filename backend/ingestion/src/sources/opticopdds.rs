/// OpticOdds source — normalised odds from 200+ sportsbooks, < 800ms.
use anyhow::Result;
use redis::aio::MultiplexedConnection;
use tracing::info;

pub async fn run(_con: MultiplexedConnection) -> Result<()> {
    let api_key = std::env::var("OPTICOPDDS_API_KEY").expect("OPTICOPDDS_API_KEY must be set");
    info!("OpticOdds source started (key: {}...)", &api_key[..4]);
    // TODO: implement polling loop against OpticOdds API
    Ok(())
}
