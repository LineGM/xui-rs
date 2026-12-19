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

[SHA256SUMS](SHA256SUMS) pins every JSON fixture. The
[release check](../scripts/check-release.py) compares the package version
with this table, verifies the files, and matches the union of controller
routes and the WebSocket upgrade to the tagged operation set.

The authentication contract records the Go allowlists for all four token
scopes, session rotation, node mTLS precedence, and capability and envelope
headers. Scope restrictions are exercised against the tagged panel.

## OpenAPI discrepancies in 3x-ui v3.12.0

The OpenAPI snapshot preserves the tagged bytes and SHA-256. The SDK follows
the tagged implementation for the discrepancies reported upstream in
[3x-ui issue #7520](https://github.com/MHSanaei/3x-ui/issues/7520).

- `AllSetting.subIncyAppAutoDetect` and `AllSettingView.subIncyAppAutoDetect`
  are booleans. When enabled, the panel uses the request's user agent to detect
  Incy and apply its headers. The empty-string omission rule applies to the
  individual string directives.
- `BulkAdjustResult.externalLinks` and `NodeTrafficSnapshotV1.structure` are
  optional object fields. The Go responses omit them when inapplicable. The
  SDK also accepts explicit `null`. In OpenAPI 3.0, `nullable` beside `allOf`
  without a local `type` does not permit null. An `anyOf` with the existing
  reference and a separate null-only branch expresses both alternatives.
- The node history route accepts `cpu`, `mem`, `netUp`, and `netDown`.
  The tagged metric description lists only the first two.
- `GET /sponsors` is anonymous. Its operation has no `security: []` override
  in the tagged OpenAPI, so a client generator may incorrectly inherit the
  global bearer and cookie authentication requirements.
