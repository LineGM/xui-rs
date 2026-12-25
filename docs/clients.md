# Client API

`Client::clients()` covers all 72 routes registered and documented by the
v3.13.0 client and group controllers.

| Area | SDK methods |
|---|---|
| Lookup | `list`, `list_paged`, `get`, `get_by_telegram_id`, `get_by_subscription_id`, `traffic` |
| Lifecycle | `create`, `patch`, `patch_on_inbounds`, `update`, `update_on_inbounds`, `delete_with_policy`, `delete` |
| Attachments | `attach`, `detach`, `bulk_attach`, `bulk_detach` |
| Links | `links`, `subscription_links`, `set_external_links` |
| Portability | `export`, `import`, `bulk_create` |
| Bulk maintenance | `bulk_adjust`, `bulk_enable`, `bulk_disable`, `bulk_delete` |
| Traffic, IPs, and devices | reset/update methods, IP/GUID maps, and HWID list/clear/delete |
| Groups | list/create/rename/delete/reset and bulk membership methods |

## Change only the fields you intend

Use `ClientPatch` for routine edits. Here the server keeps the existing
credentials, expiry, enabled state and attachments.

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

| Input | Meaning |
|---|---|
| `total_gb` (wire `totalGB`) | Bytes. 100 GiB is exactly 107374182400 bytes. Zero means unlimited. |
| `expiry_time` (wire `expiryTime`) | Positive Unix milliseconds, zero for no expiry, negative for a delay until first use. |
| `tg_id` (wire `tgId`) | A Telegram ID. Use `with_telegram_id(0)` to clear it. |
| Patch `None` | Omit the field. For the limits above, `Some(0)` explicitly removes the limit. |
| Patch `group: Some(String::new())` | Leave the group. `traffic_reset: Some(None)` sends JSON null for the independent reset policy. |

Both `ClientConfig` and `ClientPatch` accept positive whole GiB and days.
The helpers reject zero, negative values and overflow. Set zero directly
when unlimited is intentional. `try_with_expiry_days(30)` replaces the
expiry with the caller's current time, rounded up to a whole Unix
millisecond, plus 30 periods of 86,400,000 ms. It does not consult the
old expiry or local calendar. See [create_client](../examples/create_client.rs).

Use [renew_client](../examples/renew_client.rs) to extend a stored term.
For `add_days: 30`, v3.13.0 adds 2,592,000,000 to a positive timestamp
(even an expired one), subtracts that amount from a negative delay, and
skips unlimited expiry. Check whether a formerly expired client is now
active. Do not infer this from the adjustment count.

Use `client.clients().delete_with_policy(email, TrafficPolicy::Keep).await?`
to preserve the traffic row for recreation. `TrafficPolicy::Delete` removes
it. A failed deletion can leave some attachments already removed. Manual
disable or delete can also restart Xray if the panel is configured to do so.

## Creating on multiple inbounds

The [create recipe](../examples/create_client.rs) requires positive decimal
inbound IDs. It trims entries, rejects empty or invalid IDs and keeps the
first occurrence of each ID. Without `--apply` it sends no requests. With a
bearer token it sends one create. A successful `node_pending` response means
the panel saved the change. Wait for node synchronization.

The [tagged controller](https://github.com/MHSanaei/3x-ui/blob/v3.13.0/internal/web/controller/client.go#L265-L287)
can return a failure after committing a subset of attachments. A timeout or
lost response also leaves the outcome uncertain. Read `clients().get(email)`
and compare `ClientDetails.inbound_ids` as a set with the requested IDs.
All, some or none may be visible. A record can predate the attempt and a
delayed write can finish after the read.

A NodeSync token can create clients but lacks this lookup. Obtain a separate
authorized observation if access is denied. A failed read or a bare 404
does not establish absence. The tagged lookup wraps GORM's `record not found`
in an API error. Even this describes only the instant of the read. The
example exits with an error after a failed create and never retries, attaches
or deletes automatically.

## Full configurations and replacement updates

`ClientConfig` is the writable protocol model. `ClientConfig::new(email)`
creates an enabled client with unlimited quota and lets the server generate the
protocol credential appropriate for each target inbound. The writable fields
cover VMess/VLESS, Trojan, Shadowsocks, Hysteria, WireGuard, MTProto,
per-inbound allowed IPs and forwarded ports, HWID limits, and the expanded
v3.13.0 traffic-reset policy.

`ClientRecord` is the canonical database-backed response. The different types
are deliberate: for example, writable WireGuard `allowedIPs` is an array while
the record endpoint exposes the database's comma-separated string.

For a full `update`, fetch the current record, call `details.client.to_config()`,
edit that configuration and inspect the serialized fields before sending it.
A newly constructed configuration includes defaults that can overwrite
stored values. Both `patch_on_inbounds` and `update_on_inbounds` support an
attachment filter.

`update_on_inbounds` sends the v3.13.0 `inboundIds` query filter when only
selected attachments should have their settings JSON rewritten. Canonical
record fields such as group and enabled state remain global; an empty filter
has the server's ordinary unfiltered-update meaning.

On a selected attachment, omit `ClientPatch::flow` to preserve its value or
supply an empty string to clear it. Omit `forwarded_ports` to preserve the
setting and send an empty string to withdraw it. `KeepAlive::Seconds` and
`KeepAlive::Range` distinguish single values from checked AmneziaWG ranges.
Stored out-of-range scalars decode as `KeepAlive::LegacySeconds`. Preserve
usage and renewal counters with `ClientCreateRequest::traffic` on import.

## Server-side paging

`ClientPageRequest` models the complete implementation contract, including
fields missing from the OpenAPI parameter list:

- multiple status buckets, protocols, inbound IDs, and groups;
- expiry and used-traffic ranges;
- auto-renew, Telegram-ID, and comment presence filters;
- all nine actual sort keys and both sort directions.

The server defaults to page 1 with 25 rows and caps page size at 200. Summary
counters cover the full client table rather than only the selected page.

## Import, bulk operations, and groups

`export` returns `Vec<ClientCreateRequest>`. `import` performs the endpoint's
required double encoding automatically: the outer JSON has a `data` field whose
value is the JSON text of that array. Existing emails are reported as skipped,
not overwritten.

Bulk methods return typed counts and per-client skip reports. Attachment
results normalize Go's possible `null` slices into empty Rust vectors. Group
traffic reset moves the group's accounting baseline without changing the
underlying client counters.

Before replacing a client's external links, convert the rows from `get()`
with `ClientExternalLink::to_input()`. This keeps each saved enabled flag,
expiry time, and name prefix when calling `set_external_links()`.

### Bulk adjustment retries and partial results

In 3x-ui v3.13.0, `bulk_adjust` trims surrounding whitespace from emails,
discards empty entries, and removes exact duplicates within one request.
Deduplication is case-sensitive; it does not combine differently cased emails.
The SDK sends the supplied list unchanged. This request-local deduplication
does not make separate calls idempotent: repeating `add_days` or `add_bytes`
can apply the increment again. The endpoint provides no idempotency key.
These rules come from the tagged [bulk-adjust service](https://github.com/MHSanaei/3x-ui/blob/v3.13.0/internal/web/service/client_bulk.go)
and [email helpers](https://github.com/MHSanaei/3x-ui/blob/v3.13.0/internal/web/service/inbound_util.go).

An adjustment is not an atomic transaction across every client and attachment.
Inspect both `adjusted` and `skipped`, even after a successful response. A
`skipped` entry can describe one unapplied field while another field changed:
for example, a finite expiry can be extended while an unlimited quota stays
unchanged. The same client can therefore contribute to `adjusted` and appear
in `skipped`. An error also does not establish that all earlier work rolled
back; the [service performs several separate writes](https://github.com/MHSanaei/3x-ui/blob/v3.13.0/internal/web/service/client_bulk.go).

After a timeout, connection loss, unreadable response, or partial result:

1. Keep the original request and any pre-operation state needed to establish
   the intended final values. Do not replay the whole batch automatically.
2. Read affected clients with `clients().get(email)` and `clients().traffic(email)`;
   inspect attached inbound configurations when reconciling flow or attachment
   changes. Compare the observed state with the intended result.
3. Apply only confirmed outstanding changes. Coordinate with other writers
   while reconciling; a read followed by a correction does not provide an
   atomic compare-and-set. If the result remains ambiguous, resolve it before
   applying another additive adjustment.

For example, suppose a client's expiry is 1,800,000,000,000 and quota is
unlimited. Requesting both 30 days and 1 GiB can yield `adjusted: 1` and a
skip for unlimited quota. Read the record again. An expiry of
1,802,592,000,000 and `totalGB: 0` means the term already changed. Check the
traffic row and affected attachments, leave the unlimited quota intact and
do not replay the days. If the goal was a finite quota, confirm that policy
separately before sending an absolute `ClientPatch`.

The dispatcher only replays a CSRF-bearing cookie-session write after the
first HTTP 403, once and only after refreshing the token. It cannot tell
why the 403 occurred. Stock CSRF middleware runs before handlers, but a proxy
may respond after a write. There is no exactly-once guarantee. Bearer calls
skip recovery. Transport errors, timeouts, 429, 5xx, read and decode errors
and API-envelope failures do not trigger this replay. See the
[authentication guide](authentication.md).

## Subscription links and remaining quota

Use the subscription ID for `get_by_subscription_id` and `subscription_links`.
Use an email for `links`. The [link count recipe](../examples/subscription_links.rs)
stops on multiple owners and reports zero for an empty list. The tagged
controller can return an API error for a missing ID. Treat it as a failed
lookup rather than assuming every API error means zero matches.

The [traffic recipe](../examples/remaining_traffic.rs) uses the shared
`traffic(email)` row's `total`, `up` and `down` for the open period. It clamps
overspend to zero. Historical totals from `usage_history` include closed
windows and must not be subtracted from the current allowance.

## HWID devices

`hwid_devices`, `clear_hwid_devices`, and `delete_hwid_device` expose the
v3.13.0 device-limit controller. Returned hardware identifiers are redacted
from `Debug`; the explicit field remains available for administration.

## Paths and secrets

All user-controlled emails, subscription IDs, and group names are percent
encoded as single path segments. A slash inside an identifier therefore cannot
change the requested route or escape a custom panel base path.

Protocol IDs, passwords, Hysteria auth, WireGuard private/pre-shared keys,
MTProto secrets, subscription IDs, advertisement tags, and external-link URLs
are redacted from `Debug`. They remain explicitly accessible and serializable
when an application intentionally needs to update or export them.

## Happ and bulk adjustment

`happ_link(id)` generates a local encrypted Happ subscription link.
`BulkAdjustRequest` accepts `limit_hwid` (`None` preserves; `Some(0)` disables)
and `ad_tag` (empty preserves; `none` clears). Registered devices include a
short `fingerprint`. `ClientConfig::keep_alive` uses `Option<KeepAlive>`.
On update, `None` preserves the stored value and `Some(KeepAlive::Seconds(0))`
disables keepalive. `KeepAlive::Range` sets a randomized interval for AmneziaWG.
An out-of-range stored number is exposed as `KeepAlive::LegacySeconds` and
preserved when serializing records or `export()` results. `ClientRecord::to_config()`
omits it from replacement payloads. Before importing a saved export or
explicitly writing a keepalive, omit the legacy interval or choose a supported one.

For `wg_device_limit`, omission and zero both preserve the stored limit on
WireGuard and AmneziaWG updates. Send a supported positive limit to change it.

## Selection jobs, history and device management

`attach_candidates` exposes the picker's paging and freeze controls. Pass its
token and original filters to `AttachSelection::AllMatching` to schedule a
bulk attachment, or use `AttachSelection::Explicit` with database IDs.
For a frozen response, `eligible` is the selection count. `items`, `total`,
and `groups` describe ordinary pages. Poll `bulk_attach_status` until the job
finishes and check `AttachJobStatus::error`, including for stale frozen
selections. The panel retains completed jobs for a limited time and accepts
one selection job at a time.

`get_by_subscription_id` returns every match. `usage_history` returns lifetime,
current, and per-node counters plus recent settings changes. A renewal
preview takes the panel's calendar day values, with weekdays numbered Monday
through Sunday as 1–7.

Use `wireguard_devices` and its mutation methods to edit the peers sharing a
client's quota and lifecycle. Each response groups devices by inbound, since a
device can have different assigned addresses on different inbounds.
Device writes take an `email` query parameter. Results include the primary
peer and the device limit.
`set_hwid_blocked` changes the state of a subscription device registration.

Use `bulk_append_external_links` for the external-link variant of bulk
adjustment. The controller rejects requests combining link appends with
expiry, quota, flow, or HWID adjustments.

## Selection and reconciliation

Use `create_detailed`, `patch_detailed` and `update_detailed` when propagation
matters. A successful null object acknowledges the panel request without
confirming any remote result. Inspect `node_pending`, each `node_results` entry,
`delete_outcome` and `delete_pending_reason`. The convenience status remains
`Copy`. A timeout or failed response can follow a local write. Read back the
record before taking further action. A read may itself require broader access.

For `bulk_adjust_detailed`, compare `local.adjusted` with both `local.skipped`
and `skipped_count`. A shortened error list is only a sample. An adjusted row
can also be skipped for another field. The renewal example checks identity,
attachments, quota and expiry even after partial success.

`bulk_detach` takes emails and returns lists. For selection mode, inspect
`detach_candidates`, call `freeze_detach` for one inbound and review membership
with that scope token. Send `start_bulk_detach` once with a request ID and
explicit IDs or `AllMatching` with exclusions. Save the job ID and call
`bulk_detach_status` until the job stops. Check error, result, counters and
pending propagation. The detach history window is 15 minutes. A stale selection
requires another review. An expired job provides no proof of rollback.

Use `group_client_page` to freeze group membership. Keep the same search and
token when applying exclusions. TSV exports include sensitive emails and
links. `lookup_sub_links` accepts emails and returns subscription identities.
An error is distinct from an empty successful list. Follow the exclusive
`next_cursor` while the unattached audit reports more pages.

Ordinary POST deletion accepts `TrafficPolicy`. For a node push, first use
`delete_binding` and keep the original identity and record ID for
`delete_bound` (DELETE). Never substitute a fresh record on retry.
`retire_replica` verifies master ownership separately. Review conflicts and
pending reasons before any follow-up.

Supply a nonzero lowercase UUID as the detach request ID. The panel retains
at most eight detach scopes, so a token can expire before its time limit.
For `adjust_group` or `delete_group_members`, freeze an unfiltered remove
selection. Keep the token and group together and leave email targets empty.
Detailed writes can return `Error::ClientWrite` with partial progress.
The corresponding local-result methods keep `Error::Api`. Reconcile both
through [`ErrorKind::Api`](errors.md#reconciling-rejected-client-writes).

A receiver supporting bound deletion refuses a master push marked
`legacyOnly=1`. Never fall back to an unconditional deletion after a
rejected binding.
