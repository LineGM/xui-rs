# Cargo features and 3.x compatibility

## Current build

All 3.x consumers get the same SDK API, including users who previously
specified `default-features = false`. There are no SDK feature switches.
The [Cargo feature model](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification)
combines features requested by dependants. A subtractive `lite` feature
would change other callers' behavior. Moving existing functionality into
default features would remove it from existing no-default consumers.

The MSRV job runs [check-consumer.py](../scripts/check-consumer.py).
It compares locked Linux feature trees with default, no-default and all
features and checks the README program with both dependency declarations.
The consumer lives outside the SDK and cannot use its dev-dependencies.
Reproduce the tree inspection with the following commands.

```console
cargo tree --locked -e normal,build,features --format '{p} [{f}]'
cargo tree --locked -e normal,build,features --no-default-features
cargo tree --locked -e normal,build,features --all-features
cargo tree --locked -e features -i reqwest
cargo tree --locked -e features -i tokio-rustls
```

| Capability | Dependency boundary in this checkout |
|---|---|
| Panel and subscription HTTP | Both use reqwest. `reqwest/socks` enables SOCKS support for explicit proxies. Its lockfile entry does not depend on `tokio-socks`. |
| Node mTLS | `ClientBuilder::node_tls_identity` uses reqwest identities and rustls PEM parsing. HTTP also reaches rustls and tokio-rustls through the TLS stack. Keep certificate verification, custom roots and redirect restrictions. |
| Events | `events/stream.rs` uses futures-util, tokio-tungstenite and TLS with native roots. `Error::WebSocket` publicly exposes a Tungstenite source. |
| Event proxy tunnels | HTTP CONNECT uses httparse, HTTPS proxy connections use tokio-rustls, SOCKS uses tokio-socks. The latter is also exposed by `ProxyError::Socks5`. |
| Node envelopes | `nodes/wire.rs` always hashes the JSON for master pushes. `NodeConfigEncoding::Zstd` compresses eligible bodies from 1024 bytes with zstd, zstd-safe and zstd-sys. Identity and small bodies retain the current wire format. |

Removing a direct edge may leave the crate in the graph. In particular,
HTTP still uses TLS and can bring in futures-util and httparse transitively.
The lockfile contains packages for other targets and test dependencies.
No build-time or binary-size savings are claimed for 3.x.

## Proposed next major version

This is a manifest sketch for the next major version only. Keep other
dependencies unchanged, including rustls for mTLS. Replace the corresponding
dependency entries and move SOCKS activation out of reqwest's base list.

```toml
[features]
default = ["events", "proxy", "node-zstd"]
events = ["dep:futures-util", "dep:tokio-tungstenite", "dep:rustls-native-certs", "dep:tokio-rustls"]
proxy = ["reqwest/socks", "dep:httparse", "dep:tokio-socks"]
node-zstd = ["dep:zstd"]

[dependencies]
reqwest = { version = "0.13.5", features = ["cookies", "form", "json", "multipart", "query"] }
futures-util = { version = "0.3.34", optional = true }
tokio-tungstenite = { version = "0.30.0", optional = true, default-features = false, features = ["connect", "rustls-tls-native-roots"] }
rustls-native-certs = { version = "0.8.5", optional = true }
tokio-rustls = { version = "0.26.6", optional = true }
httparse = { version = "1.10.1", optional = true }
tokio-socks = { version = "0.5.3", optional = true }
zstd = { version = "0.14.5", optional = true, default-features = false }
```

- Gate the events module, accessor, re-exports, stream-only client state,
  typed error sources and related matches with `events`. Keep HTTP cookie
  login and mTLS independent. Keep stable error labels where possible.
- Gate proxy configuration, both HTTP builders and proxy errors with
  `proxy`. Compile tunnels only with both `proxy` and `events`. This simple
  grouping pays for tokio-socks in proxy-only consumers. It keeps one
  configuration for every enabled transport. Never accept a proxy that
  an enabled transport bypasses.
- Gate the Zstd encoding choice and compressor with `node-zstd`. Continue
  decoding capability advertisements even in the minimal build. Keep
  identity mode, the hash, body limits and the master-push headers in core.
  A consumer explicitly requesting a missing encoding must fail to compile.
- Set required features for relevant examples and integration targets.
  Give the multi-panel example its own dev edge for futures-util if needed.
  Keep core fixtures runnable on the minimum build.

## Migration and CI

A 3.x user upgrading with defaults keeps all three capabilities. Users
with defaults disabled must explicitly enable the capabilities they use
before upgrading. Document changed error variants and imports in the major
migration guide and review separate minimal and complete API baselines.

| Next-major configuration | Verification |
|---|---|
| Default and all | Existing cross-platform tests, package, docs, full API, coverage and live suite |
| No defaults | MSRV, external status program, HTTP, cookies, mTLS and identity node pushes |
| Each feature alone | Feature-specific fixtures and downstream imports |
| Each pair | Shared configuration, especially HTTP and WebSocket proxy routing together |

Replace the 3.x equality assertion with per-combination tree checks. Compare
unique normal/build packages and activated features on the same target with
the same toolchain and lockfile. Verify the minimal graph drops Tungstenite,
tokio-socks and zstd-sys or identify the remaining dependency paths. Measure
clean build time and binary size separately before making performance claims.
