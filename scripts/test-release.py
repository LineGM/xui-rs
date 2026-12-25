"""Exercise release checks without touching the working tree or the network."""

import json
import runpy
import unittest
from pathlib import Path

CHECK = runpy.run_path(str(Path(__file__).with_name("check-release.py")))
ROOT = CHECK["ROOT"]


class ReleaseTests(unittest.TestCase):
    def test_exact_pins(self):
        version, body = CHECK["validate"](ROOT)
        for wrong in (version + "1", version + "-dev", "prefix" + version, ""):
            with self.subTest(wrong=wrong):
                with self.assertRaisesRegex(ValueError, "Git tag"):
                    CHECK["validate"](ROOT, tag=f"v{wrong}")
                with self.assertRaisesRegex(ValueError, "container"):
                    CHECK["validate"](ROOT, live_version=wrong)
                for name in ("README.md", "README.ru.md"):
                    original = (ROOT / name).read_text(encoding="utf-8")
                    with self.assertRaises(ValueError):
                        CHECK["readme"](original.replace(f"={version}", f"={wrong}"), version, name)
        self.assertTrue(body.strip())

    def test_independent_upstream_and_digest(self):
        script = (ROOT / "scripts/live-test.sh").read_text(encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "upstream"):
            CHECK["check_spec"](ROOT / "spec", "3.13.01", script)
        with self.assertRaisesRegex(ValueError, "live image"):
            CHECK["check_spec"](ROOT / "spec", "3.13.0", script.replace("@sha256:", "@sha256:0"))

    def test_peer_enrollment_requires_node_admin(self):
        spec = ROOT / "spec"
        paths = json.loads((spec / "3x-ui-v3.13.0.openapi.json").read_bytes())["paths"]
        documented = {(m, p) for p, ops in paths.items() for m in CHECK["METHODS"] & ops.keys()}
        auth = spec / "3x-ui-v3.13.0.authentication-contract.json"
        enrollment = {"methods": ["post"], "path": "/panel/api/inboundMovePeer/enroll"}
        for scope in ("admin", "node-sync", "node-admin", "monitor"):
            with self.subTest(scope=scope):
                scopes = json.loads(auth.read_bytes())["scopes"]
                entries = scopes[scope]["allPanelApiExcept" if scope == "admin" else "allowed"]
                if scope in ("admin", "node-admin"):
                    entries.remove(enrollment)
                else:
                    entries.append(enrollment)
                with self.assertRaisesRegex(ValueError, f"{scope} peer scope"):
                    CHECK["check_peer_scopes"](scopes, documented)

    def test_last_section_includes_final_line_without_newline(self):
        text = "# Changelog\n\n## [3.13.0] - 2026-12-19\n\nFirst\n\n### API\nLast"
        self.assertEqual(CHECK["notes"](text, "3.13.0"), "First\n\n### API\nLast\n")
        other = "## [1.2.3] - 2025-01-01\n\nOther\n"
        self.assertEqual(CHECK["notes"](other + text, "3.13.0"), "First\n\n### API\nLast\n")
        self.assertEqual(CHECK["notes"](text + "\n" + other, "3.13.0"), "First\n\n### API\nLast\n")
        for broken in (text.replace("3.13.0", "3.13.01"), text.replace("12-19", "02-31"),
                       text.split("First")[0], text + "\n" + text):
            with self.assertRaises(ValueError):
                CHECK["notes"](broken, "3.13.0")


if __name__ == "__main__":
    unittest.main()
