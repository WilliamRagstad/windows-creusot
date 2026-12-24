"""Synthetic full-run reports test the evidence gate without invoking Win32."""

import importlib.util
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

SCRIPT = Path(__file__).with_name("check-report.py")
spec = importlib.util.spec_from_file_location("check_report", SCRIPT)
check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check)


def sample(build=20348):
    metadata = check.read_json(check.ROOT / "metadata/bindings.json")
    clauses = check.read_json(check.ROOT / "metadata/clauses.json")
    runs = []
    for row in reversed(metadata["apis"]):
        api = row["id"]
        name = api.rsplit("::", 1)[1]
        signature = row["signature"].replace(f"fn {name}(", "fn (")
        signature = signature.replace("NTSTATUS", ":: windows :: Win32 :: Foundation :: NTSTATUS")
        signature = signature.replace("MULTI_BYTE_TO_WIDE_CHAR_FLAGS",
                                      ":: windows :: Win32 :: Globalization :: MULTI_BYTE_TO_WIDE_CHAR_FLAGS")
        runs.append({
            "api": api, "signature": signature, "calls": 10000, "accepted": 10000,
            "shrink_calls": 0, **clauses[api],
            "coverage": [{"active": 1, "inactive": 9999, "failed": 0}
                         for _ in clauses[api]["ensures"]],
        })
    return {
        "schema": "windows-creusot/run/2", "runner": "0.2.0", "binding": "windows@0.101.0",
        "outcome": "no-disagreement-observed", "replay": False, "seed": 42, "shard": None,
        "platform": {"os": "windows", "arch": "x86_64", "major": 10, "minor": 0,
                     "build": build, "server": True, "revision": 1234},
        "contracts": runs,
    }


class ReportTests(unittest.TestCase):
    def test_complete_unordered_catalog_on_both_hosts(self):
        for build in (20348, 26100):
            summary = check.validate(sample(build), build)
            self.assertIn(f"{len(sample()['contracts']) * check.CASES} calls", summary)
            self.assertIn(f"{build}.1234", summary)

    def test_invalid_fields(self):
        for path, changes in [
            ((), {"schema": "unknown", "runner": "0.1.0", "binding": "windows@0.99",
                  "outcome": "inputs-only", "seed": 1, "shard": {"index": 1, "total": 1},
                  "replay": 0, "contracts": {}}),
            (("platform",), {"os": "linux", "arch": "aarch64", "build": 26100, "major": 11,
                             "minor": False, "server": False, "revision": -1}),
            (("contracts", 0), {"api": "MulDiv", "signature": "unsafe fn (u32) -> u32",
                                "calls": 9999, "accepted": 10000.0, "shrink_calls": 1,
                                "original": {}, "reduced": {}, "replay_result": 0,
                                "requires": [1], "ensures": ["a", " "], "coverage": []}),
            (("contracts", 0, "coverage", 1), {"failed": 1, "active": True, "inactive": 0}),
        ]:
            for field, value in changes.items():
                with self.subTest(path=path, field=field):
                    report = sample()
                    obj = report
                    for part in path:
                        obj = obj[part]
                    obj[field] = value
                    with self.assertRaises(ValueError):
                        check.validate(report, 20348)

    def test_no_vacuous_coverage(self):
        report = sample()
        run = report["contracts"][0]
        for active in (0, 10001, -1):
            run["coverage"][0].update(active=active, inactive=10000 - active)
            with self.assertRaisesRegex(ValueError, "active calls"):
                check.validate(report, 20348)
        run.update(coverage=[], ensures=[])
        with self.assertRaisesRegex(ValueError, "postcondition"):
            check.validate(report, 20348)

    def test_omitted_or_rewritten_predicates(self):
        for key in ("requires", "ensures"):
            report = sample()
            run = next(r for r in report["contracts"] if len(r[key]) > 1)
            run[key].pop()
            if key == "ensures":
                run["coverage"].pop()
            with self.assertRaisesRegex(ValueError, key):
                check.validate(report, 20348)
        report = sample()
        report["contracts"][0]["ensures"][0] = "true"
        with self.assertRaisesRegex(ValueError, "ensures"):
            check.validate(report, 20348)

    def test_missing_duplicate_and_malformed_records(self):
        report = sample()
        runs = report["contracts"]
        runs[0] = runs[1]
        with self.assertRaisesRegex(ValueError, "duplicate API"):
            check.validate(report, 20348)
        runs.pop(0)
        with self.assertRaisesRegex(ValueError, "missing APIs"):
            check.validate(report, 20348)
        for malformed in (None, [{}], [None], [], "garbage"):
            with self.assertRaises(ValueError):
                check.validate(dict(report, contracts=malformed), 20348)

    def test_cli_requires_explicit_unsharded_report_and_unique_json_fields(self):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / "windows.json"
            command = [sys.executable, str(SCRIPT), str(path), "--expect-build", "20348"]
            report = sample()
            path.write_text(json.dumps(report), encoding="utf-8")
            subprocess.run(command, capture_output=True, check=True)
            del report["shard"]
            for invalid in [json.dumps(report), '{"seed":1,"seed":42}', '{']:
                path.write_text(invalid, encoding="utf-8")
                result = subprocess.run(command, capture_output=True, text=True)
                self.assertEqual(result.returncode, 2)
                self.assertNotIn("Traceback", result.stderr)
