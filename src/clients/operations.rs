use std::fmt;

use serde::{Deserialize, Serialize};

use crate::response::null_default;

/// Filters used to build a page of bulk attachment candidates.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AttachCandidateRequest {
    /// Source inbound, or `None` to search all clients.
    pub source_id: Option<i64>,
    /// Target inbounds used to determine eligibility.
    pub inbound_ids: Vec<i64>,
    /// Requested page. The panel defaults to page one when omitted.
    pub page: Option<u32>,
    /// Email or comment search text.
    pub search: String,
    /// Optional group filter.
    pub group: String,
    /// Requests an opaque token that freezes the matching selection.
    pub freeze: bool,
    /// Search filter used when the selection was frozen.
    pub scope_search: String,
    /// Group filter used when the selection was frozen.
    pub scope_group: String,
}

/// One client that can be chosen by the attachment picker.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AttachCandidate {
    /// Client database ID.
    pub id: i64,
    /// Client email.
    pub email: String,
    /// Logical group label.
    pub group: String,
    /// Operator comment.
    pub comment: String,
    /// Whether the client is enabled.
    pub enable: bool,
    /// Whether the client is attached to every selected target.
    pub already_attached: bool,
    /// Whether the row belongs to the frozen search scope.
    pub in_scope: bool,
}

/// Candidate page, counters and optional selection snapshot.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AttachCandidatePage {
    /// Candidate rows for a normal page. Empty when freezing a selection.
    #[serde(deserialize_with = "null_default")]
    pub items: Vec<AttachCandidate>,
    /// Number of clients matching a normal page search. Use `eligible` for frozen selections.
    pub total: u64,
    /// Number of clients needing an attachment, including the count when freezing a selection.
    pub eligible: u64,
    /// Available group labels for a normal page. Empty when freezing a selection.
    #[serde(deserialize_with = "null_default")]
    pub groups: Vec<String>,
    /// Opaque token issued when `freeze` was requested.
    pub scope_token: Option<String>,
    /// Highest ID captured by the frozen snapshot, if provided.
    pub max_id: Option<i64>,
}

/// Clients selected for an asynchronous bulk attachment.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(
    tag = "mode",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AttachSelection {
    /// A fixed list of database identifiers.
    Explicit {
        /// Source inbound used to restrict eligible clients, if specified.
        #[serde(skip_serializing_if = "Option::is_none")]
        source_id: Option<i64>,
        /// Client database identifiers.
        client_ids: Vec<i64>,
    },
    /// A frozen candidate filter with optional exclusions.
    AllMatching {
        /// Source inbound used when generating the selection.
        #[serde(skip_serializing_if = "Option::is_none")]
        source_id: Option<i64>,
        /// Token returned by the candidate query.
        scope_token: String,
        /// Database identifiers manually removed from the selection.
        excluded_client_ids: Vec<i64>,
        /// Search filter used when generating the token.
        search: String,
        /// Group filter used when generating the token.
        group: String,
    },
}

/// Handle of a scheduled attachment job.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AttachJob {
    /// Job identifier for polling.
    pub job_id: String,
}

/// State of a scheduled attachment job.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct AttachJobStatus {
    /// Whether the job is in progress.
    pub running: bool,
    /// Final counters once the job completes successfully.
    pub result: Option<AttachSelectionResult>,
    /// Server diagnostic if the job failed.
    pub error: Option<String>,
}

/// Outcome counters from the asynchronous attachment service.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub struct AttachSelectionResult {
    /// Successful attachments.
    pub attached: u64,
    /// Attachments skipped by the service.
    pub skipped: u64,
    /// Attachments that failed.
    pub errors: u64,
}

/// Inputs used to calculate the panel's renewal schedule.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientRenewalPreviewRequest {
    /// Current expiry timestamp in milliseconds.
    pub expiry_time: i64,
    /// Automatic renewal period as represented by 3x-ui.
    pub reset: i32,
    /// Day of month for calendar renewal.
    pub reset_day: i32,
    /// Weekly renewal day, Monday through Sunday as 1–7.
    pub reset_weekday: i32,
    /// Maximum renewals, with zero meaning unlimited.
    pub reset_max: i32,
    /// Number of renewals already applied.
    pub reset_count: i32,
}

/// Prospective renewal schedule computed in the panel time zone.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClientRenewalPreview {
    /// Panel time zone identifier.
    pub time_zone: String,
    /// Next renewal time reported by the panel.
    pub renew_at: String,
    /// End of the current service period.
    pub valid_through: String,
    /// Expiry after the next renewal.
    pub next_expiry: String,
    /// Suggested expiry in milliseconds.
    pub suggested_expiry_time: i64,
    /// Formatted suggested expiry.
    pub suggested_expiry: String,
    /// Renewals reflected in this preview.
    pub renewals: u32,
    /// Whether the client can renew.
    pub can_renew: bool,
    /// Whether the service period starts on first use.
    pub delayed_start: bool,
}

/// Usage of one client over current and historical accounting windows.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClientUsageHistory {
    /// Client email.
    pub email: String,
    /// Lifetime uploaded bytes.
    pub lifetime_up: i64,
    /// Lifetime downloaded bytes.
    pub lifetime_down: i64,
    /// Uploaded bytes in the open window.
    pub current_up: i64,
    /// Downloaded bytes in the open window.
    pub current_down: i64,
    /// Closed accounting windows, newest first.
    #[serde(deserialize_with = "null_default")]
    pub windows: Vec<ClientTrafficWindow>,
    /// Per-node counters since their last reset.
    #[serde(deserialize_with = "null_default")]
    pub nodes: Vec<ClientNodeUsage>,
    /// Recent client settings changes, newest first.
    #[serde(deserialize_with = "null_default")]
    pub changes: Vec<ClientChangeLog>,
}

/// A closed client accounting window.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct ClientTrafficWindow {
    /// Row identifier.
    pub id: i64,
    /// Client email.
    pub email: String,
    /// Closing timestamp in milliseconds.
    pub at: i64,
    /// Bytes uploaded during the window.
    pub up: i64,
    /// Bytes downloaded during the window.
    pub down: i64,
    /// Why the panel closed the window.
    pub reason: TrafficWindowReason,
}

/// Why an accounting window was closed or merged.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum TrafficWindowReason {
    /// Counters were reset.
    Reset,
    /// The client renewed.
    Renew,
    /// Older windows were consolidated.
    Earlier,
    /// Another reason supplied by the panel.
    #[serde(other)]
    Unknown,
}

/// Client traffic recorded on a node.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClientNodeUsage {
    /// Node identifier.
    pub node_id: i64,
    /// Node display name.
    pub node_name: String,
    /// Uploaded bytes.
    pub up: i64,
    /// Downloaded bytes.
    pub down: i64,
}

/// An audited change to a client field.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClientChangeLog {
    /// Row identifier.
    pub id: i64,
    /// Client email.
    pub email: String,
    /// Change time in milliseconds.
    pub at: i64,
    /// Name of the changed field.
    pub field: String,
    /// Former value as formatted by the panel.
    pub old_value: String,
    /// New value as formatted by the panel.
    pub new_value: String,
    /// Component that changed the value.
    pub source: ClientChangeSource,
}

/// Source of one audited change.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum ClientChangeSource {
    /// Panel API or UI.
    Panel,
    /// Telegram bot.
    Tgbot,
    /// Scheduled renewal.
    AutoRenew,
    /// A different source supplied by the panel.
    #[serde(other)]
    Unknown,
}

/// A `WireGuard` peer belonging to a client.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WireGuardDevice {
    /// Device identifier. The original peer has a reserved primary identifier.
    pub id: String,
    /// Operator-facing device name.
    pub name: String,
    /// Whether this peer is enabled.
    pub enable: bool,
    /// Private key of the peer.
    pub private_key: String,
    /// Public key of the peer.
    pub public_key: String,
    /// Optional pre-shared key of the peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pre_shared_key: Option<String>,
    /// Address ranges assigned on this inbound.
    #[serde(rename = "allowedIPs", deserialize_with = "null_default")]
    pub allowed_ips: Vec<String>,
}

impl fmt::Debug for WireGuardDevice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WireGuardDevice")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("enable", &self.enable)
            .field("allowed_ips", &self.allowed_ips)
            .finish_non_exhaustive()
    }
}

/// Partial update of an existing `WireGuard` device.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct WireGuardDevicePatch {
    /// Changes the device name when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Enables or disables the device when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable: Option<bool>,
}

/// Current device limit and peers grouped by relevant inbound.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct WireGuardDevices {
    /// Effective number of allowed devices, including the primary peer.
    pub limit: u32,
    /// Devices grouped by inbound, because assigned addresses can differ.
    #[serde(deserialize_with = "null_default")]
    pub inbounds: Vec<WireGuardInboundDevices>,
}

/// `WireGuard` peers assigned to one inbound.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WireGuardInboundDevices {
    /// Inbound identifier.
    pub inbound_id: i64,
    /// Peers assigned on this inbound.
    #[serde(deserialize_with = "null_default")]
    pub devices: Vec<WireGuardDevice>,
}

/// Client tunnel keepalive expressed in seconds or as an `AmneziaWG` range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeepAlive {
    /// Fixed interval. Zero explicitly disables keepalive.
    Seconds(u16),
    /// Randomized interval between two bounds, supported by `AmneziaWG`.
    Range(KeepAliveRange),
    /// Stored scalar outside the range accepted for new writes. This variant cannot be serialized.
    LegacySeconds(i64),
}

/// Ordered bounds of a randomized keepalive interval.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeepAliveRange {
    min: u16,
    max: u16,
}

impl KeepAliveRange {
    /// Creates an interval when the minimum is less than or equal to the maximum.
    pub const fn new(min: u16, max: u16) -> Option<Self> {
        if min <= max {
            Some(Self { min, max })
        } else {
            None
        }
    }

    /// Returns the inclusive minimum interval in seconds.
    pub const fn min(self) -> u16 {
        self.min
    }

    /// Returns the inclusive maximum interval in seconds.
    pub const fn max(self) -> u16 {
        self.max
    }
}

impl Default for KeepAlive {
    fn default() -> Self {
        Self::Seconds(0)
    }
}

impl Serialize for KeepAlive {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Seconds(seconds) => serializer.serialize_u16(*seconds),
            Self::Range(range) => {
                serializer.collect_str(&format_args!("{}-{}", range.min, range.max))
            }
            Self::LegacySeconds(_) => Err(serde::ser::Error::custom(
                "legacy keepalive is read-only; omit it or choose a supported interval",
            )),
        }
    }
}

impl<'de> Deserialize<'de> for KeepAlive {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Wire {
            Number(i64),
            Text(String),
        }
        let Some(value) = Option::<Wire>::deserialize(deserializer)? else {
            return Ok(Self::default());
        };
        match value {
            Wire::Number(seconds) => {
                Ok(u16::try_from(seconds).map_or(Self::LegacySeconds(seconds), Self::Seconds))
            }
            Wire::Text(text) => {
                let canonical = |value: &str| {
                    let seconds = value.parse::<u16>().ok()?;
                    (seconds.to_string() == value).then_some(seconds)
                };
                let parsed = if let Some((min, max)) = text.split_once('-') {
                    canonical(min)
                        .zip(canonical(max))
                        .and_then(|(min, max)| KeepAliveRange::new(min, max))
                        .map(Self::Range)
                } else {
                    canonical(&text).map(Self::Seconds)
                };
                parsed.ok_or_else(|| {
                    serde::de::Error::custom("expected a keepalive interval or ordered range")
                })
            }
        }
    }
}
