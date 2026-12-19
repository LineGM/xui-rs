"""Check both README examples against the checkout as a downstream crate."""

import json
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def quick_start(name):
    readme = (ROOT / name).read_text(encoding="utf-8")
    blocks = re.findall(r"^```(toml|rust)\n(.*?)^```$", readme, re.M | re.S)
    if [lang for lang, _ in blocks[:2]] != ["toml", "rust"]:
        raise ValueError(f"{name}: expected Quick Start dependencies and Rust source")
    return blocks[0][1], blocks[1][1]


COMPATIBILITY = """use xui_rs::{Client, NodeConfigEncoding, ProxyConfig, SubscriptionClient};

pub fn check(identity: &[u8]) -> xui_rs::Result<()> {
    let proxy = ProxyConfig::new("socks5h://proxy.example.com:1080")?;
    let client = Client::builder("https://panel.example.com/base/")?
        .node_tls_identity(identity, None)?
        .node_push(NodeConfigEncoding::Zstd)
        .proxy(proxy.clone())
        .build()?;
    let _events = client.events();
    let _subscriptions = SubscriptionClient::builder("https://sub.example.com/")?
        .proxy(proxy)
        .build()?;
    Ok(())
}
"""


def feature_tree(*flags):
    return subprocess.check_output(
        ["cargo", "tree", "--locked", "--color", "never", "-e", "normal,build,features",
         "--format", "{p} [{f}]", *flags],
        cwd=ROOT, text=True,
    )


def main():
    dependencies, source = quick_start("README.md")
    if quick_start("README.ru.md") != (dependencies, source):
        raise ValueError("Quick Start examples have diverged")
    sdk = 'xui-rs = "3"'
    if dependencies.count(sdk) != 1:
        raise ValueError("Review the Quick Start dependency override")
    tree = feature_tree()
    for flag in ("--no-default-features", "--all-features"):
        if feature_tree(flag) != tree:
            raise ValueError(f"3.x consumer feature tree changed with {flag}")
    print("Identical default, no-default and all-feature trees (excluding dev edges)")
    for line in tree.splitlines():
        if re.search(r"\b(reqwest|rustls|tokio-rustls|tokio-tungstenite|tokio-socks|zstd) v", line):
            if "(*)" not in line:
                print(line)

    with tempfile.TemporaryDirectory(prefix="xui-consumer-") as directory:
        project = Path(directory)
        (project / "src").mkdir()
        (project / "src/main.rs").write_text(source, encoding="utf-8")
        # Seed the temporary lockfile with CI's versions. Cargo adds the consumer.
        shutil.copyfile(ROOT / "Cargo.lock", project / "Cargo.lock")
        package = '[package]\nname = "xui-status"\nversion = "0.1.0"\nedition = "2024"\n'
        path = json.dumps(str(ROOT))
        for options in ("", ", default-features = false"):
            if options:
                (project / "src/lib.rs").write_text(COMPATIBILITY, encoding="utf-8")
            local = f'xui-rs = {{ version = "3", path = {path}{options} }}'
            manifest = package + dependencies.replace(sdk, local)
            (project / "Cargo.toml").write_text(manifest, encoding="utf-8")
            subprocess.run(
                ["cargo", "check", "--target-dir", str(ROOT / "target")],
                cwd=project, check=True,
            )


if __name__ == "__main__":
    main()
