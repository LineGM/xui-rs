//! Poll independent panels. Use `client.nodes()` for nodes managed by one panel.

mod common;

use std::time::Duration;

use futures_util::{StreamExt, stream};
use xui_rs::Client;

const CONCURRENCY: usize = 3;

fn panel(index: usize) -> common::Result<Client> {
    if index == 1 {
        return common::panel();
    }
    let url = common::required(&format!("XUI_URL_{index}"))?;
    let token = common::required(&format!("XUI_API_TOKEN_{index}"))?;
    Ok(Client::builder(url)?.bearer_token(token).build()?)
}

async fn status(client: common::Result<Client>, timeout: Duration) -> common::Result<f64> {
    let client = client?;
    let snapshot = tokio::time::timeout(timeout, client.server().status())
        .await
        .map_err(|_| "Status deadline exceeded")??;
    Ok(snapshot.cpu)
}

#[tokio::main]
async fn main() -> common::Result<()> {
    let count = common::required("XUI_PANEL_COUNT")?
        .parse::<usize>()
        .ok()
        .filter(|&value| value > 0)
        .ok_or("XUI_PANEL_COUNT must be a positive number")?;
    let mut results = stream::iter(1..=count)
        .map(|index| async move { (index, status(panel(index), Duration::from_secs(5)).await) })
        .buffer_unordered(CONCURRENCY);
    let mut failed = false;
    while let Some((index, result)) = results.next().await {
        match result {
            Ok(cpu) => println!("Panel {index}: CPU {cpu:.1}%"),
            Err(error) => {
                eprintln!("Panel {index}: {error:?}");
                failed = true;
            }
        }
    }
    if failed {
        return Err("Some panels could not be read".into());
    }
    Ok(())
}

#[cfg(test)]
mod fixtures;

#[cfg(test)]
mod tests {
    use serde_json::json;
    use wiremock::{MockServer, ResponseTemplate};

    use super::*;

    #[tokio::test]
    async fn one_unavailable_or_slow_panel_does_not_hide_another_status() {
        let ok = MockServer::start().await;
        let denied = MockServer::start().await;
        let slow = MockServer::start().await;
        for (server, response) in [
            (&ok, fixtures::success(json!({"cpu": 12.5}))),
            (&denied, ResponseTemplate::new(403)),
            (
                &slow,
                ResponseTemplate::new(200).set_delay(Duration::from_secs(2)),
            ),
        ] {
            fixtures::endpoint("GET", "server/status")
                .respond_with(response)
                .expect(1)
                .mount(server)
                .await;
        }
        let limit = Duration::from_millis(500);
        let results = stream::iter([&ok, &denied, &slow])
            .map(|server| status(Ok(fixtures::panel(server)), limit))
            .buffer_unordered(CONCURRENCY)
            .collect::<Vec<_>>()
            .await;
        let readings: Vec<_> = results.into_iter().filter_map(Result::ok).collect();
        assert_eq!(readings, [12.5]);
    }
}
