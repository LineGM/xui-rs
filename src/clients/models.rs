use std::{collections::HashMap, fmt};

use serde::{Deserialize, Deserializer, Serialize};

use super::operations::{KeepAlive, WireGuardDevice};
use crate::{ClientTraffic, InboundProtocol};

pub(crate) fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Option::<T>::deserialize(deserializer).map(Option::unwrap_or_default)
}

/// VLESS reverse-proxy configuration attached to a client.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ClientReverse {
    /// Xray reverse tag.
    pub tag: String,
}

/// Whether to retain a client's traffic row when deleting the client.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum TrafficPolicy {
    /// Retain the counters for a future recreation.
    Keep,
    /// Remove the traffic row along with the client.
    Delete,
}

/// Complete writable client configuration accepted by 3x-ui.
///
/// Protocol-specific credentials may be left empty on create; 3x-ui generates
/// the appropriate UUID, password, auth value, or `MTProto` secret from the
/// target inbound. Use [`ClientRecord::to_config`] before replacement updates.
#[derive(Clone, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientConfig {
    /// VMess/VLESS UUID.
    #[serde(rename = "id", skip_serializing_if = "String::is_empty")]
    pub protocol_id: String,
    /// Protocol security method.
    pub security: String,
    /// Trojan or Shadowsocks password/key.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub password: String,
    /// XTLS flow value.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub flow: String,
    /// VLESS reverse-proxy settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reverse: Option<ClientReverse>,
    /// Hysteria authentication value.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub auth: String,
    /// Host override row IDs, if configured. An empty list clears the binding.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_host_rule_ids: Option<Vec<i64>>,
    /// Additional `WireGuard` peers for import/export.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wireguard_devices: Option<Vec<WireGuardDevice>>,
    /// Tunnel device limit override. On update, both `None` and `Some(0)` preserve the stored limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wg_device_limit: Option<u32>,
    /// `WireGuard` private key.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub private_key: String,
    /// `WireGuard` public key.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub public_key: String,
    /// `WireGuard` allowed networks.
    #[serde(
        rename = "allowedIPs",
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deserialize_null_default"
    )]
    pub allowed_ips: Vec<String>,
    /// Per-inbound `WireGuard`/`AmneziaWG` allowed-network overrides.
    #[serde(
        rename = "allowedIPsByInbound",
        skip_serializing_if = "HashMap::is_empty"
    )]
    pub allowed_ips_by_inbound: HashMap<i64, Vec<String>>,
    /// `WireGuard` pre-shared key.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub pre_shared_key: String,
    /// Tunnel keepalive. `None` preserves it on update, zero disables it, and ranges require `AmneziaWG`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_alive: Option<KeepAlive>,
    /// `AmneziaWG` forwarding. `None` preserves it on update and an empty string withdraws it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwarded_ports: Option<String>,
    /// `MTProto` client secret.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub secret: String,
    /// `MTProto` advertisement tag.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub ad_tag: String,
    /// Unique client email/name.
    pub email: String,
    /// Maximum concurrent source IP count.
    pub limit_ip: i32,
    /// Maximum registered subscription devices; zero disables HWID limiting.
    pub limit_hwid: i32,
    /// Traffic quota in bytes despite the `totalGB` wire name. Zero is unlimited.
    #[serde(rename = "totalGB")]
    pub total_gb: i64,
    /// Unix milliseconds, zero for unlimited, or a negative delay until first use.
    pub expiry_time: i64,
    /// Whether the client is enabled.
    pub enable: bool,
    /// Telegram user identifier for notifications.
    pub tg_id: i64,
    /// Subscription identifier.
    pub sub_id: String,
    /// Optional logical group label.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub group: String,
    /// Operator comment.
    pub comment: String,
    /// Automatic reset period encoded by 3x-ui.
    pub reset: i32,
    /// Calendar renewal day; zero keeps interval-based renewal.
    pub reset_day: i32,
    /// Weekly renewal day: Monday is one, Sunday is seven, zero disables it.
    pub reset_weekday: i32,
    /// Maximum automatic renewals; zero is unlimited.
    pub reset_max: i32,
    /// Independent per-client traffic reset cycle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traffic_reset: Option<crate::TrafficReset>,
    /// Day of month used by the per-client monthly reset cycle.
    #[serde(skip_serializing_if = "is_zero_i32")]
    pub traffic_reset_day: i32,
    /// Creation timestamp in milliseconds used by import/export.
    #[serde(rename = "created_at", skip_serializing_if = "is_zero_i64")]
    pub created_at: i64,
    /// Update timestamp in milliseconds used by import/export.
    #[serde(rename = "updated_at", skip_serializing_if = "is_zero_i64")]
    pub updated_at: i64,
}

impl ClientConfig {
    /// Creates an enabled, unlimited client and lets 3x-ui generate credentials.
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            security: "auto".to_owned(),
            enable: true,
            ..Self::default()
        }
    }
}

impl fmt::Debug for ClientConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientConfig")
            .field("protocol_id", &"[REDACTED]")
            .field("security", &self.security)
            .field("password", &"[REDACTED]")
            .field("flow", &self.flow)
            .field("reverse", &self.reverse)
            .field("auth", &"[REDACTED]")
            .field("private_key", &"[REDACTED]")
            .field("public_key", &"[REDACTED]")
            .field("allowed_ips", &self.allowed_ips)
            .field("allowed_ips_by_inbound", &self.allowed_ips_by_inbound)
            .field("pre_shared_key", &"[REDACTED]")
            .field("keep_alive", &self.keep_alive)
            .field("forwarded_ports", &self.forwarded_ports)
            .field("client_host_rule_ids", &self.client_host_rule_ids)
            .field("wireguard_devices", &self.wireguard_devices)
            .field("wg_device_limit", &self.wg_device_limit)
            .field("secret", &"[REDACTED]")
            .field("ad_tag", &"[REDACTED]")
            .field("email", &self.email)
            .field("limit_ip", &self.limit_ip)
            .field("limit_hwid", &self.limit_hwid)
            .field("total_gb", &self.total_gb)
            .field("expiry_time", &self.expiry_time)
            .field("enable", &self.enable)
            .field("tg_id", &self.tg_id)
            .field("sub_id", &"[REDACTED]")
            .field("group", &self.group)
            .field("comment", &self.comment)
            .field("reset", &self.reset)
            .field("reset_day", &self.reset_day)
            .field("reset_weekday", &self.reset_weekday)
            .field("reset_max", &self.reset_max)
            .field("traffic_reset", &self.traffic_reset)
            .field("traffic_reset_day", &self.traffic_reset_day)
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

/// Partial update accepted by the client controller.
///
/// Omitted fields retain their existing values. A present value such as zero,
/// an empty string, or an empty list is serialized as supplied.
#[derive(Clone, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientPatch {
    /// `VMess` or VLESS UUID.
    #[serde(rename = "id", skip_serializing_if = "Option::is_none")]
    pub protocol_id: Option<String>,
    /// Protocol security method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security: Option<String>,
    /// Trojan or Shadowsocks password.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// XTLS flow. An empty string clears the flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow: Option<String>,
    /// VLESS reverse settings. Use `Some(None)` to clear them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reverse: Option<Option<ClientReverse>>,
    /// Hysteria authentication value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth: Option<String>,
    /// Host override row IDs. An empty list clears the binding.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_host_rule_ids: Option<Vec<i64>>,
    /// Additional `WireGuard` peers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wireguard_devices: Option<Vec<WireGuardDevice>>,
    /// Tunnel device limit override. Both `None` and `Some(0)` preserve the stored limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wg_device_limit: Option<u32>,
    /// Tunnel private key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_key: Option<String>,
    /// Tunnel public key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    /// Shared tunnel addresses.
    #[serde(rename = "allowedIPs", skip_serializing_if = "Option::is_none")]
    pub allowed_ips: Option<Vec<String>>,
    /// Tunnel addresses overridden per inbound.
    #[serde(
        rename = "allowedIPsByInbound",
        skip_serializing_if = "Option::is_none"
    )]
    pub allowed_ips_by_inbound: Option<HashMap<i64, Vec<String>>>,
    /// Tunnel pre-shared key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pre_shared_key: Option<String>,
    /// Tunnel keepalive. Zero seconds disables it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_alive: Option<KeepAlive>,
    /// `AmneziaWG` forwarding specification. An empty string withdraws it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwarded_ports: Option<String>,
    /// `MTProto` client secret.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
    /// `MTProto` advertisement tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad_tag: Option<String>,
    /// Replacement client email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Maximum concurrent source IPs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_ip: Option<i32>,
    /// Maximum registered subscription devices.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_hwid: Option<i32>,
    /// Quota in bytes. Omit to keep the current value or send zero for unlimited.
    #[serde(rename = "totalGB", skip_serializing_if = "Option::is_none")]
    pub total_gb: Option<i64>,
    /// Unix milliseconds. Omit to keep the current value or send zero for unlimited.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_time: Option<i64>,
    /// Whether the client is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable: Option<bool>,
    /// Telegram user ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tg_id: Option<i64>,
    /// Subscription ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_id: Option<String>,
    /// Logical group. An empty string removes membership.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// Operator comment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// Renewal interval in days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset: Option<i32>,
    /// Monthly renewal day of month.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_day: Option<i32>,
    /// Weekly renewal day, Monday through Sunday as 1–7.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_weekday: Option<i32>,
    /// Maximum renewal count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_max: Option<i32>,
    /// Independent traffic reset cycle. Use `Some(None)` to clear it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traffic_reset: Option<Option<crate::TrafficReset>>,
    /// Day of month of the independent monthly reset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traffic_reset_day: Option<i32>,
    /// Creation timestamp in milliseconds.
    #[serde(rename = "created_at", skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
    /// Update timestamp in milliseconds.
    #[serde(rename = "updated_at", skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<i64>,
}

impl fmt::Debug for ClientPatch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientPatch")
            .field("email", &self.email)
            .field("enable", &self.enable)
            .finish_non_exhaustive()
    }
}

/// Canonical database-backed client record returned by list/get endpoints.
#[derive(Clone, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientRecord {
    /// Database identifier.
    pub id: i64,
    /// Unique client email/name.
    pub email: String,
    /// Subscription identifier.
    pub sub_id: String,
    /// VMess/VLESS UUID.
    pub uuid: String,
    /// Trojan or Shadowsocks password/key.
    pub password: String,
    /// Hysteria authentication value.
    pub auth: String,
    /// Effective XTLS flow.
    pub flow: String,
    /// Protocol security method.
    pub security: String,
    /// VLESS reverse-proxy settings, serialized as a nested object by v3.13.0.
    pub reverse: Option<ClientReverse>,
    /// Host override row IDs, when the client has a binding.
    pub client_host_rule_ids: Option<Vec<i64>>,
    /// Additional `WireGuard` peers.
    pub wireguard_devices: Option<Vec<WireGuardDevice>>,
    /// Saved device limit. Zero means the panel uses its default.
    pub wg_device_limit: u32,
    /// `WireGuard` private key.
    pub private_key: String,
    /// `WireGuard` public key.
    pub public_key: String,
    /// Comma-separated `WireGuard` allowed networks.
    #[serde(rename = "allowedIPs")]
    pub allowed_ips: String,
    /// `WireGuard` pre-shared key.
    pub pre_shared_key: String,
    /// `WireGuard` keepalive interval.
    pub keep_alive: KeepAlive,
    /// `AmneziaWG` per-client port-forwarding specification.
    pub forwarded_ports: String,
    /// `MTProto` client secret.
    pub secret: String,
    /// `MTProto` advertisement tag.
    pub ad_tag: String,
    /// Maximum concurrent source IP count.
    pub limit_ip: i32,
    /// Maximum registered subscription devices.
    pub limit_hwid: i32,
    /// Traffic quota in bytes.
    #[serde(rename = "totalGB")]
    pub total_gb: i64,
    /// Expiration timestamp in milliseconds.
    pub expiry_time: i64,
    /// Whether the client is enabled.
    pub enable: bool,
    /// Telegram user identifier.
    pub tg_id: i64,
    /// Logical group label.
    pub group: String,
    /// Operator comment.
    pub comment: String,
    /// Automatic reset period encoded by 3x-ui.
    pub reset: i32,
    /// Calendar renewal day; zero keeps interval-based renewal.
    pub reset_day: i32,
    /// Weekly renewal day: Monday is one, Sunday is seven, zero disables it.
    pub reset_weekday: i32,
    /// Maximum automatic renewals; zero is unlimited.
    pub reset_max: i32,
    /// Independent per-client traffic reset cycle.
    pub traffic_reset: String,
    /// Day of month for the per-client monthly reset cycle.
    pub traffic_reset_day: i32,
    /// Creation timestamp in milliseconds.
    pub created_at: i64,
    /// Last update timestamp in milliseconds.
    pub updated_at: i64,
}

impl ClientRecord {
    /// Converts the response into the full writable replacement payload.
    pub fn to_config(&self) -> ClientConfig {
        ClientConfig {
            protocol_id: self.uuid.clone(),
            security: self.security.clone(),
            password: self.password.clone(),
            flow: self.flow.clone(),
            reverse: self.reverse.clone(),
            auth: self.auth.clone(),
            private_key: self.private_key.clone(),
            public_key: self.public_key.clone(),
            allowed_ips: self
                .allowed_ips
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
                .collect(),
            allowed_ips_by_inbound: HashMap::new(),
            pre_shared_key: self.pre_shared_key.clone(),
            keep_alive: match self.keep_alive {
                KeepAlive::LegacySeconds(_) => None,
                value => Some(value),
            },
            forwarded_ports: (!self.forwarded_ports.is_empty())
                .then(|| self.forwarded_ports.clone()),
            client_host_rule_ids: self.client_host_rule_ids.clone(),
            wireguard_devices: self.wireguard_devices.clone(),
            wg_device_limit: Some(self.wg_device_limit),
            secret: self.secret.clone(),
            ad_tag: self.ad_tag.clone(),
            email: self.email.clone(),
            limit_ip: self.limit_ip,
            limit_hwid: self.limit_hwid,
            total_gb: self.total_gb,
            expiry_time: self.expiry_time,
            enable: self.enable,
            tg_id: self.tg_id,
            sub_id: self.sub_id.clone(),
            group: self.group.clone(),
            comment: self.comment.clone(),
            reset: self.reset,
            reset_day: self.reset_day,
            reset_weekday: self.reset_weekday,
            reset_max: self.reset_max,
            traffic_reset: match self.traffic_reset.as_str() {
                "hourly" => Some(crate::TrafficReset::Hourly),
                "daily" => Some(crate::TrafficReset::Daily),
                "weekly" => Some(crate::TrafficReset::Weekly),
                "monthly" => Some(crate::TrafficReset::Monthly),
                "never" => Some(crate::TrafficReset::Never),
                _ => None,
            },
            traffic_reset_day: self.traffic_reset_day,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

impl fmt::Debug for ClientRecord {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientRecord")
            .field("id", &self.id)
            .field("email", &self.email)
            .field("sub_id", &"[REDACTED]")
            .field("uuid", &"[REDACTED]")
            .field("password", &"[REDACTED]")
            .field("auth", &"[REDACTED]")
            .field("flow", &self.flow)
            .field("security", &self.security)
            .field("reverse", &self.reverse)
            .field("private_key", &"[REDACTED]")
            .field("public_key", &"[REDACTED]")
            .field("allowed_ips", &self.allowed_ips)
            .field("pre_shared_key", &"[REDACTED]")
            .field("keep_alive", &self.keep_alive)
            .field("forwarded_ports", &self.forwarded_ports)
            .field("client_host_rule_ids", &self.client_host_rule_ids)
            .field("wireguard_devices", &self.wireguard_devices)
            .field("wg_device_limit", &self.wg_device_limit)
            .field("secret", &"[REDACTED]")
            .field("ad_tag", &"[REDACTED]")
            .field("limit_ip", &self.limit_ip)
            .field("limit_hwid", &self.limit_hwid)
            .field("total_gb", &self.total_gb)
            .field("expiry_time", &self.expiry_time)
            .field("enable", &self.enable)
            .field("tg_id", &self.tg_id)
            .field("group", &self.group)
            .field("comment", &self.comment)
            .field("reset", &self.reset)
            .field("reset_day", &self.reset_day)
            .field("reset_weekday", &self.reset_weekday)
            .field("reset_max", &self.reset_max)
            .field("traffic_reset", &self.traffic_reset)
            .field("traffic_reset_day", &self.traffic_reset_day)
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

/// Client record enriched with attachments and traffic state.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientWithAttachments {
    /// Canonical client record.
    #[serde(flatten)]
    pub client: ClientRecord,
    /// Attached inbound identifiers.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub inbound_ids: Vec<i64>,
    /// Shared traffic record, when one exists.
    pub traffic: Option<ClientTraffic>,
}

/// Full payload returned by the single-client lookup endpoints.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClientDetails {
    /// Canonical client record.
    pub client: ClientRecord,
    /// Attached inbound identifiers.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub inbound_ids: Vec<i64>,
    /// Persisted external links and subscriptions.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub external_links: Vec<ClientExternalLink>,
    /// Sum of uploaded and downloaded bytes.
    pub used_traffic: i64,
    /// Effective `WireGuard`/`AmneziaWG` addresses keyed by inbound identifier.
    #[serde(
        default,
        rename = "tunnelAllowedIPs",
        deserialize_with = "deserialize_tunnel_allowed_ips"
    )]
    pub tunnel_allowed_ips: HashMap<i64, Vec<String>>,
}

fn deserialize_tunnel_allowed_ips<'de, D>(
    deserializer: D,
) -> Result<HashMap<i64, Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let entries: HashMap<i64, String> = deserialize_null_default(deserializer)?;
    Ok(entries
        .into_iter()
        .map(|(id, networks)| {
            let networks = networks
                .split(',')
                .map(str::trim)
                .filter(|network| !network.is_empty())
                .map(str::to_owned)
                .collect();
            (id, networks)
        })
        .collect())
}

/// Registered subscription device metadata. Raw HWIDs are never returned.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientHwidDevice {
    /// Whether this registration is blocked.
    pub blocked: bool,
    /// Database identifier used to revoke this registration.
    pub id: i64,
    /// First successful subscription fetch in Unix milliseconds.
    pub first_seen: i64,
    /// Most recent successful subscription fetch in Unix milliseconds.
    pub last_seen: i64,
    /// Reported subscription-client user agent.
    pub user_agent: String,
    /// Reported operating system.
    #[serde(rename = "deviceOs")]
    pub device_os: String,
    /// Reported operating-system version.
    pub os_version: String,
    /// Short fingerprint of the registered HWID hash.
    pub fingerprint: String,
    /// Reported device model.
    pub device_model: String,
}

/// Lightweight client row returned by paginated listing.
#[derive(Clone, Default, Deserialize, Eq, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientSlim {
    /// Calendar day for monthly renewal.
    pub reset_day: i32,
    /// Calendar day for weekly renewal, Monday through Sunday as 1–7.
    pub reset_weekday: i32,
    /// Maximum renewal count, or zero for unlimited.
    pub reset_max: i32,
    /// Maximum registered subscription devices.
    pub limit_hwid: i32,
    /// Unique client email/name.
    pub email: String,
    /// Subscription identifier.
    pub sub_id: String,
    /// Whether the client is enabled.
    pub enable: bool,
    /// Traffic quota in bytes.
    #[serde(rename = "totalGB")]
    pub total_gb: i64,
    /// Expiration timestamp in milliseconds.
    pub expiry_time: i64,
    /// Maximum concurrent source IP count.
    pub limit_ip: i32,
    /// Automatic reset period encoded by 3x-ui.
    pub reset: i32,
    /// Logical group label.
    pub group: String,
    /// Operator comment.
    pub comment: String,
    /// Attached inbound identifiers.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub inbound_ids: Vec<i64>,
    /// Shared traffic state, when present.
    pub traffic: Option<ClientTraffic>,
    /// Creation timestamp in milliseconds.
    pub created_at: i64,
    /// Last update timestamp in milliseconds.
    pub updated_at: i64,
}

impl fmt::Debug for ClientSlim {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientSlim")
            .field("email", &self.email)
            .field("sub_id", &"[REDACTED]")
            .field("enable", &self.enable)
            .field("total_gb", &self.total_gb)
            .field("expiry_time", &self.expiry_time)
            .field("limit_ip", &self.limit_ip)
            .field("reset", &self.reset)
            .field("limit_hwid", &self.limit_hwid)
            .field("reset_day", &self.reset_day)
            .field("reset_weekday", &self.reset_weekday)
            .field("reset_max", &self.reset_max)
            .field("group", &self.group)
            .field("comment", &self.comment)
            .field("inbound_ids", &self.inbound_ids)
            .field("traffic", &self.traffic)
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

/// Aggregate counts and capped email buckets returned with a client page.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientSummary {
    /// Total client count.
    pub total: u64,
    /// Enabled, non-depleted, non-expiring client count.
    pub active: u64,
    /// Online client count.
    pub online_count: u64,
    /// Depleted client count.
    pub depleted_count: u64,
    /// Expiring client count.
    pub expiring_count: u64,
    /// Disabled, non-depleted client count.
    pub deactive_count: u64,
    /// Capped list of online emails.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub online: Vec<String>,
    /// Capped list of depleted emails.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub depleted: Vec<String>,
    /// Capped list of expiring emails.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub expiring: Vec<String>,
    /// Capped list of disabled emails.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub deactive: Vec<String>,
}

/// One page of clients and the global dashboard summary.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientPage {
    /// Page rows.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub items: Vec<ClientSlim>,
    /// Unfiltered database row count.
    pub total: u64,
    /// Count after filters but before pagination.
    pub filtered: u64,
    /// One-indexed page number selected by the server.
    pub page: u32,
    /// Effective page size, capped by 3x-ui at 200.
    pub page_size: u16,
    /// Global dashboard summary.
    pub summary: ClientSummary,
    /// Available group names.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub groups: Vec<String>,
}

/// Status bucket used by paginated client filtering.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum ClientStatusFilter {
    /// Enabled and not depleted.
    Active,
    /// Disabled.
    Deactive,
    /// Traffic- or time-depleted.
    Depleted,
    /// Near expiry or quota according to panel thresholds.
    Expiring,
    /// Currently connected.
    Online,
}

impl ClientStatusFilter {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Deactive => "deactive",
            Self::Depleted => "depleted",
            Self::Expiring => "expiring",
            Self::Online => "online",
        }
    }
}

/// Sort key used by paginated client listing.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum ClientSort {
    /// Enabled state.
    Enable,
    /// Email/name.
    Email,
    /// Number of attached inbounds.
    InboundCount,
    /// Consumed traffic.
    Traffic,
    /// Remaining quota.
    Remaining,
    /// Expiration timestamp.
    ExpiryTime,
    /// Creation timestamp.
    CreatedAt,
    /// Update timestamp.
    UpdatedAt,
    /// Last online timestamp.
    LastOnline,
}

impl ClientSort {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Enable => "enable",
            Self::Email => "email",
            Self::InboundCount => "inboundIds",
            Self::Traffic => "traffic",
            Self::Remaining => "remaining",
            Self::ExpiryTime => "expiryTime",
            Self::CreatedAt => "createdAt",
            Self::UpdatedAt => "updatedAt",
            Self::LastOnline => "lastOnline",
        }
    }
}

/// Sort direction used by paginated client listing.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum SortOrder {
    /// Ascending order.
    #[default]
    Ascending,
    /// Descending order.
    Descending,
}

impl SortOrder {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Ascending => "ascend",
            Self::Descending => "descend",
        }
    }
}

/// Filters, ranges, and ordering accepted by the paginated listing endpoint.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClientPageRequest {
    /// One-indexed page number.
    pub page: u32,
    /// Requested rows per page; the server caps this at 200.
    pub page_size: u16,
    /// Case-insensitive search across identity and comment fields.
    pub search: String,
    /// OR-combined status buckets.
    pub statuses: Vec<ClientStatusFilter>,
    /// OR-combined attached inbound protocols.
    pub protocols: Vec<InboundProtocol>,
    /// OR-combined attached inbound identifiers.
    pub inbound_ids: Vec<i64>,
    /// Optional sort key.
    pub sort: Option<ClientSort>,
    /// Sort direction.
    pub order: SortOrder,
    /// Inclusive minimum expiry timestamp in milliseconds.
    pub expiry_from: Option<i64>,
    /// Inclusive maximum expiry timestamp in milliseconds.
    pub expiry_to: Option<i64>,
    /// Inclusive minimum used bytes.
    pub usage_from: Option<i64>,
    /// Inclusive maximum used bytes.
    pub usage_to: Option<i64>,
    /// Filters by whether automatic renewal is configured.
    pub auto_renew: Option<bool>,
    /// Filters by whether a Telegram ID is present.
    pub has_telegram_id: Option<bool>,
    /// Filters by whether a comment is present.
    pub has_comment: Option<bool>,
    /// OR-combined, case-insensitive group names.
    pub groups: Vec<String>,
}

impl Default for ClientPageRequest {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 25,
            search: String::new(),
            statuses: Vec::new(),
            protocols: Vec::new(),
            inbound_ids: Vec::new(),
            sort: None,
            order: SortOrder::Ascending,
            expiry_from: None,
            expiry_to: None,
            usage_from: None,
            usage_to: None,
            auto_renew: None,
            has_telegram_id: None,
            has_comment: None,
            groups: Vec::new(),
        }
    }
}

/// Traffic counters carried alongside exported client configuration.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientPortableTraffic {
    /// Uploaded bytes.
    pub up: i64,
    /// Downloaded bytes.
    pub down: i64,
    /// Number of automatic renewals already applied.
    pub reset_count: i32,
    /// Most recent online timestamp in milliseconds.
    pub last_online: i64,
    /// Most recent subscription fetch timestamp in milliseconds.
    pub last_sub_fetch: i64,
}

/// Request accepted by create, bulk-create, export, and import.
#[derive(Clone, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientCreateRequest {
    /// Client configuration.
    pub client: ClientConfig,
    /// Inbounds to attach the client to.
    pub inbound_ids: Vec<i64>,
    /// Optional usage to restore on import.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traffic: Option<ClientPortableTraffic>,
}

impl ClientCreateRequest {
    /// Creates a payload from a client and target inbound identifiers.
    pub fn new(client: ClientConfig, inbound_ids: Vec<i64>) -> Self {
        Self {
            client,
            inbound_ids,
            traffic: None,
        }
    }
}

impl fmt::Debug for ClientCreateRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientCreateRequest")
            .field("client", &self.client)
            .field("inbound_ids", &self.inbound_ids)
            .field("traffic", &self.traffic)
            .finish()
    }
}

impl<'de> Deserialize<'de> for ClientCreateRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Wire {
            client: ClientConfig,
            #[serde(default, deserialize_with = "deserialize_null_default")]
            inbound_ids: Vec<i64>,
            traffic: Option<ClientPortableTraffic>,
        }

        Wire::deserialize(deserializer).map(|wire| Self {
            client: wire.client,
            inbound_ids: wire.inbound_ids,
            traffic: wire.traffic,
        })
    }
}

/// Additional state returned after a mutation involving remote nodes.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientMutationStatus {
    /// The change is committed locally and awaits an offline node.
    pub node_pending: bool,
}

/// Kind of per-client external subscription entry.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ClientExternalLinkKind {
    /// One share link.
    #[default]
    Link,
    /// Remote HTTP(S) subscription.
    Subscription,
}

/// Writable external link row.
#[derive(Clone, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientExternalLinkInput {
    /// Link or subscription kind.
    pub kind: ClientExternalLinkKind,
    /// Share link or subscription URL.
    pub value: String,
    /// Optional display label.
    pub remark: String,
    /// Whether the link is enabled. Omit to use the panel's enabled default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable: Option<bool>,
    /// Expiry as a Unix timestamp in milliseconds. Zero or omission means no expiry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_time: Option<i64>,
    /// Optional prefix for the displayed names of links from a remote subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_prefix: Option<String>,
}

impl fmt::Debug for ClientExternalLinkInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientExternalLinkInput")
            .field("kind", &self.kind)
            .field("value", &"[REDACTED]")
            .field("remark", &self.remark)
            .field("enable", &self.enable)
            .field("expiry_time", &self.expiry_time)
            .field("name_prefix", &self.name_prefix)
            .finish()
    }
}

/// Persisted external link row returned with client details.
#[derive(Clone, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientExternalLink {
    /// Database identifier.
    pub id: i64,
    /// Parent client record identifier.
    pub client_id: i64,
    /// Link or subscription kind.
    pub kind: ClientExternalLinkKind,
    /// Share link or subscription URL.
    pub value: String,
    /// Optional display label.
    pub remark: String,
    /// Saved enabled flag. A missing flag uses the panel's enabled default.
    pub enable: Option<bool>,
    /// Expiry as a Unix timestamp in milliseconds. Zero means no expiry.
    pub expiry_time: i64,
    /// Prefix for displayed names from a remote subscription.
    pub name_prefix: String,
    /// Stable display order.
    pub sort_index: i32,
    /// Creation timestamp in milliseconds.
    pub created_at: i64,
}

impl ClientExternalLink {
    /// Copies the writable fields for replacing the client's external links.
    pub fn to_input(&self) -> ClientExternalLinkInput {
        ClientExternalLinkInput {
            kind: self.kind,
            value: self.value.clone(),
            remark: self.remark.clone(),
            enable: self.enable,
            expiry_time: Some(self.expiry_time),
            name_prefix: Some(self.name_prefix.clone()),
        }
    }
}

impl fmt::Debug for ClientExternalLink {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientExternalLink")
            .field("id", &self.id)
            .field("client_id", &self.client_id)
            .field("kind", &self.kind)
            .field("value", &"[REDACTED]")
            .field("remark", &self.remark)
            .field("enable", &self.enable)
            .field("expiry_time", &self.expiry_time)
            .field("name_prefix", &self.name_prefix)
            .field("sort_index", &self.sort_index)
            .field("created_at", &self.created_at)
            .finish()
    }
}

/// Typed directive for the optional flow part of a bulk adjustment.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum BulkFlowAdjustment {
    /// Leave flow unchanged.
    #[default]
    Unchanged,
    /// Clear flow.
    Clear,
    /// Set `xtls-rprx-vision` where supported.
    Vision,
    /// Set `xtls-rprx-vision-udp443` where supported.
    VisionUdp443,
}

impl BulkFlowAdjustment {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Unchanged => "",
            Self::Clear => "none",
            Self::Vision => "xtls-rprx-vision",
            Self::VisionUdp443 => "xtls-rprx-vision-udp443",
        }
    }
}

/// Bulk expiry/quota/flow adjustment request.
#[derive(Clone, Default, Eq, PartialEq)]
pub struct BulkAdjustRequest {
    /// Target emails. The panel trims whitespace, drops empty entries, and
    /// deduplicates exact, case-sensitive matches within this request only.
    pub emails: Vec<String>,
    /// Signed number of days added to finite expiry times.
    pub add_days: i32,
    /// Signed bytes added to finite quotas.
    pub add_bytes: i64,
    /// Optional typed flow directive.
    pub flow: BulkFlowAdjustment,
    /// Device limit: `None` leaves it unchanged; `Some(0)` disables the limit.
    pub limit_hwid: Option<i32>,
    /// `MTProto` advertisement tag; empty leaves it unchanged, `none` clears it.
    pub ad_tag: String,
}

impl fmt::Debug for BulkAdjustRequest {
    /// Formats bulk adjustment fields while redacting the advertisement tag.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("BulkAdjustRequest")
            .field("emails", &self.emails)
            .field("add_days", &self.add_days)
            .field("add_bytes", &self.add_bytes)
            .field("flow", &self.flow)
            .field("limit_hwid", &self.limit_hwid)
            .field("ad_tag", &"[REDACTED]")
            .finish()
    }
}

/// Per-client failure or skip report used by bulk operations.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct BulkClientIssue {
    /// Client email/name.
    pub email: String,
    /// Server-provided reason.
    pub reason: String,
}

/// Result of bulk expiry/quota/flow adjustment.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BulkAdjustResult {
    /// Link-row counts when this endpoint appended external links.
    pub external_links: Option<BulkExternalLinksResult>,
    /// Number of adjusted clients.
    pub adjusted: u64,
    /// Per-client skip reasons. A client can also be counted in `adjusted` when
    /// some requested fields changed and others were skipped.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub skipped: Vec<BulkClientIssue>,
}

/// Counts from appending external links to multiple clients.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub struct BulkExternalLinksResult {
    /// Rows appended.
    pub added: u64,
    /// Rows skipped.
    pub skipped: u64,
    /// Rows that could not be applied.
    pub errors: u64,
}

/// Result shared by bulk create and import.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct BulkCreateResult {
    /// Number of created clients.
    pub created: u64,
    /// Per-client skips.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub skipped: Vec<BulkClientIssue>,
}

/// Result of bulk deletion.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct BulkDeleteResult {
    /// Number of deleted clients.
    pub deleted: u64,
    /// Per-client skips.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub skipped: Vec<BulkClientIssue>,
}

/// Result of bulk enable/disable.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct BulkSetEnabledResult {
    /// Number of clients whose state changed.
    pub changed: u64,
    /// Per-client skips.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub skipped: Vec<BulkClientIssue>,
}

/// Result of attaching multiple clients to multiple inbounds.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(default)]
pub struct BulkAttachResult {
    /// Successfully attached emails.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub attached: Vec<String>,
    /// Emails that were already in the desired state.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub skipped: Vec<String>,
    /// Human-readable per-target errors.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub errors: Vec<String>,
}

/// Result of detaching multiple clients from multiple inbounds.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(default)]
pub struct BulkDetachResult {
    /// Successfully detached emails.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub detached: Vec<String>,
    /// Emails that were not attached to the requested inbounds.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub skipped: Vec<String>,
    /// Human-readable per-target errors.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub errors: Vec<String>,
}

/// A simple deleted-row count.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct DeletedCount {
    /// Number of deleted rows.
    pub deleted: u64,
}

/// A simple affected-row count.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct AffectedCount {
    /// Number of affected rows.
    pub affected: u64,
}

/// Name echoed after group creation or traffic reset.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct GroupName {
    /// Group name.
    pub name: String,
}

/// Group membership and traffic totals since the last group reset.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct GroupSummary {
    /// Persisted group ID, or zero for a derived group.
    pub id: i64,
    /// Ordered host group IDs used by the group's clients.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub host_group_ids: Vec<String>,
    /// Group name.
    pub name: String,
    /// Number of clients in the group.
    pub client_count: u64,
    /// Uploaded plus downloaded bytes since group reset.
    pub traffic_used: i64,
    /// Uploaded bytes since group reset.
    pub up: i64,
    /// Downloaded bytes since group reset.
    pub down: i64,
}

/// One observed source IP and its last-seen Unix timestamp in seconds.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct ClientIpEntry {
    /// Source IP address.
    pub ip: String,
    /// Last-seen Unix timestamp in seconds.
    pub timestamp: i64,
}

/// Display-ready client IP annotated with its node.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct ClientIpInfo {
    /// Source IP address.
    pub ip: String,
    /// Panel-formatted local timestamp.
    pub time: String,
    /// Node display name, or empty for the local panel.
    pub node: String,
}

/// Online emails grouped by stable panel GUID.
pub type ClientsByGuid = HashMap<String, Vec<String>>;

/// Active inbound tags grouped by stable panel GUID.
/// A missing key has no usable observation. An empty list means measured inactivity.
/// The reserved NUL tag marks partial observations.
pub type ActiveInboundsByGuid = HashMap<String, Vec<String>>;

/// Per-client IP observations grouped by panel GUID and email.
pub type ClientIpsByGuid = HashMap<String, HashMap<String, Vec<ClientIpEntry>>>;

/// Last-online timestamps keyed by client email.
pub type LastOnlineByEmail = HashMap<String, i64>;

#[allow(clippy::trivially_copy_pass_by_ref)]
const fn is_zero_i32(value: &i32) -> bool {
    *value == 0
}

#[allow(clippy::trivially_copy_pass_by_ref)]
const fn is_zero_i64(value: &i64) -> bool {
    *value == 0
}

/// Locally generated, secret-bearing Happ Crypt5 subscription link.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HappLink {
    /// Encrypted subscription link for importing into Happ.
    pub encrypted_link: String,
}

impl fmt::Debug for HappLink {
    /// Formats a Happ link without exposing its encrypted subscription URL.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HappLink")
            .field("encrypted_link", &"[REDACTED]")
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_conversion_preserves_exact_acronym_wire_fields() {
        let record: ClientRecord = serde_json::from_value(serde_json::json!({
            "id": 9,
            "email": "alice",
            "uuid": "uuid-secret",
            "subId": "sub-secret",
            "allowedIPs": "10.0.0.2/32, fd00::2/128",
            "totalGB": 4096,
            "enable": true,
            "reverse": {"tag": "reverse-tag"}
        }))
        .unwrap();
        let config = record.to_config();
        let wire = serde_json::to_value(&config).unwrap();

        assert_eq!(config.allowed_ips, ["10.0.0.2/32", "fd00::2/128"]);
        assert_eq!(
            wire["allowedIPs"],
            serde_json::json!(["10.0.0.2/32", "fd00::2/128"])
        );
        assert_eq!(wire["totalGB"], 4096);
        assert!(wire.get("allowedIps").is_none());
        assert!(wire.get("totalGb").is_none());
    }

    #[test]
    fn client_debug_redacts_protocol_and_subscription_secrets() {
        let mut client = ClientConfig::new("alice");
        client.protocol_id = "uuid-secret".to_owned();
        client.password = "password-secret".to_owned();
        client.auth = "auth-secret".to_owned();
        client.private_key = "private-secret".to_owned();
        client.pre_shared_key = "psk-secret".to_owned();
        client.secret = "mtproto-secret".to_owned();
        client.sub_id = "subscription-secret".to_owned();
        let output = format!("{client:?}");

        for secret in [
            "uuid-secret",
            "password-secret",
            "auth-secret",
            "private-secret",
            "psk-secret",
            "mtproto-secret",
            "subscription-secret",
        ] {
            assert!(!output.contains(secret));
        }
        assert!(output.contains("alice"));

        let slim = ClientSlim {
            email: "alice".to_owned(),
            sub_id: "slim-subscription-secret".to_owned(),
            ..ClientSlim::default()
        };
        assert!(!format!("{slim:?}").contains("slim-subscription-secret"));
    }

    #[test]
    fn nil_go_slices_decode_as_empty_rust_vectors() {
        let result: BulkAttachResult = serde_json::from_value(serde_json::json!({
            "attached": null,
            "skipped": null,
            "errors": null
        }))
        .unwrap();
        let client: ClientWithAttachments = serde_json::from_value(serde_json::json!({
            "email": "orphan",
            "inboundIds": null
        }))
        .unwrap();

        assert!(result.attached.is_empty());
        assert!(result.skipped.is_empty());
        assert!(result.errors.is_empty());
        assert!(client.inbound_ids.is_empty());
    }

    #[test]
    fn record_and_link_debug_views_redact_credentials() {
        let record = ClientRecord {
            email: "alice".into(),
            uuid: "record-uuid-secret".into(),
            password: "record-password-secret".into(),
            auth: "record-auth-secret".into(),
            private_key: "record-private-secret".into(),
            public_key: "record-public-secret".into(),
            pre_shared_key: "record-psk-secret".into(),
            secret: "record-mtproto-secret".into(),
            ad_tag: "record-ad-secret".into(),
            sub_id: "record-sub-secret".into(),
            ..ClientRecord::default()
        };
        let record_debug = format!("{record:?}");
        assert!(record_debug.contains("alice"));
        for secret in [
            "record-uuid-secret",
            "record-password-secret",
            "record-auth-secret",
            "record-private-secret",
            "record-public-secret",
            "record-psk-secret",
            "record-mtproto-secret",
            "record-ad-secret",
            "record-sub-secret",
        ] {
            assert!(!record_debug.contains(secret));
        }

        let request = ClientCreateRequest::new(ClientConfig::new("bob"), vec![7, 9]);
        assert!(format!("{request:?}").contains("bob"));
        let input = ClientExternalLinkInput {
            kind: ClientExternalLinkKind::Subscription,
            value: "https://example.com/input-link-secret".into(),
            remark: "primary".into(),
            ..Default::default()
        };
        let link = ClientExternalLink {
            id: 3,
            client_id: 4,
            kind: ClientExternalLinkKind::Link,
            value: "vless://persisted-link-secret".into(),
            remark: "backup".into(),
            sort_index: 2,
            created_at: 5,
            ..Default::default()
        };
        assert!(!format!("{input:?}").contains("input-link-secret"));
        assert!(!format!("{link:?}").contains("persisted-link-secret"));
    }

    #[test]
    fn paging_and_bulk_enums_match_source_vocabulary() {
        assert_eq!(
            [
                ClientStatusFilter::Active,
                ClientStatusFilter::Deactive,
                ClientStatusFilter::Depleted,
                ClientStatusFilter::Expiring,
                ClientStatusFilter::Online,
            ]
            .map(ClientStatusFilter::as_str),
            ["active", "deactive", "depleted", "expiring", "online"]
        );
        assert_eq!(
            [
                ClientSort::Enable,
                ClientSort::Email,
                ClientSort::InboundCount,
                ClientSort::Traffic,
                ClientSort::Remaining,
                ClientSort::ExpiryTime,
                ClientSort::CreatedAt,
                ClientSort::UpdatedAt,
                ClientSort::LastOnline,
            ]
            .map(ClientSort::as_str),
            [
                "enable",
                "email",
                "inboundIds",
                "traffic",
                "remaining",
                "expiryTime",
                "createdAt",
                "updatedAt",
                "lastOnline",
            ]
        );
        assert_eq!(SortOrder::Ascending.as_str(), "ascend");
        assert_eq!(SortOrder::Descending.as_str(), "descend");
        assert_eq!(
            [
                BulkFlowAdjustment::Unchanged,
                BulkFlowAdjustment::Clear,
                BulkFlowAdjustment::Vision,
                BulkFlowAdjustment::VisionUdp443,
            ]
            .map(BulkFlowAdjustment::as_str),
            ["", "none", "xtls-rprx-vision", "xtls-rprx-vision-udp443"]
        );
    }

    #[test]
    fn create_request_accepts_legacy_null_inbound_ids() {
        let request: ClientCreateRequest = serde_json::from_value(serde_json::json!({
            "client": {"email": "alice"},
            "inboundIds": null
        }))
        .unwrap();
        assert_eq!(request.client.email, "alice");
        assert!(request.inbound_ids.is_empty());
    }
}
