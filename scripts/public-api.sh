#!/usr/bin/env sh

set -eu

command_name=${1:-check}
case "$command_name" in
    check|update) ;;
    *)
        echo "usage: scripts/public-api.sh [check|update]" >&2
        exit 2
        ;;
esac

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
temporary_path=$(mktemp "${TMPDIR:-/tmp}/xui-rs-public-api.XXXXXX")
trap 'rm -f "$temporary_path"' EXIT HUP INT TERM

expected_version="cargo-public-api 0.52.0"
actual_version=$(cargo public-api --version)
if [ "$actual_version" != "$expected_version" ]; then
    echo "expected $expected_version, found $actual_version" >&2
    echo "install it with: cargo +1.98.0 install cargo-public-api --version 0.52.0 --locked" >&2
    exit 2
fi

cd "$project_root"
target_dir=${CARGO_TARGET_DIR:-target}
status=0
for configuration in full minimal; do
    case "$configuration" in
        full) flag=--all-features; snapshot_path=api/public-api.txt ;;
        minimal) flag=--no-default-features; snapshot_path=api/minimal-api.txt ;;
    esac
    echo "Generating $configuration public API ($flag)"
    # Generate the rustdoc input explicitly so Cargo enforces the lockfile.
    cargo +nightly-2026-08-31 rustdoc --locked --lib "$flag" --target-dir "$target_dir" \
        -- -Z unstable-options --output-format json
    cargo +nightly-2026-08-31 public-api \
        --simplified --simplified --simplified \
        --rustdoc-json "$target_dir/doc/xui_rs.json" \
        --color never > "$temporary_path"
    test -s "$temporary_path"
    case "$command_name" in
        check)
            if [ ! -f "$snapshot_path" ]; then
                echo "missing $snapshot_path; review the generated candidate" >&2
                status=1
            elif ! diff -u "$snapshot_path" "$temporary_path"; then
                status=1
            fi
            ;;
        update)
            mkdir -p api
            cp "$temporary_path" "$snapshot_path"
            ;;
    esac
done
exit "$status"
