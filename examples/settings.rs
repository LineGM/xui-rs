//! Reads panel and Xray settings without printing secret-bearing documents.

mod common;

#[tokio::main]
async fn main() -> common::Result<()> {
    let client = common::panel()?;

    let panel = client.settings().all().await?;
    let xray = client.xray_settings().settings().await?;

    println!(
        "panel port {}; {} inbound tags; API tokens present: {}",
        panel.settings.web.web_port,
        xray.inbound_tags.len(),
        panel.has_api_token
    );
    Ok(())
}
