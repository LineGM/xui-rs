# Inbound API

`Client::inbounds()` provides the operator-facing inbound API for 3x-ui v3.13.0.

| SDK method | Upstream operation |
|---|---|
| `list`, `list_slim`, `options`, `all_links`, `get` | Read and share-link views |
| `create`, `update`, `delete`, `delete_many` | Lifecycle management |
| `set_enabled`, `set_subscription_sort_index` | Lightweight switches and ordering |
| `reset_traffic`, `reset_all_traffic` | Traffic reset operations |
| `delete_all_clients` | Optimized bulk client deletion |
| `import` | Portable form-based import |
| `fallbacks`, `set_fallbacks` | Atomic fallback configuration |
| `push_client_traffic` | Master-panel traffic synchronization |
| `traffic_snapshot` | Revisioned topology and live node traffic counters |
| `amneziawg_kernel_readiness` | Kernel-mode readiness and blockers |

The 42 inbound operations include seven dedicated peer routes. The SDK
contract test compares both inventories, so documentation or controller drift
cannot silently remove a supported operation.

## Create and update

`InboundConfig::new(protocol, port)` supplies the normalization defaults used
by the panel: enabled, unlimited traffic, one-based subscription sorting,
`never` traffic reset, day 1, and node-based share addressing.

3x-ui's update handler is a replacement operation despite using a `POST`
route. It copies every writable field from the payload. Fetch the record and
call `Inbound::to_config()` before changing fields to avoid dropping settings
or resetting limits:

```rust
use xui_rs::Client;
async fn example(client: &Client, id: i64) -> xui_rs::Result<()> {
    let inbound = client.inbounds().get(id).await?;
    let mut config = inbound.to_config();
    config.enable = false;
    client.inbounds().update(id, &config).await?;
    Ok(())
}
```

For enable switches, prefer `set_enabled`; the dedicated upstream endpoint
does not resend potentially thousands of client settings.

Subscription sort indices can be negative. Creation normalizes omitted
and zero indices to one. The dedicated setter rejects zero.

## Xray JSON

`settings`, `stream_settings`, and `sniffing` remain `serde_json::Value` on
purpose. Their shape depends on the selected Xray protocol, transport,
security layer, and installed Xray version; pretending they have one closed
schema would reject valid panel configurations. All surrounding panel models
and response envelopes are strongly typed.

Start with `TcpSettings::new()`, `WebSocketSettings::new()` or
`SniffingSettings::new()`. These non-exhaustive types expose chainable
setters. For example, `WebSocketSettings::new().with_path("").with_heartbeat_period(0)`
clears the path and disables heartbeats while leaving the host unchanged.

For common changes use `set_tcp`, `set_websocket` and `set_sniffing` on
`InboundConfig`. See [the example](../examples/inbounds.rs). The transport
methods select `network` and merge supplied keys into `tcpSettings` or
`wsSettings`, creating an object when absent. Existing security options,
headers, inactive transport fragments and unknown keys survive. Sniffing
edits work the same way. `None` omits a field. `Some(false)`, an empty path
or an empty destination list explicitly replaces the old value.

The helpers reject non-object containers without changing the configuration.
Keep using raw JSON for protocol settings, custom headers and extensions.
Pass objects directly to create and update. The SDK handles the separate
import form encoding. The field names follow the tagged panel's
[TCP](https://github.com/MHSanaei/3x-ui/blob/v3.13.0/frontend/src/schemas/protocols/stream/tcp.ts),
[WebSocket](https://github.com/MHSanaei/3x-ui/blob/v3.13.0/frontend/src/schemas/protocols/stream/ws.ts)
and [sniffing](https://github.com/MHSanaei/3x-ui/blob/v3.13.0/frontend/src/schemas/primitives/sniffing.ts)
schemas.

These fragments can contain client credentials and private keys. Their values,
along with client UUID and subscription IDs, are redacted from `Debug` output.

`InboundProtocol::Amneziawg` and `AmneziaWgServerSettings` cover the panel's
v3.13.0 AmneziaWG configuration. `InboundConfig::disable_flow` and
`InboundOption::awg_server` preserve the other new wire fields.

## Import and traffic synchronization

`import` sends the form-encoded JSON format required by the panel and preserves
the supplied `client_stats` rows while the server replaces panel-local IDs.
This differs from an ordinary create and is why it has a separate SDK method.

`push_client_traffic` accepts only the fields the receiving v3.13.0 service
actually consumes: master GUID, client email, upload bytes, and download
bytes. Unknown clients are ignored by the panel and each master's latest
snapshot replaces its previous values.

`InboundProtocol::Masque` represents the new MASQUE inbound. Its clients
use the usual panel password field. For AmneziaWG, check
`amneziawg_kernel_readiness` before setting `AmneziaWgServerSettings::kernel_mode`.
`exclude_from_sub` leaves an inbound operational while excluding it from
subscription output. `preserve_client_traffic` controls scheduled inbound
resets and distinguishes omission from an explicit value.

Use `MasqueInboundSettings`, `TunInboundSettings`, and
`MtprotoInboundSettings` to construct the corresponding protocol fragments.
Serialize the selected struct to `InboundConfig::settings` with
`serde_json::to_value`. The open-ended inbound fields also retain
Xray options beyond the panel's editor schema.

## Inspect and move

Read `summary` for counts and timestamps, `catalog` for the compact node view
and `info` for a single page. Check badge availability, revision and staleness
before using `clients`. Mixed links and peer pages contain credentials. The
download limit applies to the whole NDJSON response. Each page must have
1–50 peers, the same inbound ID and total, consecutive offsets and a final
newline. Discard the entire export on failure.

Call `check_tag` before renaming. Clearing incompatible fallbacks requires
`update_clearing_fallbacks`. A master can restrict a remark change with
the expected tag and repeated `deleteFenceEmail` fields via `guarded_remark`.

Inspect both ends and the digest from `preview_move`. Only after approval
pass the reviewed preview to `reserve_move`. Check `move_status` before an
explicit `start_move`, `cancel_move` or `recover_move`. Enrollment is separate.
The SDK never starts a move during inspection. `Client::inbound_move_peer`
is intended for authenticated node coordination and recovery evidence.
