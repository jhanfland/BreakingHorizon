/// Bitquery source — real-time Kafka streams for Polymarket / Kalshi on-chain events.
///
/// Bitquery provides 2+ years of historical Polymarket data and real-time
/// Kafka streams for on-chain events, essential for cross-platform arbitrage
/// between decentralised and regulated prediction markets.
use anyhow::Result;
use redis::aio::MultiplexedConnection;
use tracing::info;

pub async fn run(_con: MultiplexedConnection) -> Result<()> {
    let api_key = std::env::var("BITQUERY_API_KEY").expect("BITQUERY_API_KEY must be set");
    info!("Bitquery source started (key: {}...)", &api_key[..4]);
    // TODO: implement Kafka consumer for Bitquery real-time streams
    Ok(())
}
