/// OddsJam source — polls the real-time odds endpoint.
///
/// OddsJam provides sub-second updates across 100+ sportsbooks.
/// This module fetches the latest lines, normalises them into
/// `OddsEvent`, and publishes to the `odds:live` Redis stream.

use anyhow::Result;
use redis::aio::MultiplexedConnection;
use tracing::{error, info};

pub async fn run(_con: MultiplexedConnection) -> Result<()> {
    let api_key = std::env::var("ODDSJAM_API_KEY").expect("ODDSJAM_API_KEY must be set");
    info!("OddsJam source started (key: {}...)", &api_key[..4]);
    // TODO: implement polling loop against OddsJam REST/WebSocket API
    Ok(())
}
