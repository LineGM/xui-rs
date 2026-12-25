"""Verify the SDK version, independent panel contract and release notes."""

import argparse
import datetime
import hashlib
import json
import re
import tomllib
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
METHODS = {"get", "head", "post", "put", "patch", "delete", "options", "trace"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def exact(label, actual, expected):
    require(actual == expected, f"{label}: expected {expected!r}, got {actual!r}")


def one(pattern, text, label):
    values = re.findall(pattern, text, re.MULTILINE)
    require(len(values) == 1, f"Expected exactly one {label}")
    return values[0]


def notes(changelog, version):
    heading = rf"^## \[{re.escape(version)}\] - (\d{{4}}-\d{{2}}-\d{{2}})$"
    date = one(heading, changelog, f"dated section for {version}")
    datetime.date.fromisoformat(date)
    start = re.search(heading, changelog, re.MULTILINE).end()
    body = re.split(r"^## ", changelog[start:], maxsplit=1, flags=re.MULTILINE)[0].strip()
    require(body, f"Empty release notes for {version}")
    return body + "\n"


def readme(text, version, name):
    dependency = one(r'^xui-rs = "([^"]+)"$', text, f"{name} dependency")
    exact(name, dependency, f"={version}")
    tag = one(r"^.*?\[3x-ui (v[^\]]+)\]\(https://github\.com/MHSanaei/3x-ui/releases/tag/([^)]+)\)",
              text, f"{name} target tag")
    exact(f"{name} panel", tag, (f"v{version}", f"v{version}"))
    for value in re.findall(r"cargo add xui-rs@([^`\s]+)", text):
        exact(f"{name} cargo add", value, f"={version}")


def check_links(root):
    for folder in (root, root / "docs", root / "api", root / "spec"):
        for document in folder.glob("*.md"):
            for link in re.findall(r"\]\(([^)]+)\)", document.read_text(encoding="utf-8")):
                url = urlsplit(link)
                if url.scheme or url.netloc:
                    continue
                target = (document.parent / unquote(url.path)).resolve() if url.path else document
                require(target.is_relative_to(root) and target.exists(), f"{document}: {link}")
                if url.fragment and target.suffix == ".md":
                    headings = re.findall(r"^#+ (.+)$", target.read_text(encoding="utf-8"), re.M)
                    anchors = {re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-") for h in headings}
                    require(unquote(url.fragment) in anchors, f"Missing heading: {link}")


def check_peer_scopes(scopes, documented):
    prefix = "/panel/api/inboundMovePeer/"
    peers = {route for route in documented if route[1].startswith(prefix)}
    exact("peer route count", len(peers), 7)
    enrollment = ("post", prefix + "enroll")
    require(enrollment in peers, "Missing peer enrollment")
    for scope, key, expected in (
        ("admin", "allPanelApiExcept", peers),
        ("node-sync", "allowed", peers - {enrollment}),
        ("node-admin", "allowed", peers),
        ("monitor", "allowed", set()),
    ):
        actual = {(method, entry["path"]) for entry in scopes[scope][key]
                  if entry["path"].startswith(prefix) for method in entry["methods"]}
        exact(f"{scope} peer scope", actual, expected)


def check_spec(folder, version, script):
    pin = (folder / "README.md").read_text(encoding="utf-8")

    def field(name):
        return one(rf"^\| {re.escape(name)} \| `([^`]+)` \|$", pin, name)

    exact("upstream", field("Release"), f"v{version}")
    exact("source commit", field("Commit"), "522ad1e4b1da642e3acb3c22af0e920b585ca5ce")
    exact("source path", field("OpenAPI source"), "docs/public/openapi.json")
    digest = field("GHCR image index")
    require(re.fullmatch(r"sha256:[0-9a-f]{64}", digest), "Invalid image digest")
    exact("live image", one(r'^readonly PANEL_IMAGE="([^"]+)"$', script, "image"),
          f"ghcr.io/mhsanaei/3x-ui@{digest}")
    exact("live pin", one(r'^readonly PANEL_VERSION="([^"]+)"$', script, "live pin"), version)

    prefix = f"3x-ui-v{version}."
    manifest = (folder / "SHA256SUMS").read_text(encoding="utf-8").splitlines()
    files = sorted(folder.glob("*.json"))
    require(files and all(p.name.startswith(prefix) for p in files), "Unexpected spec version")
    actual = [f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}" for p in files]
    exact("spec checksums", actual, manifest)
    source = folder / f"{prefix}openapi.json"
    exact("OpenAPI checksum", hashlib.sha256(source.read_bytes()).hexdigest(), field("OpenAPI SHA-256"))
    document = json.loads(source.read_bytes())
    paths = document["paths"]
    exact("OpenAPI path count", len(paths), 251)
    exact("OpenAPI schema count", len(document["components"]["schemas"]), 133)
    documented = {(m, path) for path, operations in paths.items() for m in METHODS & operations.keys()}
    exact("OpenAPI operation count", len(documented), 268)
    websocket = json.loads((folder / f"{prefix}websocket-contract.json").read_bytes())
    route = websocket["route"]
    upgrade = (route["method"], route["path"])
    exact("WebSocket upgrade", upgrade, ("get", "/ws"))
    exact("WebSocket authentication", route["authentication"], "session-cookie")
    require(route["bearerTokenSupported"] is False, "Unexpected bearer upgrade")
    exact("WebSocket envelope", websocket["envelopeFields"], ["type", "payload", "time"])
    exact("message count", len(websocket["messageTypes"]), 10)
    scopes = json.loads((folder / f"{prefix}authentication-contract.json").read_bytes())["scopes"]
    check_peer_scopes(scopes, documented)
    inventory = {upgrade}
    additional = set()
    for path in folder.glob(f"{prefix}*-routes.json"):
        for entry in json.loads(path.read_bytes())["routes"]:
            key = (entry["method"], entry["path"])
            require(key not in inventory | additional, f"Duplicate route {key}")
            (inventory if entry.get("openapi", True) else additional).add(key)
    require(inventory == documented, f"OpenAPI route mismatch: {inventory ^ documented}")
    expected = {(m, f"/{alias}/{{subid}}") for alias in ("mihomo", "clash-legacy")
                for m in ("get", "head")}
    exact("additional routes", additional, expected | {("get", "/sponsors/logo/{name}")})


def validate(root, tag=None, live_version=None):
    package = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]
    exact("crate", package["name"], "xui-rs")
    version = package["version"]
    require(re.fullmatch(r"(?:0|[1-9]\d*)(?:\.(?:0|[1-9]\d*)){2}", version), "Expected stable X.Y.Z")
    if tag is not None:
        exact("Git tag", tag, f"v{version}")
    if live_version is not None:
        exact("container -v", live_version, version)
    check_spec(root / "spec", version, (root / "scripts/live-test.sh").read_text(encoding="utf-8"))
    for name in ("README.md", "README.ru.md"):
        readme((root / name).read_text(encoding="utf-8"), version, name)
    check_links(root)
    return version, notes((root / "CHANGELOG.md").read_text(encoding="utf-8"), version)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag")
    parser.add_argument("--live-version")
    parser.add_argument("--notes", type=Path)
    args = parser.parse_args()
    version, body = validate(ROOT, args.tag, args.live_version)
    if args.notes:
        args.notes.write_text(body, encoding="utf-8", newline="\n")
    print(f"Verified xui-rs {version} against 3x-ui v{version}: 268 operations and 5 source routes")


if __name__ == "__main__":
    main()
