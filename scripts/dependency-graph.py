"""Measure reachable Linux package IDs without SDK dev dependencies."""

import argparse
import collections
import json
import re
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-unknown-linux-gnu"
STACKS = {"tokio-tungstenite", "tungstenite", "tokio-socks", "zstd", "zstd-safe", "zstd-sys"}
TRACE = STACKS | {"reqwest", "rustls", "tokio", "tokio-rustls", "httparse", "futures-util",
                  "tracing", "sha2", "encoding_rs", "aws-lc-sys"}


def measure(root, label, minimal, report_dir):
    packages = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    sources = collections.defaultdict(set)
    for package in packages:
        sources[package["name"], package["version"]].add(package.get("source"))
    command = ["cargo", "tree", "--locked", "-p", "xui-rs", "--target", TARGET, "--color", "never"]
    if minimal:
        command.append("--no-default-features")
    mode = "minimal" if minimal else "defaults"
    title = f"{label}-{mode}"
    print(f"{title}: {' '.join(command)} -e normal,build", flush=True)

    def tree(edges, *args):
        return subprocess.check_output([*command, "-e", edges, *args], cwd=root, text=True)

    def graph(edges, *args):
        result = collections.defaultdict(set)
        output = tree(edges, "--prefix", "none", "--format", "{p}|{f}|", *args)
        for line in output.splitlines():
            match = re.fullmatch(r"(\S+) v([^ |]+)(?: \([^|]+\))?\|([^|]*)\|(?: \(\*\))?", line)
            if not match:
                raise ValueError(f"Unrecognized cargo tree package: {line}")
            name, version, flags = match.groups()
            if name == "xui-rs":
                continue
            # Refuse ambiguous IDs instead of collapsing equal versions from multiple sources.
            source, = sources[name, version]
            if not source:
                raise ValueError(f"Unidentified package source for {name} {version}")
            result[name, version, source].update(filter(None, flags.split(",")))
        return result

    direct = graph("normal", "--depth", "1")
    normal = graph("normal")
    combined = graph("normal,build")
    if not direct.keys() <= normal.keys() <= combined.keys() or not direct:
        raise ValueError("Inconsistent dependency graph")
    build_only = combined.keys() - normal.keys()
    active = {name for name, _, _ in combined}
    if label == "current" and minimal and active & STACKS:
        raise ValueError(f"Optional stacks leaked into HTTP core: {active & STACKS}")
    if label == "current" and not minimal and STACKS - active:
        raise ValueError(f"Missing default stacks: {STACKS - active}")

    def names(group):
        return sorted(f"{name}@{version}" for name, version, _ in group)

    counts = {
        "direct": len(direct),
        "normal": len(normal),
        "build_only": len(build_only),
        "transitive": len(combined.keys() - direct.keys()),
        "total": len(combined),
        "features": sum(map(len, combined.values())),
        "sys": names(key for key in combined if key[0].endswith("-sys")),
    }
    print(title, json.dumps(counts), flush=True)
    print("Direct:", ", ".join(names(direct)))
    print("Build-only:", ", ".join(names(build_only)))
    for (name, version, _), flags in sorted(combined.items()):
        if name in TRACE or name in {"url", "serde", "tokio-socks"}:
            print(f"{name} {version}: {','.join(sorted(flags))}")

    details = [
        tree("normal,build"),
        tree("normal,build,features"),
        tree("normal,build", "-d"),
    ]
    for name in sorted(TRACE & active):
        details.append(tree("normal,build,features", "-i", name))
    if report_dir:
        (report_dir / f"{title}.txt").write_text("\n".join(details), encoding="utf-8")
        records = [{"id": key, "features": sorted(flags), "direct": key in direct,
                    "build_only": key in build_only} for key, flags in sorted(combined.items())]
        (report_dir / f"{title}.json").write_text(json.dumps(records, indent=2), encoding="utf-8")
    return counts


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, help="Checkout with its own Cargo.lock")
    parser.add_argument("--report-dir", type=Path)
    args = parser.parse_args()
    if args.report_dir:
        args.report_dir.mkdir(parents=True, exist_ok=True)
    print(TARGET, subprocess.check_output(["cargo", "--version"], text=True).strip())
    results = {}
    for label, root in (("baseline", args.baseline), ("current", ROOT)):
        if root:
            for minimal in (False, True):
                mode = "minimal" if minimal else "defaults"
                results[f"{label}-{mode}"] = measure(root, label, minimal, args.report_dir)
    if args.report_dir:
        (args.report_dir / "summary.json").write_text(json.dumps(results, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
