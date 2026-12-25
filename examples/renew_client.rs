//! Extend a stored term by 30 days. Pass --apply to make one adjustment.

mod common;

use xui_rs::{BulkAdjustRequest, Client};

const DAYS: i32 = 30;

fn extended(expiry: i64) -> common::Result<i64> {
    if expiry == 0 {
        return Err("Unlimited expiry. No extension needed.".into());
    }
    // A negative expiry represents a delay until first use.
    let delta = expiry.signum() * i64::from(DAYS) * 86_400_000;
    expiry
        .checked_add(delta)
        .ok_or_else(|| "Expiry would overflow".into())
}

async fn renew(client: &Client, email: &str, apply: bool) -> common::Result<()> {
    let api = client.clients();
    let original = api.get(email).await?;
    let before = original.client;
    let target = extended(before.expiry_time)?;
    if !apply {
        println!("Dry run. Pass --apply to extend the stored term by 30 days.");
        return Ok(());
    }

    let result = api
        .bulk_adjust_detailed(&BulkAdjustRequest {
            emails: vec![email.to_owned()],
            add_days: DAYS,
            ..Default::default()
        })
        .await;
    let complete = match result {
        Ok(report)
            if report.local.adjusted == 1
                && report.local.skipped.is_empty()
                && report.skipped_count.unwrap_or_default() == 0
                && !report.propagation.needs_reconciliation() =>
        {
            true
        }
        Ok(report) => {
            println!(
                "Incomplete confirmation. Adjusted {}, skipped {}",
                report.local.adjusted,
                report
                    .skipped_count
                    .unwrap_or(report.local.skipped.len() as u64)
            );
            false
        }
        Err(error) => {
            if error.is_timeout() {
                println!("Timed out. The write may have committed.");
            } else {
                println!("Adjustment failed ({}). Checking state.", error.kind());
            }
            false
        }
    };

    // Reconcile even if the same client was both adjusted and skipped.
    let after = api
        .get(email)
        .await
        .map_err(|_| "Cannot verify the outcome. Reconcile before retrying.")?;
    let mut previous_ids = original.inbound_ids;
    let mut current_ids = after.inbound_ids;
    previous_ids.sort_unstable();
    current_ids.sort_unstable();
    if after.client.id != before.id
        || after.client.expiry_time != target
        || after.client.total_gb != before.total_gb
        || previous_ids != current_ids
    {
        return Err("Unexpected state. Investigate before any further adjustment.".into());
    }
    println!("Expected stored expiry observed. An expired term may still be in the past.");
    if !complete {
        return Err("The write was not fully acknowledged. Reconcile before acting.".into());
    }
    Ok(())
}

#[tokio::main]
async fn main() -> common::Result<()> {
    let email = common::required("XUI_CLIENT_EMAIL")?;
    renew(&common::panel()?, email.trim(), common::writes_enabled()).await
}

#[cfg(test)]
mod fixtures;

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::json;
    use wiremock::{MockServer, ResponseTemplate, matchers};

    use super::*;

    #[test]
    fn extension_preserves_the_panel_time_basis() {
        assert_eq!(extended(10).unwrap(), 2_592_000_010);
        assert_eq!(extended(-10).unwrap(), -2_592_000_010);
        for expiry in [0, i64::MAX, i64::MIN] {
            assert!(extended(expiry).is_err());
        }
    }

    #[tokio::test]
    async fn unlimited_expiry_and_dry_run_never_write() {
        for (expiry, apply) in [(0, true), (10, false)] {
            let server = MockServer::start().await;
            fixtures::endpoint("GET", "clients/get/sample")
                .respond_with(fixtures::success(json!({
                    "client":{"id":7,"email":"sample","expiryTime":expiry}, "usedTraffic":0
                })))
                .expect(1)
                .mount(&server)
                .await;
            let result = renew(&fixtures::panel(&server), "sample", apply).await;
            assert_eq!(result.is_err(), expiry == 0);
            assert_eq!(server.received_requests().await.unwrap().len(), 1);
        }
    }

    #[tokio::test]
    async fn renewal_uses_the_stored_basis_and_reconciles_without_replay() {
        let complete = fixtures::success(json!({"adjusted":1}));
        let partial = fixtures::success(json!({
            "adjusted":1,"skipped":[{"email":"sample","reason":"unlimited quota"}]
        }));
        let late = ResponseTemplate::new(200).set_delay(Duration::from_secs(3));
        for (before, response, acknowledged, committed) in [
            (4_102_444_800_000_i64, complete.clone(), true, true),
            (-86_400_000, complete.clone(), true, true),
            (10, complete.clone(), true, true),
            (10, complete, true, false),
            (10, partial, false, true),
            (10, late, false, true),
        ] {
            let server = MockServer::start().await;
            let client = fixtures::panel(&server);
            let after = if committed {
                extended(before).unwrap()
            } else {
                before
            };
            for (priority, expiry) in [(1, before), (2, after)] {
                fixtures::endpoint("GET", "clients/get/sample")
                    .respond_with(fixtures::success(json!({
                        "client":{"id":7,"email":"sample","expiryTime":expiry}, "usedTraffic":0
                    })))
                    .with_priority(priority)
                    .up_to_n_times(1)
                    .expect(1)
                    .mount(&server)
                    .await;
            }
            fixtures::endpoint("POST", "clients/bulkAdjust")
                .and(matchers::body_partial_json(
                    json!({"emails":["sample"],"addDays":30}),
                ))
                .respond_with(response)
                .expect(1)
                .mount(&server)
                .await;
            assert_eq!(
                renew(&client, "sample", true).await.is_ok(),
                acknowledged && committed
            );
            assert_eq!(server.received_requests().await.unwrap().len(), 3);
        }
    }
}
