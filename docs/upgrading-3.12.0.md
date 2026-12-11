# Upgrading to xui-rs 3.0 and 3x-ui 3.12.0

Upgrade the panel to 3x-ui v3.12.0 before switching the SDK dependency to
`xui-rs = "3"`. The panel rotates the session signing key once during the
upgrade. Obtain a fresh cookie session with `AuthApi::login` for cookie-based
automation and WebSocket consumers. Bearer scopes and endpoint restrictions
are described in the [authentication guide](authentication.md).

## Rust migration

| xui-rs 2.x | xui-rs 3.x |
| --- | --- |
| `ClientConfig::keep_alive = Some(25)` | Use `Some(KeepAlive::Seconds(25))`. AmneziaWG also supports `KeepAlive::Range` with checked bounds. Out-of-range stored scalars decode as `KeepAlive::LegacySeconds`. |
| `ClientConfig::forwarded_ports: String` | Use `None` to preserve the value or `Some(String::new())` to remove forwarded ports. |
| `ClientsApi::update` with a reconstructed full client | Prefer `patch` with a `ClientPatch` for individual field changes. The controller preserves omitted fields. |
| `ClientRecord::to_config()` for editing | Still available. For export/import, `ClientCreateRequest::traffic` now carries usage and renewal counters. |
| `SettingsApi::restart_panel() -> Result<()>` | The method returns `PanelRestart` with the current and next listener port and TLS mode. |
| Three API token scopes | Add a match arm for `ApiTokenScope::NodeAdmin` where needed. It includes node synchronization and direct panel restart/update. |
| Subscription rejection surfaced as an HTTP 404 | An HWID-specific 404 is now `Error::SubscriptionDeviceRejected` with a typed reason and redacted URL. Ordinary 404s retain their original category. |
| Private-target probe rejection surfaced as a generic API or decode error | Match `ErrorKind::PrivateTarget` when the panel returns its private-target diagnostic. |
| Struct literals for affected models | Prefer existing constructors and defaults. Full struct literals must account for the new settings, scheduling, node, host, and event fields. |

Example partial edit that removes membership in a client group.

```rust
use xui_rs::{Client, ClientPatch};

async fn clear_group(client: &Client, email: &str) -> xui_rs::Result<()> {
    client
        .clients()
        .patch(
            email,
            &ClientPatch {
                group: Some(String::new()),
                ..ClientPatch::default()
            },
        )
        .await?;
    Ok(())
}
```

With a full `ClientConfig`, inspect what is serialized before using it as a
replacement. Use `ClientPatch::flow = Some(String::new())` to clear flow on
the selected attachments. Leave flow omitted to retain each inbound's value.
Use the dedicated WireGuard device operations for live device changes.

## Upstream review

The audit range starts at `7ef22f94c950ff09f0870e2295fa65ad5968742c` and ends at
`0ed4e0355cf1fe94a396d60cb637745a2ded28ec`. The two tagged trees and the
intervening history were compared. The [commit inventory](upstream-3.12.0-commits.md)
gives the exact range partitions.

| Release | Commits since preceding release | OpenAPI operations | SDK-relevant changes |
| --- | ---: | ---: | --- |
| [v3.9.0](https://github.com/MHSanaei/3x-ui/releases/tag/v3.9.0) | 99 | 195 | Portable traffic counters, weekly renewal preview, Incy directives, external user agent, TLS cipher overrides |
| [v3.10.0](https://github.com/MHSanaei/3x-ui/releases/tag/v3.10.0) | 73 | 195 | MASQUE inbounds and WARP enrollment, host certificate name migration, Shadowsocks validation, node-scoped synchronization and TUN behavior |
| [v3.10.2](https://github.com/MHSanaei/3x-ui/releases/tag/v3.10.2) | 14 | 195 | Sponsor fetch and scope changes, Incy routing isolation, MTProto handshake settings and Hysteria2 rendering |
| [v3.11.0](https://github.com/MHSanaei/3x-ui/releases/tag/v3.11.0) | 68 | 199 | Host pools and sort order, per-client host bindings, subscription-ID lookup, kernel AmneziaWG, optional remote Clash DNS |
| [v3.12.0](https://github.com/MHSanaei/3x-ui/releases/tag/v3.12.0) | 296 | 224 | Session rotation, node-admin and revisioned traffic snapshots, MCP, asynchronous attachment, WireGuard peers, HWID blocking, network interface selection, REALITY watch |

The changed-path inventory covers 1,607 upstream files. These columns count
commits that touch each contract area, so one commit may appear in several
columns.

| Release | Controllers and OpenAPI | Services, runtime and database | Session, middleware, WS and MCP | Subscription server |
| --- | ---: | ---: | ---: | ---: |
| v3.9.0 | 16 | 53 | 0 | 20 |
| v3.10.0 | 7 | 24 | 2 | 11 |
| v3.10.2 | 0 | 4 | 0 | 2 |
| v3.11.0 | 14 | 37 | 2 | 17 |
| v3.12.0 | 41 | 166 | 5 | 42 |

The vendored OpenAPI describes 224 operations. The SDK also covers four
conditional subscription aliases and the public sponsor logo route. The Go
controllers and services settle several details the tagged document leaves
generic or omits.

- `clients/get`, `clients/update` and `clients/del` accept an `email` query
  alias for dot-segment names. The SDK uses the aliases when appropriate.
  Updating a client named `.` or `..` through the alias requires a valid
  replacement email in the request body. Subscription-ID lookup, usage history,
  and HWID blocking have no query alias and reject exact `.` and `..` locally.
  The attachment picker returns a job ID for a database-ID or frozen selection.
  Supplying an email list to the existing `bulk_attach` still returns the
  synchronous per-email result.
- WireGuard mutations use an `email` query parameter and return a limit and
  devices grouped by inbound, including the primary peer.
- `server/overviewHistory/{bucket}` returns eight metric series together.
  A five-second bucket is valid on all of the server and node history routes.
- Node snapshots always carry the latest counters. Sending the previous
  revision lets the server omit identical topology and attachments.
- `GET /sub-balancers` reports configuration advisories with each row.
  Create and update continue to return the persisted settings.
- MCP uses JSON-RPC over stateless HTTP. It is disabled until enabled in panel
  settings, and forwards the authenticated identity to each dispatched tool.
- Public subscription lookups have tighter validation and resource limits.
  With the replacement-response setting enabled, an HWID denial may be a
  successful HTTP response with a substitute configuration and an announcement.

Related controller, settings, and WebSocket contracts are pinned under
[`spec/`](../spec/README.md).

## Deployment checks

The tagged panel has runtime configuration checks for Xray v26.11.9, including
geodata schedules and certain private-range outbound destinations. Check the
panel's published upgrade notes before copying older Xray documents. A failed
validation can leave the prior configuration active. [3x-ui v3.12.0 release notes](https://github.com/MHSanaei/3x-ui/releases/tag/v3.12.0)

The real-panel suite uses a disposable database. See [live testing](live-testing.md)
for the scope of its checks and the commands used by CI.
