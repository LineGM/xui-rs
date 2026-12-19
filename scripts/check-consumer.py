"""Check independent SDK consumers and run both READMEs' shared Quick Start."""

import argparse
import json
import os
import re
import shutil
import subprocess
import tempfile
import threading
import time
import tomllib
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
PACKAGE = '[package]\nname = "xui-consumer"\nversion = "0.1.0"\nedition = "2024"\n'
SDK = f'xui-rs = "={VERSION}"'


def quick_start(name):
    readme = (ROOT / name).read_text(encoding="utf-8")
    blocks = re.findall(r"^```(toml|rust)\n(.*?)^```$", readme, re.M | re.S)
    if [lang for lang, _ in blocks[:2]] != ["toml", "rust"]:
        raise ValueError(f"{name}: expected Quick Start dependencies and Rust source")
    manifest = tomllib.loads(blocks[0][1])
    if set(manifest) != {"dependencies"} or set(manifest["dependencies"]) != {"xui-rs", "tokio"}:
        raise ValueError(f"{name}: unexpected Quick Start dependencies")
    if manifest["dependencies"]["xui-rs"] != f"={VERSION}" or blocks[0][1].count(SDK) != 1:
        raise ValueError(f"{name}: expected {SDK}")
    return blocks[0][1], blocks[1][1]


CORE = """use xui_rs::{
    Client, InboundConfig, InboundProtocol, NodeCapability, NodeConfigEncoding,
    SniffingSettings, SubscriptionClient, TcpSettings, WebSocketSettings,
};

pub async fn check(identity: &[u8]) -> xui_rs::Result<()> {
    let client = Client::builder("https://panel.invalid/base/")?
        .node_tls_identity(identity, None)?
        .node_push(NodeConfigEncoding::Identity)
        .build()?;
    let _status = client.server().status().await?;
    let _peer = NodeCapability::Zstd;
    let _subscriptions = SubscriptionClient::builder("https://sub.invalid/")?.build()?;
    let mut inbound = InboundConfig::new(InboundProtocol::Vless, 443);
    inbound.set_tcp(TcpSettings::new().with_accept_proxy_protocol(false))?;
    inbound.set_websocket(&WebSocketSettings::new().with_path("").with_heartbeat_period(0))?;
    inbound.set_sniffing(&SniffingSettings::new().with_enabled(false).with_dest_override(vec![]))?;
    Ok(())
}
"""

FULL = """
pub async fn optional() -> xui_rs::Result<()> {
    let proxy = xui_rs::ProxyConfig::new("socks5h://proxy.invalid:1080")?;
    let client = Client::builder("https://panel.invalid/base/")?
        .node_push(NodeConfigEncoding::Zstd)
        .proxy(proxy.clone())
        .build()?;
    let _subscriptions = SubscriptionClient::builder("https://sub.invalid/")?
        .proxy(proxy)
        .build()?;
    let _stream: xui_rs::EventStream = client.events().connect().await?;
    Ok(())
}
"""


class Status(BaseHTTPRequestHandler):
    def do_GET(self):
        if (self.path != "/nested/panel/api/server/status"
                or self.headers.get("Authorization") != "Bearer fixture"):
            self.send_error(403)
            return
        body = b'{"success":true,"obj":{"cpu":12.5}}'
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
        self.server.requests += 1

    def log_message(self, *_):
        pass


def run_status(binary):
    with HTTPServer(("127.0.0.1", 0), Status) as server:
        server.requests = 0
        worker = threading.Thread(target=server.serve_forever, daemon=True)
        worker.start()
        try:
            env = dict(os.environ, XUI_URL=f"http://127.0.0.1:{server.server_port}/nested/",
                       XUI_API_TOKEN="fixture", HTTP_PROXY="http://127.0.0.1:9", NO_PROXY="")
            line = subprocess.check_output([binary], env=env, text=True, timeout=15).strip()
            if line != "Panel reachable. CPU 12.5%" or server.requests != 1:
                raise ValueError("Unexpected Quick Start output or request count")
        finally:
            server.shutdown()
            worker.join()


def lock_consumer(project, registry_checksum):
    if registry_checksum is None:
        # Seed the consumer with the SDK's resolution, then add its own root package.
        shutil.copyfile(ROOT / "Cargo.lock", project / "Cargo.lock")
        subprocess.run(["cargo", "tree", "--depth", "1"], cwd=project, check=True)
    else:
        # Index propagation can lag publication. This job has no publish credentials.
        for attempt in range(10):
            result = subprocess.run(["cargo", "generate-lockfile"], cwd=project, check=False)
            if result.returncode == 0:
                break
            if attempt == 9:
                raise RuntimeError("Published SDK is not resolvable in the registry")
            time.sleep(20)
    packages = tomllib.loads((project / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    sdk, = (p for p in packages if p["name"] == "xui-rs")
    if sdk["version"] != VERSION:
        raise ValueError("Wrong SDK version")
    if registry_checksum is not None:
        if (sdk.get("source") != "registry+https://github.com/rust-lang/crates.io-index"
                or sdk.get("checksum") != registry_checksum):
            raise ValueError("Registry source or package checksum mismatch")
    elif "source" in sdk:
        raise ValueError("Local consumer did not resolve the checkout")


def check(dependencies, source, minimal=False, registry_checksum=None):
    binary = dependencies is not None
    with tempfile.TemporaryDirectory(prefix="xui-consumer-") as directory:
        project = Path(directory)
        (project / "src").mkdir()
        filename = "main.rs" if binary else "lib.rs"
        (project / "src" / filename).write_text(source, encoding="utf-8")
        manifest = dependencies or f"[dependencies]\n{SDK}\n"
        if registry_checksum is None:
            options = ", default-features = false" if minimal else ""
            local = f'xui-rs = {{ version = "={VERSION}", path = {json.dumps(str(ROOT))}{options} }}'
            manifest = manifest.replace(SDK, local)
        (project / "Cargo.toml").write_text(PACKAGE + manifest, encoding="utf-8")
        lock_consumer(project, registry_checksum)
        target = project / "target" if registry_checksum is not None else ROOT / "target"
        command = "build" if binary else "check"
        subprocess.run(["cargo", command, "--locked", "--target-dir", target], cwd=project, check=True)
        if binary:
            run_status(target / "debug" / ("xui-consumer.exe" if os.name == "nt" else "xui-consumer"))
        mode = "registry" if registry_checksum is not None else "minimal" if minimal else "default"
        print(f"Verified {mode} consumer ({filename}) for xui-rs {VERSION}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--registry-checksum", help="Run only the crates.io Quick Start")
    args = parser.parse_args()
    dependencies, source = quick_start("README.md")
    if quick_start("README.ru.md") != (dependencies, source):
        raise ValueError("Quick Start examples have diverged")
    if args.registry_checksum is not None:
        if not re.fullmatch(r"[a-f0-9]{64}", args.registry_checksum):
            raise ValueError("Expected the verified crate's SHA-256")
        check(dependencies, source, registry_checksum=args.registry_checksum)
        return
    for minimal in (True, False):
        check(None, CORE if minimal else CORE + FULL, minimal)
        check(dependencies, source, minimal)


if __name__ == "__main__":
    main()
