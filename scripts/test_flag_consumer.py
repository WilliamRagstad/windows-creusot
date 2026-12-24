"""Regression cases for type names in the Creusot flag audit."""
from pathlib import Path
import runpy
import unittest

CHECK = runpy.run_path(str(Path(__file__).with_name("check-flags-consumer.py")))


class ComaNames(unittest.TestCase):
    def test_selective_type_prefix(self):
        for name, expected in (("DUPLICATE_HANDLE_OPTIONS", "t_DUPLICATE_HANDLE_OPTIONS"),
                               ("_EXPCMDFLAGS", "_EXPCMDFLAGS"),
                               ("lower", "lower")):
            with self.subTest(name=name):
                self.assertEqual(CHECK["coma_type"](name), expected)
