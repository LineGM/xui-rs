# Contributing to xui-rs

Thanks for helping build a reliable Rust SDK for 3x-ui.

## Before opening a pull request

1. Base changes on `main` and keep each pull request focused.
2. Use Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`,
   or `chore:`).
3. Document every public item and add tests for successful and failing paths.
4. Run the same quality gates as CI:

   ```console
   cargo fmt --all -- --check
   cargo clippy --locked --all-targets --all-features -- -D warnings
   cargo test --locked --all-targets --all-features
   cargo test --locked --all-targets --no-default-features
   cargo test --locked --doc --all-features
   RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
   actionlint
   cargo deny check
   python3 scripts/check-release.py
   python3 scripts/test-release.py
   python3 scripts/dependency-graph.py
   python3 scripts/check-consumer.py
   scripts/package-check.sh --allow-dirty
   ```

   CI additionally enforces at least 95% line coverage across all targets. New
   endpoint behavior still requires focused success and failure assertions;
   aggregate coverage is a regression floor, not a substitute for contracts.

5. Check both [public contracts](api/README.md) when changing a public item.

   ```console
   cargo +1.98.0 install cargo-public-api --version 0.52.0 --locked
   rustup toolchain install nightly-2026-08-31 --profile minimal
   scripts/public-api.sh check
   ```

   Only run `scripts/public-api.sh update` after reviewing the complete diff
   and deciding that the change belongs in the targeted panel release.

6. Changes to authentication, transport, endpoint paths, or wire models should
   also pass the disposable real-panel harness:

   ```console
   scripts/live-test.sh
   ```

   See [docs/live-testing.md](docs/live-testing.md). Never opt into its mutation
   test against a panel containing data that must be preserved.

## API implementation rules

- Keep the Cargo version aligned with the independent [panel pin](spec/README.md).
  Review the [feature matrix](docs/cargo-features.md) for all transport changes.
- Treat the pinned 3x-ui OpenAPI document and v3.13.0 source as the contract.
- Use explicit domain re-exports; a glob can accidentally make a helper part of
  the permanent public API.
- Mark enums that may gain variants `#[non_exhaustive]`, and prefer generic
  borrowed inputs such as `&[impl AsRef<str>]` over forcing caller allocations.
- Prefer explicit Rust types; use `serde_json::Value` only for intentionally
  open-ended Xray configuration fragments.
- Never include credentials, API tokens, cookies, CSRF tokens, or secret model
  fields in `Debug`, `Display`, tracing fields, or error response bodies.
- Never read a response body without the shared bounded reader. Keep ordinary
  API, explicit download, and public subscription limits semantically separate.
- Transport tracing must not include origins, paths, queries, headers, bodies,
  cookies, subscription identifiers, or other caller-controlled URL data.
- Preserve custom panel base paths and percent-encode user-controlled path
  segments.
- Mutating endpoints require both success and error contract tests.
- Preserve the [dispatcher retry policy](docs/errors.md#retry-deliberately).
  Only a CSRF-bearing session request receiving HTTP 403 triggers a token
  refresh and at most one replay. The dispatcher cannot identify the cause.
  The stock CSRF middleware runs before handlers. A proxy may return 403
  after a write. Never assume exactly-once delivery.

## Coverage reporting

The line threshold is enforced by cargo-llvm-cov. If Coveralls saves the
report but warns that the owner's GitHub connection needs renewal, the
owner should sign in to [Coveralls](https://coveralls.io/) with GitHub
again and authorize the connection. For an organization, check the
Coveralls GitHub App installation. Verify the next Coverage upload response,
commit status and any configured PR comment. Do not add a personal token
to the workflow.

## Reporting bugs

Open a GitHub issue with the xui-rs version, 3x-ui version, minimal reproduction,
and the redacted request/response shape. Report security-sensitive bugs through
the private process in [SECURITY.md](SECURITY.md).

Participation is governed by [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
Release maintainers must additionally follow [docs/releasing.md](docs/releasing.md).
