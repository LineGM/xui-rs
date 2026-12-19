//! Create a 100 GiB, 30-day client on selected inbounds. Pass --apply to write.

mod common;

use xui_rs::{Client, ClientConfig, ClientCreateRequest};

fn inbound_ids(input: &str) -> common::Result<Vec<i64>> {
    input
        .split(',')
        .map(|id| {
            id.trim()
                .parse::<i64>()
                .ok()
                .filter(|&value| value > 0)
                .ok_or_else(|| "XUI_INBOUND_IDS must list positive IDs separated by commas".into())
        })
        .collect()
}

async fn create(client: &Client, request: &ClientCreateRequest, apply: bool) -> common::Result<()> {
    if !apply {
        println!("Dry run. Pass --apply to create this client.");
        return Ok(());
    }
    if client.clients().create(request).await?.node_pending {
        println!("Saved on the panel. Wait for node synchronization before checking access.");
    } else {
        println!("Client created.");
    }
    Ok(())
}

#[tokio::main]
async fn main() -> common::Result<()> {
    let config = ClientConfig::new(common::required("XUI_CLIENT_EMAIL")?)
        .try_with_quota_gib(100)?
        .try_with_expiry_days(30)?;
    let ids = inbound_ids(&common::required("XUI_INBOUND_IDS")?)?;
    let request = ClientCreateRequest::new(config, ids);
    create(&common::panel()?, &request, common::writes_enabled()).await
}

#[cfg(test)]
mod fixtures;

#[cfg(test)]
mod tests {
    use serde_json::json;
    use wiremock::{MockServer, matchers};

    use super::*;

    #[tokio::test]
    async fn only_apply_sends_the_selected_inbounds() {
        for invalid in ["", "0", "-1", "2,", "x"] {
            assert!(inbound_ids(invalid).is_err());
        }
        let server = MockServer::start().await;
        let client = fixtures::panel(&server);
        let config = ClientConfig::new("sample")
            .try_with_quota_gib(100)
            .unwrap()
            .try_with_expiry_days(30)
            .unwrap();
        let request = ClientCreateRequest::new(config, inbound_ids("7, 9").unwrap());
        create(&client, &request, false).await.unwrap();
        assert!(server.received_requests().await.unwrap().is_empty());
        fixtures::endpoint("POST", "clients/add")
            .and(matchers::body_partial_json(json!({
                "client":{"totalGB":107_374_182_400_i64, "expiryTime":request.client.expiry_time},
                "inboundIds":[7,9]
            })))
            .respond_with(fixtures::success(json!({"nodePending":true})))
            .expect(1)
            .mount(&server)
            .await;
        create(&client, &request, true).await.unwrap();
    }
}
