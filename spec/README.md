# Upstream API contracts

| Item | Pinned value |
| --- | --- |
| Repository | `MHSanaei/3x-ui` |
| Release | `v3.12.0` |
| Commit | `0ed4e0355cf1fe94a396d60cb637745a2ded28ec` |
| OpenAPI source | `docs/public/openapi.json` |
| OpenAPI SHA-256 | `5fb87c79381d1be03a3d8b0e85dceb32af03bec1a3c61ffadf0f728e8cc03fbd` |
| Documented HTTP operations | 224, including the WebSocket upgrade |
| GHCR image index | `sha256:5c7afa4188dcc2220b3f8a19993b0a8c8f9ff1804803259d3dad2595bc7c9ed5` |

`3x-ui-v3.12.0.openapi.json` is copied verbatim from the tagged source.
The per-domain inventories were checked against the tagged Go router groups.
The actual subscription controller adds four conditional GET and HEAD alias
operations for `/mihomo/{subid}` and `/clash-legacy/{subid}`. These aliases
require Clash and unoccupied alias paths. The index controller also serves
`/sponsors/logo/{name}`. Those five source routes are marked `openapi: false`.

The WebSocket snapshot covers the cookie-authenticated upgrade, optional Origin
validation, hub limits, ten declared names, and the sources of traffic deltas.
Nine names are used as direct messages. `clients` also appears as the target
of `invalidate`.

See the [migration guide](../docs/upgrading-3.12.0.md) for wire and behavior
changes and the [commit inventory](../docs/upstream-3.12.0-commits.md) for the
audited release partitions.

The authentication contract records the Go allowlists for all four token
scopes, session rotation, node mTLS precedence, and capability and envelope
headers. Scope restrictions are exercised against the tagged panel.
