<div align="center">

# xui-rs

**A modern, typed async Rust SDK for 3x-ui**

[![CI](https://github.com/LineGM/xui-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/LineGM/xui-rs/actions/workflows/ci.yml)
[![3x-ui live](https://github.com/LineGM/xui-rs/actions/workflows/live.yml/badge.svg)](https://github.com/LineGM/xui-rs/actions/workflows/live.yml)
[![Coverage](https://coveralls.io/repos/github/LineGM/xui-rs/badge.svg?branch=main)](https://coveralls.io/github/LineGM/xui-rs?branch=main)
[![crates.io](https://img.shields.io/crates/v/xui-rs.svg)](https://crates.io/crates/xui-rs)
[![docs.rs](https://docs.rs/xui-rs/badge.svg)](https://docs.rs/xui-rs)
[![MSRV](https://img.shields.io/badge/MSRV-1.88.0-dea584.svg)](https://www.rust-lang.org)
[![3x-ui](https://img.shields.io/badge/3x--ui-v3.13.0-0ea5e9.svg)](https://github.com/MHSanaei/3x-ui/releases/tag/v3.13.0)
[![License](https://img.shields.io/badge/license-Unlicense-blue.svg)](LICENSE)

</div>

[Русское руководство](README.ru.md) · [API reference](https://docs.rs/xui-rs)

## Installation

Use Rust 1.88.0 or newer. The SDK version **3.13.0** matches the supported
[3x-ui v3.13.0](https://github.com/MHSanaei/3x-ui/releases/tag/v3.13.0) tag.
Pin the dependency exactly for reproducible builds. In an existing project,
run `cargo add xui-rs@=3.13.0`.

## Quick Start

Create a binary with `cargo new xui-status` and `cd xui-status`. Replace the
empty dependencies section in `Cargo.toml` with this one.

```toml
[dependencies]
xui-rs = "=3.13.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Save this as `src/main.rs`. A **Monitor** token is sufficient for server status.
Keep the panel's full base path in the URL. The example prints only CPU usage
or an error category.

```rust
use xui_rs::Client;

fn required(name: &str) -> Result<String, String> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("Set {name} to a non-empty value"))
}

#[tokio::main]
async fn main() -> Result<(), String> {
    let url = required("XUI_URL")?;
    let token = required("XUI_API_TOKEN")?;
    let client = Client::builder(url)
        .and_then(|builder| builder.bearer_token(token).build())
        .map_err(|error| error.kind().to_string())?;
    let status = client
        .server()
        .status()
        .await
        .map_err(|error| error.kind().to_string())?;
    println!("Panel reachable. CPU {:.1}%", status.cpu);
    Ok(())
}
```

Set both variables in the same shell and run `cargo run`. Replace these
placeholders privately. Avoid saving real credentials in shell history.

**Bash**

```bash
export XUI_URL='https://panel.example.com/my/panel/'
export XUI_API_TOKEN='replace-with-monitor-token'
```

**PowerShell**

```powershell
$env:XUI_URL = 'https://panel.example.com/my/panel/'
$env:XUI_API_TOKEN = 'replace-with-monitor-token'
```

Expect a line such as `Panel reachable. CPU 4.2%`. For `unauthorized` or
`forbidden`, check the token and [scope](docs/authentication.md). For
`http_status`, check the base path.

## Recipes

From this repository run `cargo run --example api_token` or choose a recipe
below. The examples use `XUI_URL` first and accept the legacy `XUI_PANEL_URL`
only when `XUI_URL` is absent. A blank primary variable is an error. The
standalone Quick Start above uses only the two names shown. The SDK and
examples do not load `.env` automatically. [.env.example](.env.example) lists
placeholders for local configuration. Keep any local `.env` out of Git.

| Run with `cargo run --example` | Inputs beyond panel URL and token | Result |
|---|---|---|
| [create_client](examples/create_client.rs) | `XUI_CLIENT_EMAIL`, `XUI_INBOUND_IDS=7,9` | Plan 100 GiB for 30 days and check for pending node sync |
| [renew_client](examples/renew_client.rs) | `XUI_CLIENT_EMAIL` | Extend a stored term by 30 days and reconcile the result |
| [subscription_links](examples/subscription_links.rs) | `XUI_SUB_ID` | Count links for a unique subscription ID |
| [remaining_traffic](examples/remaining_traffic.rs) | `XUI_CLIENT_EMAIL` | Report remaining bytes or unlimited traffic |
| [panel_status](examples/panel_status.rs) | `XUI_PANEL_COUNT=2`, `XUI_URL_2`, `XUI_API_TOKEN_2` | Check independent panels, three at a time with a five-second deadline each |

Use a Monitor token per independent panel for status. Use an Admin token
for the client recipes that read client records or adjust expiry. The create
route also accepts NodeSync, which cannot read client details. Review targets before
adding `-- --apply` to **create_client** or **renew_client**. Without this
flag neither writes. A pending node means the panel already committed the
change. A failed create can still attach some inbounds. [Check current
attachments](docs/clients.md#creating-on-multiple-inbounds) before taking
further action. For nodes managed by one panel use
[`client.nodes()`](docs/nodes.md).

## Edit a client

Prefer `ClientPatch` for individual changes. A full `update` sends every
serialized field, including defaults. Start a replacement from the fetched
record's `to_config()`. For deletion choose `TrafficPolicy::Keep` or
`TrafficPolicy::Delete` explicitly with `delete_with_policy`.

```rust
use xui_rs::{Client, ClientPatch};

async fn set_quota(client: &Client, email: &str) -> xui_rs::Result<()> {
    let patch = ClientPatch::default().try_with_quota_gib(100)?;
    let status = client.clients().patch(email, &patch).await?;
    if status.node_pending {
        println!("Saved. Waiting for node synchronization.");
    }
    Ok(())
}
```

The dispatcher treats the first HTTP 403 on a CSRF-bearing cookie-session
write as a reason to clear and refresh CSRF and replay once if refresh
succeeds. It cannot tell why the request was forbidden. Stock CSRF middleware
runs before handlers, but a proxy could return 403 after a write. There is
no exactly-once guarantee. Bearer API calls skip this recovery. Transport
errors, timeouts, 429, 5xx, body read or decode failures and API-envelope
errors do not cause dispatcher retries. [Reconcile additive changes](docs/clients.md#bulk-adjustment-retries-and-partial-results)
before trying again.

## Guides

- [Authentication](docs/authentication.md), [errors and retries](docs/errors.md),
  [transport limits and tracing](docs/transport.md), [proxies](docs/proxies.md)
- [Clients and traffic](docs/clients.md), [inbounds and Xray JSON](docs/inbounds.md),
  [server and Xray](docs/server.md), [settings](docs/settings.md)
- [Hosts](docs/hosts.md), [subscriptions and panel metadata](docs/subscriptions.md),
  [nodes](docs/nodes.md), [cookie-authenticated WebSocket events](docs/events.md)
- [More examples](examples), including [MCP discovery](examples/mcp.rs) and
  [node mTLS](examples/node_mtls.rs). The API also includes
  `subscription_balancers()` and `reality_watch()`.

## Cargo features

Defaults include `events`, `proxy` and `node-zstd`. With `default-features = false`
you get the panel and subscription HTTP APIs, cookie sessions, bearer auth,
mTLS and uncompressed node pushes. Enable each optional stack you use.
See [Cargo features](docs/cargo-features.md) for exact dependency examples.

## Development

See [contributing](CONTRIBUTING.md), [API stability](docs/api-stability.md),
[Cargo features](docs/cargo-features.md), [disposable live tests](docs/live-testing.md),
[the pinned contracts](spec/README.md), [security reporting](SECURITY.md)
and [release procedure](docs/releasing.md).

## License

Released into the public domain under the [Unlicense](LICENSE).

## Panel workflows

See the [contract map](docs/panel-contract.md) for per-operation references.
Use [detailed client writes](docs/clients.md) to reconcile partial results,
[inbound previews](docs/inbounds.md) before moves, and [node snapshots](docs/nodes.md)
to fetch topology changes separately from traffic. The operator and node
interfaces have different authorization requirements.

When [saving panel settings](docs/settings.md), `settings().update()` reads
the current traffic alerts, inbound order and manual HWID import preference
before writing. Use `all_detailed()` and `update_detailed()` to edit them.
