# Remote nodes

`Client::nodes()` covers all 21 routes registered by the 3x-ui v3.13.0
`NodeController`: registration, connectivity tests, remote inbound discovery,
health/history, panel updates, certificate pinning, and node mTLS.

| Area | SDK methods |
|---|---|
| Inventory | `list`, `get`, `web_certificate_files` |
| Lifecycle | `create`, `update`, `delete`, `set_enabled` |
| Connectivity | `test_connection`, `certificate_fingerprint`, `remote_inbounds`, `probe` |
| Operations | `update_panels`, `history` |
| mTLS | `mtls_ca`, `set_mtls_trust_ca`, `reload_mtls_client` |

## Safe read and write contracts

The tagged controller returns the browser-safe `NodeView`. API tokens are write-only:
reads expose `has_api_token` and never contain `apiToken`. `NodeView` covers all
41 fields returned by the source, including health, Xray state, traffic rates,
client counts, dirty configuration state, and multi-hop identity.

`NodeRequest` is the complete write/probe contract. Its constructor supplies
the panel defaults for HTTPS, normal certificate verification, `/` base path,
all-inbound synchronization, and an enabled node.

```rust
use xui_rs::{Client, NodeRequest, NodeTlsVerifyMode};
async fn example(client: &Client, node_token: String) -> xui_rs::Result<()> {
    let mut request = NodeRequest::new("edge-de", "node.example.com", 2053)
        .with_api_token(node_token);
    request.remark = "Frankfurt edge".into();
    request.tls_verify_mode = NodeTlsVerifyMode::Pin;
    request.pinned_cert_sha256 = client.nodes().certificate_fingerprint(&request).await?;

    // After independent verification, explicitly register with client.nodes().create(&request).
    Ok(())
}
```

The fingerprint endpoint deliberately makes an unverified bootstrap TLS
connection. Verify the fingerprint through another trusted channel before
pinning it when the node is security-sensitive.

## Updating credentials

Node updates replace every writable connection/synchronization field, but the
API token has three distinct actions:

- `NodeView::to_request()` or `retain_stored_api_token()` omits both credential
  fields and retains the stored token.
- `set_api_token()` sends a replacement token.
- `clear_stored_api_token()` sends only `clearApiToken: true`.

The SDK makes replacement and clearing mutually exclusive. 3x-ui rejects
clearing credentials on an enabled node unless `NodeTlsVerifyMode::Mtls` is
active. A token is required when creating every non-mTLS node.

```rust
use xui_rs::Client;
async fn example(client: &Client) -> xui_rs::Result<()> {
    let node = client.nodes().get(7).await?;
    let mut request = node.to_request();
    request.remark = "renamed edge".into();
    client.nodes().update(node.id, &request).await?;
    Ok(())
}
```

Transitive entries from a chained topology have `transitive == true` and
`id == 0`. They are read-only projections managed from their direct parent,
not valid targets for update/delete operations.

## Probe and remote discovery semantics

`test_connection` probes unsaved details. `probe` probes a stored node and
updates its heartbeat cache. An unreachable remote is a successfully decoded
`NodeProbeResult` with `NodeStatus::Offline` and a friendly `error`; only
validation, transport, envelope, and decoding failures become SDK errors.

`remote_inbounds` returns the remote tags available to
`NodeInboundSyncMode::Selected`. Protocol values are typed but preserve unknown
strings from newer remote panels. Legacy `null` inbound-tag lists in `NodeView`
are normalized to empty vectors.

Private and loopback destinations are blocked by the panel's SSRF guard unless
`allow_private_address` is explicitly enabled. Only enable it for an intended,
trusted private-network node.

## Monitoring and updates

`history` accepts `NodeMetric::{Cpu, Memory, NetworkUp, NetworkDown}` and the
shared `HistoryBucket` type. Results use the same uniform `MetricPoint { t, v }`
shape and 60-point maximum as server history.

`update_panels` targets either `NodeUpdateChannel::Stable` or `Development`.
Missing, disabled, or offline nodes are reported as individual
`NodeUpdateResult { ok: false, error }` entries; they do not fail successful
dispatch to other nodes.

## Node mTLS

`mtls_ca()` returns the managing panel's public node-auth CA and lazily creates
its master client certificate. Call `set_mtls_trust_ca()` through a `Client`
connected to the remote panel, restart that remote panel, then configure the
managing panel's node with `NodeTlsVerifyMode::Mtls`.

```rust
use xui_rs::Client;
async fn example(manager: &Client, remote: &Client) -> xui_rs::Result<()> {
    let ca = manager.nodes().mtls_ca().await?;
    remote.nodes().set_mtls_trust_ca(&ca.ca_cert).await?;
    // Restart `remote`, then select NodeTlsVerifyMode::Mtls on `manager`.
    Ok(())
}
```

Sending an empty CA disables trust for incoming node client certificates after
restart.

`reload_mtls_client()` reloads the local node client certificate without a
panel restart after the certificate material has changed.

API tokens, remote secret base paths, and internal egress tags are redacted
from `Debug`; explicit fields/accessors and serialization remain available for
intentional use.

## Node transport and traffic snapshots

`nodes().capabilities()` reads `X-3x-Node-Caps` from the connected panel.
A managing client can set `ClientBuilder::node_push` to match the upstream
master-push header and checksum. Use `NodeConfigEncoding::Identity` for an
uncompressed JSON envelope. The [`node-zstd` feature](cargo-features.md)
adds `NodeConfigEncoding::Zstd` for peers advertising Zstandard support.
Capabilities are readable in either build. Concurrent node operations can
succeed on only a subset of targets. Reconcile each node before retrying.

Fetch `inbounds().traffic_snapshot(None)` for the current topology and counters.
Keep the validated topology and attachments together with the returned revision.
Pass the revision on the next poll only if its matching catalog is still
available. Omit the revision to fetch the full catalog again. When topology
is unchanged, the panel sends counters and online maps without the catalog.

`nodes().restart_xray(id)` and `nodes().restart_panel(id)` ask the managing
panel to restart the specified registered node. For remote panel restart with
token authentication, configure an admin or node-admin token on the node.
For an mTLS-enrolled node, supply an explicit node-admin bearer token alongside
the certificate.

## Fleet and split snapshots

Use `overview` for fleet totals and sample ages. Inspect `online_observation`
before treating a count as complete. Read the shared routing hash before
replacing target IDs and rule objects. Node pushes can apply one master's
routing layer. Keep unknown rule keys when editing. The JSON client can read
the advertised protobuf capability while continuing to request JSON.

`traffic_snapshot_parts` requests `structureMode=parts-v1` with separate
traffic and structure revisions. Pass each returned reference to
`traffic_snapshot_part`. A part request contains only `structurePart` and
`partToken`. The receiver must echo `X-3x-Snapshot-Part-Token`. On HTTP 409
(`SNAPSHOT_PART_STALE`) discard the incomplete topology and fetch current
references. Do not mix parts from different revisions. Omitted last-online
data carries no observation.

The overview retains null node slots without losing fleet and master counts.
In a split snapshot each GUID maps to an optional tag list. Null indicates
a legacy node without activity reporting. An empty list means confirmed
inactivity. An absent GUID means no usable sample. A NUL tag marks partial
coverage, so unlisted tags have unknown activity.
