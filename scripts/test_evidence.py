"""Portable regressions for the source cross-reference. No upstream checkout needed."""
import csv
import json
from pathlib import Path
import runpy
import unittest

index = runpy.run_path(str(Path(__file__).with_name("check-evidence.py")))


class NativeEvidence(unittest.TestCase):
    def test_pins_and_catalog(self):
        pins = json.loads(index["PINS"].read_text())
        rows = list(csv.DictReader(index["TABLE"].read_text().splitlines()))
        apis = [a for a in json.loads((index["META"] / "contracts.json").read_text())["apis"]
                if a["id"].startswith("windows::Win32::")]
        index["validate"](rows, apis, pins)
        self.assertEqual(set(pins["sha256"]), {r["header"] for r in rows} | {index["VARTYPE"]})
        for sha in pins["sha256"].values():
            self.assertRegex(sha, r"^[0-9a-f]{64}$")
        ros = runpy.run_path(str(Path(__file__).with_name("reactos-evidence.py")))
        sal = runpy.run_path(str(Path(__file__).with_name("sal-candidates.py")))
        self.assertEqual(pins["reactos"], ros["PIN"])
        self.assertIn(pins["win32metadata"], json.loads(
            (index["META"] / "sal.json").read_text())["records"][0]["source"])
        for header, (sha, _) in sal["SNAPSHOT"].items():
            self.assertEqual(pins["sha256"]["um/" + header], sha)
        with self.assertRaises(ValueError):
            index["validate"](rows[:-1], apis, pins)

    def test_header_locations_ignore_comments_and_calls(self):
        lines = ["// Input(x);", "WINBASEAPI", "_Success_(return != 0)", "BOOL",
                 "WINAPI", "Input(", "    _In_reads_(n) int* x, _In_ int n", "    );",
                 "    return Input(x, n);"]
        found = list(index["declarations"]("um/header.h", lines, {"Input"}))
        self.assertEqual(found, [("Input", ("um/header.h", 2, 8, "_In_ _In_reads_ _Success_"))])

    def test_misnamed_test_is_not_evidence(self):
        name = "VarBoolFromUI4"
        lines = [f"static void test_{name}(void)", "{", "  CONVERT(VarBoolFromI4, 1);", "}"]
        with self.assertRaisesRegex(ValueError, "no direct conversion"):
            index["automation_cases"](lines, {name})
        lines[2] = "  CONVERT(VarBoolFromUI4, 1);"
        self.assertEqual(index["automation_cases"](lines, {name}), {name: (1, 4)})


if __name__ == "__main__":
    unittest.main()
