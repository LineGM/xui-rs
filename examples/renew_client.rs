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
    let before = api.get(email).await?.client;
    let target = extended(before.expiry_time)?;
    if !apply {
        println!("Dry run. Pass --apply to extend the stored term by 30 days.");
        return Ok(());
    }

    let result = api
        .bulk_adjust(&BulkAdjustRequest {
            emails: vec![email.to_owned()],
            add_days: DAYS,
            ..Default::default()
        })
        .await;
    match result {
        Ok(report) if report.adjusted == 1 && report.skipped.is_empty() => {}
        Ok(report) => {
            println!(
                "Adjusted {}, skipped {}",
                report.adjusted,
                report.skipped.len()
            );
        }
        Err(error) if error.is_timeout() => println!("Timed out. The write may have committed."),
        Err(error) => println!("Adjustment failed ({}). Checking state.", error.kind()),
    }

    // Reconcile even if the same client was both adjusted and skipped.
    let after = api
        .get(email)
        .await
        .map_err(|_| "Cannot verify the outcome. Reconcile before retrying.")?
        .client;
    if after.id != before.id || after.expiry_time != target || after.total_gb != before.total_gb {
        return Err("Unexpected state. Investigate before any further adjustment.".into());
    }
    println!("Expected expiry observed on the panel. Verify attachments before proceeding.");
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
    async fn partial_or_timed_out_write_is_read_back_without_replay() {
        for timed_out in [false, true] {
            let server = MockServer::start().await;
            let client = fixtures::panel(&server);
            let after = if timed_out { 10 } else { extended(10).unwrap() };
            for (priority, expiry) in [(1, 10), (2, after)] {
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
            let response = if timed_out {
                ResponseTemplate::new(200).set_delay(Duration::from_secs(3))
            } else {
                fixtures::success(json!({
                    "adjusted":1,"skipped":[{"email":"sample","reason":"unlimited quota"}]
                }))
            };
            fixtures::endpoint("POST", "clients/bulkAdjust")
                .and(matchers::body_partial_json(
                    json!({"emails":["sample"],"addDays":30}),
                ))
                .respond_with(response)
                .expect(1)
                .mount(&server)
                .await;
            assert_eq!(renew(&client, "sample", true).await.is_err(), timed_out);
        }
    }
}
