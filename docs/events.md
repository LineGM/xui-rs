# Real-time WebSocket events

Enable the [`events` feature](cargo-features.md), included by default.

`Client::events()` covers the complete real-time protocol registered by 3x-ui
v3.13.0. The endpoint is the panel base path plus `/ws`, so custom secret paths
are handled in the same way as HTTP API routes.

## Authentication and the shared cookie jar

The upstream controller requires a valid session cookie before upgrading.
When sent by a browser, Origin is checked against the request hostname,
explicit Host port, and scheme. The SDK uses the upstream-supported
originless handshake for native clients.

Call `AuthApi::login` before connecting:

```rust
use xui_rs::{Client, LoginRequest};
async fn example() -> xui_rs::Result<()> {
    let client = Client::new("https://panel.example.com/secret/")?;
    client
        .auth()
        .login(LoginRequest::new("admin", "password"))
        .await?;

    let mut events = client.events().connect().await?;
    events.close().await?;
    Ok(())
}
```

HTTP login and the WebSocket handshake query one shared
`reqwest::cookie::Jar`. The jar applies domain, path, secure, expiry, and
replacement rules and produces only the `Cookie` header appropriate for the
exact `/ws` URL. The SDK never copies a full `Set-Cookie` header, parses cookie
strings itself, exposes cookie values, or sends a configured bearer token in
the handshake.

A client may have both a bearer token and a cookie session: use the token for
panel APIs, explicitly call `login` once for events, and the WebSocket still
sends only its matching cookie.

## Receiving events

`EventStream` implements `futures_util::Stream<Item = xui_rs::Result<PanelEvent>>`
and also offers `next_event` when importing `StreamExt` is undesirable:

```rust
use xui_rs::{Client, PanelEventKind};
async fn example(client: &Client) -> xui_rs::Result<()> {
    let mut events = client.events().connect().await?;
    while let Some(event) = events.next_event().await? {
        match event.kind {
            PanelEventKind::Status(status) => {
                println!("CPU {:.1}%; Xray {:?}", status.cpu, status.xray.state);
            }
            PanelEventKind::Invalidate(invalidation) => {
                println!("refresh {} through HTTP", invalidation.target.as_str());
            }
            _ => {}
        }
    }
    Ok(())
}
```

Every message carries the server-generated Unix timestamp in
`PanelEvent::timestamp_ms`. Ping/pong control frames are handled internally.
The SDK accepts at most 10 MiB per message, matching the hub's own outbound
limit, and rejects binary application frames because v3.13.0 sends JSON text
only.

3x-ui currently discards every client application frame and applies a 512-byte
read limit. Accordingly, the SDK intentionally exposes no arbitrary `send`
operation; only a standards-compliant close frame can be written.

## Complete message inventory

| Wire type | `PanelEventKind` | Payload semantics |
|---|---|---|
| `status` | `Status` | Complete `ServerStatus` snapshot every two seconds |
| `traffic` | `Traffic` | Partial Xray, TUIC, and remote-node live deltas |
| `inbounds` | `Inbounds` | Complete inbound-list replacement |
| `outbounds` | `Outbounds` | Complete outbound-traffic replacement |
| `nodes` | `Nodes` | Complete node-tree replacement |
| `notification` | `Notification` | Title, body, and typed severity |
| `xray_state` | `XrayState` | Xray `running`/`stop`/`error` transition |
| `client_stats` | `ClientStats` | Absolute client and inbound counters |
| `clients` | `Clients` | Reserved source constant with no v3.13.0 direct broadcaster |
| `invalidate` | `Invalidate` | Resource that must be refreshed over HTTP |

Unknown message names are preserved as `PanelEventKind::Unknown` with their
exact JSON payload, allowing applications to observe events added by newer
panels before upgrading the SDK. The reserved `clients` payload and unknown
payloads remain open-ended because v3.13.0 defines no stable structure for
them.

The tagged OpenAPI now describes all nine emitted events in the
`x-websocket-events` extension on `GET /ws`, with the correct
`{type,payload,time}` envelope and `xray_state` name. The SDK also preserves
the tenth, reserved `clients` constant. The source snapshot remains the
reference for hub limits and broadcaster semantics.

## Traffic and invalidation semantics

`TrafficUpdate` is deliberately partial. Local and remote-node jobs publish
independently:

- `traffics` contains local Xray deltas;
- `node_traffics` contains remote-node inbound deltas;
- `client_traffics` contains clients that moved bytes in the latest sample.
  Tagged TUIC and managed-node samples also carry `client_traffic_source`
  and `client_traffic_interval_ms` for rate calculations.
- online/active maps and last-online timestamps accompany both forms.

An absent optional delta list means that the other job produced this event.
For `node_traffics`, `Some(vec![])` is distinct from absence: it tells a
consumer to clear stale remote-node speeds. Counters in `ClientStatsUpdate`
are absolute. `snapshot == true` means `clients` replaces the complete
collection; `false` means it contains active rows only.

Large or structurally changed resources arrive as `Invalidate`. Re-fetch the
target through the typed HTTP API rather than treating invalidation as a data
payload. The current source emits `inbounds` and `clients` targets, while the
forward-compatible enum preserves any future target.

## Close and reconnect

`next_event` returns `Ok(None)` after a normal close frame and records its code
and reason in `close_info`. Abrupt transport/protocol failures are errors,
because one or more state-changing events may have been lost.

There is intentionally no hidden automatic reconnect and the server does not
replay missed events. After an unexpected end:

1. refresh the HTTP snapshots relevant to the application;
2. re-authenticate if the error is `Error::Unauthorized`;
3. call `EventStream::reconnect`.

Calling `reconnect` while the current socket is active is rejected. `close`
sends code 1000 with a fixed SDK reason and is idempotent after termination.

Notification text, Xray error details, opaque payloads, inbound credentials,
client UUID/subscription IDs, connection path, cookie jar, and socket internals
are summarized or redacted from `Debug`. Explicit fields remain available when
an application intentionally needs their contents.

## Status samples

The upgrade still requires a session cookie. Treat status payloads as samples.
For a fresh read with sample age, use `server().sample()`. Fleet telemetry and
online observation metadata are available from `nodes().overview()`.

A legacy node can report null activity. The existing `active_inbounds`
map omits GUIDs without usable data, as do the ordinary snapshot and
`clients().active_inbounds_by_guid()`. An explicit empty list is measured
inactivity. A NUL tag marks partial data. Use the split snapshot for the
distinction between a missing GUID and a confirmed legacy node.
