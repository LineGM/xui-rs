//! A typed, asynchronous SDK for the 3x-ui v3.13.0 API.
//!
//! API tokens are the preferred authentication mechanism for automation.
//! Cookie sessions remain available for username/password and 2FA login flows,
//! and are required by the authenticated WebSocket stream (`events` feature).
//!
//! # Quick start
//!
//! ```no_run
//! use xui_rs::Client;
//!
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! // A Monitor token is enough for status.
//! let client = Client::builder(std::env::var("XUI_URL")?)?
//!     .bearer_token(std::env::var("XUI_API_TOKEN")?)
//!     .build()?;
//! let status = client.server().status().await?;
//! println!("Panel reachable. CPU {:.1}%", status.cpu);
//! # Ok(())
//! # }
//! ```
//!
//! Types are available both from the crate root for concise imports and from
//! domain modules such as [`inbounds`], [`clients`], [`server`], [`settings`],
//! [`hosts`], [`nodes`], [`panel`], and [`subscription`] for
//! discoverable API documentation.
//!
//! The default features are `events` (authenticated WebSocket), `proxy`
//! (explicit proxy routing), and `node-zstd` (compressed node pushes).
//! Without defaults, panel and subscription HTTP, cookie and token auth,
//! mutual TLS and identity-encoded node pushes remain available.

pub mod auth;
pub mod client;
pub mod clients;
pub mod error;
#[cfg(feature = "events")]
pub mod events;
pub mod hosts;
pub mod inbounds;
pub mod mcp;
pub mod nodes;
pub mod operations;
pub use operations::{
    BalancerDetails, BulkReport, CatalogInbound, ClientEmailSuggestions, ClientNodeApplyOutcome,
    ClientNodeApplyResponse, ClientSubLinkIdentity, ClientWriteFailure, DeleteBinding,
    DetachCandidate, DetachCandidatePage, DetachJob, DetachJobStatus, DetachScopeSummary,
    DetachSelection, DetachSelectionResult, GroupClientPage, GroupClientRow, GroupPageQuery,
    GroupSelection, InboundBadgeClient, InboundBadgePage, InboundClientQuery, InboundInfoPage,
    InboundMovePeerIdentity, InboundMovePeerRecoveryRequest, InboundMovePeerRecoveryStatus,
    InboundMovePeerRequest, InboundMovePeerStatus, InboundMovePreview, InboundMoveStatus,
    InboundOptionDetails, InboundSummaryCounts, InboundSummaryFallback, InboundSummaryRow,
    InboundTagChangeCheck, MasterRouting, MasterRoutingAck, MixedProxyAccount, MixedProxyEndpoint,
    MixedProxyLink, MixedProxyLinks, NodeDetails, NodeFleetCounts, NodeMasterView,
    NodeOnlineObservation, NodeOverview, NodeSnapshotInboundRef, NodeSnapshotTopology,
    NodeTelemetry, OpenVpnFinding, OpenVpnPreflightReport, OpenVpnProfile, OpenVpnStatus,
    PanelOptions, PanelSettingsDetails, PeerRecoveryEvidence, RebindProof, ReplicaRetirement,
    ServerSample, SharedRouting, SubBalancerObservatory, TrafficSnapshotParts,
    UnattachedClientAuditItem, UnattachedClientAuditReport, UnattachedClientAuditSummary,
};
pub mod panel;
#[cfg(feature = "proxy")]
pub mod proxy;
pub mod reality_watch;
mod response;
mod transport;

#[cfg(test)]
mod remaining_http_contract_tests;

pub mod server;
pub mod settings;
pub mod subscription;
pub mod subscription_balancers;

pub use auth::{AuthApi, CsrfToken, LoginRequest};
pub use client::{
    AuthenticationKind, Client, ClientBuilder, DEFAULT_API_RESPONSE_BODY_LIMIT,
    DEFAULT_DOWNLOAD_RESPONSE_BODY_LIMIT,
};
pub use clients::{
    ActiveInboundsByGuid, AffectedCount, BulkAdjustRequest, BulkAdjustResult, BulkAttachResult,
    BulkClientIssue, BulkCreateResult, BulkDeleteResult, BulkDetachResult, BulkFlowAdjustment,
    BulkSetEnabledResult, ClientConfig, ClientCreateRequest, ClientDetails, ClientExternalLink,
    ClientExternalLinkInput, ClientExternalLinkKind, ClientHwidDevice, ClientIpEntry, ClientIpInfo,
    ClientIpsByGuid, ClientMutationStatus, ClientPage, ClientPageRequest, ClientRecord,
    ClientReverse, ClientSlim, ClientSort, ClientStatusFilter, ClientSummary,
    ClientWithAttachments, ClientsApi, ClientsByGuid, DeletedCount, GroupName, GroupSummary,
    HappLink, LastOnlineByEmail, SortOrder, TrafficPolicy,
};
pub use clients::{
    AttachCandidate, AttachCandidatePage, AttachCandidateRequest, AttachJob, AttachJobStatus,
    AttachSelection, AttachSelectionResult, BulkExternalLinksResult, ClientChangeLog,
    ClientChangeSource, ClientNodeUsage, ClientPatch, ClientPortableTraffic, ClientRenewalPreview,
    ClientRenewalPreviewRequest, ClientTrafficWindow, ClientUsageHistory, KeepAlive,
    KeepAliveRange, TrafficWindowReason, WireGuardDevice, WireGuardDevicePatch, WireGuardDevices,
    WireGuardInboundDevices,
};
pub use error::{Error, ErrorKind, Result};
#[cfg(feature = "events")]
pub use events::{
    ClientStatsUpdate, ClientTrafficSource, EventMessageType, EventStream, EventsApi,
    InboundTrafficSummary, Invalidation, NotificationLevel, PanelEvent, PanelEventKind,
    PanelNotification, TrafficDelta, TrafficUpdate, WebSocketClose, XrayStateChange,
};
pub use hosts::{
    HostGroup, HostJsonOverride, HostOptions, HostRow, HostSecurity, HostsApi, MihomoIpVersion,
    SubscriptionFormat, VlessRoute,
};
pub use inbounds::{
    AmneziaWgKernelBlocker, AmneziaWgKernelBlockerCode, AmneziaWgKernelReadiness,
    InboundMovePeerApi, MasqueInboundSettings, MtprotoDomainFronting, MtprotoInboundSettings,
    MtprotoIpPreference, NodeClientTraffic, NodeInboundTraffic, NodeSnapshotAttachment,
    NodeSnapshotStructure, NodeTrafficSnapshot, TunInboundSettings,
};
pub use inbounds::{
    AmneziaWgServerSettings, BulkDeleteClientsResult, BulkDeleteInboundsResult, ClientTraffic,
    ClientTrafficUsage, FallbackInput, FallbackParent, Inbound, InboundConfig, InboundFallback,
    InboundOption, InboundProtocol, InboundsApi, ShareAddressStrategy, SkippedClient,
    SkippedInbound, TrafficPushRequest, TrafficReset, TuicServerSettings,
};
pub use inbounds::{SniffingDestination, SniffingSettings, TcpSettings, WebSocketSettings};
pub use mcp::{
    McpApi, McpContent, McpImplementation, McpInitialization, McpResponse, McpRpcError,
    McpServerCapabilities, McpTool, McpToolAnnotations, McpToolPage, McpToolResult,
    McpToolsCapability, McpToolset,
};
pub use nodes::{
    NodeCapability, NodeConfigEncoding, NodeInboundSyncMode, NodeMetric, NodeMtlsCa,
    NodeProbeResult, NodeRequest, NodeScheme, NodeStatus, NodeTlsVerifyMode, NodeUpdateChannel,
    NodeUpdateResult, NodeView, NodesApi, RemoteInboundOption, RemoteInboundProtocol,
};
pub use panel::{OpenApiDocument, PanelApi, Sponsor, SponsorList, SponsorLogo};
#[cfg(feature = "proxy")]
pub use proxy::{ProxyConfig, ProxyError, ProxyScheme};
pub use reality_watch::{
    RealityWatchApi, RealityWatchConfig, RealityWatchEvent, RealityWatchStatus,
};
pub use server::{
    AmneziaWgLogs, AmneziaWgPeerActivity, AmneziaWgStatus, AppStats, ClientIpObservation,
    ClientIpRecord, DatabaseFile, DiskIo, EchKeyPair, Fail2banStatus, HistoryBucket,
    LegacyCpuPoint, LogLevel, MetricPoint, Mldsa65KeyPair, Mlkem768KeyPair, NetworkIo,
    NetworkTraffic, NodeSummary, PanelLogRequest, PanelUpdateInfo, PanelUpdateRun,
    PanelUpdateState, PanelUpdateStatus, ProcessState, PublicAddresses, RealityScanRequest,
    RealityScanResult, ResourceUsage, ServerApi, ServerStatus, SystemMetric, VlessEncryptionAuth,
    VlessEncryptionOptions, WebCertificateFiles, X25519KeyPair, XrayConfig, XrayLogEntry,
    XrayLogEvent, XrayLogRequest, XrayMetric, XrayMetricsState, XrayObservatoryEntry, XrayStatus,
};
pub use server::{
    NetworkInterfaceOption, NetworkInterfaces, NetworkTrafficMode, NetworkTrafficSelection,
    OverviewHistory, ResourceScope,
};
pub use settings::{
    ApiTokenCreateRequest, ApiTokenMetadata, ApiTokenScope, BalancerStatus, CreatedApiToken,
    DiscordSettings, DisplaySettings, EffectiveDefaults, FactoryDefaults, GeoCategory,
    GeoCategoryPage, GeoEntry, GeoEntryPage, GeoFile, GeodataSource, GeodataTokenIssue,
    HappSettings, LdapSettings, MoveDirection, OutboundDocuments, OutboundSubscription,
    OutboundSubscriptionInput, OutboundTestMode, OutboundTestResult, OutboundTraffic,
    PanelSettings, PanelSettingsUpdate, PanelSettingsView, PiaAccount, PiaCountry, PiaKey,
    PiaRegion, PiaServer, PiaServers, RouteTestRequest, RouteTestResult, SecuritySettings,
    SensitivePayload, SettingsApi, SmtpSettings, SmtpTestResult, SubscriptionSettings,
    TelegramSettings, TestEgressResult, TestEndpointResult, UserCredentialsUpdate,
    WarpRegistration, WebSettings, XraySettingsApi, XraySettingsSnapshot,
};
pub use settings::{
    IncySettings, PanelRestart, TgBotCapabilities, WarpMasqueRegistration, WechatSettings,
};
pub use subscription::{
    DEFAULT_SUBSCRIPTION_RESPONSE_BODY_LIMIT, HappMetadata, HwidRejection, HwidSlotStatus,
    IncyMetadata, SubscriptionClient, SubscriptionClientBuilder, SubscriptionDecodeError,
    SubscriptionDevice, SubscriptionDocument, SubscriptionInfo, SubscriptionJson,
    SubscriptionMetadata, SubscriptionResponse, SubscriptionTraffic,
};
pub use subscription_balancers::{
    SubscriptionBalancer, SubscriptionBalancerInput, SubscriptionBalancerProblem,
    SubscriptionBalancerProblemCode, SubscriptionBalancerStrategy, SubscriptionBalancersApi,
};
