use anyhow::Result;
use tracing::info;

mod canonical;
mod sources;

/// Entry point for the ingestion firehose.
///
/// Spawns one async task per data source (OddsJam, OpticOdds, Bitquery)
/// and fans normalised `OddsEvent` structs into the shared Redis stream
/// `odds:live`.
///
/// Target end-to-end latency: < 500ms from source event to Redis write.
#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let redis_url = std::env::var("REDIS_URL").expect("REDIS_URL must be set");
    let client = redis::Client::open(redis_url)?;
    let mut con = client.get_multiplexed_tokio_connection().await?;

    info!("Ingestion service starting");

    let oddsjam_handle = tokio::spawn(sources::oddsjam::run(con.clone()));
    let opticopdds_handle = tokio::spawn(sources::opticopdds::run(con.clone()));
    let bitquery_handle = tokio::spawn(sources::bitquery::run(con.clone()));

    tokio::try_join!(oddsjam_handle, opticopdds_handle, bitquery_handle)?;

    Ok(())
}
