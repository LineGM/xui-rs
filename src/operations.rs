//! Typed results and requests for panel operations and authenticated peer exchanges.

use serde::{Deserialize, Serialize};
use serde_json::Value;

// Payloads may contain credentials, client addresses, routing rules and selection tokens.
macro_rules! redacted {
    ($($model:ident),+ $(,)?) => {
        $(impl std::fmt::Debug for $model {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct(stringify!($model)).finish_non_exhaustive()
            }
        })+
    };
}

/// Client email suggestions.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct ClientEmailSuggestions {
    /// Emails.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub emails: Vec<String>,
}

/// Client node apply outcome.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct ClientNodeApplyOutcome {
    /// Node id.
    #[serde(rename = "nodeId")]
    pub node_id: i64,
    /// Reason.
    pub reason: Option<String>,
    /// Status.
    pub status: String,
}

/// Client node apply response.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct ClientNodeApplyResponse {
    /// Delete outcome.
    #[serde(rename = "deleteOutcome")]
    pub delete_outcome: Option<String>,
    /// Reason a requested deletion has not converged.
    #[serde(rename = "deletePendingReason")]
    pub delete_pending_reason: Option<String>,
    /// Whether local success still requires node reconciliation.
    #[serde(rename = "nodePending")]
    pub node_pending: Option<bool>,
    /// Per-node outcomes when returned by the panel.
    #[serde(rename = "nodeResults")]
    pub node_results: Option<Vec<ClientNodeApplyOutcome>>,
}

/// Client sub link identity.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct ClientSubLinkIdentity {
    /// Email.
    pub email: String,
    /// Id.
    pub id: i64,
    /// Sub id.
    #[serde(rename = "subId")]
    pub sub_id: String,
}

/// Detach candidate.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct DetachCandidate {
    /// Comment.
    pub comment: String,
    /// Email.
    pub email: String,
    /// Enable.
    pub enable: bool,
    /// Id.
    pub id: i64,
    /// Whether the row belongs to the frozen scope.
    #[serde(rename = "inScope")]
    pub in_scope: bool,
}

/// Detach candidate page.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct DetachCandidatePage {
    /// Attached.
    pub attached: i64,
    /// Items.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub items: Vec<DetachCandidate>,
    /// Total.
    pub total: i64,
}

/// Detach job status.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct DetachJobStatus {
    /// Error.
    pub error: Option<String>,
    /// Number of records examined so far.
    pub processed: i64,
    /// Result.
    pub result: Option<DetachSelectionResult>,
    /// Running.
    pub running: bool,
    /// Total.
    pub total: i64,
}

/// Detach scope summary.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct DetachScopeSummary {
    /// Opaque selection token. Keep it private and discard it after expiration.
    #[serde(rename = "scopeToken")]
    pub scope_token: String,
    /// Total.
    pub total: i64,
}

/// Detach selection result.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct DetachSelectionResult {
    /// Detached.
    pub detached: i64,
    /// Errors.
    pub errors: i64,
    /// Whether local success still requires node reconciliation.
    #[serde(rename = "nodePending")]
    pub node_pending: Option<bool>,
    /// Skipped.
    pub skipped: i64,
}

/// Group client page.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct GroupClientPage {
    /// Items.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub items: Vec<GroupClientRow>,
    /// Max id.
    #[serde(rename = "maxId")]
    pub max_id: Option<i64>,
    /// Opaque selection token. Keep it private and discard it after expiration.
    #[serde(rename = "scopeToken")]
    pub scope_token: Option<String>,
    /// Total.
    pub total: i64,
}

/// Group client row.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct GroupClientRow {
    /// Comment.
    pub comment: String,
    /// Email.
    pub email: String,
    /// Enable.
    pub enable: bool,
    /// Group.
    pub group: String,
    /// Id.
    pub id: i64,
    /// Whether the row belongs to the frozen scope.
    #[serde(rename = "inScope")]
    pub in_scope: bool,
    /// Sub id.
    #[serde(rename = "subId")]
    pub sub_id: String,
}

/// Inbound badge client.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct InboundBadgeClient {
    /// Comment.
    pub comment: String,
    /// Email.
    pub email: String,
}

/// Inbound badge page.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct InboundBadgePage {
    /// Available.
    pub available: bool,
    /// Has more.
    #[serde(rename = "hasMore")]
    pub has_more: bool,
    /// Items.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub items: Vec<InboundBadgeClient>,
    /// Observed at.
    #[serde(rename = "observedAt")]
    pub observed_at: i64,
    /// Page.
    pub page: i64,
    /// Page size.
    #[serde(rename = "pageSize")]
    pub page_size: i64,
    /// Opaque revision issued by the server.
    pub revision: String,
    /// Stale.
    pub stale: bool,
    /// Total.
    pub total: i64,
}

/// Inbound info page.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct InboundInfoPage {
    /// Inbound.
    pub inbound: Option<crate::Inbound>,
    /// Number of peers preceding this page.
    #[serde(rename = "peerOffset")]
    pub peer_offset: i64,
    /// Total peer count in the frozen export.
    #[serde(rename = "totalPeers")]
    pub total_peers: i64,
}

/// Inbound move preview.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct InboundMovePreview {
    /// Client count.
    #[serde(rename = "clientCount")]
    pub client_count: i64,
    /// Inbound id.
    #[serde(rename = "inboundId")]
    pub inbound_id: i64,
    /// Port.
    pub port: i64,
    /// Digest of the preview accepted by the operator.
    #[serde(rename = "snapshotDigest")]
    pub snapshot_digest: String,
    /// Source address.
    #[serde(rename = "sourceAddress")]
    pub source_address: String,
    /// Source name.
    #[serde(rename = "sourceName")]
    pub source_name: String,
    /// Source node id.
    #[serde(rename = "sourceNodeId")]
    pub source_node_id: i64,
    /// Target address.
    #[serde(rename = "targetAddress")]
    pub target_address: String,
    /// Target name.
    #[serde(rename = "targetName")]
    pub target_name: String,
    /// Target node id.
    #[serde(rename = "targetNodeId")]
    pub target_node_id: i64,
    /// Was enabled.
    #[serde(rename = "wasEnabled")]
    pub was_enabled: bool,
}

/// Inbound move status.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct InboundMoveStatus {
    /// Inbound id.
    #[serde(rename = "inboundId")]
    pub inbound_id: i64,
    /// Operation id.
    #[serde(rename = "operationId")]
    pub operation_id: String,
    /// Phase.
    pub phase: String,
    /// Source node id.
    #[serde(rename = "sourceNodeId")]
    pub source_node_id: i64,
    /// Step.
    pub step: String,
    /// Target node id.
    #[serde(rename = "targetNodeId")]
    pub target_node_id: i64,
}

/// Inbound summary counts.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct InboundSummaryCounts {
    /// Active.
    pub active: i64,
    /// Depleted.
    pub depleted: i64,
    /// Disabled.
    pub disabled: i64,
    /// Expiring.
    pub expiring: i64,
    /// Total.
    pub total: i64,
}

/// Inbound summary fallback.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct InboundSummaryFallback {
    /// Master id.
    #[serde(rename = "masterId")]
    pub master_id: i64,
    /// Path.
    pub path: String,
}

/// Inbound summary row.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct InboundSummaryRow {
    /// Counts.
    pub counts: InboundSummaryCounts,
    /// Down.
    pub down: i64,
    /// Enable.
    pub enable: bool,
    /// Exclude from sub.
    #[serde(rename = "excludeFromSub")]
    pub exclude_from_sub: bool,
    /// Expiry time.
    #[serde(rename = "expiryTime")]
    pub expiry_time: i64,
    /// Fallback parent.
    #[serde(rename = "fallbackParent")]
    pub fallback_parent: Option<InboundSummaryFallback>,
    /// Id.
    pub id: i64,
    /// Last traffic reset time.
    #[serde(rename = "lastTrafficResetTime")]
    pub last_traffic_reset_time: i64,
    /// Listen.
    pub listen: String,
    /// Network.
    pub network: String,
    /// Next refresh at.
    #[serde(rename = "nextRefreshAt")]
    pub next_refresh_at: Option<i64>,
    /// Node id.
    #[serde(rename = "nodeId")]
    pub node_id: Option<i64>,
    /// Observed at.
    #[serde(rename = "observedAt")]
    pub observed_at: Option<i64>,
    /// Online.
    pub online: Option<i64>,
    /// Online attribution.
    #[serde(rename = "onlineAttribution")]
    pub online_attribution: String,
    /// Origin node guid.
    #[serde(rename = "originNodeGuid")]
    pub origin_node_guid: String,
    /// Port.
    pub port: i64,
    /// Protocol.
    pub protocol: String,
    /// Remark.
    pub remark: String,
    /// Security.
    pub security: String,
    /// Share addr.
    #[serde(rename = "shareAddr")]
    pub share_addr: String,
    /// Share addr strategy.
    #[serde(rename = "shareAddrStrategy")]
    pub share_addr_strategy: String,
    /// Sub sort index.
    #[serde(rename = "subSortIndex")]
    pub sub_sort_index: i64,
    /// Tag.
    pub tag: String,
    /// Total.
    pub total: i64,
    /// Traffic reset.
    #[serde(rename = "trafficReset")]
    pub traffic_reset: String,
    /// Traffic reset day.
    #[serde(rename = "trafficResetDay")]
    pub traffic_reset_day: i64,
    /// Udp supported.
    #[serde(rename = "udpSupported")]
    pub udp_supported: bool,
    /// Up.
    pub up: i64,
}

/// Inbound tag change check.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct InboundTagChangeCheck {
    /// Loopback refs.
    #[serde(rename = "loopbackRefs")]
    pub loopback_refs: i64,
    /// Reason.
    pub reason: String,
    /// Routing refs.
    #[serde(rename = "routingRefs")]
    pub routing_refs: i64,
    /// Unchanged.
    pub unchanged: bool,
    /// Valid.
    pub valid: bool,
}

/// Master routing.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct MasterRouting {
    /// Hash.
    pub hash: String,
    /// Master guid.
    #[serde(rename = "masterGuid")]
    pub master_guid: String,
    /// Rules.
    pub rules: String,
    /// Updated at.
    #[serde(rename = "updatedAt")]
    pub updated_at: i64,
}

/// Master routing ack.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct MasterRoutingAck {
    /// Hash.
    pub hash: String,
}

/// Mixed proxy account.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct MixedProxyAccount {
    /// Number.
    pub number: i64,
    /// Pass.
    pub pass: String,
    /// User.
    pub user: String,
}

/// Mixed proxy endpoint.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct MixedProxyEndpoint {
    /// Address.
    pub address: String,
    /// Links.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub links: Vec<MixedProxyLink>,
}

/// Mixed proxy link.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct MixedProxyLink {
    /// Account.
    pub account: i64,
    /// Http.
    pub http: String,
    /// Plain.
    pub plain: String,
    /// Socks5.
    pub socks5: String,
    /// Socks5h.
    pub socks5h: String,
    /// Telegram.
    pub telegram: String,
}

/// Mixed proxy links.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct MixedProxyLinks {
    /// Accounts.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub accounts: Vec<MixedProxyAccount>,
    /// Endpoints.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub endpoints: Vec<MixedProxyEndpoint>,
}

/// Node fleet counts.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct NodeFleetCounts {
    /// Active count.
    #[serde(rename = "activeCount")]
    pub active_count: i64,
    /// Client count.
    #[serde(rename = "clientCount")]
    pub client_count: i64,
    /// Depleted count.
    #[serde(rename = "depletedCount")]
    pub depleted_count: i64,
    /// Disabled count.
    #[serde(rename = "disabledCount")]
    pub disabled_count: i64,
    /// Inbound count.
    #[serde(rename = "inboundCount")]
    pub inbound_count: i64,
    /// Online complete.
    #[serde(rename = "onlineComplete")]
    pub online_complete: Option<bool>,
    /// Online count.
    #[serde(rename = "onlineCount")]
    pub online_count: i64,
}

/// Node master view.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct NodeMasterView {
    /// Counts.
    pub counts: NodeFleetCounts,
    /// Panel version.
    #[serde(rename = "panelVersion")]
    pub panel_version: Option<String>,
    /// Telemetry.
    pub telemetry: Option<NodeTelemetry>,
    /// Xray error.
    #[serde(rename = "xrayError")]
    pub xray_error: Option<String>,
    /// Xray state.
    #[serde(rename = "xrayState")]
    pub xray_state: Option<String>,
    /// Xray version.
    #[serde(rename = "xrayVersion")]
    pub xray_version: Option<String>,
}

/// Node online observation.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct NodeOnlineObservation {
    /// Failure.
    pub failure: Option<String>,
    /// Observed at.
    #[serde(rename = "observedAt")]
    pub observed_at: Option<i64>,
    /// Status.
    pub status: String,
    /// Synced.
    pub synced: i64,
    /// Total.
    pub total: i64,
}

/// Node overview.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct NodeOverview {
    /// Fleet.
    pub fleet: NodeFleetCounts,
    /// Master.
    pub master: NodeMasterView,
    /// Node slots in panel order. A null slot has no current observation.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub nodes: Vec<Option<NodeDetails>>,
}

/// Node snapshot inbound ref.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct NodeSnapshotInboundRef {
    /// Id.
    pub id: i64,
    /// Opaque token binding the part to this snapshot.
    pub token: String,
}

/// Node telemetry.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct NodeTelemetry {
    /// Cpu pct.
    #[serde(rename = "cpuPct")]
    pub cpu_pct: Option<f64>,
    /// Load1.
    pub load1: Option<f64>,
    /// Load15.
    pub load15: Option<f64>,
    /// Load5.
    pub load5: Option<f64>,
    /// Logical cores.
    #[serde(rename = "logicalCores")]
    pub logical_cores: Option<i64>,
    /// Mem available bytes.
    #[serde(rename = "memAvailableBytes")]
    pub mem_available_bytes: Option<i64>,
    /// Mem total bytes.
    #[serde(rename = "memTotalBytes")]
    pub mem_total_bytes: Option<i64>,
    /// Mem used bytes.
    #[serde(rename = "memUsedBytes")]
    pub mem_used_bytes: Option<i64>,
    /// Net down.
    #[serde(rename = "netDown")]
    pub net_down: Option<i64>,
    /// Net up.
    #[serde(rename = "netUp")]
    pub net_up: Option<i64>,
    /// Physical cores.
    #[serde(rename = "physicalCores")]
    pub physical_cores: Option<i64>,
    /// Resource scope.
    #[serde(rename = "resourceScope")]
    pub resource_scope: Option<String>,
    /// Age of the sample in milliseconds.
    #[serde(rename = "sampleAgeMillis")]
    pub sample_age_millis: Option<i64>,
    /// Sampled at.
    #[serde(rename = "sampledAt")]
    pub sampled_at: i64,
    /// Tcp count.
    #[serde(rename = "tcpCount")]
    pub tcp_count: Option<i64>,
    /// Udp count.
    #[serde(rename = "udpCount")]
    pub udp_count: Option<i64>,
    /// Uptime secs.
    #[serde(rename = "uptimeSecs")]
    pub uptime_secs: Option<i64>,
}

/// Open vpn finding.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct OpenVpnFinding {
    /// Capability.
    pub capability: String,
    /// Code.
    pub code: Option<String>,
    /// Directive.
    pub directive: Option<String>,
    /// Line.
    pub line: i64,
}

/// Open vpn preflight report.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct OpenVpnPreflightReport {
    /// Entries.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub entries: Vec<OpenVpnFinding>,
    /// Inspected.
    pub inspected: bool,
    /// Terminal.
    pub terminal: Option<OpenVpnFinding>,
    /// Truncated.
    pub truncated: bool,
    /// Validated.
    pub validated: bool,
}

/// Catalog inbound.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct CatalogInbound {
    /// Id.
    pub id: i64,
    /// Listen.
    pub listen: String,
    /// Port.
    pub port: i64,
    /// Protocol.
    pub protocol: String,
    /// Remark.
    pub remark: String,
    /// Tag.
    pub tag: String,
}

/// Shared routing.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct SharedRouting {
    /// Hash.
    pub hash: String,
    /// Node ids.
    #[serde(rename = "nodeIds", deserialize_with = "crate::response::null_default")]
    pub node_ids: Vec<i64>,
    /// Rules.
    pub rules: Value,
}

/// Sub balancer observatory.
#[derive(Clone, Deserialize, Default, Serialize)]
#[non_exhaustive]
pub struct SubBalancerObservatory {
    /// Destination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    /// Interval.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<String>,
    /// Sampling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling: Option<i64>,
}

/// Inbound move peer identity.
#[derive(Clone, Deserialize, Default, Serialize)]
#[non_exhaustive]
pub struct InboundMovePeerIdentity {
    /// Version.
    pub version: i64,
    /// Guid.
    pub guid: String,
    /// Incarnation.
    pub incarnation: String,
}

/// Inbound move peer request.
#[derive(Clone, Deserialize, Default, Serialize)]
#[non_exhaustive]
pub struct InboundMovePeerRequest {
    /// Peer.
    pub peer: InboundMovePeerIdentity,
    /// Coordinator guid.
    #[serde(rename = "coordinatorGuid")]
    pub coordinator_guid: String,
    /// Coordinator incarnation.
    #[serde(rename = "coordinatorIncarnation")]
    pub coordinator_incarnation: String,
    /// Operation id.
    #[serde(rename = "operationId")]
    pub operation_id: String,
    /// Epoch.
    pub epoch: i64,
    /// Inbound id.
    #[serde(rename = "inboundId")]
    pub inbound_id: i64,
    /// Role.
    pub role: String,
    /// Resource.
    pub resource: String,
    /// Digest of the preview accepted by the operator.
    #[serde(rename = "snapshotDigest")]
    pub snapshot_digest: String,
    /// Keep disabled.
    #[serde(rename = "keepDisabled")]
    pub keep_disabled: bool,
    /// Step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    /// Digest binding a peer step to one request.
    #[serde(rename = "requestDigest", skip_serializing_if = "Option::is_none")]
    pub request_digest: Option<String>,
    /// Stage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<Value>,
    /// Expected local id.
    #[serde(rename = "expectedLocalId", skip_serializing_if = "Option::is_none")]
    pub expected_local_id: Option<i64>,
    /// Recover runtime.
    #[serde(rename = "recoverRuntime", skip_serializing_if = "Option::is_none")]
    pub recover_runtime: Option<bool>,
    /// Allow unreserved abort.
    #[serde(
        rename = "allowUnreservedAbort",
        skip_serializing_if = "Option::is_none"
    )]
    pub allow_unreserved_abort: Option<bool>,
    /// Rebind.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rebind: Option<RebindProof>,
}

/// Inbound move peer status.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct InboundMovePeerStatus {
    /// Peer.
    pub peer: InboundMovePeerIdentity,
    /// Operation id.
    #[serde(rename = "operationId")]
    pub operation_id: String,
    /// Epoch.
    pub epoch: i64,
    /// Inbound id.
    #[serde(rename = "inboundId")]
    pub inbound_id: i64,
    /// Role.
    pub role: String,
    /// Resource.
    pub resource: String,
    /// Digest of the preview accepted by the operator.
    #[serde(rename = "snapshotDigest")]
    pub snapshot_digest: String,
    /// Keep disabled.
    #[serde(rename = "keepDisabled")]
    pub keep_disabled: bool,
    /// Step.
    pub step: Option<String>,
    /// Digest binding a peer step to one request.
    #[serde(rename = "requestDigest")]
    pub request_digest: Option<String>,
    /// Evidence digest.
    #[serde(rename = "evidenceDigest")]
    pub evidence_digest: Option<String>,
    /// Active.
    pub active: bool,
    /// Local inbound id.
    #[serde(rename = "localInboundId")]
    pub local_inbound_id: Option<i64>,
}

/// Inbound move peer recovery request.
#[derive(Clone, Deserialize, Default, Serialize)]
#[non_exhaustive]
pub struct InboundMovePeerRecoveryRequest {
    /// Peer.
    pub peer: InboundMovePeerIdentity,
    /// Coordinator guid.
    #[serde(rename = "coordinatorGuid")]
    pub coordinator_guid: String,
    /// Inbound id.
    #[serde(rename = "inboundId")]
    pub inbound_id: i64,
}

/// Inbound move peer recovery status.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct InboundMovePeerRecoveryStatus {
    /// Peer.
    pub peer: InboundMovePeerIdentity,
    /// Evidence.
    pub evidence: PeerRecoveryEvidence,
}

/// Rebind proof.
#[derive(Clone, Deserialize, Default, Serialize)]
#[non_exhaustive]
pub struct RebindProof {
    /// Previous coordinator.
    #[serde(rename = "previousCoordinator")]
    pub previous_coordinator: String,
    /// Previous participant.
    #[serde(rename = "previousParticipant")]
    pub previous_participant: String,
    /// Reserved.
    pub reserved: bool,
    /// Required.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub required: Vec<String>,
    /// Pending.
    pub pending: String,
    /// Aborting.
    pub aborting: bool,
    /// Source digest.
    #[serde(rename = "sourceDigest", skip_serializing_if = "Option::is_none")]
    pub source_digest: Option<String>,
    /// Destination digest.
    #[serde(rename = "destinationDigest", skip_serializing_if = "Option::is_none")]
    pub destination_digest: Option<String>,
    /// Unstarted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unstarted: Option<bool>,
}

/// Peer recovery evidence.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct PeerRecoveryEvidence {
    /// Coordinator guid.
    #[serde(rename = "coordinatorGuid")]
    pub coordinator_guid: String,
    /// Coordinator incarnation.
    #[serde(rename = "coordinatorIncarnation")]
    pub coordinator_incarnation: String,
    /// Participant incarnation.
    #[serde(rename = "participantIncarnation")]
    pub participant_incarnation: String,
    /// Inbound id.
    #[serde(rename = "inboundId")]
    pub inbound_id: i64,
    /// High water epoch.
    #[serde(rename = "highWaterEpoch")]
    pub high_water_epoch: i64,
    /// Operation id.
    #[serde(rename = "operationId")]
    pub operation_id: Option<String>,
    /// Role.
    pub role: Option<String>,
    /// Resource.
    pub resource: Option<String>,
    /// Digest of the preview accepted by the operator.
    #[serde(rename = "snapshotDigest")]
    pub snapshot_digest: Option<String>,
    /// Keep disabled.
    #[serde(rename = "keepDisabled")]
    pub keep_disabled: bool,
    /// Active.
    pub active: bool,
    /// Recovery required.
    #[serde(rename = "recoveryRequired")]
    pub recovery_required: bool,
}

/// Unattached client audit item.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct UnattachedClientAuditItem {
    /// Id.
    pub id: i64,
    /// Created at.
    #[serde(rename = "createdAt")]
    pub created_at: i64,
    /// Enable.
    pub enable: bool,
    /// Has traffic.
    #[serde(rename = "hasTraffic")]
    pub has_traffic: bool,
    /// Classification.
    pub classification: String,
    /// Reason.
    pub reason: String,
    /// Sync orphaned at.
    #[serde(rename = "syncOrphanedAt")]
    pub sync_orphaned_at: Option<i64>,
    /// Has pending delete.
    #[serde(rename = "hasPendingDelete")]
    pub has_pending_delete: Option<bool>,
    /// Has pending replica retirement.
    #[serde(rename = "hasPendingReplicaRetirement")]
    pub has_pending_replica_retirement: Option<bool>,
}

/// Unattached client audit summary.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct UnattachedClientAuditSummary {
    /// Total unattached.
    #[serde(rename = "totalUnattached")]
    pub total_unattached: i64,
    /// Enabled count.
    #[serde(rename = "enabledCount")]
    pub enabled_count: i64,
    /// With traffic count.
    #[serde(rename = "withTrafficCount")]
    pub with_traffic_count: i64,
    /// Counts by class.
    #[serde(
        rename = "countsByClass",
        deserialize_with = "crate::response::null_default"
    )]
    pub counts_by_class: std::collections::BTreeMap<String, i64>,
    /// Counts by reason.
    #[serde(
        rename = "countsByReason",
        deserialize_with = "crate::response::null_default"
    )]
    pub counts_by_reason: std::collections::BTreeMap<String, i64>,
    /// Former peer tracked.
    #[serde(rename = "formerPeerTracked")]
    pub former_peer_tracked: i64,
    /// Pending replica retirements.
    #[serde(rename = "pendingReplicaRetirements")]
    pub pending_replica_retirements: i64,
    /// Quarantined retirements by reason.
    #[serde(
        rename = "quarantinedRetirementsByReason",
        deserialize_with = "crate::response::null_default"
    )]
    pub quarantined_retirements_by_reason: std::collections::BTreeMap<String, i64>,
}

/// Unattached client audit report.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct UnattachedClientAuditReport {
    /// Items.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub items: Vec<UnattachedClientAuditItem>,
    /// Exclusive lower bound for the next page.
    #[serde(rename = "nextCursor")]
    pub next_cursor: i64,
    /// Has more.
    #[serde(rename = "hasMore")]
    pub has_more: bool,
    /// Summary.
    pub summary: Option<UnattachedClientAuditSummary>,
}

/// Node details.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct NodeDetails {
    /// Node.
    #[serde(flatten)]
    pub node: crate::NodeView,
    /// Shared routing.
    #[serde(rename = "sharedRouting", default)]
    pub shared_routing: bool,
    /// Routing hash.
    #[serde(rename = "routingHash", default)]
    pub routing_hash: String,
    /// Last reported routing error.
    #[serde(rename = "routingError", default)]
    pub routing_error: String,
    /// Telemetry.
    pub telemetry: Option<NodeTelemetry>,
    /// Online observation.
    #[serde(rename = "onlineObservation")]
    pub online_observation: Option<NodeOnlineObservation>,
}

/// Node snapshot topology.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct NodeSnapshotTopology {
    /// Inbounds.
    #[serde(default, deserialize_with = "crate::response::null_default")]
    pub inbounds: Vec<crate::Inbound>,
    /// Parts to fetch separately with their exact echoed tokens.
    #[serde(rename = "inboundRefs")]
    pub inbound_refs: Option<Vec<NodeSnapshotInboundRef>>,
    /// Attachments.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub attachments: Vec<crate::NodeSnapshotAttachment>,
}

/// Traffic snapshot parts.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct TrafficSnapshotParts {
    /// Version.
    pub version: u32,
    /// Opaque revision issued by the server.
    pub revision: String,
    /// Structure revision.
    #[serde(rename = "structureRevision")]
    pub structure_revision: Option<String>,
    /// Topology, omitted on an unchanged revision.
    pub structure: Option<NodeSnapshotTopology>,
    /// Inbound traffic.
    #[serde(
        rename = "inboundTraffic",
        deserialize_with = "crate::response::null_default"
    )]
    pub inbound_traffic: Vec<crate::NodeInboundTraffic>,
    /// Clients.
    #[serde(deserialize_with = "crate::response::null_default")]
    pub clients: Vec<crate::NodeClientTraffic>,
    /// Online emails.
    #[serde(
        rename = "onlineEmails",
        deserialize_with = "crate::response::null_default"
    )]
    pub online_emails: Vec<String>,
    /// Online tree.
    #[serde(
        rename = "onlineTree",
        deserialize_with = "crate::response::null_default"
    )]
    pub online_tree: crate::ClientsByGuid,
    /// Activity by GUID. A null value means a legacy node, an empty list means idle,
    /// and a missing key means no usable report. The NUL tag marks a partial sample.
    #[serde(
        rename = "activeInboundTree",
        deserialize_with = "crate::response::null_default"
    )]
    pub active_inbound_tree: std::collections::HashMap<String, Option<Vec<String>>>,
    /// Last online times, absent when omitted to reduce the response.
    #[serde(rename = "lastOnlineMap")]
    pub last_online_map: Option<crate::LastOnlineByEmail>,
}

/// Inbound client query.
#[derive(Clone, Deserialize, Default, Serialize)]
#[non_exhaustive]
pub struct InboundClientQuery {
    /// Category.
    pub category: String,
    /// Page.
    pub page: u32,
    /// Page size.
    #[serde(rename = "pageSize")]
    pub page_size: u32,
    /// Opaque revision issued by the server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
}

/// Group page query.
#[derive(Clone, Deserialize, Default, Serialize)]
#[non_exhaustive]
pub struct GroupPageQuery {
    /// Group.
    pub group: String,
    /// Mode.
    pub mode: String,
    /// Page.
    pub page: u32,
    /// Search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// Freeze.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freeze: Option<bool>,
    /// Search filter used when the selection was frozen.
    #[serde(rename = "scopeSearch", skip_serializing_if = "Option::is_none")]
    pub scope_search: Option<String>,
    /// Max id.
    #[serde(rename = "maxId", skip_serializing_if = "Option::is_none")]
    pub max_id: Option<i64>,
}

/// Detach job.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct DetachJob {
    /// Job id.
    #[serde(rename = "jobId")]
    pub job_id: String,
}

/// Delete binding.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct DeleteBinding {
    /// Delete record id.
    #[serde(rename = "deleteRecordId")]
    pub delete_record_id: i64,
    /// Delete version.
    #[serde(rename = "deleteVersion")]
    pub delete_version: String,
    /// Delete binding state.
    #[serde(rename = "deleteBindingState")]
    pub delete_binding_state: Option<String>,
}

/// Replica retirement.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct ReplicaRetirement {
    /// Retire outcome.
    #[serde(rename = "retireOutcome")]
    pub retire_outcome: String,
    /// Retire conflict.
    #[serde(rename = "retireConflict")]
    pub retire_conflict: Option<String>,
    /// Retire pending reason.
    #[serde(rename = "retirePendingReason")]
    pub retire_pending_reason: Option<String>,
    /// Whether local success still requires node reconciliation.
    #[serde(rename = "nodePending")]
    pub node_pending: Option<bool>,
}

/// Open vpn status.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct OpenVpnStatus {
    /// State.
    pub state: String,
    /// Error.
    pub error: Option<String>,
}

/// Open vpn profile.
#[derive(Clone, Deserialize, Default, Serialize)]
#[non_exhaustive]
pub struct OpenVpnProfile {
    /// Profile.
    pub profile: String,
    /// Username.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Password.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Server name.
    #[serde(rename = "serverName", skip_serializing_if = "Option::is_none")]
    pub server_name: Option<String>,
    /// Profile mode.
    #[serde(rename = "profileMode", skip_serializing_if = "Option::is_none")]
    pub profile_mode: Option<String>,
    /// Disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
}

/// Inbound option details.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct InboundOptionDetails {
    /// Option.
    #[serde(flatten)]
    pub option: crate::InboundOption,
    /// Wg client allowed ips.
    #[serde(rename = "wgClientAllowedIPs")]
    pub wg_client_allowed_ips: Option<String>,
    /// Tls server name.
    #[serde(rename = "tlsServerName")]
    pub tls_server_name: Option<String>,
}

/// Server sample.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct ServerSample {
    /// Status.
    #[serde(flatten)]
    pub status: crate::ServerStatus,
    /// Age of the sample in milliseconds.
    #[serde(rename = "sampleAgeMillis")]
    pub sample_age_millis: Option<i64>,
}

/// Balancer details.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct BalancerDetails {
    /// Balancer.
    #[serde(flatten)]
    pub balancer: crate::SubscriptionBalancer,
    /// Optional probe configuration for this balancer.
    pub observatory: Option<SubBalancerObservatory>,
}

redacted!(
    BalancerDetails,
    CatalogInbound,
    ClientEmailSuggestions,
    ClientNodeApplyOutcome,
    ClientNodeApplyResponse,
    ClientSubLinkIdentity,
    DeleteBinding,
    DetachCandidate,
    DetachCandidatePage,
    DetachJob,
    DetachJobStatus,
    DetachScopeSummary,
    DetachSelectionResult,
    GroupClientPage,
    GroupClientRow,
    GroupPageQuery,
    InboundBadgeClient,
    InboundBadgePage,
    InboundClientQuery,
    InboundInfoPage,
    InboundMovePeerIdentity,
    InboundMovePeerRecoveryRequest,
    InboundMovePeerRecoveryStatus,
    InboundMovePeerRequest,
    InboundMovePeerStatus,
    InboundMovePreview,
    InboundMoveStatus,
    InboundOptionDetails,
    InboundSummaryCounts,
    InboundSummaryFallback,
    InboundSummaryRow,
    InboundTagChangeCheck,
    MasterRouting,
    MasterRoutingAck,
    MixedProxyAccount,
    MixedProxyEndpoint,
    MixedProxyLink,
    MixedProxyLinks,
    NodeDetails,
    NodeFleetCounts,
    NodeMasterView,
    NodeOnlineObservation,
    NodeOverview,
    NodeSnapshotInboundRef,
    NodeSnapshotTopology,
    NodeTelemetry,
    OpenVpnFinding,
    OpenVpnPreflightReport,
    OpenVpnProfile,
    OpenVpnStatus,
    PeerRecoveryEvidence,
    RebindProof,
    ReplicaRetirement,
    ServerSample,
    SharedRouting,
    SubBalancerObservatory,
    TrafficSnapshotParts,
    UnattachedClientAuditItem,
    UnattachedClientAuditReport,
    UnattachedClientAuditSummary
);

/// Local bulk counts together with the propagation status reported by the same write.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct BulkReport<T> {
    /// Domain-specific result including any returned skip details.
    #[serde(flatten)]
    pub local: T,
    /// Node outcomes and deletion status.
    #[serde(flatten)]
    pub propagation: ClientNodeApplyResponse,
    /// Full skip count when only a sample of failures is returned.
    #[serde(rename = "skippedCount")]
    pub skipped_count: Option<u64>,
}

impl<T> std::fmt::Debug for BulkReport<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BulkReport")
            .field("skipped_count", &self.skipped_count)
            .finish_non_exhaustive()
    }
}

/// Records selected for one inbound detach job.
#[derive(Clone, Serialize)]
#[serde(
    tag = "mode",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[non_exhaustive]
pub enum DetachSelection {
    /// Only these stable client IDs.
    Explicit {
        /// IDs to detach.
        client_ids: Vec<i64>,
    },
    /// A frozen selection minus optional exclusions.
    AllMatching {
        /// Token from the freeze operation.
        scope_token: String,
        /// IDs to leave attached.
        excluded_client_ids: Vec<i64>,
    },
}

/// Group membership selection. The frozen search is part of the scope.
#[derive(Clone, Serialize)]
#[serde(
    tag = "mode",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[non_exhaustive]
pub enum GroupSelection {
    /// Only these stable client IDs.
    Explicit {
        /// IDs to edit.
        client_ids: Vec<i64>,
    },
    /// A frozen set with exclusions.
    AllMatching {
        /// Token returned by the group page.
        scope_token: String,
        /// Frozen search filter.
        search: String,
        /// Client IDs to leave unchanged.
        excluded_client_ids: Vec<i64>,
    },
}
redacted!(DetachSelection, GroupSelection);

/// Additional panel fields. Keep absent values distinct from explicit zero and false.
#[non_exhaustive]
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelOptions {
    /// Alert threshold in megabytes.
    #[serde(
        rename = "clientTrafficAlertMB",
        skip_serializing_if = "Option::is_none"
    )]
    pub client_traffic_alert_mb: Option<i64>,
    /// Alert interval in minutes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_traffic_alert_minutes: Option<i64>,
    /// Persisted inbound ordering preference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_list_order: Option<String>,
    /// Allow manual device import on the subscription page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_hwid_manual_import_on_page: Option<bool>,
}

/// Settings and redacted credential flags with extended preferences.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct PanelSettingsDetails {
    /// Settings supported by the standard view.
    #[serde(flatten)]
    pub view: crate::PanelSettingsView,
    /// Additional preferences.
    #[serde(flatten)]
    pub options: PanelOptions,
}
redacted!(PanelSettingsDetails, PanelOptions);

impl ClientNodeApplyResponse {
    /// Whether a returned status requires further reconciliation.
    /// A null response carries no per-node evidence and must be handled separately.
    pub fn needs_reconciliation(&self) -> bool {
        self.node_pending == Some(true)
            || self
                .delete_outcome
                .as_deref()
                .is_some_and(|outcome| !matches!(outcome, "applied" | "verified_absent"))
            || self
                .delete_pending_reason
                .as_deref()
                .is_some_and(|s| !s.is_empty())
            || self
                .node_results
                .as_ref()
                .is_some_and(|rows| rows.iter().any(|row| row.status != "applied"))
    }
}

/// Partial result returned inside a rejected client operation.
/// Unmodeled fields can contain personal data. Debug output omits all payloads.
#[derive(Clone, Deserialize)]
#[non_exhaustive]
pub struct ClientWriteFailure {
    #[serde(skip)]
    pub(crate) message: String,
    /// Node results reported alongside the rejection.
    #[serde(flatten)]
    pub propagation: ClientNodeApplyResponse,
    /// Operation-specific data, including counts and record binding details.
    #[serde(flatten)]
    pub details: std::collections::BTreeMap<String, Value>,
}
redacted!(ClientWriteFailure);

impl ClientWriteFailure {
    /// Borrow the panel's rejection message. It can contain sensitive data.
    /// Debug and display output deliberately omit this value.
    pub fn rejection_message(&self) -> &str {
        &self.message
    }
}
