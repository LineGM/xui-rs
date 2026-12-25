# Panel and Xray settings APIs

3x-ui v3.13.0 splits this surface between `SettingController` and
`XraySettingController`. `Client::settings()` covers the 17 panel-settings,
credential, notification, and API-token routes. `Client::xray_settings()`
covers all 33 Xray settings and integration routes. All 50 operations are
documented by the tagged OpenAPI and independently pinned from the Go routers.

## Full-replacement panel settings

The update endpoint replaces the complete `AllSetting` record. The SDK models
that contract as `PanelSettings`, organized into web, display, Telegram, SMTP,
security, subscription, and LDAP groups. Serde flattens the groups back to the
exact lower-camel 3x-ui body, including acronym spellings such as
`trustedProxyCIDRs`, `tgBotAPIServer`, `subURI`, and `ldapDefaultTotalGB`.

Fetch `settings().all_detailed()` before editing an existing deployment.
Pass the returned options back with the replacement. Supplying all four
options lets `update_detailed()` send the replacement without another read.

```rust
use xui_rs::{Client, PanelSettingsUpdate};
async fn example(client: &Client) -> xui_rs::Result<()> {
    let current = client.settings().all_detailed().await?;
    let mut update = PanelSettingsUpdate::new(current.view.settings);
    update.settings.display.page_size = 100;
    client.settings().update_detailed(&update, &current.options).await?;
    Ok(())
}
```

Existing callers can keep using `all()` and `update()`. The base view lacks
`clientTrafficAlertMB`, `clientTrafficAlertMinutes`, `inboundListOrder` and
`subHwidManualImportOnPage`. Before writing, `update()` reads these values
from `POST /panel/api/setting/all`. A partial `PanelOptions` triggers the same
read in `update_detailed()`. Only absent options inherit the current values.
An explicit zero can disable traffic alerts. Explicit false and empty strings
also reach the panel. If the read fails or a needed value is missing or null,
the SDK returns an error without sending `setting/update`.

The read and replacement are serialized across clones of one client. Other
clients can still write between requests. Coordinate writers and always
start from current base settings. The SDK cannot recover preferences that
were already reset. Check them against your intended configuration.

3x-ui redacts stored Telegram, SMTP, LDAP, and 2FA secrets on reads. A blank
secret in an update means “preserve the stored value”; the three `clear_*`
flags explicitly erase Telegram, SMTP, or LDAP credentials. Disabling 2FA may
also require `two_factor_code`. Secret-bearing settings and requests have
redacted `Debug` implementations.

## API tokens and notification tests

`api_tokens()` returns `ApiTokenMetadata`, which cannot contain plaintext
tokens. `create_api_token()` accepts `ApiTokenCreateRequest` with a typed
admin, monitor, node-sync, or node-admin scope and optional expiry, then returns
`CreatedApiToken`; copy its token to secure storage immediately because the
panel shows it only once. Delete and enable operations require the expected
scope, matching v3.13.0's confused-deputy protection. `Debug` never prints the
token.

SMTP testing is an intentional exception to the normal 3x-ui envelope: an
authentication or connection failure is HTTP 200 with `success: false`,
`stage`, and `msg`. `test_smtp()` therefore returns `Ok(SmtpTestResult)` for a
completed unsuccessful probe so callers retain the stage. Transport,
authentication, HTTP, and decoding failures still return `Err`.

## Xray settings and nested JSON

The `/panel/api/xray/` endpoint JSON-encodes its object into a string inside the
normal response envelope. `xray_settings().settings()` removes that historical
double encoding and returns `XraySettingsSnapshot`. Likewise, `update()` takes
an `XrayConfig` and serializes the form field automatically.

The SDK keeps Xray documents open-ended because valid fields follow the
installed xray-core rather than only the panel release. Explicit access remains
available through `XrayConfig::as_value`; `Debug` is redacted. WARP and NordVPN
actions return `SensitivePayload`, whose raw string and optional parsed JSON are
available explicitly without appearing in logs.

The typed PIA integration covers country, region, and server discovery,
registration, persisted account state, deletion, and key creation.
To renew 24-hour PIA tokens automatically, enable `NODE_TOKEN_ENCRYPTION`
on the panel and call `register_pia_with_renewal` with `auto_renew = true`.
The panel needs encryption to store the password and rejects the opt-in
when encryption is disabled.

Private keys and credentials remain redacted. Geodata file, category, entry,
pagination, and token-validation responses are also fully typed.

## Tests, routing, and remote outbounds

Outbound probes accept `serde_json::Value` documents and automatically encode
the nested JSON form fields. `OutboundTestMode` restricts mode selection to the
three source-supported behaviours. Balancer status, override, and route tests
have typed requests and results.

Remote outbound subscriptions use full-replacement input. `url`, cached
outbounds, parsed previews, and refresh results are redacted from `Debug`
because subscription URLs and Xray outbound documents commonly contain access
tokens, passwords, or private keys. Both the normal HTTP DELETE endpoint and
the source-defined POST compatibility alias are exposed.

## Notifications and Happ settings

The request types cover all persisted fields. `PanelSettings::discord` carries the
Discord bot configuration and `subscriptions.happ` carries Happ application
settings. Blank Discord tokens preserve stored credentials; clearing one
requires `PanelSettingsUpdate::clear_discord_bot_token`. `test_discord` is an
explicit operation that asks the panel to send a notification.

Outbound subscription create/update inputs include `user_agent`; use
`parse_outbound_subscription_with_user_agent` for previews with the same header.
Xray settings snapshots include typed `geodata_sources` presets.

## 3.13.0 settings

The extended view and update cover all 207 persisted settings. WeChat webhook URLs
and tokens are redacted in browser views and debug formatting. Their explicit
clear flags follow the same update pattern as the Telegram, LDAP, and SMTP
fields. `telegram_bot_capabilities` reads the running bot's inline-mode and
group-privacy status.

`register_warp_masque` enrolls a separate MASQUE device and decodes the JSON
registration returned inside the panel's string response.

## Deployment checks

`restart_panel()` returns the current and next listener port and TLS mode.
Reconnect using the effective settings. For Xray v26.11.9, check geodata
schedules and private-range outbound destinations before applying a document.
Validation failure can leave the prior configuration running with a nonempty
status error. A private-target diagnostic is exposed as `ErrorKind::PrivateTarget`.
See the [panel release notes](https://github.com/MHSanaei/3x-ui/releases/tag/v3.13.0).

## Routing and runtime diagnostics

The Xray settings endpoint wraps JSON in a string.
Edit the retained template and preserve unknown fields, including direct address
fields in outbound settings. Runtime subscription outbounds stay separate.
`parse_outbound_link` returns the outbound object and accepts an explicit
proxy-import choice. Keep links, OpenVPN profiles and parsed documents private.

Check `openvpn_preflight` findings and truncation before use. The experimental
feature may be disabled. Read `openvpn_status` by tag. Only an explicit
`reconnect_openvpn` request restarts a connection. Balancer observatory
configuration is encoded once as JSON in the form field. Supply it explicitly
when replacing a balancer.
