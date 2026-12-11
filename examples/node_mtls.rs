//! Reads a node's revisioned snapshot using a client TLS identity.

use xui_rs::{Client, NodeCapability};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let identity = std::fs::read(std::env::var("XUI_NODE_IDENTITY_PEM")?)?;
    let server_ca = std::env::var_os("XUI_NODE_SERVER_CA_PEM")
        .map(std::fs::read)
        .transpose()?;
    let client = Client::builder(std::env::var("XUI_URL")?)?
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
