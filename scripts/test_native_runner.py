"""Portable adversarial controls for the native coverage pipeline."""
from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
import runpy
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
native = runpy.run_path(str(ROOT / "runner/native.py"))
values = runpy.run_path(str(ROOT / "runner/values/run.py"))
API = "windows::Demo::Call"
OPT = "windows::Demo::Optional"
PLAN = {"schema": 1, "ids": [API], "optional": [OPT]}
ROW = {"id": API, "kind": "scenario", "calls": 4}
SKIP = {"id": OPT, "reason": "missing activation factory"}
REPORT = {"schema": 1, "observations": [ROW], "skipped": [SKIP]}
validate = native["validate"]


class NativeCoverage(unittest.TestCase):
    def test_require_positive_counts_for_actual_calls(self):
        self.assertEqual(validate("state", PLAN, REPORT), ([ROW], [SKIP]))
        for count in (True, 1.0, "4", None, 0, -1):
            with self.subTest(count=count), self.assertRaises(ValueError):
                validate("state", PLAN, dict(REPORT, observations=[dict(ROW, calls=count)]))
        with self.assertRaises(ValueError):
            validate("state", dict(PLAN, exact={API: 5}), REPORT)

    def test_omissions_duplicates_wrong_kind_and_skip_conflicts(self):
        for rows, skips in [
            ([], [SKIP]), ([ROW, ROW], [SKIP]), ([ROW], []), ([ROW], [SKIP, SKIP]),
            ([ROW, dict(ROW, id=OPT)], [SKIP]), ([], [SKIP, dict(SKIP, id=API)]),
            ([dict(ROW, id=OPT)], [dict(SKIP, id=API)]), ([ROW], [dict(SKIP, reason=" ")]),
            ([dict(ROW, kind="contract")], [SKIP]), ([dict(ROW, kind="dry-run")], [SKIP]),
        ]:
            with self.subTest(rows=rows, skips=skips), self.assertRaises(ValueError):
                validate("state", PLAN, dict(REPORT, observations=rows, skipped=skips))
        with self.assertRaises(ValueError):
            validate("icu", PLAN, REPORT)
        for plan in [dict(PLAN, ids=[]), dict(PLAN, ids=[API, OPT]), dict(PLAN, schema=True)]:
            with self.assertRaises(ValueError):
                validate("state", plan, REPORT)

    def test_reject_credited_skips_and_changed_evidence_kinds(self):
        for fields in [dict(kind="scenario"), dict(calls=1), dict(kind="contract", calls=99)]:
            with self.assertRaises(ValueError):
                validate("state", PLAN, dict(REPORT, skipped=[dict(SKIP, **fields)]))
        plan = {"schema": 1, "ids": [API], "kinds": {API: "scenario"}}
        with self.assertRaises(ValueError):
            validate("winrt", plan, dict(schema=1, observations=[dict(ROW, kind="contract")]))
        for successes in (-1, 5, True):
            with self.assertRaises(ValueError):
                validate("gdiplus", plan, dict(schema=1, observations=[
                    dict(ROW, kind="contract", successes=successes)]))

    def test_wrong_host_revision_or_duplicate_artifacts(self):
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp)
            data = dict(REPORT, os="windows", arch="x86_64", build=20348,
                        commit="a" * 40, suite="state", shard=None)
            def merge():
                return native["merge"](src, 20348, "a" * 40, {"state": PLAN})
            artifact = src / "state.native.json"
            for fields in [dict(os="linux"), dict(arch="x86"), dict(build=26100),
                           dict(commit="b" * 40), dict(shard="1/2")]:
                artifact.write_text(json.dumps({**data, **fields}))
                with self.assertRaises(ValueError):
                    merge()
            artifact.write_text(json.dumps(data))
            self.assertEqual(set(merge()), {API, OPT})
            (src / "stale.native.json").write_text(json.dumps(data))
            with self.assertRaises(ValueError):
                merge()

    def test_duplicate_icu_calls_count_once(self):
        key = sorted(native["SHARED"]["icu"])[0]
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp)
            plans = {}
            for suite, calls in [("properties", 10000), ("icu", 310)]:
                plans[suite] = {"schema": 1, "ids": [key]}
                data = dict(schema=1, os="windows", arch="x86_64", build=26100, commit="1" * 40,
                            suite=suite, shard=None, observations=[dict(id=key, kind="contract", calls=calls)])
                (src / (suite + ".native.json")).write_text(json.dumps(data))
            merged = native["merge"](src, 26100, "1" * 40, plans)
            self.assertEqual(list(merged), [key])
            self.assertEqual(merged[key]["calls"], 10310)

    def test_auxiliary_operations_and_unavailable_targets_cannot_inflate_coverage(self):
        aux = "windows::Example::T::clone"
        observations = {API: dict(ROW, suite="state"), OPT: dict(SKIP, suite="winrt"),
                        aux: dict(ROW, id=aux, kind="contract", suite="values")}
        entries = [(API, "dedicated"), (OPT, "hresult"), ("unknown", "unmodeled")]
        with tempfile.TemporaryDirectory() as tmp, patch.dict("os.environ", {"GITHUB_STEP_SUMMARY": ""}), redirect_stdout(StringIO()):
            dest = Path(tmp)
            self.assertFalse(native["summarize"](entries, observations, dest, 20348, "1"*40, [(aux, "clone")]))
            report = native["read"](dest / "native.json")
            self.assertEqual(report["surveyed_calls"], 4)
            self.assertEqual(report["auxiliary_observed"], 1)
            self.assertEqual(report["surveyed_by_kind"], {"scenario": 1, "unavailable": 1, "untested": 1})
            with self.assertRaises(ValueError):
                native["summarize"](entries * 2, observations, dest, 20348, "1"*40, [(aux, "clone")])

    def test_value_lowering_fails_on_changed_contracts(self):
        src = (ROOT / "specs/src/projection/mod.rs").read_text()
        values["check_templates"](src)
        for clause in ["result == *self", "result.0@ == 0", "result.0.is_null_logic()"]:
            with self.assertRaises(ValueError):
                values["check_templates"](src.replace(clause, "true"))
        with self.assertRaises(KeyError):
            values["sentinel"]("self.0@ == 1", "i32")
        self.assertEqual(values["sentinel"]("self.0@ == -1 || self.0@ == 0", "i32"),
                         "v.0 == -1 || v.0 == 0")
