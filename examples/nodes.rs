//! Lists remote nodes and builds a non-persistent typed registration request.

mod common;

use xui_rs::NodeRequest;

#[tokio::main]
async fn main() -> common::Result<()> {
    let client = common::panel()?;

    let nodes = client.nodes().list().await?;
    let online = nodes
        .iter()
        .filter(|node| node.status.as_str() == "online")
        .count();
    println!("{} nodes, {online} online", nodes.len());

    let _proposed = NodeRequest::new("edge-de", "node.example.com", 2053)
        .with_api_token(common::required("NODE_API_TOKEN")?);

    // Persist only after reviewing the node endpoint and credentials.
    println!("Prepared a node registration request");
    Ok(())
}
