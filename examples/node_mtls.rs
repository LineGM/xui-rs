//! Reads a node's revisioned snapshot using a client TLS identity.

mod common;

use xui_rs::{Client, NodeCapability};

#[tokio::main]
async fn main() -> common::Result<()> {
    let identity = std::fs::read(common::required("XUI_NODE_IDENTITY_PEM")?)
        .map_err(|_| "Cannot read XUI_NODE_IDENTITY_PEM")?;
    let server_ca = std::env::var_os("XUI_NODE_SERVER_CA_PEM")
        .map(std::fs::read)
        .transpose()
        .map_err(|_| "Cannot read XUI_NODE_SERVER_CA_PEM")?;
    let client = Client::builder(common::panel_url()?)?
        .node_tls_identity(&identity, server_ca.as_deref())?
        .build()?;

    let capabilities = client.nodes().capabilities().await?;
    if capabilities.contains(&NodeCapability::TrafficSnapshotV1) {
        let snapshot = client.inbounds().traffic_snapshot(None).await?;
        println!(
            "{} inbound counters and {} client counters",
            snapshot.inbound_traffic.len(),
            snapshot.clients.len()
        );
    }
    Ok(())
}
