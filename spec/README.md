# Upstream API contracts

| Item | Pinned value |
| --- | --- |
| Repository | `MHSanaei/3x-ui` |
| Release | `v3.13.0` |
| Commit | `522ad1e4b1da642e3acb3c22af0e920b585ca5ce` |
| OpenAPI source | `docs/public/openapi.json` |
| OpenAPI SHA-256 | `aa5fe669d667ecb8a6f0433de58e62d8c9afe32ac8f5a92cafaf6ba777522bf1` |
| Documented HTTP operations | 268, including the WebSocket upgrade |
| GHCR image index | `sha256:d67f2c5eaf7e7fb137541cb747ff4879393558dc48c8d8746d085ea151c052b2` |

`3x-ui-v3.13.0.openapi.json` is copied verbatim from the tagged source.
The per-domain inventories were checked against the tagged Go router groups.
The actual subscription controller adds four conditional GET and HEAD alias
operations for `/mihomo/{subid}` and `/clash-legacy/{subid}`. These aliases
require Clash and unoccupied alias paths. The index controller also serves
`/sponsors/logo/{name}`. Those five source routes are marked `openapi: false`.

The WebSocket snapshot covers the cookie-authenticated upgrade, optional Origin
validation, hub limits, ten declared names, and the sources of traffic deltas.
Nine names are used as direct messages. `clients` also appears as the target
of `invalidate`.

[SHA256SUMS](SHA256SUMS) pins every JSON fixture. The
[release check](../scripts/check-release.py) compares the package version
with this table, verifies the files, and matches the union of controller
routes and the WebSocket upgrade to the tagged operation set.

The authentication contract records the Go allowlists for all four token
scopes, session rotation, node mTLS precedence, and capability and envelope
headers. Scope restrictions are exercised against the tagged panel.

## Contract notes

[Upstream PR #7522](https://github.com/MHSanaei/3x-ui/pull/7522) addresses
[issue #7520](https://github.com/MHSanaei/3x-ui/issues/7520). The tagged spec
uses boolean Incy detection, nullable external link and snapshot objects,
documents network history metrics, and marks sponsors as anonymous.

Some response schemas are deliberately broad. Consult the controllers for
peer move envelopes, replica outcomes and the audit cursor. A successful
write can return a null object. An authenticated MCP GET returns 405 when
enabled. A 404 can also hide the endpoint from bare anonymous callers.
Without credentials the SDK's XHR header triggers 401 instead. Check the
setting separately. The route does not open an event stream.

The ordinary admin scope excludes the seven peer operations listed in
`allPanelApiExcept`. The peer controller uses a separate authorization
check for node-sync and node-admin identities, including verified mTLS.
Node-sync permits six routes. Only node-admin permits all seven, including
`POST /panel/api/inboundMovePeer/enroll`. Verified mTLS alone grants node-sync.
