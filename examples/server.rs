//! Reads typed server status and CPU history using API-token authentication.

mod common;

use xui_rs::{HistoryBucket, SystemMetric};

#[tokio::main]
async fn main() -> common::Result<()> {
    let client = common::panel()?;

    let status = client.server().status().await?;
    let history = client
        .server()
        .system_history(SystemMetric::Cpu, HistoryBucket::Hour1)
        .await?;

    println!("CPU {:.1}%, {} history samples", status.cpu, history.len());
    Ok(())
}
