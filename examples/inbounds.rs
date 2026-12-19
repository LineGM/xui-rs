#![allow(missing_docs)]

mod common;

use xui_rs::{
    InboundConfig, InboundProtocol, SniffingDestination, SniffingSettings, TcpSettings,
    WebSocketSettings,
};

#[tokio::main]
async fn main() -> common::Result<()> {
    let client = common::panel()?;

    let inbounds = client.inbounds().list_slim().await?;
    println!("{} inbounds", inbounds.len());

    let mut config = InboundConfig::new(InboundProtocol::Vless, 443);
    "managed-by-xui-rs".clone_into(&mut config.remark);
    config.settings = serde_json::json!({ "clients": [] });
    config.set_tcp(TcpSettings::default())?;
    config.set_sniffing(&SniffingSettings {
        enabled: Some(true),
        dest_override: Some(vec![SniffingDestination::Http, SniffingDestination::Tls]),
        ..Default::default()
    })?;

    // To switch to WebSocket, keep sibling settings and edit only this transport.
    config.set_websocket(&WebSocketSettings {
        path: Some("/stream".into()),
        ..Default::default()
    })?;
    println!("Prepared a local inbound configuration");
    Ok(())
}
