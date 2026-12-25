"""Reject drift between the generator's decisions and the full contract ledger."""
from copy import deepcopy
from pathlib import Path
import runpy
import unittest

coverage = runpy.run_path(str(Path(__file__).with_name("check-coverage.py")))
validate = coverage["validate"]
API = {
    "id": "windows::Win32::System::Ole::Example",
    "contract": "specs/src/windows/Win32/System/Ole/example.rs",
    "requires": ["x@ >= 0"],
    "ensures": ["result@ >= 0", "valid(result)", "result@ <= 12"],
}
PARTIAL = {
    "id": API["id"], "status": "partial", "backend": "wincheck", "checked_ensures": [1, 3],
    "reasons": [{"code": "unsupported-ensures", "clause": "ensures[2]", "detail": "unknown logic function"}],
}


def report(*rows):
    return {"schema": 1, "contracts": list(rows)}


class TestCoverage(unittest.TestCase):
    def test_partial_selection_is_by_contract_not_folder(self):
        decisions = validate([API], report(PARTIAL))
        table = coverage["ledger"]([API], decisions)
        self.assertIn("partial | wincheck | 2/3", table)
        self.assertIn("unsupported-ensures ensures[2]", table)

    def test_every_id_exactly_once(self):
        for rows in [[], [PARTIAL, PARTIAL], [dict(PARTIAL, id="unknown")]]:
            with self.assertRaises(ValueError):
                validate([API], report(*rows))
        with self.assertRaises(ValueError):
            validate([API, API], report(PARTIAL))

    def test_omitted_checks_need_reasons_and_stable_indices(self):
        for fields in [
            {"checked_ensures": [0, 3]}, {"checked_ensures": [1, 1, 3]},
            {"checked_ensures": [1, 2]}, {"checked_ensures": [True, 3]},
            {"checked_ensures": [1, 2, 3]}, {"checked_ensures": []},
            {"status": "executable"}, {"reasons": []}, {"backend": None},
        ]:
            with self.subTest(fields=fields), self.assertRaises(ValueError):
                validate([API], report({**PARTIAL, **fields}))

    def test_missing_requires_prohibits_any_call(self):
        row = deepcopy(PARTIAL)
        row["reasons"] = [{"code": "unsupported-requires", "clause": "requires[1]", "detail": "unsupported"}]
        with self.assertRaises(ValueError):
            validate([API], report(row))
        row.update(backend=None, status="verification-only", checked_ensures=[])
        validate([API], report(row))
        for reasons in [[], [{"code": "unknown", "detail": "?"}],
                        [{"code": "unreviewed-call", "detail": ""}], PARTIAL["reasons"]]:
            with self.subTest(reasons=reasons), self.assertRaises(ValueError):
                validate([API], report(dict(row, reasons=reasons)))

    def test_repeated_input_reasons_count_once_per_function(self):
        row = dict(PARTIAL, backend=None, status="verification-only", checked_ensures=[],
                   reasons=[{"code": "raw-pointer", "detail": p} for p in ["a", "b"]])
        table = coverage["ledger"]([API], validate([API], report(row)))
        self.assertIn("raw-pointer` | 1 |", table)
