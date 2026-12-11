use std::fmt;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Option::<T>::deserialize(deserializer).map(Option::unwrap_or_default)
}

/// Current state of the managed Xray process.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ProcessState {
    /// Xray is running normally.
    Running,
    /// Xray is stopped.
    Stop,
    /// Xray failed to start or reload.
    Error,
    /// A newer server returned a state unknown to this SDK version.
    #[default]
    #[serde(other)]
    Unknown,
}

/// Used and total bytes for memory, swap, or disk capacity.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct ResourceUsage {
    /// Bytes currently used.
    pub current: u64,
    /// Total available bytes.
    pub total: u64,
}

/// Cumulative disk IO counters.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct DiskIo {
    /// Bytes read.
    pub read: u64,
    /// Bytes written.
    pub write: u64,
}

/// Current network IO rates and packet rates.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NetworkIo {
    /// Upload bytes per sample interval.
    pub up: u64,
    /// Download bytes per sample interval.
    pub down: u64,
    /// Uploaded packets per sample interval.
    pub pkt_up: u64,
    /// Downloaded packets per sample interval.
    pub pkt_down: u64,
}

/// Cumulative network traffic counters.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NetworkTraffic {
    /// Bytes sent.
    pub sent: u64,
    /// Bytes received.
    pub recv: u64,
    /// Packets sent.
    pub pkt_sent: u64,
    /// Packets received.
    pub pkt_recv: u64,
}

/// Managed Xray process state included in [`ServerStatus`].
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct XrayStatus {
    /// Process state.
    pub state: ProcessState,
    /// Last startup or reload error.
    pub error_msg: String,
    /// Installed Xray version.
    pub version: String,
}

/// Live activity for one peer of an embedded `AmneziaWG` interface.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AmneziaWgPeerActivity {
    /// Kernel interface name.
    #[serde(rename = "interface")]
    pub interface_name: String,
    /// Xray-compatible inbound tag.
    pub tag: String,
    /// Parent inbound identifier.
    pub inbound_id: i64,
    /// Client email/name.
    pub email: String,
    /// Most recently observed remote endpoint.
    pub endpoint: String,
    /// Peer tunnel addresses.
    #[serde(rename = "allowedIPs")]
    pub allowed_ips: String,
    /// Latest handshake timestamp in Unix milliseconds.
    pub handshake: i64,
    /// Received bytes, exposed as upload traffic by 3x-ui.
    pub up: i64,
    /// Transmitted bytes, exposed as download traffic by 3x-ui.
    pub down: i64,
    /// Whether the handshake is within the panel's three-minute window.
    pub online: bool,
}

/// `AmneziaWG` peer activity and recent panel lifecycle events.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct AmneziaWgLogs {
    /// Live peer rows, newest handshake first.
    pub peers: Vec<AmneziaWgPeerActivity>,
    /// Recent panel log lines related to `AmneziaWG`.
    pub events: Vec<String>,
    /// Whether at least one embedded interface is running.
    pub running: bool,
}

/// Embedded `AmneziaWG` subsystem state included in [`ServerStatus`].
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct AmneziaWgStatus {
    /// At least one `AmneziaWG` inbound exists.
    pub configured: bool,
    /// At least one embedded `AmneziaWG` interface is running.
    pub running: bool,
}

/// Complete assembled Xray configuration.
///
/// The inner JSON remains open-ended because it depends on the installed
/// xray-core version. `Debug` is deliberately redacted because the document can
/// contain client credentials, private keys, and certificate material.
#[derive(Clone, Deserialize, PartialEq, Serialize)]
#[serde(transparent)]
pub struct XrayConfig(Value);

impl XrayConfig {
    /// Borrows the complete Xray JSON document.
    pub const fn as_value(&self) -> &Value {
        &self.0
    }

    /// Consumes the wrapper and returns the complete Xray JSON document.
    pub fn into_value(self) -> Value {
        self.0
    }
}

impl From<Value> for XrayConfig {
    fn from(value: Value) -> Self {
        Self(value)
    }
}

impl fmt::Debug for XrayConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("XrayConfig")
            .field(&"[REDACTED]")
            .finish()
    }
}

/// Public addresses detected by the panel.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct PublicAddresses {
    /// Detected IPv4 address.
    pub ipv4: String,
    /// Detected `IPv6` address.
    pub ipv6: String,
}

/// Runtime resource use of the panel process itself.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct AppStats {
    /// Number of Go runtime threads.
    pub threads: u32,
    /// Resident memory in bytes.
    pub mem: u64,
    /// Panel process uptime in seconds.
    pub uptime: u64,
}

/// Complete cached machine and Xray status snapshot.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ServerStatus {
    /// Interface used for network counters, when available.
    pub network_interface: Option<NetworkTrafficSelection>,
    /// Whether resource counters describe the host or its container.
    pub resource_scope: Option<ResourceScope>,
    /// Names of metrics whose counters were unavailable.
    pub unavailable_metrics: Vec<String>,
    /// CPU use percentage.
    pub cpu: f64,
    /// Physical CPU core count.
    pub cpu_cores: i32,
    /// Logical processor count.
    pub logical_pro: i32,
    /// Reported CPU speed in MHz.
    pub cpu_speed_mhz: f64,
    /// Memory usage.
    pub mem: ResourceUsage,
    /// Swap usage.
    pub swap: ResourceUsage,
    /// Disk usage.
    pub disk: ResourceUsage,
    /// Cumulative disk IO.
    #[serde(rename = "diskIO")]
    pub disk_io: DiskIo,
    /// Disk throughput since the previous sample.
    pub disk_traffic: DiskIo,
    /// Xray state.
    pub xray: XrayStatus,
    /// Embedded `AmneziaWG` subsystem state.
    pub amneziawg: AmneziaWgStatus,
    /// Running panel version.
    pub panel_version: String,
    /// Stable panel identifier.
    pub panel_guid: String,
    /// Host uptime in seconds.
    pub uptime: u64,
    /// Load averages reported by the host.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub loads: Vec<f64>,
    /// Open TCP connection count.
    pub tcp_count: i32,
    /// Open UDP connection count.
    pub udp_count: i32,
    /// Current network IO.
    #[serde(rename = "netIO")]
    pub net_io: NetworkIo,
    /// Cumulative network traffic.
    pub net_traffic: NetworkTraffic,
    /// Detected public addresses.
    #[serde(rename = "publicIP")]
    pub public_ip: PublicAddresses,
    /// Panel process statistics.
    pub app_stats: AppStats,
}

/// Scope of the machine resources reported by the panel.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ResourceScope {
    /// Whole-host resource counters.
    Host,
    /// Resources limited to the panel's container.
    Container,
    /// Scope introduced by a newer panel.
    #[serde(other)]
    Unknown,
}

/// Configured policy for selecting the interface used for network counters.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum NetworkTrafficMode {
    /// Legacy counters aggregated across interfaces.
    #[default]
    Legacy,
    /// Select the interface with the default route.
    Auto,
    /// Use the interface explicitly named in panel settings.
    Manual,
    /// A mode introduced by a newer panel.
    #[serde(other)]
    Unknown,
}

/// Effective interface and availability of its network counters.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct NetworkTrafficSelection {
    /// Configured selection policy.
    pub mode: NetworkTrafficMode,
    /// Selected name or an empty string when unavailable.
    pub name: String,
    /// Whether counters could be read from this interface.
    pub available: bool,
    /// Diagnostic supplied when counters are unavailable.
    pub error: String,
}

/// One interface available for selection.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct NetworkInterfaceOption {
    /// Operating system interface name.
    pub name: String,
    /// Whether the interface is up.
    pub up: bool,
}

/// Interface inventory and the default route's effective interface.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkInterfaces {
    /// Enumerated interfaces.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub interfaces: Vec<NetworkInterfaceOption>,
    /// Name selected in automatic mode, or an empty string.
    pub automatic: String,
    /// Diagnostic when automatic detection failed.
    pub automatic_error: String,
}

/// Server overview history, returned together at the selected resolution.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewHistory {
    /// CPU usage.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub cpu: Vec<MetricPoint>,
    /// Memory usage.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub mem: Vec<MetricPoint>,
    /// Swap usage.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub swap: Vec<MetricPoint>,
    /// Disk usage.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub disk_usage: Vec<MetricPoint>,
    /// Network upload rate.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub net_up: Vec<MetricPoint>,
    /// Network download rate.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub net_down: Vec<MetricPoint>,
    /// Open TCP connections.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub tcp_count: Vec<MetricPoint>,
    /// Open UDP connections.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub udp_count: Vec<MetricPoint>,
}

/// History windows accepted by v3.12.0 history endpoints.
///
/// Every response contains at most 60 points. The wire value is the bucket size
/// in seconds, while variant names describe the resulting history window shown
/// by the panel UI.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum HistoryBucket {
    /// Approximately two minutes at two-second resolution.
    Minutes2,
    /// Approximately five minutes at five-second resolution.
    Minutes5,
    /// Approximately thirty minutes at thirty-second resolution.
    Minutes30,
    /// Approximately one hour at one-minute resolution.
    Hour1,
    /// Approximately three hours at three-minute resolution.
    Hours3,
    /// Approximately six hours at six-minute resolution.
    Hours6,
    /// Approximately twelve hours at twelve-minute resolution.
    Hours12,
    /// Approximately one day at 24-minute resolution.
    Day1,
    /// Approximately two days at 48-minute resolution.
    Days2,
    /// Approximately seven days at 168-minute resolution.
    Days7,
}

impl HistoryBucket {
    pub(crate) const fn seconds(self) -> u32 {
        match self {
            Self::Minutes2 => 2,
            Self::Minutes5 => 5,
            Self::Minutes30 => 30,
            Self::Hour1 => 60,
            Self::Hours3 => 180,
            Self::Hours6 => 360,
            Self::Hours12 => 720,
            Self::Day1 => 1_440,
            Self::Days2 => 2_880,
            Self::Days7 => 10_080,
        }
    }
}

/// Host metric accepted by the uniform system history endpoint.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum SystemMetric {
    /// CPU percentage.
    Cpu,
    /// Memory usage.
    Memory,
    /// Swap usage.
    Swap,
    /// Upload rate.
    NetworkUp,
    /// Download rate.
    NetworkDown,
    /// Uploaded packet rate.
    PacketUp,
    /// Downloaded packet rate.
    PacketDown,
    /// Disk read throughput.
    DiskRead,
    /// Disk write throughput.
    DiskWrite,
    /// Disk usage.
    DiskUsage,
    /// Open TCP connection count.
    TcpCount,
    /// Open UDP connection count.
    UdpCount,
    /// Online client count.
    Online,
    /// One-minute load average.
    Load1,
    /// Five-minute load average.
    Load5,
    /// Fifteen-minute load average.
    Load15,
}

impl SystemMetric {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Memory => "mem",
            Self::Swap => "swap",
            Self::NetworkUp => "netUp",
            Self::NetworkDown => "netDown",
            Self::PacketUp => "pktUp",
            Self::PacketDown => "pktDown",
            Self::DiskRead => "diskRead",
            Self::DiskWrite => "diskWrite",
            Self::DiskUsage => "diskUsage",
            Self::TcpCount => "tcpCount",
            Self::UdpCount => "udpCount",
            Self::Online => "online",
            Self::Load1 => "load1",
            Self::Load5 => "load5",
            Self::Load15 => "load15",
        }
    }
}

/// Xray expvar metric accepted by its history endpoint.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum XrayMetric {
    /// Allocated heap bytes.
    Alloc,
    /// Bytes obtained from the operating system.
    Sys,
    /// Live heap object count.
    HeapObjects,
    /// Completed garbage collection cycles.
    NumGc,
    /// Garbage collector pause time.
    PauseNs,
}

impl XrayMetric {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Alloc => "xrAlloc",
            Self::Sys => "xrSys",
            Self::HeapObjects => "xrHeapObjects",
            Self::NumGc => "xrNumGC",
            Self::PauseNs => "xrPauseNs",
        }
    }
}

/// One uniform time-series sample.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct MetricPoint {
    /// Unix timestamp in seconds.
    #[serde(rename = "t")]
    pub timestamp: i64,
    /// Aggregated value.
    #[serde(rename = "v")]
    pub value: f64,
}

/// One sample returned by the legacy CPU-only history route.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct LegacyCpuPoint {
    /// Unix timestamp in seconds.
    #[serde(rename = "t")]
    pub timestamp: i64,
    /// Aggregated CPU percentage.
    pub cpu: f64,
}

/// Xray metrics discovery and collection state.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct XrayMetricsState {
    /// Whether Xray metrics are configured and reachable.
    pub enabled: bool,
    /// Configured metrics listen address.
    pub listen: String,
    /// Explanation when metrics are unavailable.
    pub reason: String,
}

/// Latest observatory health snapshot for one outbound.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct XrayObservatoryEntry {
    /// Outbound tag.
    pub tag: String,
    /// Whether the latest probe succeeded.
    pub alive: bool,
    /// Probe delay in milliseconds.
    pub delay: i64,
    /// Last successful probe timestamp.
    pub last_seen_time: i64,
    /// Last attempted probe timestamp.
    pub last_try_time: i64,
    /// Snapshot update timestamp.
    pub updated_at: i64,
}

/// Available panel update information.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PanelUpdateInfo {
    /// `stable` or `dev`.
    pub channel: String,
    /// Installed version label.
    pub current_version: String,
    /// Latest available version label.
    pub latest_version: String,
    /// Installed commit for the dev channel.
    pub current_commit: String,
    /// Latest commit for the dev channel.
    pub latest_commit: String,
    /// Whether an update is available.
    pub update_available: bool,
}

/// Identifier returned after starting a panel self-update.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PanelUpdateRun {
    /// Decimal update run identifier.
    pub run_id: String,
}

/// State of a panel self-update.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum PanelUpdateState {
    /// Update is still running.
    Pending,
    /// Update completed successfully.
    Success,
    /// Update failed.
    Failed,
    /// A newer panel returned an unknown state.
    #[default]
    #[serde(other)]
    Unknown,
}

/// Outcome of the most recently started panel self-update.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PanelUpdateStatus {
    /// Decimal update run identifier.
    pub run_id: String,
    /// Current outcome.
    pub state: PanelUpdateState,
    /// Updater process exit code.
    pub exit_code: i32,
    /// Completion timestamp in Unix seconds, or zero while pending.
    pub finished_at: i64,
}

/// Whether IP-limit enforcement is available on this host.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)]
pub struct Fail2banStatus {
    /// Whether integration is enabled by environment configuration.
    pub enabled: bool,
    /// Whether Fail2ban is installed.
    pub installed: bool,
    /// Whether client IP limits can be enforced.
    pub usable: bool,
    /// Whether the panel is running on Windows.
    pub windows: bool,
}

/// Read-only identity and health of a descendant panel node.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NodeSummary {
    /// Stable node GUID.
    pub guid: String,
    /// Stable GUID of its managing panel.
    pub parent_guid: String,
    /// Display name.
    pub name: String,
    /// Host or IP address.
    pub address: String,
    /// HTTP scheme.
    pub scheme: String,
    /// HTTP port.
    pub port: i32,
    /// Connectivity state.
    pub status: String,
    /// Last heartbeat in Unix seconds.
    pub last_heartbeat: i64,
    /// Last heartbeat latency in milliseconds.
    pub latency_ms: i32,
    /// Panel version.
    pub panel_version: String,
    /// Xray version.
    pub xray_version: String,
    /// Xray process state.
    pub xray_state: String,
    /// Last Xray error.
    pub xray_error: String,
}

/// One recently observed client source IP.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ClientIpObservation {
    /// IP address.
    pub ip: String,
    /// Last-seen Unix timestamp in seconds.
    pub timestamp: i64,
}

/// Cluster-wide IP observations for one client.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientIpRecord {
    /// Database row identifier. Remote identifiers are ignored during merge.
    pub id: i32,
    /// Unique client email/name.
    pub client_email: String,
    /// Recently observed source IPs; old/invalid panel rows may return `null`.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub ips: Vec<ClientIpObservation>,
}

/// Generated X25519 Reality keypair.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct X25519KeyPair {
    /// Private key.
    pub private_key: String,
    /// Public key.
    pub public_key: String,
}

impl fmt::Debug for X25519KeyPair {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("X25519KeyPair")
            .field("private_key", &"[REDACTED]")
            .field("public_key", &self.public_key)
            .finish()
    }
}

/// Generated ML-DSA-65 material.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub struct Mldsa65KeyPair {
    /// Signing seed.
    pub seed: String,
    /// Verification key.
    pub verify: String,
}

impl fmt::Debug for Mldsa65KeyPair {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Mldsa65KeyPair")
            .field("seed", &"[REDACTED]")
            .field("verify", &self.verify)
            .finish()
    }
}

/// Generated ML-KEM-768 material.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub struct Mlkem768KeyPair {
    /// Server seed.
    pub seed: String,
    /// Client key.
    pub client: String,
}

impl fmt::Debug for Mlkem768KeyPair {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Mlkem768KeyPair")
            .field("seed", &"[REDACTED]")
            .field("client", &self.client)
            .finish()
    }
}

/// Generated ECH server key and public config list.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EchKeyPair {
    /// Private ECH server keys.
    pub ech_server_keys: String,
    /// Public ECH configuration list.
    pub ech_config_list: String,
}

impl fmt::Debug for EchKeyPair {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EchKeyPair")
            .field("ech_server_keys", &"[REDACTED]")
            .field("ech_config_list", &self.ech_config_list)
            .finish()
    }
}

/// One generated VLESS encryption choice.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub struct VlessEncryptionAuth {
    /// Stable choice identifier.
    pub id: String,
    /// Display label.
    pub label: String,
    /// Xray encryption value.
    pub encryption: String,
    /// Xray decryption value.
    pub decryption: String,
}

impl fmt::Debug for VlessEncryptionAuth {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("VlessEncryptionAuth")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("encryption", &"[REDACTED]")
            .field("decryption", &"[REDACTED]")
            .finish()
    }
}

/// Generated VLESS encryption choices.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct VlessEncryptionOptions {
    /// Available authentication/encryption combinations.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub auths: Vec<VlessEncryptionAuth>,
}

/// TLS certificate and key paths configured for the panel web server.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WebCertificateFiles {
    /// Certificate chain path.
    pub web_cert_file: String,
    /// Private key path.
    pub web_key_file: String,
}

/// Structured result of probing a candidate REALITY target.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
#[allow(clippy::struct_excessive_bools)]
pub struct RealityScanResult {
    /// Original target.
    pub target: String,
    /// TLS server name.
    pub host: String,
    /// Resolved address.
    #[serde(rename = "ip")]
    pub ip_address: String,
    /// Target port.
    pub port: i32,
    /// Overall REALITY feasibility verdict.
    pub feasible: bool,
    /// Whether TLS 1.3 was negotiated.
    #[serde(rename = "tls13", alias = "TLS13")]
    pub tls13: bool,
    /// Negotiated TLS version.
    #[serde(rename = "tlsVersion", alias = "TLSVersion")]
    pub tls_version: String,
    /// Whether HTTP/2 was negotiated.
    #[serde(rename = "h2", alias = "H2")]
    pub h2: bool,
    /// Negotiated ALPN.
    #[serde(rename = "alpn", alias = "ALPN")]
    pub alpn: String,
    /// Whether X25519 was negotiated.
    #[serde(rename = "x25519", alias = "X25519")]
    pub x25519: bool,
    /// Negotiated curve identifier.
    #[serde(rename = "curveID", alias = "curveId")]
    pub curve_id: String,
    /// Whether the target resolved to a private address.
    pub private_target: bool,
    /// Whether the presented certificate chain is trusted, ignoring its name.
    pub cert_chain_valid: bool,
    /// Total DER certificate-chain size in bytes (ML-DSA-65 requires at least 3500).
    pub cert_chain_bytes: i32,
    /// Whether the certificate validated.
    pub cert_valid: bool,
    /// Leaf certificate subject.
    pub cert_subject: String,
    /// Leaf certificate issuer.
    pub cert_issuer: String,
    /// Certificate expiration in RFC 3339 form.
    pub not_after: String,
    /// Usable certificate server names.
    #[serde(deserialize_with = "deserialize_null_default")]
    pub server_names: Vec<String>,
    /// End-to-end probe latency in milliseconds.
    pub latency_ms: i32,
    /// Failure or infeasibility reason.
    pub reason: String,
}

/// Input for probing one REALITY target.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RealityScanRequest {
    /// Host, host:port, IP, or IP:port.
    pub target: String,
    /// Optional Xray version compatibility selector used by the panel.
    pub xray_version: i32,
    /// Explicit SNI to use during the probe, when provided.
    pub sni: Option<String>,
    /// Allows the panel to connect to a private address for this probe.
    pub allow_private: bool,
}

impl RealityScanRequest {
    /// Creates a scan request using the panel's default compatibility mode.
    pub fn new(target: impl Into<String>) -> Self {
        Self {
            target: target.into(),
            xray_version: 0,
            sni: None,
            allow_private: false,
        }
    }
}

/// Panel application log level filter.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum LogLevel {
    /// No level filtering.
    #[default]
    All,
    /// Debug and above.
    Debug,
    /// Informational and above.
    Info,
    /// Warnings and errors.
    Warning,
    /// Errors only.
    Error,
}

impl LogLevel {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::All => "",
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// Filters for reading panel logs.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PanelLogRequest {
    /// Maximum number of trailing lines.
    pub count: u32,
    /// Minimum log level.
    pub level: LogLevel,
    /// Read the system journal instead of the panel log file.
    pub syslog: bool,
}

/// Filters for reading Xray logs.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct XrayLogRequest {
    /// Maximum number of trailing lines.
    pub count: u32,
    /// Free-text filter.
    pub filter: String,
    /// Include direct/freedom traffic.
    pub show_direct: bool,
    /// Include blocked/blackhole traffic.
    pub show_blocked: bool,
    /// Include proxy traffic.
    pub show_proxy: bool,
}

/// Traffic classification assigned to one parsed Xray access-log entry.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum XrayLogEvent {
    /// Direct/freedom outbound.
    #[default]
    Direct,
    /// Blocked/blackhole outbound.
    Blocked,
    /// Proxied outbound.
    Proxied,
    /// A newer panel returned an unknown numeric classification.
    Unknown,
}

impl From<i32> for XrayLogEvent {
    fn from(value: i32) -> Self {
        match value {
            0 => Self::Direct,
            1 => Self::Blocked,
            2 => Self::Proxied,
            _ => Self::Unknown,
        }
    }
}

impl From<XrayLogEvent> for i32 {
    fn from(value: XrayLogEvent) -> Self {
        match value {
            XrayLogEvent::Direct => 0,
            XrayLogEvent::Blocked => 1,
            XrayLogEvent::Proxied => 2,
            XrayLogEvent::Unknown => -1,
        }
    }
}

impl<'de> Deserialize<'de> for XrayLogEvent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        i32::deserialize(deserializer).map(Self::from)
    }
}

impl Serialize for XrayLogEvent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        i32::from(*self).serialize(serializer)
    }
}

/// One structured entry parsed from the Xray access log.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct XrayLogEntry {
    /// UTC timestamp in RFC 3339 form.
    pub date_time: String,
    /// Client source address.
    pub from_address: String,
    /// Requested destination address.
    pub to_address: String,
    /// Inbound tag.
    pub inbound: String,
    /// Outbound tag.
    pub outbound: String,
    /// Client email/name when present.
    pub email: String,
    /// Direct, blocked, or proxied classification.
    pub event: XrayLogEvent,
}

/// Binary database backup or migration downloaded from the panel.
#[derive(Clone, Default, Eq, PartialEq)]
pub struct DatabaseFile {
    /// Suggested attachment filename, when supplied by the panel.
    pub filename: Option<String>,
    /// Response content type, when supplied by the panel.
    pub content_type: Option<String>,
    /// Complete file contents.
    pub bytes: Vec<u8>,
}

impl fmt::Debug for DatabaseFile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DatabaseFile")
            .field("filename", &self.filename)
            .field("content_type", &self.content_type)
            .field(
                "bytes",
                &format_args!("[REDACTED; {} bytes]", self.bytes.len()),
            )
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_variants_match_the_source_allowlists() {
        let buckets = [
            HistoryBucket::Minutes2,
            HistoryBucket::Minutes5,
            HistoryBucket::Minutes30,
            HistoryBucket::Hour1,
            HistoryBucket::Hours3,
            HistoryBucket::Hours6,
            HistoryBucket::Hours12,
            HistoryBucket::Day1,
            HistoryBucket::Days2,
            HistoryBucket::Days7,
        ]
        .map(HistoryBucket::seconds);
        assert_eq!(buckets, [2, 5, 30, 60, 180, 360, 720, 1_440, 2_880, 10_080]);

        let metrics = [
            SystemMetric::Cpu,
            SystemMetric::Memory,
            SystemMetric::Swap,
            SystemMetric::NetworkUp,
            SystemMetric::NetworkDown,
            SystemMetric::PacketUp,
            SystemMetric::PacketDown,
            SystemMetric::DiskRead,
            SystemMetric::DiskWrite,
            SystemMetric::DiskUsage,
            SystemMetric::TcpCount,
            SystemMetric::UdpCount,
            SystemMetric::Online,
            SystemMetric::Load1,
            SystemMetric::Load5,
            SystemMetric::Load15,
        ]
        .map(SystemMetric::as_str);
        assert_eq!(
            metrics,
            [
                "cpu",
                "mem",
                "swap",
                "netUp",
                "netDown",
                "pktUp",
                "pktDown",
                "diskRead",
                "diskWrite",
                "diskUsage",
                "tcpCount",
                "udpCount",
                "online",
                "load1",
                "load5",
                "load15",
            ]
        );
    }

    #[test]
    fn open_xray_config_has_explicit_secret_accessors() {
        let value = serde_json::json!({"privateKey": "xray-private-secret"});
        let config = XrayConfig::from(value.clone());
        assert_eq!(config.as_value(), &value);
        assert!(!format!("{config:?}").contains("xray-private-secret"));
        assert_eq!(config.into_value(), value);
    }

    #[test]
    fn xray_metrics_and_log_filters_match_wire_vocabulary() {
        assert_eq!(
            [
                XrayMetric::Alloc,
                XrayMetric::Sys,
                XrayMetric::HeapObjects,
                XrayMetric::NumGc,
                XrayMetric::PauseNs,
            ]
            .map(XrayMetric::as_str),
            ["xrAlloc", "xrSys", "xrHeapObjects", "xrNumGC", "xrPauseNs"]
        );
        assert_eq!(
            [
                LogLevel::All,
                LogLevel::Debug,
                LogLevel::Info,
                LogLevel::Warning,
                LogLevel::Error,
            ]
            .map(LogLevel::as_str),
            ["", "debug", "info", "warning", "error"]
        );

        for (wire, event) in [
            (0, XrayLogEvent::Direct),
            (1, XrayLogEvent::Blocked),
            (2, XrayLogEvent::Proxied),
            (99, XrayLogEvent::Unknown),
        ] {
            assert_eq!(XrayLogEvent::from(wire), event);
            let expected = if event == XrayLogEvent::Unknown {
                -1
            } else {
                wire
            };
            assert_eq!(i32::from(event), expected);
            assert_eq!(serde_json::to_value(event).unwrap(), expected);
            assert_eq!(
                serde_json::from_value::<XrayLogEvent>(serde_json::json!(wire)).unwrap(),
                event
            );
        }
    }

    #[test]
    fn generated_key_material_is_redacted_selectively() {
        let x25519 = X25519KeyPair {
            private_key: "x25519-private-secret".into(),
            public_key: "x25519-public".into(),
        };
        let mldsa = Mldsa65KeyPair {
            seed: "mldsa-seed-secret".into(),
            verify: "mldsa-verify".into(),
        };
        let mlkem = Mlkem768KeyPair {
            seed: "mlkem-seed-secret".into(),
            client: "mlkem-client".into(),
        };
        let ech = EchKeyPair {
            ech_server_keys: "ech-private-secret".into(),
            ech_config_list: "ech-public".into(),
        };
        let vless = VlessEncryptionAuth {
            id: "option-1".into(),
            label: "recommended".into(),
            encryption: "vless-encryption-secret".into(),
            decryption: "vless-decryption-secret".into(),
        };
        let cases = [
            (
                format!("{x25519:?}"),
                "x25519-private-secret",
                "x25519-public",
            ),
            (format!("{mldsa:?}"), "mldsa-seed-secret", "mldsa-verify"),
            (format!("{mlkem:?}"), "mlkem-seed-secret", "mlkem-client"),
            (format!("{ech:?}"), "ech-private-secret", "ech-public"),
            (
                format!("{vless:?}"),
                "vless-encryption-secret",
                "recommended",
            ),
        ];
        for (output, secret, visible) in cases {
            assert!(!output.contains(secret));
            assert!(output.contains(visible));
        }
        assert!(!format!("{vless:?}").contains("vless-decryption-secret"));
    }
}
