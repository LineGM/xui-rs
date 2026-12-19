# Cargo features

The default build includes all three additive features. The HTTP core works
without defaults. Pin the version that matches the target panel.

```toml
[dependencies]
xui-rs = { version = "=3.12.0", default-features = false }
```

To receive events through an explicit proxy, select both features.

```toml
[dependencies]
xui-rs = { version = "=3.12.0", default-features = false, features = ["events", "proxy"] }
```

| Feature | Public surface | Transport |
| --- | --- | --- |
| HTTP core | Panel and subscription APIs, client and inbound models, cookie/CSRF, bearer, node mTLS, limits and typed HTTP errors | reqwest with rustls, HTTP/2, cookies, forms, JSON, multipart and query encoding |
| `events` | `Client::events`, event models, stream and WebSocket errors | Tokio network, I/O and time, futures utilities, rustls roots and tokio-tungstenite handshake over an open socket |
| `proxy` | Explicit panel and subscription proxy builders, `ProxyConfig`, `ProxyScheme` and `ProxyError` | reqwest SOCKS support and typed SOCKS errors. With events, HTTP(S) CONNECT and SOCKS tunnels follow the same route. |
| `node-zstd` | `NodeConfigEncoding::Zstd` | Zstandard encoding for eligible pushes of at least 1 KiB |

System proxy discovery is disabled in every build. Without `proxy`, requests
connect directly. Without `node-zstd`, `NodeCapability::Zstd` still reports the
peer's capabilities. `NodeConfigEncoding::Identity` retains the SHA-256,
size checks and master headers. Selecting compression requires the feature.
Xray `WebSocketSettings` edits are JSON model operations available in the core.

Cargo unifies features requested by all users of a package. A second dependency
can re-enable defaults. The CONNECT parser and TLS adapter are already in the
WebSocket transport graph and are declared explicitly for tunnel code.
`tokio-socks` belongs to `proxy` because its error is part of `ProxyError`,
including builds without events. The multi-panel example uses a separate
dev dependency on futures utilities.

## Inspect the graph

```console
cargo tree --locked -p xui-rs -e normal,build,features
cargo tree --locked -p xui-rs -e normal,build --no-default-features
python3 scripts/dependency-graph.py
```

CI checks all eight subsets on Linux, plus normal defaults and
`--all-features`. It checks full and minimal imports on Linux, macOS and
Windows. Separate downstream projects depend only on xui-rs. The Quick Start
also runs with Tokio and a loopback fixture. The archive gate checks both
library configurations from the unpacked crate.

Graph counts use a single Linux target and each revision's lockfile. They
exclude the root and dev edges. A package reached by both normal and build
edges counts once in the normal set. Only-build packages are reported
separately. Feature counts are unique package ID and feature pairs. These
counts measure dependency selection only.
