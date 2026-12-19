# Changelog

## [3.12.0] - 2026-12-19

xui-rs 3.12.0 is a typed async Rust SDK for
[3x-ui v3.12.0](https://github.com/MHSanaei/3x-ui/releases/tag/v3.12.0).
The SDK version follows the panel tag. Pin `xui-rs = "=3.12.0"` for
reproducible builds. The minimum Rust version is 1.88.0.

### Getting started

- Run the status example with `XUI_URL` and `XUI_API_TOKEN`. A Monitor token
  is sufficient. The English and Russian guides share a tested Quick Start.
- Follow the recipes for creating and renewing clients, looking up subscription
  links, calculating remaining traffic and polling independent panels.
  The write recipes require `--apply` and show how to reconcile partial results.

### Panel operations

- Manage clients, inbounds, hosts, nodes, settings, server operations and
  subscriptions. The pinned contracts cover 224 documented operations including
  the WebSocket upgrade, four conditional aliases and the sponsor logo route.
- Use `ClientPatch` for targeted edits, checked GiB quotas and expiration
  dates, and `delete_with_policy` for an explicit traffic retention choice.
- Edit TCP, WebSocket and sniffing settings while preserving unknown Xray
  fields. Use typed device rejections, revisioned node snapshots and
  per-inbound WireGuard devices.
- Configure bearer or cookie authentication, mTLS, response limits and
  timeouts. CSRF recovery can replay a session write once after HTTP 403.
  A timeout or panel error can leave changes committed.

### Cargo features

Defaults include `events`, `proxy` and `node-zstd`. With
`default-features = false` the SDK provides panel and subscription HTTP,
cookie/CSRF, bearer authentication, mTLS and identity-encoded node pushes.
Enable each additional feature explicitly when using a minimal dependency.
