//! Inbound configuration, traffic, fallback, import, and lifecycle APIs.

mod xray;

pub use xray::{SniffingDestination, SniffingSettings, TcpSettings, WebSocketSettings};

use std::fmt;

use reqwest::Method;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::{Client, Error, Result, client::AuthenticationScope, response::ApiResponse};

const ROOT: &str = "panel/api/inbounds";

/// Xray protocols accepted by 3x-ui v3.13.0 inbound endpoints.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum InboundProtocol {
    /// `VMess`.
    Vmess,
    /// VLESS.
    Vless,
    /// Trojan.
    Trojan,
    /// Shadowsocks.
    Shadowsocks,
    /// `WireGuard`.
    Wireguard,
    /// Hysteria (including Hysteria 2 through stream settings).
    Hysteria,
    /// HTTP proxy.
    Http,
    /// Mixed HTTP/SOCKS proxy.
    Mixed,
    /// Tunnel.
    Tunnel,
    /// TUN interface.
    Tun,
    /// `MTProto` proxy.
    Mtproto,
    /// Embedded `AmneziaWG` tunnel.
    Amneziawg,
    /// TUIC v5 through the bundled sidecar.
    Tuic,
    /// MASQUE over HTTP/2 or HTTP/3.
    Masque,
}

impl InboundProtocol {
    /// Returns the protocol name used by 3x-ui and Xray.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Vmess => "vmess",
            Self::Vless => "vless",
            Self::Trojan => "trojan",
            Self::Shadowsocks => "shadowsocks",
            Self::Wireguard => "wireguard",
            Self::Hysteria => "hysteria",
            Self::Http => "http",
            Self::Mixed => "mixed",
            Self::Tunnel => "tunnel",
            Self::Tun => "tun",
            Self::Mtproto => "mtproto",
            Self::Amneziawg => "amneziawg",
            Self::Tuic => "tuic",
            Self::Masque => "masque",
        }
    }
}

/// Schedule used to reset an inbound's traffic counters.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum TrafficReset {
    /// Never reset counters automatically.
    #[default]
    Never,
    /// Reset every hour.
    Hourly,
    /// Reset every day.
    Daily,
    /// Reset every week.
    Weekly,
    /// Reset every month.
    Monthly,
}

/// Strategy used to choose the public address in generated share links.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ShareAddressStrategy {
    /// Prefer the hosting node's public address.
    #[default]
    Node,
    /// Use the inbound listen address.
    Listen,
    /// Use the explicitly configured share address.
    Custom,
}

/// Per-client traffic state returned with an inbound.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientTraffic {
    /// Database row identifier.
    pub id: i64,
    /// Parent inbound identifier.
    pub inbound_id: i64,
    /// Whether this client is enabled.
    pub enable: bool,
    /// Globally unique client email/name.
    pub email: String,
    /// Protocol client identifier, when applicable.
    #[serde(default)]
    pub uuid: String,
    /// Subscription identifier.
    #[serde(default)]
    pub sub_id: String,
    /// Uploaded bytes.
    pub up: i64,
    /// Downloaded bytes.
    pub down: i64,
    /// Expiration timestamp in milliseconds, or zero when unlimited.
    pub expiry_time: i64,
    /// Traffic limit in bytes, or zero when unlimited.
    pub total: i64,
    /// Client traffic reset policy encoded by the panel.
    pub reset: i32,
    /// Most recent online timestamp in milliseconds.
    pub last_online: i64,
    /// Most recent subscription fetch timestamp in milliseconds.
    #[serde(default)]
    pub last_sub_fetch: i64,
    /// Calendar renewal day; zero selects interval-based renewal.
    #[serde(default)]
    pub reset_day: i32,
    /// Weekly renewal day, Monday through Sunday as 1–7.
    #[serde(default)]
    pub reset_weekday: i32,
    /// Maximum number of automatic renewals; zero is unlimited.
    #[serde(default)]
    pub reset_max: i32,
    /// Number of automatic renewals already applied.
    #[serde(default)]
    pub reset_count: i32,
}

impl fmt::Debug for ClientTraffic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientTraffic")
            .field("id", &self.id)
            .field("inbound_id", &self.inbound_id)
            .field("enable", &self.enable)
            .field("email", &self.email)
            .field("uuid", &"[REDACTED]")
            .field("sub_id", &"[REDACTED]")
            .field("up", &self.up)
            .field("down", &self.down)
            .field("expiry_time", &self.expiry_time)
            .field("total", &self.total)
            .field("reset", &self.reset)
            .field("last_online", &self.last_online)
            .field("last_sub_fetch", &self.last_sub_fetch)
            .field("reset_day", &self.reset_day)
            .field("reset_weekday", &self.reset_weekday)
            .field("reset_max", &self.reset_max)
            .field("reset_count", &self.reset_count)
            .finish()
    }
}

/// Complete writable configuration accepted by create, update, and import.
///
/// Use [`InboundConfig::new`] for safe panel defaults. Convert a fetched
/// [`Inbound`] with [`Inbound::to_config`] before replacing it through
/// [`InboundsApi::update`]. The open-ended JSON fields intentionally mirror
/// Xray's protocol-specific configuration fragments.
#[derive(Clone, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InboundConfig {
    /// Uploaded bytes to seed during import.
    pub up: i64,
    /// Downloaded bytes to seed during import.
    pub down: i64,
    /// Traffic limit in bytes, or zero when unlimited.
    pub total: i64,
    /// Human-readable label.
    pub remark: String,
    /// Position in subscription output; negatives are allowed, and zero normalizes to one.
    pub sub_sort_index: i32,
    /// Whether the inbound is enabled.
    pub enable: bool,
    /// Disables client flow values when generating subscription links.
    #[serde(default)]
    pub disable_flow: bool,
    /// Keeps the inbound active while excluding it from subscription output.
    #[serde(default)]
    pub exclude_from_sub: bool,
    /// Keeps per-client usage when scheduled inbound traffic resets run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preserve_client_traffic: Option<bool>,
    /// Expiration timestamp in milliseconds, or zero when unlimited.
    pub expiry_time: i64,
    /// Automatic traffic reset schedule.
    pub traffic_reset: TrafficReset,
    /// Day of month used by monthly reset schedules.
    pub traffic_reset_day: u8,
    /// Most recent automatic reset timestamp in milliseconds.
    pub last_traffic_reset_time: i64,
    /// Per-client traffic rows preserved by imports.
    #[serde(default, deserialize_with = "crate::response::null_default")]
    pub client_stats: Vec<ClientTraffic>,
    /// Local listen address, or an empty string for all interfaces.
    pub listen: String,
    /// Listen port; zero lets compatible server flows choose it.
    pub port: u16,
    /// Xray inbound protocol.
    pub protocol: InboundProtocol,
    /// Protocol-specific Xray settings object.
    pub settings: Value,
    /// Transport and security settings object.
    pub stream_settings: Value,
    /// Stable Xray tag; leave empty on create to let 3x-ui generate it.
    pub tag: String,
    /// Xray sniffing settings object.
    pub sniffing: Value,
    /// Hosting node identifier, or `None` for the local panel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_id: Option<i64>,
    /// Public share-address selection strategy.
    pub share_addr_strategy: ShareAddressStrategy,
    /// Explicit share address used with the custom strategy.
    pub share_addr: String,
}

impl InboundConfig {
    /// Creates an enabled configuration with unlimited traffic and safe panel defaults.
    pub fn new(protocol: InboundProtocol, port: u16) -> Self {
        Self {
            up: 0,
            down: 0,
            total: 0,
            remark: String::new(),
            sub_sort_index: 1,
            enable: true,
            disable_flow: false,
            exclude_from_sub: false,
            preserve_client_traffic: None,
            expiry_time: 0,
            traffic_reset: TrafficReset::Never,
            traffic_reset_day: 1,
            last_traffic_reset_time: 0,
            client_stats: Vec::new(),
            listen: String::new(),
            port,
            protocol,
            settings: Value::Object(serde_json::Map::new()),
            stream_settings: Value::Object(serde_json::Map::new()),
            tag: String::new(),
            sniffing: Value::Object(serde_json::Map::new()),
            node_id: None,
            share_addr_strategy: ShareAddressStrategy::Node,
            share_addr: String::new(),
        }
    }
}

impl fmt::Debug for InboundConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("InboundConfig")
            .field("up", &self.up)
            .field("down", &self.down)
            .field("total", &self.total)
            .field("remark", &self.remark)
            .field("sub_sort_index", &self.sub_sort_index)
            .field("enable", &self.enable)
            .field("disable_flow", &self.disable_flow)
            .field("exclude_from_sub", &self.exclude_from_sub)
            .field("preserve_client_traffic", &self.preserve_client_traffic)
            .field("expiry_time", &self.expiry_time)
            .field("traffic_reset", &self.traffic_reset)
            .field("traffic_reset_day", &self.traffic_reset_day)
            .field("last_traffic_reset_time", &self.last_traffic_reset_time)
            .field("client_stats", &self.client_stats)
            .field("listen", &self.listen)
            .field("port", &self.port)
            .field("protocol", &self.protocol)
            .field("settings", &"[REDACTED]")
            .field("stream_settings", &"[REDACTED]")
            .field("tag", &self.tag)
            .field("sniffing", &"[REDACTED]")
            .field("node_id", &self.node_id)
            .field("share_addr_strategy", &self.share_addr_strategy)
            .field("share_addr", &self.share_addr)
            .finish()
    }
}

/// Metadata describing a master inbound used by a fallback child.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FallbackParent {
    /// Master inbound identifier.
    pub master_id: i64,
    /// Match path on the master.
    #[serde(default)]
    pub path: String,
}

/// Full inbound record returned by 3x-ui.
#[derive(Clone, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inbound {
    /// Inbound identifier.
    pub id: i64,
    /// Writable configuration and current traffic state.
    #[serde(flatten)]
    pub config: InboundConfig,
    /// GUID of the node where the inbound originated.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub origin_node_guid: String,
    /// Master relationship when this inbound is used as a fallback.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback_parent: Option<FallbackParent>,
}

impl Inbound {
    /// Clones the complete writable payload for update or import.
    pub fn to_config(&self) -> InboundConfig {
        self.config.clone()
    }

    /// Consumes the response and returns its writable payload.
    pub fn into_config(self) -> InboundConfig {
        self.config
    }
}

impl fmt::Debug for Inbound {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Inbound")
            .field("id", &self.id)
            .field("config", &self.config)
            .field("origin_node_guid", &self.origin_node_guid)
            .field("fallback_parent", &self.fallback_parent)
            .finish()
    }
}

/// Lightweight inbound projection used by picker UIs.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InboundOption {
    /// Inbound identifier.
    pub id: i64,
    /// Human-readable label.
    pub remark: String,
    /// Stable Xray tag.
    pub tag: String,
    /// Xray inbound protocol.
    pub protocol: InboundProtocol,
    /// Listen port.
    pub port: u16,
    /// Whether the inbound is enabled.
    pub enable: bool,
    /// Whether the transport supports VLESS Vision flow.
    pub tls_flow_capable: bool,
    /// Shadowsocks method, when applicable.
    #[serde(default)]
    pub ss_method: String,
    /// `WireGuard` public key, when applicable.
    #[serde(default)]
    pub wg_public_key: String,
    /// `WireGuard` MTU, when applicable.
    #[serde(default)]
    pub wg_mtu: u32,
    /// `WireGuard` DNS value, when applicable.
    #[serde(default)]
    pub wg_dns: String,
    /// `MTProto` domain, when applicable.
    #[serde(default)]
    pub mtproto_domain: String,
    /// Hosting node identifier.
    #[serde(default)]
    pub node_id: Option<i64>,
    /// Hosting node's externally reachable address.
    #[serde(default)]
    pub node_address: String,
    /// Local listen address.
    #[serde(default)]
    pub listen: String,
    /// Explicit public share address.
    #[serde(default)]
    pub share_addr: String,
    /// Share-address strategy, when populated by the panel.
    #[serde(default)]
    pub share_addr_strategy: Option<ShareAddressStrategy>,
    /// Complete `AmneziaWG` server settings, when applicable.
    #[serde(default)]
    pub awg_server: Option<AmneziaWgServerSettings>,
    /// Transport network, when supplied by the panel.
    #[serde(default)]
    pub network: String,
    /// Transport security, when supplied by the panel.
    #[serde(default)]
    pub security: String,
    /// Complete TUIC sidecar settings, when applicable.
    #[serde(default)]
    pub tuic_server: Option<TuicServerSettings>,
}

/// Server-side settings embedded in an `AmneziaWG` inbound.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AmneziaWgServerSettings {
    /// Uses the Linux kernel module instead of the embedded userspace tunnel.
    pub kernel_mode: bool,
    /// Server tunnel private key.
    pub private_key: String,
    /// Server tunnel public key.
    pub public_key: String,
    /// IPv4 subnet address.
    pub subnet_ip: String,
    /// IPv4 subnet prefix length.
    pub subnet_cidr: u8,
    /// Primary DNS server offered to clients.
    pub primary_dns: String,
    /// Secondary DNS server offered to clients.
    pub secondary_dns: String,
    /// Tunnel MTU.
    pub mtu: i32,
    /// Preferred external interface.
    pub external_interface: String,
    /// Enables `IPv6` tunnel addressing.
    pub ipv6_enabled: bool,
    /// `IPv6` subnet.
    pub ipv6_subnet: String,
    /// Preferred external `IPv6` interface.
    pub ipv6_external_interface: String,
    /// Legacy routing flag retained by 3x-ui for stored configurations.
    pub route_through_xray: bool,
    /// `AmneziaWG` junk packet count.
    pub jc: i32,
    /// Minimum junk packet size.
    pub jmin: i32,
    /// Maximum junk packet size.
    pub jmax: i32,
    /// Obfuscation header value.
    pub s1: i32,
    /// Obfuscation header value.
    pub s2: i32,
    /// Obfuscation header value.
    pub s3: i32,
    /// Obfuscation header value.
    pub s4: i32,
    /// Magic header value.
    pub h1: String,
    /// Magic header value.
    pub h2: String,
    /// Magic header value.
    pub h3: String,
    /// Magic header value.
    pub h4: String,
    /// Init packet signature value.
    pub i1: String,
    /// Response packet signature value.
    pub i2: String,
    /// Under-load packet signature value.
    pub i3: String,
    /// Transport packet signature value.
    pub i4: String,
    /// Additional transport signature value.
    pub i5: String,
    /// Rekey interval accepted by `AmneziaWG`.
    pub rekey_after_time: String,
    /// Rekey timeout accepted by `AmneziaWG`.
    pub rekey_timeout: String,
    /// Reject-after interval accepted by `AmneziaWG`.
    pub reject_after_time: String,
    /// Keepalive timeout accepted by `AmneziaWG`.
    pub keepalive_timeout: String,
    /// Maximum handshake attempts accepted by `AmneziaWG`.
    pub max_handshake_attempts: String,
    /// Enables randomized trailer bytes.
    pub random_trailers: bool,
    /// Disables `AmneziaWG` cookies.
    pub disable_cookies: bool,
    /// Base64 header-protection key for `AmneziaWG` 3.0.
    pub header_protection_key: String,
    /// Padding range for `AmneziaWG` 3.0.
    pub content_padding_addition: String,
}

/// A persisted fallback rule attached to a master inbound.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InboundFallback {
    /// Fallback row identifier.
    pub id: i64,
    /// Master inbound identifier.
    pub master_id: i64,
    /// Child inbound identifier.
    pub child_id: i64,
    /// Optional SNI/server name match.
    pub name: String,
    /// Optional ALPN match.
    pub alpn: String,
    /// Optional path match.
    pub path: String,
    /// Explicit Xray destination, or empty to derive it from the child.
    pub dest: String,
    /// PROXY protocol version.
    pub xver: i32,
    /// Stable ordering value.
    pub sort_order: i32,
}

/// Input used when atomically replacing a master's fallback rules.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FallbackInput {
    /// Child inbound identifier.
    pub child_id: i64,
    /// Optional SNI/server name match.
    pub name: String,
    /// Optional ALPN match.
    pub alpn: String,
    /// Optional path match.
    pub path: String,
    /// Explicit Xray destination, or empty to derive it from the child.
    pub dest: String,
    /// PROXY protocol version.
    pub xver: i32,
    /// Stable ordering value.
    pub sort_order: i32,
}

/// An inbound that could not be deleted by a bulk operation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct SkippedInbound {
    /// Inbound identifier.
    pub id: i64,
    /// Server-provided failure reason.
    pub reason: String,
}

/// Result of deleting multiple inbounds.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct BulkDeleteInboundsResult {
    /// Number of deleted inbounds.
    pub deleted: u64,
    /// Per-inbound failures; other inbounds were still processed.
    #[serde(default)]
    pub skipped: Vec<SkippedInbound>,
}

/// A client that could not be deleted by a bulk operation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct SkippedClient {
    /// Client email/name.
    pub email: String,
    /// Server-provided failure reason.
    pub reason: String,
}

/// Result of deleting all clients from one inbound.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct BulkDeleteClientsResult {
    /// Number of deleted clients.
    pub deleted: u64,
    /// Per-client failures; other clients were still processed.
    #[serde(default)]
    pub skipped: Vec<SkippedClient>,
}

/// Minimal per-client aggregate consumed by traffic synchronization.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientTrafficUsage {
    /// Client email/name known to the receiving panel.
    pub email: String,
    /// Aggregated uploaded bytes.
    pub up: i64,
    /// Aggregated downloaded bytes.
    pub down: i64,
}

/// Traffic snapshot pushed from a master panel.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrafficPushRequest {
    /// Stable GUID of the sending master panel.
    pub master_guid: String,
    /// Aggregated per-client usage rows.
    pub traffics: Vec<ClientTrafficUsage>,
}

impl TrafficPushRequest {
    /// Creates a traffic snapshot for a master panel.
    pub fn new(master_guid: impl Into<String>, traffics: Vec<ClientTrafficUsage>) -> Self {
        Self {
            master_guid: master_guid.into(),
            traffics,
        }
    }
}

/// Revisioned traffic and topology response from a node panel.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NodeTrafficSnapshot {
    /// Snapshot wire format version.
    pub version: u32,
    /// Opaque identifier of the topology supplied by the panel.
    pub revision: String,
    /// Topology, omitted when the requested revision still matches.
    pub structure: Option<NodeSnapshotStructure>,
    /// Current counters for each inbound.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub inbound_traffic: Vec<NodeInboundTraffic>,
    /// Current counters and renewal state for each client.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub clients: Vec<NodeClientTraffic>,
    /// Flat online email list, used when the online tree is empty.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub online_emails: Vec<String>,
    /// Online clients keyed by their reporting panel GUID.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub online_tree: crate::ClientsByGuid,
    /// Observed tags by GUID. Unknown activity is absent. An empty list means idle.
    #[serde(deserialize_with = "crate::response::observed_activity")]
    pub active_inbound_tree: crate::ActiveInboundsByGuid,
    /// Last seen timestamp by client email.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub last_online_map: crate::LastOnlineByEmail,
}

/// Inbounds and their membership at the reported topology revision.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct NodeSnapshotStructure {
    /// Inbounds at this revision.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub inbounds: Vec<Inbound>,
    /// Clients attached to each inbound.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub attachments: Vec<NodeSnapshotAttachment>,
}

/// A client-to-inbound membership in the revisioned topology.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NodeSnapshotAttachment {
    /// Node-local inbound identifier.
    pub inbound_id: i64,
    /// Client email.
    pub email: String,
}

/// Current counters for one node inbound.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct NodeInboundTraffic {
    /// Node-local inbound identifier.
    pub id: i64,
    /// Uploaded bytes.
    pub up: i64,
    /// Downloaded bytes.
    pub down: i64,
}

/// Compact traffic row returned for one client on a node.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NodeClientTraffic {
    /// Node-local traffic row identifier.
    pub id: i64,
    /// Node-local inbound identifier.
    pub inbound_id: i64,
    /// Client email.
    pub email: String,
    /// Whether the client is enabled.
    pub enable: bool,
    /// Uploaded bytes.
    pub up: i64,
    /// Downloaded bytes.
    pub down: i64,
    /// Quota in bytes.
    pub total: i64,
    /// Expiration time in milliseconds.
    pub expiry_time: i64,
    /// Renewal interval.
    pub reset: i32,
    /// Calendar day for monthly renewal.
    pub reset_day: i32,
    /// Calendar day for weekly renewal.
    pub reset_weekday: i32,
    /// Maximum renewal count.
    pub reset_max: i32,
    /// Renewals already performed.
    pub reset_count: i32,
    /// Last seen time in milliseconds.
    pub last_online: i64,
}

/// Linux kernel `AmneziaWG` prerequisites reported by the host.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AmneziaWgKernelReadiness {
    /// Whether all host prerequisites are satisfied.
    pub ready: bool,
    /// Unmet host prerequisites.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub blockers: Vec<AmneziaWgKernelBlocker>,
    /// Operator-facing installation command reported by the panel.
    pub install_command: String,
}

/// An unmet kernel-mode prerequisite.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct AmneziaWgKernelBlocker {
    /// Kind of unmet prerequisite.
    pub code: AmneziaWgKernelBlockerCode,
    /// Optional detail such as the missing tool name.
    pub detail: Option<String>,
}

/// Reasons `AmneziaWG` cannot use the Linux kernel datapath.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum AmneziaWgKernelBlockerCode {
    /// Requires root privileges.
    Root,
    /// Required userspace tools are unavailable.
    Tools,
    /// The kernel module is unavailable.
    Module,
    /// The nftables backend is unavailable.
    Nft,
    /// The inbound's `IPv6` configuration conflicts with kernel mode.
    Ipv6,
    /// Port forwarding conflicts with kernel mode.
    PortForwarding,
    /// Routing through Xray conflicts with kernel mode.
    RouteThroughXray,
    /// The inbound listen address conflicts with kernel mode.
    ListenAddress,
    /// An additional requirement introduced by the panel.
    #[serde(other)]
    Unknown,
}

/// Inbound management endpoints for a [`Client`].
#[derive(Clone, Copy, Debug)]
pub struct InboundsApi<'client> {
    client: &'client Client,
}

impl<'client> InboundsApi<'client> {
    pub(crate) const fn new(client: &'client Client) -> Self {
        Self { client }
    }

    /// Returns all inbounds with complete client configuration.
    ///
    /// # Errors
    ///
    /// Returns an error when the request fails or the response violates the
    /// v3.13.0 contract.
    pub async fn list(self) -> Result<Vec<Inbound>> {
        self.get_object("list").await
    }

    /// Fetches the revisioned node snapshot with current traffic counters.
    ///
    /// Supply the revision from a previous snapshot to omit unchanged structure.
    ///
    /// # Errors
    /// Returns an error when the request or decoding fails.
    pub async fn traffic_snapshot(self, revision: Option<&str>) -> Result<NodeTrafficSnapshot> {
        let path = format!("{ROOT}/trafficSnapshot");
        let envelope = if let Some(revision) = revision {
            self.client
                .execute_query(
                    Method::GET,
                    &path,
                    &[("revision", revision)],
                    AuthenticationScope::PanelApi,
                )
                .await?
        } else {
            self.client
                .execute::<_, ()>(Method::GET, &path, None, AuthenticationScope::PanelApi)
                .await?
        };
        envelope.required(Method::GET, self.client.endpoint(&path)?)
    }

    /// Reports whether the host can run kernel-mode `AmneziaWG` inbounds.
    ///
    /// # Errors
    /// Returns an error when the status cannot be fetched or decoded.
    pub async fn amneziawg_kernel_readiness(self) -> Result<AmneziaWgKernelReadiness> {
        self.get_object("amneziawgKernelReadiness").await
    }

    /// Returns all inbounds with slimmed `settings.clients` entries.
    ///
    /// The outer response remains [`Inbound`]; protocol-specific client JSON
    /// contains only the fields selected by 3x-ui's slim endpoint.
    ///
    /// # Errors
    ///
    /// Returns an error when the request fails or the response is invalid.
    pub async fn list_slim(self) -> Result<Vec<Inbound>> {
        self.get_object("list/slim").await
    }

    /// Returns lightweight inbound options for selectors and dashboards.
    ///
    /// # Errors
    ///
    /// Returns an error when the request fails or the response is invalid.
    pub async fn options(self) -> Result<Vec<InboundOption>> {
        self.get_object("options").await
    }

    /// Returns every generated inbound share link.
    ///
    /// An empty panel encodes its nil Go slice as `obj: null`; the SDK
    /// normalizes that response to an empty vector.
    ///
    /// # Errors
    ///
    /// Returns an error when the request fails or the response is invalid.
    pub async fn all_links(self) -> Result<Vec<String>> {
        let path = format!("{ROOT}/allLinks");
        let envelope = self
            .client
            .execute::<Vec<String>, ()>(Method::GET, &path, None, AuthenticationScope::PanelApi)
            .await?;
        Ok(envelope.obj.unwrap_or_default())
    }

    /// Fetches one inbound by identifier.
    ///
    /// # Errors
    ///
    /// Returns an error when the request fails or the response is invalid.
    pub async fn get(self, id: i64) -> Result<Inbound> {
        self.get_object(&format!("get/{id}")).await
    }

    /// Creates a new inbound.
    ///
    /// # Errors
    ///
    /// Returns an error when validation fails, the request fails, or the
    /// response is invalid.
    pub async fn create(self, inbound: &InboundConfig) -> Result<Inbound> {
        self.post_object("add", Some(inbound)).await
    }

    /// Permanently deletes one inbound and returns its identifier.
    ///
    /// # Errors
    ///
    /// Returns an error when deletion fails or the response is invalid.
    pub async fn delete(self, id: i64) -> Result<i64> {
        self.post_object::<i64, ()>(&format!("del/{id}"), None)
            .await
    }

    /// Deletes multiple inbounds, retaining per-item failure reports.
    ///
    /// # Errors
    ///
    /// Returns an error when the bulk operation itself fails or its response
    /// is invalid.
    pub async fn delete_many(self, ids: &[i64]) -> Result<BulkDeleteInboundsResult> {
        #[derive(Serialize)]
        struct Body<'a> {
            ids: &'a [i64],
        }

        self.post_object("bulkDel", Some(&Body { ids })).await
    }

    /// Replaces an inbound's complete writable configuration.
    ///
    /// Start from [`Inbound::to_config`] when editing an existing inbound;
    /// 3x-ui's update endpoint is a replacement operation rather than PATCH.
    ///
    /// # Errors
    ///
    /// Returns an error when validation fails, the request fails, or the
    /// response is invalid.
    pub async fn update(self, id: i64, inbound: &InboundConfig) -> Result<Inbound> {
        self.post_object(&format!("update/{id}"), Some(inbound))
            .await
    }

    /// Enables or disables an inbound without sending its large settings JSON.
    ///
    /// # Errors
    ///
    /// Returns an error when the panel cannot persist or apply the change.
    pub async fn set_enabled(self, id: i64, enable: bool) -> Result<()> {
        #[derive(Serialize)]
        struct Body {
            enable: bool,
        }

        self.post_empty(&format!("setEnable/{id}"), Some(&Body { enable }))
            .await
    }

    /// Changes only the inbound's nonzero subscription ordering index (negatives allowed).
    ///
    /// This avoids replacing large protocol settings and potentially writing
    /// a stale client list during a concurrent edit.
    ///
    /// # Errors
    ///
    /// Returns an error when the index is invalid or cannot be persisted.
    pub async fn set_subscription_sort_index(self, id: i64, sub_sort_index: i32) -> Result<()> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body {
            sub_sort_index: i32,
        }

        self.post_empty(
            &format!("{id}/subSortIndex"),
            Some(&Body { sub_sort_index }),
        )
        .await
    }

    /// Resets all traffic counters for one inbound.
    ///
    /// # Errors
    ///
    /// Returns an error when the panel cannot reset the counters.
    pub async fn reset_traffic(self, id: i64) -> Result<()> {
        self.post_empty::<()>(&format!("{id}/resetTraffic"), None)
            .await
    }

    /// Deletes every client attached to one inbound.
    ///
    /// # Errors
    ///
    /// Returns an error when the bulk operation itself fails or its response
    /// is invalid.
    pub async fn delete_all_clients(self, id: i64) -> Result<BulkDeleteClientsResult> {
        self.post_object::<BulkDeleteClientsResult, ()>(&format!("{id}/delAllClients"), None)
            .await
    }

    /// Resets traffic counters across every inbound.
    ///
    /// # Errors
    ///
    /// Returns an error when the panel cannot reset the counters.
    pub async fn reset_all_traffic(self) -> Result<()> {
        self.post_empty::<()>("resetAllTraffics", None).await
    }

    /// Imports a complete inbound configuration using the panel's form endpoint.
    ///
    /// Unlike [`InboundsApi::create`], this preserves supplied client traffic
    /// rows while resetting panel-local database identifiers.
    ///
    /// # Errors
    ///
    /// Returns an error when JSON/form encoding, validation, transport, or
    /// response decoding fails.
    pub async fn import(self, inbound: &InboundConfig) -> Result<Inbound> {
        #[derive(Serialize)]
        struct Form<'a> {
            data: &'a str,
        }

        let data = serde_json::to_string(inbound).map_err(|source| Error::Encode {
            operation: "import inbound",
            source,
        })?;
        let path = format!("{ROOT}/import");
        let envelope = self
            .client
            .execute_form::<Inbound, _>(
                Method::POST,
                &path,
                &Form { data: &data },
                AuthenticationScope::PanelApi,
            )
            .await?;
        self.required_object(Method::POST, &path, envelope)
    }

    /// Pushes a master's aggregate client traffic snapshot.
    ///
    /// # Errors
    ///
    /// Returns an error when the receiving panel rejects the snapshot.
    pub async fn push_client_traffic(self, traffic: &TrafficPushRequest) -> Result<()> {
        self.post_empty("pushClientTraffics", Some(traffic)).await
    }

    /// Returns fallback rules attached to a master inbound.
    ///
    /// # Errors
    ///
    /// Returns an error when the request fails or the response is invalid.
    pub async fn fallbacks(self, id: i64) -> Result<Vec<InboundFallback>> {
        self.get_object(&format!("{id}/fallbacks")).await
    }

    /// Atomically replaces every fallback rule on a master inbound.
    ///
    /// # Errors
    ///
    /// Returns an error when validation or replacement fails.
    pub async fn set_fallbacks(self, id: i64, fallbacks: &[FallbackInput]) -> Result<()> {
        #[derive(Serialize)]
        struct Body<'a> {
            fallbacks: &'a [FallbackInput],
        }

        self.post_empty(&format!("{id}/fallbacks"), Some(&Body { fallbacks }))
            .await
    }

    async fn get_object<T>(self, suffix: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("{ROOT}/{suffix}");
        let envelope = self
            .client
            .execute::<T, ()>(Method::GET, &path, None, AuthenticationScope::PanelApi)
            .await?;
        self.required_object(Method::GET, &path, envelope)
    }

    async fn post_object<T, B>(self, suffix: &str, body: Option<&B>) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let path = format!("{ROOT}/{suffix}");
        let envelope = self
            .client
            .execute(Method::POST, &path, body, AuthenticationScope::PanelApi)
            .await?;
        self.required_object(Method::POST, &path, envelope)
    }

    async fn post_empty<B>(self, suffix: &str, body: Option<&B>) -> Result<()>
    where
        B: Serialize + ?Sized,
    {
        let path = format!("{ROOT}/{suffix}");
        self.client
            .execute::<Value, B>(Method::POST, &path, body, AuthenticationScope::PanelApi)
            .await?;
        Ok(())
    }

    fn required_object<T>(self, method: Method, path: &str, envelope: ApiResponse<T>) -> Result<T> {
        let url = self.client.endpoint(path)?;
        envelope.obj.ok_or_else(|| Error::MissingObject {
            method,
            url: Box::new(url),
        })
    }
}

/// MASQUE inbound settings as stored by the panel.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct MasqueInboundSettings {
    /// Clients that authenticate using their email and password.
    pub clients: Vec<crate::ClientConfig>,
    /// Tunnel address pools, with at most one IPv4 and one IPv6 prefix.
    pub address: Vec<String>,
    /// Maximum transmission unit. Omit to use Xray's default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtu: Option<u16>,
}

impl Default for MasqueInboundSettings {
    fn default() -> Self {
        Self {
            clients: Vec::new(),
            address: vec!["10.14.0.1/24".into(), "fd14::1/64".into()],
            mtu: None,
        }
    }
}

/// Xray TUN inbound configuration, including platform-specific routing controls.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TunInboundSettings {
    /// Interface name.
    pub name: String,
    /// Optional Windows Wintun adapter type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    /// Maximum transmission unit.
    pub mtu: u16,
    /// Gateway CIDRs.
    pub gateway: Vec<String>,
    /// DNS servers routed through the inbound.
    pub dns: Vec<String>,
    /// Xray user policy level.
    pub user_level: u32,
    /// Routes installed by Xray.
    pub auto_system_routing_table: Vec<String>,
    /// Outbound interface name or the automatic selection directive.
    pub auto_outbounds_interface: String,
    /// Routes DNS through the configured gateway on Linux.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_system_dns_to_gateway: Option<bool>,
    /// Optional Windows leak-block rules such as a named mode or a transport/port rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_system_wfp_block_leak: Option<Vec<String>>,
}

impl Default for TunInboundSettings {
    fn default() -> Self {
        Self {
            name: "xray0".into(),
            desc: None,
            mtu: 1500,
            gateway: Vec::new(),
            dns: Vec::new(),
            user_level: 0,
            auto_system_routing_table: Vec::new(),
            auto_outbounds_interface: "auto".into(),
            auto_system_dns_to_gateway: None,
            auto_system_wfp_block_leak: None,
        }
    }
}

/// Address-family preference for the `MTProto` sidecar.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum MtprotoIpPreference {
    /// Prefer IPv4 with IPv6 fallback.
    PreferIpv4,
    /// Prefer IPv6 with IPv4 fallback.
    PreferIpv6,
    /// Use IPv4 exclusively.
    OnlyIpv4,
    /// Use IPv6 exclusively.
    OnlyIpv6,
}

/// Optional upstream for forwarded non-Telegram traffic.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MtprotoDomainFronting {
    /// Destination IP or hostname. An empty string leaves the destination unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    /// Destination port.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    /// Whether to send the PROXY protocol to the destination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_protocol: Option<bool>,
}

/// Settings for the panel's `MTProto` sidecar inbound.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MtprotoInboundSettings {
    /// Default `FakeTLS` host used to generate client secrets.
    pub fake_tls_domain: String,
    /// Sidecar clients and their credentials.
    pub clients: Vec<crate::ClientConfig>,
    /// Whether the listener expects the PROXY protocol.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_protocol_listener: Option<bool>,
    /// IP-family preference for egress.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefer_ip: Option<MtprotoIpPreference>,
    /// Enables sidecar debug logging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debug: Option<bool>,
    /// Optional domain-fronting configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_fronting: Option<MtprotoDomainFronting>,
    /// Total concurrent connection cap, or zero to disable it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub throttle_max_connections: Option<u32>,
    /// Per-IP limit on pending handshakes, or zero to disable it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_handshakes_max_per_ip: Option<u32>,
    /// Uses an Xray bridge for sidecar egress.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_through_xray: Option<bool>,
    /// Outbound tag used by the Xray bridge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_tag: Option<String>,
    /// Server-assigned SOCKS bridge port.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_xray_port: Option<u16>,
    /// Optional public IPv4 override for ad-tagged clients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_ipv4: Option<String>,
    /// Optional public IPv6 override for ad-tagged clients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_ipv6: Option<String>,
}

impl Default for MtprotoInboundSettings {
    fn default() -> Self {
        Self {
            fake_tls_domain: "www.cloudflare.com".into(),
            clients: Vec::new(),
            proxy_protocol_listener: None,
            prefer_ip: None,
            debug: None,
            domain_fronting: None,
            throttle_max_connections: None,
            pending_handshakes_max_per_ip: None,
            route_through_xray: None,
            outbound_tag: None,
            route_xray_port: None,
            public_ipv4: None,
            public_ipv6: None,
        }
    }
}

/// TUIC v5 server settings, using the sidecar's `snake_case` wire names.
#[derive(Clone, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct TuicServerSettings {
    /// Certificate file path.
    pub certificate: String,
    /// Private-key file path.
    pub private_key: String,
    /// Congestion control algorithm, such as `bbr`.
    pub congestion_control: String,
    /// Advertised ALPN protocols.
    pub alpn: Vec<String>,
    /// UDP relay mode, such as `native`.
    pub udp_relay_mode: String,
    /// Enables zero-RTT handshakes.
    pub zero_rtt_handshake: bool,
    /// Sidecar log level.
    pub log_level: String,
    /// Maximum idle duration in seconds.
    pub max_idle_time: i32,
    /// Authentication timeout in seconds.
    pub authentication_timeout: i32,
    /// Maximum relayed UDP packet size in bytes.
    pub max_udp_relay_packet_size: i32,
    /// TLS server name.
    pub sni: String,
}

impl fmt::Debug for TuicServerSettings {
    /// Formats TUIC transport settings while redacting the private key and omitting other details.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TuicServerSettings")
            .field("private_key", &"[REDACTED]")
            .field("congestion_control", &self.congestion_control)
            .field("alpn", &self.alpn)
            .finish_non_exhaustive()
    }
}

impl InboundsApi<'_> {
    /// Read aggregate traffic, attribution and client counts.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn summary(self) -> Result<Vec<crate::InboundSummaryRow>> {
        self.get_object("summary").await
    }

    /// Read the compact remote catalog with local identifiers.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn catalog(self) -> Result<Vec<crate::CatalogInbound>> {
        self.get_object("catalog").await
    }

    /// Read options including TLS names and allowed IPs.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn options_detailed(self) -> Result<Vec<crate::InboundOptionDetails>> {
        self.get_object("options").await
    }

    /// Read sensitive mixed proxy credentials and links.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn mixed_links(self, id: i64) -> Result<crate::MixedProxyLinks> {
        self.get_object(&format!("{id}/mixedLinks")).await
    }

    /// Read one detail page and the total peer count.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn info(self, id: i64, page: u32) -> Result<crate::InboundInfoPage> {
        let path = format!("{ROOT}/{id}/info");
        let response = self
            .client
            .execute_query(
                Method::GET,
                &path,
                &[("page", page)],
                AuthenticationScope::PanelApi,
            )
            .await?;
        self.required_object(Method::GET, &path, response)
    }

    /// Read category membership at a revision. Check the stale and available flags.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn clients(
        self,
        id: i64,
        query: &crate::InboundClientQuery,
    ) -> Result<crate::InboundBadgePage> {
        let path = format!("{ROOT}/{id}/clients");
        let response = self
            .client
            .execute_query(Method::GET, &path, query, AuthenticationScope::PanelApi)
            .await?;
        self.required_object(Method::GET, &path, response)
    }

    /// Read share links for a single inbound.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn links_for(self, id: i64) -> Result<Vec<String>> {
        let path = format!("{ROOT}/allLinks");
        let response = self
            .client
            .execute_query(
                Method::GET,
                &path,
                &[("inboundId", id)],
                AuthenticationScope::PanelApi,
            )
            .await?;
        Ok(response.obj.unwrap_or_default())
    }

    /// Request a split snapshot. Fetch only the referenced parts.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn traffic_snapshot_parts(
        self,
        revision: Option<&str>,
        structure_revision: Option<&str>,
        omit_last_online: bool,
    ) -> Result<crate::TrafficSnapshotParts> {
        let mut query = vec![("structureMode", "parts-v1")];
        if let Some(token) = revision {
            query.push(("revision", token));
        }
        if let Some(token) = structure_revision {
            query.push(("structureRevision", token));
        }
        if omit_last_online {
            query.push(("omitLastOnline", "1"));
        }
        let path = format!("{ROOT}/trafficSnapshot");
        let response = self
            .client
            .execute_query(Method::GET, &path, &query, AuthenticationScope::PanelApi)
            .await?;
        self.required_object(Method::GET, &path, response)
    }

    /// Fetch one topology part and verify both its ID and echoed token.
    /// On HTTP 409 (`SNAPSHOT_PART_STALE`) discard the stale references.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn traffic_snapshot_part(
        self,
        part: &crate::NodeSnapshotInboundRef,
    ) -> Result<Inbound> {
        let path = "panel/api/inbounds/trafficSnapshot";
        let (headers, bytes) = self
            .client
            .read_bytes(
                Method::GET,
                path,
                AuthenticationScope::PanelApi,
                self.client.response_body_limit(),
                crate::transport::ErrorUrlPolicy::Redact,
                |r| {
                    r.query(&[
                        ("structurePart", part.id.to_string()),
                        ("partToken", part.token.clone()),
                    ])
                },
            )
            .await?;
        let response = Client::decode_envelope(Method::GET, self.client.endpoint(path)?, &bytes)?;
        let inbound: Inbound = self.required_object(Method::GET, path, response)?;
        if inbound.id != part.id
            || part.token.is_empty()
            || headers
                .get("x-3x-snapshot-part-token")
                .map(reqwest::header::HeaderValue::as_bytes)
                != Some(part.token.as_bytes())
        {
            return Err(Error::Configuration(
                "snapshot part does not match the requested reference".into(),
            ));
        }
        Ok(inbound)
    }

    /// Download the complete bounded NDJSON peer export. Truncated or discontinuous pages fail as a unit.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn peer_export(self, id: i64) -> Result<Vec<crate::InboundInfoPage>> {
        let (_, bytes) = self
            .client
            .execute_bytes(
                Method::GET,
                &format!("{ROOT}/{id}/peerExport"),
                AuthenticationScope::PanelApi,
            )
            .await?;
        decode_peer_pages(id, &bytes)
    }

    /// Validate a proposed tag against routing and loopback references.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn check_tag(self, id: i64, new_tag: &str) -> Result<crate::InboundTagChangeCheck> {
        self.post_object(
            "checkTag",
            Some(&serde_json::json!({"inboundId":id,"newTag":new_tag})),
        )
        .await
    }

    /// Update a node-owned remark only if the expected tag and membership fences still hold.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn guarded_remark(
        self,
        id: i64,
        tag: &str,
        remark: &str,
        fences: &[String],
    ) -> Result<()> {
        self.client.require_node_push()?;
        let mut form = vec![("tag", tag), ("remark", remark)];
        form.extend(
            fences
                .iter()
                .map(|email| ("deleteFenceEmail", email.as_str())),
        );
        self.client
            .execute_form::<Value, _>(
                Method::POST,
                &format!("{ROOT}/{id}/guardedRemark"),
                &form,
                AuthenticationScope::PanelApi,
            )
            .await?;
        Ok(())
    }

    /// Replace an inbound and explicitly clear incompatible fallbacks. The panel ignores this flag for node synchronization.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn update_clearing_fallbacks(
        self,
        id: i64,
        inbound: &InboundConfig,
    ) -> Result<Inbound> {
        let path = format!("{ROOT}/update/{id}");
        let response = self
            .client
            .execute_query_json(
                Method::POST,
                &path,
                &[("clearFallbacks", "true")],
                inbound,
                AuthenticationScope::PanelApi,
            )
            .await?;
        self.required_object(Method::POST, &path, response)
    }

    /// Preview a move without reserving or starting it.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn preview_move(
        self,
        id: i64,
        destination_id: i64,
    ) -> Result<crate::InboundMovePreview> {
        self.post_object(
            &format!("move/{id}/preview"),
            Some(&serde_json::json!({"destinationId":destination_id})),
        )
        .await
    }

    /// Reserve a reviewed preview using its exact digest. Starting is a separate operation.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn reserve_move(
        self,
        preview: &crate::InboundMovePreview,
    ) -> Result<crate::InboundMoveStatus> {
        if preview.snapshot_digest.trim().is_empty() {
            return Err(Error::Configuration("missing preview digest".into()));
        }
        self.post_object(&format!("move/{}/reserve",preview.inbound_id),Some(&serde_json::json!({"destinationId":preview.target_node_id,"snapshotDigest":preview.snapshot_digest}))).await
    }

    /// Read the move for an inbound. Null indicates no current operation.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn move_status(self, id: i64) -> Result<Option<crate::InboundMoveStatus>> {
        Ok(self
            .client
            .execute::<_, ()>(
                Method::GET,
                &format!("{ROOT}/move/{id}/status"),
                None,
                AuthenticationScope::PanelApi,
            )
            .await?
            .obj)
    }

    /// Explicitly enroll an inbound for coordinated moves.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn enroll_move(self, id: i64) -> Result<()> {
        self.post_empty::<()>(&format!("move/enroll/{id}"), None)
            .await
    }

    /// Start one operation by its opaque ID.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn start_move(self, operation: &str) -> Result<()> {
        if matches!(operation.trim(), "" | "." | "..") {
            return Err(Error::Configuration("invalid move operation ID".into()));
        }
        let operation =
            percent_encoding::utf8_percent_encode(operation, percent_encoding::NON_ALPHANUMERIC);
        self.post_empty::<()>(&format!("move/operation/{operation}/start"), None)
            .await
    }

    /// Cancel one operation by its opaque ID.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn cancel_move(self, operation: &str) -> Result<()> {
        if matches!(operation.trim(), "" | "." | "..") {
            return Err(Error::Configuration("invalid move operation ID".into()));
        }
        let operation =
            percent_encoding::utf8_percent_encode(operation, percent_encoding::NON_ALPHANUMERIC);
        self.post_empty::<()>(&format!("move/operation/{operation}/cancel"), None)
            .await
    }

    /// Recover one operation by its opaque ID.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn recover_move(self, operation: &str) -> Result<()> {
        if matches!(operation.trim(), "" | "." | "..") {
            return Err(Error::Configuration("invalid move operation ID".into()));
        }
        let operation =
            percent_encoding::utf8_percent_encode(operation, percent_encoding::NON_ALPHANUMERIC);
        self.post_empty::<()>(&format!("move/operation/{operation}/recover"), None)
            .await
    }
}

fn decode_peer_pages(id: i64, bytes: &[u8]) -> Result<Vec<crate::InboundInfoPage>> {
    let invalid = || Error::Configuration("invalid or incomplete inbound peer export".into());
    let data = bytes.strip_suffix(b"\n").ok_or_else(invalid)?;
    let mut pages = Vec::new();
    let mut offset = 0_i64;
    let mut total = None;
    for line in data.split(|byte| *byte == b'\n') {
        let page: crate::InboundInfoPage = serde_json::from_slice(line).map_err(|_| invalid())?;
        let inbound = page.inbound.as_ref().ok_or_else(invalid)?;
        let settings = &inbound.config.settings;
        let peers = settings
            .get("peers")
            .or_else(|| settings.get("clients"))
            .and_then(Value::as_array)
            .ok_or_else(invalid)?;
        let count = i64::try_from(peers.len()).map_err(|_| invalid())?;
        if inbound.id != id
            || page.peer_offset != offset
            || *total.get_or_insert(page.total_peers) != page.total_peers
            || !(1..=50).contains(&count)
        {
            return Err(invalid());
        }
        offset = offset.checked_add(count).ok_or_else(invalid)?;
        if offset > page.total_peers {
            return Err(invalid());
        }
        pages.push(page);
    }
    if total != Some(offset) {
        return Err(invalid());
    }
    Ok(pages)
}

/// Low-level node peer exchange. Requires a node-sync or node-admin identity.
#[derive(Clone, Copy, Debug)]
pub struct InboundMovePeerApi<'client> {
    client: &'client Client,
}

impl Client {
    /// Access the internal peer protocol. Operator move commands are on [`InboundsApi`].
    pub const fn inbound_move_peer(&self) -> InboundMovePeerApi<'_> {
        InboundMovePeerApi { client: self }
    }
}

impl InboundMovePeerApi<'_> {
    /// Exchange one authenticated peer `identity` message.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn identity(self) -> Result<crate::InboundMovePeerIdentity> {
        let path = "panel/api/inboundMovePeer/identity";
        let method = Method::GET;
        self.client
            .execute(
                method.clone(),
                path,
                None::<&()>,
                AuthenticationScope::PanelApi,
            )
            .await?
            .required(method, self.client.endpoint(path)?)
    }

    /// Exchange one authenticated peer `reserve` message.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn reserve(
        self,
        request: &crate::InboundMovePeerRequest,
    ) -> Result<crate::InboundMovePeerStatus> {
        let path = "panel/api/inboundMovePeer/reserve";
        let method = Method::POST;
        self.client
            .execute(
                method.clone(),
                path,
                Some(request),
                AuthenticationScope::PanelApi,
            )
            .await?
            .required(method, self.client.endpoint(path)?)
    }

    /// Exchange one authenticated peer `apply` message.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn apply(
        self,
        request: &crate::InboundMovePeerRequest,
    ) -> Result<crate::InboundMovePeerStatus> {
        let path = "panel/api/inboundMovePeer/apply";
        let method = Method::POST;
        self.client
            .execute(
                method.clone(),
                path,
                Some(request),
                AuthenticationScope::PanelApi,
            )
            .await?
            .required(method, self.client.endpoint(path)?)
    }

    /// Exchange one authenticated peer `preflight` message.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn preflight(
        self,
        request: &crate::InboundMovePeerRequest,
    ) -> Result<crate::InboundMovePeerStatus> {
        let path = "panel/api/inboundMovePeer/preflight";
        let method = Method::POST;
        self.client
            .execute(
                method.clone(),
                path,
                Some(request),
                AuthenticationScope::PanelApi,
            )
            .await?
            .required(method, self.client.endpoint(path)?)
    }

    /// Exchange one authenticated peer `status` message.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn status(
        self,
        request: &crate::InboundMovePeerRequest,
    ) -> Result<crate::InboundMovePeerStatus> {
        let path = "panel/api/inboundMovePeer/status";
        let method = Method::POST;
        self.client
            .execute(
                method.clone(),
                path,
                Some(request),
                AuthenticationScope::PanelApi,
            )
            .await?
            .required(method, self.client.endpoint(path)?)
    }

    /// Enroll a coordinator with a node-admin credential.
    /// Node-sync and verified mTLS alone cannot authorize enrollment.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn enroll(
        self,
        request: &crate::InboundMovePeerRequest,
    ) -> Result<crate::InboundMovePeerStatus> {
        let path = "panel/api/inboundMovePeer/enroll";
        let method = Method::POST;
        self.client
            .execute(
                method.clone(),
                path,
                Some(request),
                AuthenticationScope::PanelApi,
            )
            .await?
            .required(method, self.client.endpoint(path)?)
    }

    /// Exchange one authenticated peer `recoveryStatus` message.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn recovery_status(
        self,
        request: &crate::InboundMovePeerRecoveryRequest,
    ) -> Result<crate::InboundMovePeerRecoveryStatus> {
        let path = "panel/api/inboundMovePeer/recoveryStatus";
        let method = Method::POST;
        self.client
            .execute(
                method.clone(),
                path,
                Some(request),
                AuthenticationScope::PanelApi,
            )
            .await?
            .required(method, self.client.endpoint(path)?)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    const SDK_ROUTES: &[(&str, &str, Option<&str>)] = &[
        (
            "post",
            "/panel/api/inboundMovePeer/apply",
            Some("post_panel_api_inboundMovePeer_apply"),
        ),
        (
            "post",
            "/panel/api/inboundMovePeer/enroll",
            Some("post_panel_api_inboundMovePeer_enroll"),
        ),
        (
            "get",
            "/panel/api/inboundMovePeer/identity",
            Some("get_panel_api_inboundMovePeer_identity"),
        ),
        (
            "post",
            "/panel/api/inboundMovePeer/preflight",
            Some("post_panel_api_inboundMovePeer_preflight"),
        ),
        (
            "post",
            "/panel/api/inboundMovePeer/recoveryStatus",
            Some("post_panel_api_inboundMovePeer_recoveryStatus"),
        ),
        (
            "post",
            "/panel/api/inboundMovePeer/reserve",
            Some("post_panel_api_inboundMovePeer_reserve"),
        ),
        (
            "post",
            "/panel/api/inboundMovePeer/status",
            Some("post_panel_api_inboundMovePeer_status"),
        ),
        (
            "get",
            "/panel/api/inbounds/catalog",
            Some("get_panel_api_inbounds_catalog"),
        ),
        (
            "post",
            "/panel/api/inbounds/checkTag",
            Some("post_panel_api_inbounds_checkTag"),
        ),
        (
            "post",
            "/panel/api/inbounds/move/enroll/{id}",
            Some("post_panel_api_inbounds_move_enroll_id"),
        ),
        (
            "post",
            "/panel/api/inbounds/move/operation/{operation}/cancel",
            Some("post_panel_api_inbounds_move_operation_operation_cancel"),
        ),
        (
            "post",
            "/panel/api/inbounds/move/operation/{operation}/recover",
            Some("post_panel_api_inbounds_move_operation_operation_recover"),
        ),
        (
            "post",
            "/panel/api/inbounds/move/operation/{operation}/start",
            Some("post_panel_api_inbounds_move_operation_operation_start"),
        ),
        (
            "post",
            "/panel/api/inbounds/move/{id}/preview",
            Some("post_panel_api_inbounds_move_id_preview"),
        ),
        (
            "post",
            "/panel/api/inbounds/move/{id}/reserve",
            Some("post_panel_api_inbounds_move_id_reserve"),
        ),
        (
            "get",
            "/panel/api/inbounds/move/{id}/status",
            Some("get_panel_api_inbounds_move_id_status"),
        ),
        (
            "get",
            "/panel/api/inbounds/summary",
            Some("get_panel_api_inbounds_summary"),
        ),
        (
            "get",
            "/panel/api/inbounds/{id}/clients",
            Some("get_panel_api_inbounds_id_clients"),
        ),
        (
            "post",
            "/panel/api/inbounds/{id}/guardedRemark",
            Some("post_panel_api_inbounds_id_guardedRemark"),
        ),
        (
            "get",
            "/panel/api/inbounds/{id}/info",
            Some("get_panel_api_inbounds_id_info"),
        ),
        (
            "get",
            "/panel/api/inbounds/{id}/mixedLinks",
            Some("get_panel_api_inbounds_id_mixedLinks"),
        ),
        (
            "get",
            "/panel/api/inbounds/{id}/peerExport",
            Some("get_panel_api_inbounds_id_peerExport"),
        ),
        (
            "get",
            "/panel/api/inbounds/list",
            Some("get_panel_api_inbounds_list"),
        ),
        (
            "get",
            "/panel/api/inbounds/list/slim",
            Some("get_panel_api_inbounds_list_slim"),
        ),
        (
            "get",
            "/panel/api/inbounds/options",
            Some("get_panel_api_inbounds_options"),
        ),
        (
            "get",
            "/panel/api/inbounds/allLinks",
            Some("get_panel_api_inbounds_allLinks"),
        ),
        (
            "get",
            "/panel/api/inbounds/get/{id}",
            Some("get_panel_api_inbounds_get_id"),
        ),
        (
            "get",
            "/panel/api/inbounds/{id}/fallbacks",
            Some("get_panel_api_inbounds_id_fallbacks"),
        ),
        (
            "post",
            "/panel/api/inbounds/add",
            Some("post_panel_api_inbounds_add"),
        ),
        (
            "post",
            "/panel/api/inbounds/del/{id}",
            Some("post_panel_api_inbounds_del_id"),
        ),
        (
            "post",
            "/panel/api/inbounds/bulkDel",
            Some("post_panel_api_inbounds_bulkDel"),
        ),
        (
            "post",
            "/panel/api/inbounds/update/{id}",
            Some("post_panel_api_inbounds_update_id"),
        ),
        (
            "post",
            "/panel/api/inbounds/setEnable/{id}",
            Some("post_panel_api_inbounds_setEnable_id"),
        ),
        (
            "post",
            "/panel/api/inbounds/{id}/subSortIndex",
            Some("post_panel_api_inbounds_id_subSortIndex"),
        ),
        (
            "post",
            "/panel/api/inbounds/{id}/resetTraffic",
            Some("post_panel_api_inbounds_id_resetTraffic"),
        ),
        (
            "post",
            "/panel/api/inbounds/{id}/delAllClients",
            Some("post_panel_api_inbounds_id_delAllClients"),
        ),
        (
            "post",
            "/panel/api/inbounds/resetAllTraffics",
            Some("post_panel_api_inbounds_resetAllTraffics"),
        ),
        (
            "post",
            "/panel/api/inbounds/import",
            Some("post_panel_api_inbounds_import"),
        ),
        (
            "post",
            "/panel/api/inbounds/{id}/fallbacks",
            Some("post_panel_api_inbounds_id_fallbacks"),
        ),
        (
            "post",
            "/panel/api/inbounds/pushClientTraffics",
            Some("post_panel_api_inbounds_pushClientTraffics"),
        ),
        (
            "get",
            "/panel/api/inbounds/amneziawgKernelReadiness",
            Some("get_panel_api_inbounds_amneziawgKernelReadiness"),
        ),
        (
            "get",
            "/panel/api/inbounds/trafficSnapshot",
            Some("get_panel_api_inbounds_trafficSnapshot"),
        ),
    ];

    /// Compares the SDK route inventory with both tagged `OpenAPI` operations and Go-router snapshots.
    /// Source-only routes are checked separately so omissions in `OpenAPI` cannot hide SDK gaps.
    #[test]
    fn sdk_covers_openapi_and_source_routes() {
        let openapi: Value =
            serde_json::from_str(include_str!("../spec/3x-ui-v3.13.0.openapi.json")).unwrap();
        let paths = openapi["paths"].as_object().unwrap();
        let http_methods = [
            "get", "post", "put", "patch", "delete", "head", "options", "trace",
        ];
        let operation_count = paths
            .values()
            .filter_map(Value::as_object)
            .flat_map(serde_json::Map::keys)
            .filter(|method| http_methods.contains(&method.as_str()))
            .count();
        assert_eq!(operation_count, 268, "vendored OpenAPI changed");

        let documented = paths
            .iter()
            .flat_map(|(path, item)| {
                item.as_object().into_iter().flat_map(move |operations| {
                    operations
                        .iter()
                        .filter(|(_, operation)| {
                            operation["tags"]
                                .as_array()
                                .is_some_and(|tags| tags.iter().any(|tag| tag == "Inbounds"))
                        })
                        .map(move |(method, operation)| {
                            (
                                method.as_str(),
                                path.as_str(),
                                operation["operationId"].as_str().unwrap(),
                            )
                        })
                })
            })
            .collect::<BTreeSet<_>>();
        let implemented_openapi = SDK_ROUTES
            .iter()
            .filter_map(|(method, path, operation)| {
                operation.map(|operation| (*method, *path, operation))
            })
            .collect::<BTreeSet<_>>();
        assert_eq!(documented, implemented_openapi);

        let source: Value =
            serde_json::from_str(include_str!("../spec/3x-ui-v3.13.0.inbounds-routes.json"))
                .unwrap();
        let source_routes = source["routes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|route| {
                (
                    route["method"].as_str().unwrap(),
                    route["path"].as_str().unwrap(),
                )
            })
            .collect::<BTreeSet<_>>();
        let implemented_routes = SDK_ROUTES
            .iter()
            .map(|(method, path, _)| (*method, *path))
            .collect::<BTreeSet<_>>();
        assert_eq!(source_routes, implemented_routes);
    }

    #[test]
    fn defaults_match_server_normalization() {
        let config = InboundConfig::new(InboundProtocol::Vless, 443);
        assert!(config.enable);
        assert_eq!(config.sub_sort_index, 1);
        assert_eq!(config.traffic_reset, TrafficReset::Never);
        assert_eq!(config.traffic_reset_day, 1);
        assert_eq!(config.share_addr_strategy, ShareAddressStrategy::Node);
    }

    #[test]
    fn sensitive_xray_values_are_redacted_from_debug() {
        let mut config = InboundConfig::new(InboundProtocol::Trojan, 443);
        config.settings = serde_json::json!({"clients": [{"password": "secret"}]});
        config.stream_settings = serde_json::json!({"privateKey": "private-secret"});
        let output = format!("{config:?}");
        assert!(!output.contains("secret"));
        assert!(!output.contains("private-secret"));
    }

    /// Checks that `WireGuard` and remote-node option fields decode into their typed SDK fields.
    #[test]
    fn actual_v385_option_extensions_are_typed() {
        let option: InboundOption = serde_json::from_value(serde_json::json!({
            "id": 7,
            "remark": "wg",
            "tag": "in-wg",
            "protocol": "wireguard",
            "port": 51820,
            "enable": true,
            "tlsFlowCapable": false,
            "ssMethod": "",
            "wgPublicKey": "public",
            "wgMtu": 1420,
            "wgDns": "1.1.1.1",
            "nodeId": 3,
            "nodeAddress": "node.example.com",
            "shareAddrStrategy": "node"
        }))
        .unwrap();

        assert_eq!(option.wg_mtu, 1420);
        assert_eq!(option.node_id, Some(3));
        assert_eq!(option.node_address, "node.example.com");
    }

    #[test]
    fn config_round_trips_nested_xray_json() {
        let mut config = InboundConfig::new(InboundProtocol::Vmess, 20_000);
        config.settings = serde_json::json!({"clients": [{"id": "client-secret"}]});
        let value = serde_json::to_value(&config).unwrap();
        let decoded: InboundConfig = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(decoded, config);
        assert!(value["settings"].is_object());
    }

    /// Pins each inbound protocol to its Xray wire name, including the TUIC sidecar.
    #[test]
    fn every_inbound_protocol_has_the_exact_xray_name() {
        assert_eq!(
            [
                InboundProtocol::Vmess,
                InboundProtocol::Vless,
                InboundProtocol::Trojan,
                InboundProtocol::Shadowsocks,
                InboundProtocol::Wireguard,
                InboundProtocol::Hysteria,
                InboundProtocol::Http,
                InboundProtocol::Mixed,
                InboundProtocol::Tunnel,
                InboundProtocol::Tun,
                InboundProtocol::Mtproto,
                InboundProtocol::Amneziawg,
                InboundProtocol::Tuic,
                InboundProtocol::Masque,
            ]
            .map(InboundProtocol::as_str),
            [
                "vmess",
                "vless",
                "trojan",
                "shadowsocks",
                "wireguard",
                "hysteria",
                "http",
                "mixed",
                "tunnel",
                "tun",
                "mtproto",
                "amneziawg",
                "tuic",
                "masque",
            ]
        );
    }

    #[test]
    fn traffic_and_inbound_debug_redact_client_credentials() {
        let traffic: ClientTraffic = serde_json::from_value(serde_json::json!({
            "id": 1,
            "inboundId": 7,
            "enable": true,
            "email": "alice",
            "uuid": "traffic-uuid-secret",
            "subId": "traffic-sub-secret",
            "up": 10,
            "down": 20,
            "expiryTime": 0,
            "total": 100,
            "reset": 0,
            "lastOnline": 30
        }))
        .unwrap();
        let output = format!("{traffic:?}");
        assert!(output.contains("alice"));
        assert!(!output.contains("traffic-uuid-secret"));
        assert!(!output.contains("traffic-sub-secret"));

        let mut config = InboundConfig::new(InboundProtocol::Vless, 443);
        config.remark = "production".into();
        let inbound = Inbound {
            id: 7,
            config: config.clone(),
            origin_node_guid: "node-guid".into(),
            fallback_parent: Some(FallbackParent {
                master_id: 3,
                path: "/fallback".into(),
            }),
        };
        assert_eq!(inbound.to_config(), config);
        assert!(format!("{inbound:?}").contains("node-guid"));
        assert_eq!(inbound.into_config(), config);
    }
}
