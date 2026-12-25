//! Create a 100 GiB, 30-day client on selected inbounds. Pass --apply to write.

mod common;

use std::collections::HashSet;

use xui_rs::{Client, ClientConfig, ClientCreateRequest, ClientDetails, Error, ErrorKind};

fn inbound_ids(input: &str) -> common::Result<Vec<i64>> {
    let mut ids = Vec::new();
    let mut seen = HashSet::new();
    for field in input.split(',').map(str::trim) {
        let id = field
            .parse::<i64>()
            .ok()
            .filter(|&value| value > 0 && field.bytes().all(|b| b.is_ascii_digit()))
            .ok_or("XUI_INBOUND_IDS must list positive decimal IDs separated by commas")?;
        if seen.insert(id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

fn observe(request: &ClientCreateRequest, read: xui_rs::Result<ClientDetails>) -> &'static str {
    let details = match read {
        Ok(details) if details.client.email == request.client.email => details,
        Ok(_) => return "The returned record does not confirm the requested client.",
        Err(error) if error.is_forbidden() || error.is_unauthorized() => {
            return "Read access denied. Ask a reader to check the attachments.";
        }
        // The tagged controller wraps GORM's lookup error in a localized message.
        Err(Error::Api { message, .. }) if message.ends_with(" (record not found)") => {
            return "The panel reported no matching record at read time.";
        }
        Err(_) => return "Read failed. Current attachments are unknown.",
    };
    let attached: HashSet<_> = details.inbound_ids.into_iter().collect();
    let matches = request
        .inbound_ids
        .iter()
        .filter(|id| attached.contains(*id))
        .count();
    match matches {
        0 => "No requested attachment confirmed.",
        count if count == request.inbound_ids.len() => "All requested attachments observed.",
        _ => "Only some requested attachments observed.",
    }
}

// Capture safe diagnostics only. A matching record could predate our request.
#[derive(Debug)]
struct CreateFailure {
    kind: ErrorKind,
    observation: &'static str,
}

async fn create(
    client: &Client,
    request: &ClientCreateRequest,
    apply: bool,
) -> Result<&'static str, CreateFailure> {
    if !apply {
        return Ok("Dry run. Pass --apply to create this client.");
    }
    let api = client.clients();
    match api.create_detailed(request).await {
        Ok(Some(status)) if status.needs_reconciliation() => {
            Ok("Saved on the panel. Wait for node synchronization before checking access.")
        }
        Ok(None) => Ok(
            "Panel acknowledged the write without a node report. Verify attachments before granting access.",
        ),
        Ok(Some(_)) => Ok("Panel acknowledged the write. Check access on the intended inbounds."),
        Err(error) => Err(CreateFailure {
            kind: error.kind(),
            observation: observe(request, api.get(&request.client.email).await),
        }),
    }
}

#[tokio::main]
async fn main() -> common::Result<()> {
    let config = ClientConfig::new(common::required("XUI_CLIENT_EMAIL")?.trim())
        .try_with_quota_gib(100)?
        .try_with_expiry_days(30)?;
    let ids = inbound_ids(&common::required("XUI_INBOUND_IDS")?)?;
    let request = ClientCreateRequest::new(config, ids);
    match create(&common::panel()?, &request, common::writes_enabled()).await {
        Ok(message) => {
            println!("{message}");
            Ok(())
        }
        Err(failure) => {
            eprintln!("Create failed ({}). {}", failure.kind, failure.observation);
            Err("Existing state cannot prove this write succeeded. Reconcile before acting.".into())
        }
    }
}

#[cfg(test)]
mod fixtures;

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::json;
    use wiremock::{MockServer, ResponseTemplate, matchers};

    use super::*;

    fn request() -> ClientCreateRequest {
        let config = ClientConfig::new("sample")
            .try_with_quota_gib(100)
            .unwrap()
            .try_with_expiry_days(30)
            .unwrap();
        ClientCreateRequest::new(config, inbound_ids("7, 9, 07").unwrap())
    }

    #[test]
    fn normalize_ids_before_sending() {
        for invalid in [
            "",
            " ",
            "0",
            "-1",
            "+1",
            "2,",
            "2,,3",
            "x",
            "9223372036854775808",
        ] {
            assert!(inbound_ids(invalid).is_err());
        }
        assert_eq!(inbound_ids("9, 7, 09, 7").unwrap(), [9, 7]);
    }

    #[tokio::test]
    async fn only_apply_sends_the_selected_inbounds() {
        for pending in [false, true] {
            let server = MockServer::start().await;
            let client = fixtures::panel(&server);
            let request = request();
            create(&client, &request, false).await.unwrap();
            assert!(server.received_requests().await.unwrap().is_empty());
            fixtures::endpoint("POST", "clients/add")
                .and(matchers::body_partial_json(json!({
                    "client":{"totalGB":107_374_182_400_i64, "expiryTime":request.client.expiry_time},
                    "inboundIds":[7,9]
                })))
                .respond_with(fixtures::success(json!({"nodePending":pending})))
                .expect(1)
                .mount(&server)
                .await;
            let message = create(&client, &request, true).await.unwrap();
            assert_eq!(message.contains("synchronization"), pending);
            assert_eq!(server.received_requests().await.unwrap().len(), 1);
        }
    }

    fn details(ids: &[i64]) -> ResponseTemplate {
        fixtures::success(json!({
            "client":{"email":"sample"}, "usedTraffic":0, "inboundIds":ids
        }))
    }

    async fn failed_create(write: ResponseTemplate, read: ResponseTemplate) -> CreateFailure {
        let server = MockServer::start().await;
        fixtures::endpoint("POST", "clients/add")
            .respond_with(write)
            .expect(1)
            .mount(&server)
            .await;
        fixtures::endpoint("GET", "clients/get/sample")
            .respond_with(read)
            .expect(1)
            .mount(&server)
            .await;
        let failure = create(&fixtures::panel(&server), &request(), true)
            .await
            .unwrap_err();
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].method, reqwest::Method::POST);
        assert_eq!(requests[1].method, reqwest::Method::GET);
        assert!(!format!("{failure:?}").contains("sample"));
        failure
    }

    #[tokio::test]
    async fn partial_creation_is_observed_without_replaying_or_undoing_it() {
        let absent = ResponseTemplate::new(200)
            .set_body_json(json!({"success":false,"msg":"Lookup (record not found)"}));
        for (read, expected) in [
            (details(&[7, 7, 11]), "Only some"),
            (details(&[11]), "No requested"),
            (ResponseTemplate::new(403), "Read access denied"),
            (ResponseTemplate::new(500), "Read failed"),
            (ResponseTemplate::new(404), "Read failed"),
            (absent, "The panel reported no matching record"),
        ] {
            let write = ResponseTemplate::new(200)
                .set_body_json(json!({"success":false,"msg":"private sample data"}));
            let failure = failed_create(write, read).await;
            assert_eq!(failure.kind, ErrorKind::Api);
            assert!(failure.observation.starts_with(expected));
        }
    }

    #[tokio::test]
    async fn timeout_remains_a_failure_even_if_all_attachments_are_visible() {
        let late = fixtures::success(json!({})).set_delay(Duration::from_secs(3));
        let failure = failed_create(late, details(&[9, 7, 11])).await;
        assert_eq!(failure.kind, ErrorKind::Transport);
        assert!(failure.observation.starts_with("All requested"));
    }
}
