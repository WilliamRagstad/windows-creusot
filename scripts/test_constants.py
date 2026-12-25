"""Portable SDK projections preserve signedness and reject unsupported forms."""
import json
from pathlib import Path
import re
import runpy
import tempfile
import unittest

CHECK = runpy.run_path(str(Path(__file__).with_name("check-constants.py")))
ROOT = CHECK["ROOT"]
integer = CHECK["integer"]


class ConstantTests(unittest.TestCase):
    def test_literal_forms(self):
        self.assertEqual(integer("NTSTATUS", "NTSTATUS(0x80000000_u32 as _)", True), -(1 << 31))
        self.assertEqual(integer("NTSTATUS", "NTSTATUS(0xFFFFFFFF_u32 as _)", True), -1)
        self.assertEqual(integer("WIN32_ERROR", "WIN32_ERROR(5)", True), 5)
        self.assertEqual(integer("VARIANT_BOOL", "VARIANT_BOOL(-1)", True), -1)
        self.assertEqual(integer("u16", "65535", False), (1 << 16) - 1)

    def test_unsupported_values_fail_closed(self):
        for ty, value, field in [
            ("i32", "1 + 1", False), ("u16", "65536", False),
            ("u32", "1", True), ("WIN32_ERROR", "WIN32_ERROR(1)", False),
            ("NTSTATUS", "NTSTATUS(0x1FFFFFFFF_u32 as _)", True),
            ("VARIANT_BOOL", "VARIANT_BOOL(1)", True),
            ("WIN32_ERROR", "Other(1)", True),
        ]:
            with self.subTest(value=value), self.assertRaises(ValueError):
                integer(ty, value, field)

    def test_paths_and_source_identity(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            module = root / "Win32" / "Example"
            module.mkdir(parents=True)
            source = module / "mod.rs"
            definition = "pub const SAMPLE: u32 = 42;\n"
            apis = [{"requires": ["x @ == windows :: Win32 :: Example :: SAMPLE @"],
                     "ensures": ["result @ == wrong :: windows :: Win32 :: Other :: BAD @"]}]
            source.write_text(definition)
            self.assertIn("windows::Win32::Example::SAMPLE => 42i128", CHECK["generate"](apis, root))
            for contents in ("", definition * 2):
                source.write_text(contents)
                with self.assertRaises(ValueError):
                    CHECK["generate"](apis, root)

    def test_contract_integer_limits_use_projections(self):
        # Check the canonical AST inventory. Excludes comments, generated values,
        # archived reports and changing fields such as SDK revision identifiers.
        for api in json.loads((ROOT / "metadata/contracts.json").read_text())["apis"]:
            for clause in api["requires"] + api["ensures"]:
                for token in re.findall(r"(?<!\w)\d[\d_]*(?!\w)", clause):
                    self.assertNotIn(int(token), {(1 << bits) - 1 for bits in (16, 31, 32, 63, 64)},
                                     f"{api['id']} should use a typed limit or a named SDK constant")
