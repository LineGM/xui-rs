# Authentication design

xui-rs supports API tokens, cookie sessions, and node mutual TLS for 3x-ui
v3.13.0.

## API tokens and node certificates

A verified bearer token skips CSRF. Its scope controls the routes it can use.

| Scope | Granted access |
| --- | --- |
| `Admin` | Panel API operations except the inbound move peer protocol, including MCP when enabled |
| `Monitor` | Server status, metric/history, version, and node history reads |
| `NodeSync` | Inbound synchronization, traffic snapshots and counters, selected client mutations, Xray restart, host list, and node topology |
| `NodeAdmin` | The node-sync operations plus `inbounds/summary`, a master-routing push and direct `server/updatePanel` and `setting/restartPanel` |

`ClientBuilder::node_tls_identity` loads a client chain and private key for
the node HTTPS API. Supply the panel server's private CA bundle as the second
argument when needed. The SDK keeps certificate-authenticated requests on
the configured endpoint by rejecting redirects. Upstream treats a verified
certificate as node-sync unless it also verifies a node-admin bearer token.
[3x-ui API authentication and scope allowlists](https://github.com/MHSanaei/3x-ui/blob/v3.13.0/internal/web/controller/api.go)

Invalid or disabled bearer tokens can produce HTTP 401. Missing credentials
and wrong base paths can also surface as HTTP 404. The NodeSync scope allows
client creation but does not permit reading the client back by email.

## Cookie sessions

The tagged panel rotates the signing key during installation of the release.
Log in again after rotation, including before opening WebSocket streams.

Cookie authentication follows the same sequence as the 3x-ui web client:

1. `GET /csrf-token` creates a pre-auth session and returns its CSRF token.
2. `POST /login` sends the token in `X-CSRF-Token` with the matching signed
   cookie from the shared jar.
3. Successful login replaces the session cookie and discards its CSRF token.
   The next unsafe request obtains a CSRF token tied to the authenticated
   cookie.
4. `POST /logout` expires the cookie. The next session request obtains a
   fresh token when needed.

The SDK does not parse `Max-Age`, copy a complete `Set-Cookie` value into the
`Cookie` request header, retain passwords, or perform hidden automatic login.
Those behaviours are both unnecessary with a cookie jar and surprising for
applications that control credential access.

Clones synchronize CSRF initialization and unsafe cookie requests.
On the first HTTP 403 from a CSRF-bearing request the dispatcher discards
its cached CSRF value, fetches a fresh token through the cookie jar and
retries once. It cannot identify the cause of the 403. Bearer panel
API calls and panel requests authenticated with node mTLS skip this recovery.
If the refresh fails, the dispatcher returns that error without resending the
write. A second 403 ends the operation. There is no exactly-once guarantee.

For the pinned v3.13.0 `bulkAdjust` route, the built-in CSRF, domain-validation,
and token-scope middleware reject requests before the mutation handler runs.
The handler reports service failures through API envelopes. A reverse proxy
or modified server may generate HTTP 403 after a mutation.
See the tagged [CSRF middleware](https://github.com/MHSanaei/3x-ui/blob/v3.13.0/internal/web/middleware/security.go),
[domain validator](https://github.com/MHSanaei/3x-ui/blob/v3.13.0/internal/web/middleware/domainValidator.go),
[API middleware registration](https://github.com/MHSanaei/3x-ui/blob/v3.13.0/internal/web/controller/api.go),
and [client controller](https://github.com/MHSanaei/3x-ui/blob/v3.13.0/internal/web/controller/client.go).

Transport errors, timeouts, HTTP 429 or 5xx, response-reading, decoding and
API-envelope failures do not trigger another SDK-dispatcher attempt. The outcome
can still be unknown. Follow the [bulk adjustment recovery guidance](clients.md#bulk-adjustment-retries-and-partial-results)
before repeating additive operations.

The jar is stored explicitly and shared by all cloned HTTP clients and
WebSocket handshakes. This is required because `/ws` accepts only an
authenticated session cookie; 3x-ui does not apply API-token authentication to
that route. Cookie selection still belongs entirely to `reqwest::cookie::Jar`,
including domain/path/secure/expiry rules. See [the event-stream guide](events.md).

## Upstream references

This design is based on the v3.13.0 implementations in:

- `internal/web/controller/index.go`
- `internal/web/controller/api.go`
- `internal/web/middleware/security.go`
- `internal/web/session/csrf.go`
- `internal/web/session/session.go`
- `internal/web/controller/websocket.go`

## Scoped operations

Consult the [contract map](panel-contract.md) and the tagged allowlist in
[the authentication fixture](../spec/3x-ui-v3.13.0.authentication-contract.json).
Node-sync also allows the catalog, guarded remarks, record-bound deletion,
replica retirement and depleted-session cutoff. A binding probe is a
conditional GET with `deleteBinding` and `X-3x-Master-Push: 1`. Node-admin
additionally permits the summary and master-routing push. Six peer operations
accept either node-sync or node-admin. Only node-admin can enroll a coordinator
with `POST /panel/api/inboundMovePeer/enroll`. With verified mTLS, supply
an explicit node-admin bearer token for enrollment. A browser session or
general admin token alone cannot authorize the peer protocol.

An authenticated GET probe of the stateless MCP endpoint returns HTTP 405
when enabled.
HTTP 404 is ambiguous. An incorrect path, a disabled endpoint or a bare
anonymous GET can each produce it. The SDK sends the XHR header
(`X-Requested-With: XMLHttpRequest`), so missing credentials normally
produce HTTP 401. Verify the setting with authenticated `settings().all()`
before reporting MCP as disabled.
