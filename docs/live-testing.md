# Live 3x-ui testing

The ordinary test suite is deterministic and uses protocol-level local test
servers. Before release, the SDK is also exercised against the official 3x-ui
v3.13.0 container:

```console
scripts/live-test.sh
```

The harness pulls the official multi-architecture image by immutable digest,
verifies the reported panel version, initializes a fresh SQLite database, and
publishes the panel only on a random loopback port. The container has no
Linux capabilities, cannot gain privileges, and has CPU, memory, and process
limits. Fail2ban is disabled because the disposable panel is not exposed to the
network.

Both the container and its uniquely named Docker volume are removed by an exit
trap, including after a test failure or interrupt. Container logs are printed
on failure. Do not store anything valuable in a resource carrying the
`io.xui-rs.live-test=true` label.

## What the harness proves

The ignored `tests/live.rs` target checks:

- the real CSRF, username/password login, shared HTTP/WebSocket cookie, logout,
  and post-logout rejection lifecycle;
- settings, server status, runtime OpenAPI, full/slim inbound lists, and an
  authenticated WebSocket handshake plus a decoded status event and timestamp;
- preservation of nonzero traffic alert thresholds, inbound order and manual
  HWID import across a page size change through the base settings API,
  followed by restoration of the original settings
- API-token creation, bearer authentication, listing, disabling (HTTP 401),
  re-enabling, and deletion;
- a disabled VLESS inbound create/read/update/list/options/reset/delete round
  trip, including negative subscription ordering indices;
- fractional balancer weights through create/update/list/delete and geodata
  presets from Xray settings, with best-effort cleanup before container removal;
- rotated CSRF, monitor and node-scope restrictions, and MCP discovery and tool calls;
- revision-aware node snapshots, compressed node requests, subscription-ID
  lookup, partial client edits, bulk external link append, and renewal previews;
- WireGuard device creation, editing, and deletion.

Mutation tests refuse to start unless `XUI_LIVE_ALLOW_MUTATION=1` is set. The
script supplies this only for its disposable panel.

## Testing another disposable panel

Read-only and cookie/WebSocket checks can be run directly when the target is
exactly 3x-ui v3.13.0 and the account does not require 2FA:

```console
export XUI_LIVE_BASE_URL=https://panel.example.com/secret/
export XUI_LIVE_USERNAME=integration-user
export XUI_LIVE_PASSWORD=replace-me
export XUI_LIVE_EXPECTED_VERSION=3.13.0
cargo test --locked --test live live_cookie_http_and_websocket_smoke \
  -- --ignored --nocapture
```

Only enable the mutation tests for a disposable panel. It creates and deletes
real database rows:

```console
XUI_LIVE_ALLOW_MUTATION=1 cargo test --locked --test live \
  -- --ignored --test-threads=1 --nocapture
```

The reusable **3x-ui live** GitHub Actions workflow runs the complete container
harness on every CI push/PR and as a release gate, as well as manually and every
Monday. It retains the harness log as a workflow artifact, including on failure.
A normal `cargo test` compiles the live target but keeps the live tests ignored.

## Troubleshooting

Docker, curl, and the pinned Rust toolchain must be available. Docker must be
able to pull from GitHub Container Registry and bind a loopback port. On
failure, inspect the emitted panel log before the trap removes the container;
the harness never prints its generated password or API token.

## Required check names

The reusable job is named `3x-ui integration`. The harness prints the
verified panel version before running the live tests and pins the image by
digest. If branch rules still require the previous versioned check, the
repository owner should select `Real 3x-ui compatibility / 3x-ui integration`
after its first successful PR run. The release caller is named
`Verify against isolated 3x-ui`. Check any external merge rules that match
the old display names.
