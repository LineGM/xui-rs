# Release engineering

The [Release workflow](https://github.com/LineGM/xui-rs/blob/main/.github/workflows/release.yml)
publishes only on a push of an annotated stable tag. A manual run on `main`
verifies the package without publishing. Rust 1.88.0 is the SDK MSRV. Use
the pinned development toolchain, Python 3.11 or newer and the repository's
[API generator](../api/README.md) for release checks.

## One-time repository setup

1. Create a GitHub environment named `release`. Require approval, prevent
   self-review where the repository plan supports it, and restrict deployment
   branches and tags to protected release tags.
2. On crates.io, add a trusted publisher for crate `xui-rs` with owner
   `LineGM`, repository `xui-rs`, workflow `release.yml`, and environment
   `release`.
3. Protect `main` and require every CI job before merging. Keep tag creation
   limited to maintainers who can release the crate.

The workflow intentionally has no long-lived `CARGO_REGISTRY_TOKEN`. The
official crates.io authentication action exchanges GitHub's OIDC identity for
a short-lived token and revokes that token after the job. The publish job has
write permissions; all other jobs and workflows remain read-only.

GitHub Actions are pinned to full commit SHAs because a full SHA is the only
immutable action reference. Dependabot may propose pin updates, but each update
must retain the full SHA and its human-readable release comment.

## Preparing a release

1. Set the package version in `Cargo.toml` to match the exact
   [panel tag](../spec/README.md). Update only the affected lockfile entries.
   Verify the independent upstream commit, OpenAPI bytes, domain inventories,
   WebSocket contract, SHA-256 manifest and container image digest.
2. Update both READMEs with the exact dependency and the dated CHANGELOG
   section. Run `python3 scripts/check-release.py --tag v3.12.0` and
   `python3 scripts/test-release.py`. The notes file is the reviewed body
   of this section through the end of the file.
3. Review both API diffs, dependency reports, package contents, live results
   and all [quality gates](../CONTRIBUTING.md). Require a current PR base
   comparison and any approvals mandated by repository rules. Merge only the
   tested revision, then check `main` CI on the actual merge commit.
4. Confirm the intended tag, GitHub Release and registry version (including
   yanked versions) are free. Check out the verified main commit by SHA for
   reference. If a rehearsal is needed, run Release on the `main` branch.
5. Create one annotated tag on the verified SHA, check its type and peeled
   commit, then push only that tag.

   ```bash
   git tag -a v3.12.0 "$verified_main_sha" -m "xui-rs 3.12.0"
   test "$(git cat-file -t refs/tags/v3.12.0)" = tag
   test "$(git rev-parse 'v3.12.0^{commit}')" = "$verified_main_sha"
   git push origin refs/tags/v3.12.0
   ```

6. Release checks provenance against `origin/main`, builds and tests the
   unpacked archive, runs isolated panel tests and waits for environment
   approval where configured. The publishing job reproduces the crate,
   compares it byte for byte, attests it and uses OIDC for crates.io.
   GitHub receives the same file and the checked CHANGELOG notes.

## Verification and recovery

Verify the Git tag, GitHub assets and notes, registry checksum, attestation,
read-only registry Quick Start job and [docs.rs](https://docs.rs/xui-rs/3.12.0/).
Documentation indexing is independent of package publication.

```console
gh attestation verify xui-rs-3.12.0.crate --repo LineGM/xui-rs
```

If a job fails, inventory what already exists before retrying. On the same
tag the publisher skips an identical, non-yanked registry version. It checks
existing release notes and asset bytes before adding a missing asset.
Retry only failed jobs. Retry registry resolution separately if indexing
lags. Never move a tag, overwrite a published file or reuse a registry
version. A conflicting checksum or a need for a second release for the same
panel tag requires a separate owner decision.

The policy enforced by `deny.toml` covers all enabled features and Linux,
macOS, and Windows dependency graphs. RustSec advisories, yanked packages,
unapproved licenses, wildcard requirements, unknown registries, unknown Git
sources, native TLS, and OpenSSL dependencies fail CI. Exact unavoidable
duplicate versions are documented in the policy and must be reconsidered when
their parent dependencies update.
