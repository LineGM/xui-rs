//! Receives a bounded number of typed real-time events from a cookie session.

mod common;

use xui_rs::{Client, LoginRequest, PanelEventKind};

#[tokio::main]
async fn main() -> common::Result<()> {
    let client = Client::new(common::panel_url()?)?;
    client
        .auth()
        .login(LoginRequest::new(
            common::required("XUI_USERNAME")?,
            common::required("XUI_PASSWORD")?,
        ))
        .await?;

    let limit = std::env::var("XUI_EVENT_LIMIT")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(10);
    let mut events = client.events().connect().await?;
    for _ in 0..limit {
        let Some(event) = events.next_event().await? else {
            break;
        };
        if let PanelEventKind::Status(status) = &event.kind {
            println!("CPU {:.1}%", status.cpu);
        } else {
            println!("Received a panel event");
        }
    }

    events.close().await?;
    client.auth().logout().await?;
    Ok(())
}
