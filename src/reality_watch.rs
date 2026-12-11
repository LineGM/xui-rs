//! Monitoring and replacement of targets for REALITY inbounds.

use reqwest::Method;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{
    Client, RealityScanResult, Result, client::AuthenticationScope, response::null_default,
};

/// Automatic failover policy and ordered spare targets for an inbound.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct RealityWatchConfig {
    /// Automatically switch after the active target repeatedly fails.
    pub auto: bool,
    /// Spare targets in preference order, as host and port.
    #[serde(deserialize_with = "null_default")]
    pub spares: Vec<String>,
}

/// One target switch or unsuccessful attempt to find a replacement.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RealityWatchEvent {
    /// Time of the attempt in Unix seconds.
    pub at: i64,
    /// Target before the attempt.
    pub from: String,
    /// New target, or an empty string when no spare worked.
    pub to: String,
    /// Diagnostic from the watch service.
    pub reason: String,
}

/// Current watch configuration, health and recent target changes.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RealityWatchStatus {
    /// Inbound identifier.
    pub inbound_id: i64,
    /// Active REALITY target.
    pub target: String,
    /// SNI names configured on the inbound.
    #[serde(deserialize_with = "null_default")]
    pub server_names: Vec<String>,
    /// Effective failover policy.
    #[serde(flatten)]
    pub config: RealityWatchConfig,
    /// Last check in Unix seconds, or zero when no check has run.
    pub checked_at: i64,
    /// Whether the last check succeeded.
    pub ok: bool,
    /// Consecutive failures.
    pub fails: u32,
    /// Diagnostic from the most recent check.
    pub reason: String,
    /// Last measurement in milliseconds.
    pub latency_ms: i64,
    /// Recent failover activity.
    #[serde(deserialize_with = "null_default")]
    pub events: Vec<RealityWatchEvent>,
}

/// REALITY watch API.
#[derive(Clone, Copy, Debug)]
pub struct RealityWatchApi<'client> {
    client: &'client Client,
}

impl<'client> RealityWatchApi<'client> {
    pub(crate) const fn new(client: &'client Client) -> Self {
        Self { client }
    }

    /// Lists watched REALITY inbounds and their current status.
    ///
    /// # Errors
    /// Returns an error when the list cannot be fetched or decoded.
    pub async fn list(self) -> Result<Vec<RealityWatchStatus>> {
        self.object::<_, ()>(Method::GET, "list", None).await
    }

    /// Fetches watch status for an inbound.
    ///
    /// # Errors
    /// Returns an error when the status cannot be fetched or decoded.
    pub async fn status(self, inbound_id: i64) -> Result<RealityWatchStatus> {
        self.object::<_, ()>(Method::GET, &format!("status/{inbound_id}"), None)
            .await
    }

    /// Saves spare targets and the automatic failover policy for an inbound.
    ///
    /// # Errors
    /// Returns an error when the configuration is rejected or the result cannot be decoded.
    pub async fn save(
        self,
        inbound_id: i64,
        config: &RealityWatchConfig,
    ) -> Result<RealityWatchStatus> {
        self.object(Method::POST, &format!("save/{inbound_id}"), Some(config))
            .await
    }

    /// Validates and switches an inbound to the requested target.
    ///
    /// # Errors
    /// Returns an error if the panel cannot validate or apply the target.
    pub async fn switch_target(self, inbound_id: i64, target: &str) -> Result<RealityWatchStatus> {
        self.object(
            Method::POST,
            &format!("switch/{inbound_id}"),
            Some(&Target { target }),
        )
        .await
    }

    /// Runs the panel's REALITY compatibility test for a target.
    ///
    /// # Errors
    /// Returns an error when the target is invalid or the result cannot be decoded.
    pub async fn test_target(self, target: &str) -> Result<RealityScanResult> {
        self.object(Method::POST, "test", Some(&Target { target }))
            .await
    }

    async fn object<T: DeserializeOwned, B: Serialize>(
        self,
        method: Method,
        suffix: &str,
        body: Option<&B>,
    ) -> Result<T> {
        let path = format!("panel/api/realityWatch/{suffix}");
        self.client
            .execute(method.clone(), &path, body, AuthenticationScope::PanelApi)
            .await?
            .required(method, self.client.endpoint(&path)?)
    }
}

#[derive(Serialize)]
struct Target<'a> {
    target: &'a str,
}
