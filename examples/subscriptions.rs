//! Reads public subscription metadata without downloading its secret body.

mod common;

use xui_rs::SubscriptionClient;

#[tokio::main]
async fn main() -> common::Result<()> {
    let client = SubscriptionClient::new(common::required("XUI_SUB_URL")?)?;
    let subscription_id = common::required("XUI_SUB_ID")?;

    let metadata = client.raw_metadata(&subscription_id).await?;
    println!("Traffic metadata present: {}", metadata.traffic.is_some());

    let info = client.info(&subscription_id).await?;
    println!("enabled: {}; online: {}", info.enabled, info.is_online);
    Ok(())
}
