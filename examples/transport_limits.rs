#![allow(missing_docs)]

mod common;

use xui_rs::{Client, SubscriptionClient};

fn main() -> common::Result<()> {
    let panel_url = common::panel_url()?;

    let panel = Client::builder(panel_url)?
        .response_body_limit(16 * 1024 * 1024)
        .download_body_limit(1024 * 1024 * 1024)
        .build()?;
    let subscriptions = SubscriptionClient::builder(common::required("XUI_SUB_URL")?)?
        .response_body_limit(32 * 1024 * 1024)
        .build()?;

    println!(
        "Limits: API={} MiB, database={} MiB, subscriptions={} MiB",
        panel.response_body_limit() / 1024 / 1024,
        panel.download_body_limit() / 1024 / 1024,
        subscriptions.response_body_limit() / 1024 / 1024,
    );
    Ok(())
}
