//! Look up a subscription ID on the panel. Never log the ID or returned links.

mod common;

use xui_rs::Client;

async fn count_links(client: &Client, sub_id: &str) -> common::Result<usize> {
    let api = client.clients();
    let matches = api.get_by_subscription_id(sub_id).await?;
    match matches.as_slice() {
        [] => Ok(0),
        [_] => Ok(api.subscription_links(sub_id).await?.len()),
        _ => Err("Multiple clients share this ID. Resolve ownership first.".into()),
    }
}

#[tokio::main]
async fn main() -> common::Result<()> {
    let id = common::required("XUI_SUB_ID")?;
    let count = count_links(&common::panel()?, &id).await?;
    println!("{count}");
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
    async fn only_a_unique_match_fetches_links_by_subscription_id() {
        let row = json!({"client":{"email":"sample","subId":"key"}, "usedTraffic":0});
        for count in 0..=2 {
            let server = MockServer::start().await;
            let records = vec![row.clone(); count];
            fixtures::endpoint("GET", "clients/get/subId/key")
                .respond_with(fixtures::success(json!(records)))
                .expect(1)
                .mount(&server)
                .await;
            fixtures::endpoint("GET", "clients/subLinks/key")
                .respond_with(fixtures::success(json!(["private", "private"])))
                .expect(u64::from(count == 1))
                .mount(&server)
                .await;
            let result = count_links(&fixtures::panel(&server), "key").await;
            match count {
                0 => assert_eq!(result.unwrap(), 0),
                1 => assert_eq!(result.unwrap(), 2),
                _ => assert!(result.is_err()),
            }
        }

        let server = MockServer::start().await;
        fixtures::endpoint("GET", "clients/get/subId/key")
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"success": false})))
            .expect(1)
            .mount(&server)
            .await;
        assert!(count_links(&fixtures::panel(&server), "key").await.is_err());
    }
}
