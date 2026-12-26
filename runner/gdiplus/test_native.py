"""Portable regression tests. No result from this suite is native evidence."""

from copy import deepcopy
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

import run


class NativeProbeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.specs = run.declarations()
        cls.names, cls.source = run.generate()

    def test_exact_plan_and_wrappers(self):
        self.assertEqual(len(self.names), 591)
        self.assertNotIn("GdipGetPathData", self.names)
        for name in self.names:
            self.assertEqual(self.source.count("unsafe fn " + self.specs[name][0].split("(")[0] + "("), 1)
            self.assertEqual(self.source.count(f"unsafe {{ gp::{name}("), 1)
            self.assertIn(f'"{name} rejected actual status', self.source)
            self.assertIn(f'"{name} accepted invalid status"', self.source)
        self.assertEqual(self.source.count(" precondition "), 420)

    def test_contract_mutation_changes_executable_predicate(self):
        sig, attrs = deepcopy(self.specs["GdipBitmapGetPixel"])
        old = run.wrapper("GdipBitmapGetPixel", sig, attrs)
        attrs["requires"][0] = "x@ > 17"
        attrs["ensures"][1] = "result.0@ == 0 ==> bitmap.is_null_logic()"
        new = run.wrapper("GdipBitmapGetPixel", sig, attrs)
        self.assertNotEqual(old, new)
        self.assertIn("(x as i128) > 17", new)
        self.assertIn("|| (bitmap.is_null())", new)
        self.assertNotIn("|| (bitmap.is_null())", old)
        attrs["ensures"].pop(0)
        with self.assertRaises(ValueError):
            run.wrapper("GdipBitmapGetPixel", sig, attrs)

    def test_poststate_and_quantifiers(self):
        self.assertIn("name.contains(&0)", self.source)
        self.assertIn("types.len() == old_length", self.source)
        self.assertIn(".all(|row|", self.source)
        self.assertIn("!valid(gp::Status(22)) && !valid(gp::Status(-1))", self.source)
        with self.assertRaises(ValueError):
            run.emit("forall<i: Int> 0 <= i ==> (^name)@[i]@ == 0")

    def test_exact_event_counts(self):
        rows = run.observe({"A", "B"}, "B 0\nA 0\nA 2\n")
        self.assertEqual(rows, [
            {"id": run.PREFIX + "A", "calls": 2, "kind": "contract", "successes": 1},
            {"id": run.PREFIX + "B", "calls": 1, "kind": "contract", "successes": 1},
        ])

    def test_incomplete_or_mutated_traces_are_rejected(self):
        for log in ("A 0\n", "A 0\nB 0\nC 0", "A 0\nB -1", "A 22\nB 0", "A 0\nB"):
            with self.subTest(log=log), self.assertRaises(ValueError):
                run.observe({"A", "B"}, log)

    @unittest.skipUnless(shutil.which("rustc"), "Rust compiler unavailable for predicate tests")
    def test_run_translated_predicates_on_mutated_values(self):
        # Compile and evaluate the exact expressions without loading Windows
        # or generating any event log. The stand-in is only the Status layout.
        pre = run.emit(self.specs["GdipBitmapGetPixel"][1]["requires"][0])
        post = run.emit(self.specs["GdipBitmapGetPixel"][1]["ensures"][1])
        family = run.emit(self.specs["GdipGetFamilyName"][1]["ensures"][2])
        source = """
#![allow(dead_code)]
mod gp { pub struct Status(pub i32); }
""" + run.models() + """
fn main() {
    for s in -1..=22 {
        assert_eq!(logic::status(gp::Status(s)), (0..=21).contains(&s));
    }
    let coords = |x: i32, y: i32| PRE;
    assert!(coords(0, i32::MAX));
    assert!(!coords(-1, 0));
    let outputs = |result: gp::Status, bitmap: *const u8, color: *mut u32| POST;
    assert!(outputs(gp::Status(0), &0, &mut 0));
    assert!(!outputs(gp::Status(0), &0, std::ptr::null_mut()));
    assert!(outputs(gp::Status(2), &0, std::ptr::null_mut()));
    let terminated = |result: gp::Status, name: [u16; 32]| FAMILY;
    let mut name = [1; 32];
    assert!(!terminated(gp::Status(0), name));
    name[31] = 0;
    assert!(terminated(gp::Status(0), name));
    assert!(logic::buffer(usize::MAX, 1));
    assert!(!logic::buffer(usize::MAX, 2));
    assert!(!logic::buffer(0, 1));
    assert!(logic::buffer(0, 0));
    assert!(logic::scanlines(None, 1, 1, 0, 0x26200a));
    assert!(logic::scanlines(Some(&1), 1, 1, 4, 0x26200a));
    assert!(!logic::scanlines(Some(&1), 1, 1, 2, 0x26200a));
    assert!(!logic::scanlines(Some(4usize as *const u8), 1, 2, -4, 0x26200a));
}
""".replace("PRE", pre).replace("POST", post).replace("FAMILY", family)
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            test = folder / "predicates.rs"
            exe = folder / "predicates.exe"
            test.write_text(source, encoding="utf-8")
            subprocess.run(["rustc", "--edition=2024", str(test), "-o", str(exe)], check=True)
            subprocess.run([str(exe)], check=True)
