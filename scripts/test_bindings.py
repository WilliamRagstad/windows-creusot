"""The wincheck audit follows the generator's per-function decisions."""
import json
from pathlib import Path
import runpy
import tempfile
import unittest

audit = runpy.run_path(str(Path(__file__).with_name("check-bindings.py")))
API = {
    "id": "windows::Win32::Demo::Sample",
    "feature": "demo",
    "contract": "specs/src/windows/Win32/Demo/mixed.rs",
    "signature": "unsafe fn Sample (data : & [u8] ,) -> i32",
    "requires": ["data @. len () > 0"],
    "ensures": ["result @ >= 0", "valid (data)", "result @ > 0 ==> result @ <= 8"],
}
DECISION = {"id": API["id"], "backend": "wincheck", "status": "partial", "checked_ensures": [1, 3]}


class BindingAudit(unittest.TestCase):
    def test_selects_by_qualified_id_and_backend_in_mixed_sources(self):
        other = dict(API, id="windows::Win32::Demo::Other")
        proof = dict(API, id="windows::Win32::Elsewhere::Sample")
        selected = audit["wincheck"]([other, API, proof], [
            {"id": proof["id"], "backend": None},
            {"id": other["id"], "backend": "automation"},
            DECISION,
        ])
        self.assertEqual(list(selected), [API["id"]])
        self.assertEqual(selected[API["id"]]["ensures"], API["ensures"][::2])
        self.assertEqual(selected[API["id"]]["requires"], API["requires"])

    def test_rejects_missing_or_duplicate_classifications(self):
        for rows in ([], [DECISION, DECISION], [dict(DECISION, id="unexpected")]):
            with self.assertRaisesRegex(SystemExit, "inventories"):
                audit["wincheck"]([API], rows)

    def test_rejects_ambiguous_or_misreported_postcondition_coverage(self):
        for indexes in ([], [0], [4], [True], [2, 1], [1, 1], [1, 2, 3]):
            with self.subTest(indexes=indexes), self.assertRaisesRegex(SystemExit, "selection"):
                audit["wincheck"]([API], [dict(DECISION, checked_ensures=indexes)])
        with self.assertRaisesRegex(SystemExit, "selection"):
            audit["wincheck"]([API], [dict(DECISION, status="executable")])

    def test_dry_run_must_match_every_selected_clause(self):
        selected = audit["wincheck"]([API], [DECISION])
        row = {"api": API["id"], "requires": ["data @ . len () > 0"],
               "ensures": ["result @ >= 0", "result @ > 0 == > result @ <= 8"]}
        audit["checked_clauses"](selected, {"contracts": [row]})
        for bad in (dict(row, requires=[]), dict(row, ensures=API["ensures"]),
                    dict(row, ensures=["result @ > 0", row["ensures"][1]])):
            with self.assertRaisesRegex(SystemExit, "selected clauses"):
                audit["checked_clauses"](selected, {"contracts": [bad]})

    def test_pinned_binding_check_still_detects_signature_drift(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / ".cargo_vcs_info.json").write_text(json.dumps({
                "git": {"sha1": "abcdef"}, "path_in_vcs": "bindings"}))
            namespace = root / "src/Windows/Win32/Demo"
            namespace.mkdir(parents=True)
            (namespace / "mod.rs").write_text("pub unsafe fn Sample(x: &[u8]) -> i32 {\n}\n")
            package = {"manifest_path": str(root / "Cargo.toml"), "version": "0.0.0"}
            data = audit["records"](package, {API["id"]: API})
            self.assertEqual(data["apis"][0]["signature"], "unsafe fn Sample(&[u8]) -> i32")
            for signature in ("unsafe fn Other (x : & [u8]) -> i32", "unsafe fn Sample () -> i32",
                              "unsafe fn Sample (x : & [u16]) -> i32"):
                with self.assertRaisesRegex(SystemExit, "signature"):
                    audit["records"](package, {API["id"]: dict(API, signature=signature)})


if __name__ == "__main__":
    unittest.main()
