# API stability

xui-rs 3.12.0 targets exactly [3x-ui v3.12.0](../spec/README.md).
The SDK version follows the panel tag. Use `xui-rs = "=3.12.0"` for
reproducible resolution. A broad Cargo requirement can select a release
for a different panel. Check the target tag and feature set before updating.

## Public contract

Review the complete and minimal APIs separately. The public contract includes
module paths, root re-exports, signatures, public fields, documented traits
such as `Send` and `Sync`, stable `ErrorKind` labels, serde names and wire
behavior. [Cargo features](cargo-features.md) determine which modules, methods
and error variants are present. All features are additive.

Use constructors and setters for `#[non_exhaustive]` settings and a wildcard
arm for non-exhaustive enums. Unknown values are preserved where a wire model
has an explicit unknown or custom representation. Review changes to struct
literal construction, generic bounds and trait implementations as carefully
as method removals. Panel authorization, runtime behavior and availability
are separate from Rust source compatibility.

## Verification

[Generated snapshots](../api/README.md) record the rustdoc surface with all
features and with no defaults. [Public API tests](../tests/public_api.rs)
compile as a downstream crate and exercise re-exports, traits, error
introspection, constants and representative `Send` futures. Separate
[consumer projects](../scripts/check-consumer.py) exclude SDK dev-dependencies.

CI checks the full build with cargo-semver-checks against the actual pull
request base SHA. Investigate every reported regression. Review both snapshot
diffs, including additions, and test wire changes against the tagged panel.
The version number alone cannot establish compatibility.
