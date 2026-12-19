# Public API snapshots

[public-api.txt](public-api.txt) covers `--all-features`.
[minimal-api.txt](minimal-api.txt) covers `--no-default-features`.
Both are simplified rustdoc JSON listings. The generator omits compiler
blanket, auto-trait and derived implementation noise. See the
[API contract](../docs/api-stability.md) and [feature guide](../docs/cargo-features.md).

Use the pinned tools from the repository root.

```console
rustup toolchain install nightly-2026-08-31 --profile minimal
cargo +1.98.0 install cargo-public-api --version 0.52.0 --locked
scripts/public-api.sh check
```

A mismatch fails the contracts job. The diagnostic artifact is generated
by `scripts/public-api.sh update` in an isolated copy. Verify the run,
checkout SHA (the merge SHA on pull requests), artifact digest and
`SHA256SUMS`. Review both complete diffs before copying either file.
Confirm feature boundaries and run the check again. Never edit a listing
by hand or accept a baseline merely to make CI pass.
