#!/usr/bin/env python3
"""Exercise the actual GDI+ declarations and numeric logic on portable fixtures."""
import ast
import ctypes
import operator
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gdiplus_contracts as gp

MODEL = (gp.ROOT / "specs/src/models/gdiplus.rs").read_text()


def model(name):
    body = MODEL.split(f"pub fn {name}(", 1)[1].split("\n}", 1)[0].split("pearlite! {", 1)[1]
    return " ".join(body.rsplit("}", 1)[0].split())


def arithmetic(term, **values):
    """Reject any Pearlite outside the tiny integer expression grammar in these tests."""
    operations = {
        ast.Mult: operator.mul, ast.Add: operator.add, ast.Sub: operator.sub,
        ast.Div: operator.floordiv, ast.Mod: operator.mod, ast.Eq: operator.eq,
        ast.NotEq: operator.ne, ast.Lt: operator.lt, ast.LtE: operator.le,
        ast.Gt: operator.gt, ast.GtE: operator.ge,
    }

    def check(node):
        if isinstance(node, ast.Name):
            return values[node.id]
        if isinstance(node, ast.Constant) and type(node.value) is int:
            return node.value
        if isinstance(node, ast.BinOp):
            return operations[type(node.op)](check(node.left), check(node.right))
        if isinstance(node, ast.Compare) and len(node.ops) == 1:
            return operations[type(node.ops[0])](check(node.left), check(node.comparators[0]))
        if isinstance(node, ast.BoolOp):
            combine = {ast.And: all, ast.Or: any}[type(node.op)]
            return combine(check(n) for n in node.values)
        raise ValueError(f"unreviewed term {term}")

    text = term.replace(".0@", "").replace("@", "").replace("&&", " and ").replace("||", " or ")
    text = text.replace("usize::MAX", "maximum").replace("usize::BITS", "bits")
    return check(ast.parse(text, mode="eval").body)


class GdiPlusContracts(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.projection = gp.binding_source()
        cls.clauses = {}
        for file in gp.OUT.glob("flat_*.rs"):
            for block in file.read_text().split("\n\n"):
                [name] = re.findall(r"unsafe fn (\w+)", block)
                attrs = re.findall(r"#\[(requires|ensures)\((.*?)\)\]", block)
                if name in cls.clauses or not attrs:
                    raise ValueError(name)
                cls.clauses[name] = attrs

    def clause(self, name, contains, kind="requires"):
        [term] = [t for k, t in self.clauses["Gdip" + name] if kind == k and contains in t]
        return term

    def test_locked_projection_and_drift(self):
        for path, contents in gp.generate(self.projection).items():
            self.assertEqual(contents, path.read_text())
        with self.assertRaisesRegex(ValueError, "signatures changed"):
            gp.generate(self.projection.replace("GdipSetPenWidth(", "GdipRenamed(", 1))
        expected = set(re.findall(r"^pub unsafe fn (\w+).* -> Status", self.projection, re.M))
        constrained = {n for n, clauses in self.clauses.items()
                       if ("ensures", gp.MODEL + "status(result)") in clauses}
        self.assertEqual(expected, constrained)
        self.assertEqual(len(expected), 623)
        self.assertEqual(set(self.clauses) - constrained, {"GdipEmfToWmfBits"})
        for name, clauses in self.clauses.items():
            self.assertTrue(len(clauses) > 1, name)

    def test_enum_and_failure_boundary(self):
        codes = set(map(int, re.findall(r": Status = Status\((\d+)\);", self.projection)))
        self.assertEqual(codes, {i for i in range(-4, 32) if arithmetic(model("status"), value=i)})
        for name, args in [("BitmapGetPixel", ["bitmap", "color"]), ("BitmapSetPixel", ["bitmap"]),
                           ("GetNearestColor", ["graphics", "argb"]), ("lusStartup", ["token", "input"])]:
            # ReactOS winetests image.c / graphics.c and GdiplusStartup SAL
            term = self.clause(name, "==>", "ensures")
            self.assertEqual(term, "result.0@ == 0 ==> " + " && ".join(f"!{a}.is_null_logic()" for a in args))
        for name, args in [("BitmapLockBits", ["rect"]), ("GetRegionHRgn", ["graphics"]),
                           ("DrawImageFX", ["xform", "effect", "imageattributes"]),
                           ("GetPathWorldBoundsI", ["matrix", "pen"]),
                           ("MeasureString", ["codepointsfitted", "linesfilled", "stringformat"]),
                           ("DrawImagePointsRect", ["callbackdata", "imageattributes"])]:
            for a in args:
                self.assertNotIn(f"{a}.is_null_logic()", str(self.clauses["Gdip" + name]))
        self.assertEqual(self.clause("SetImageAttributesWrapMode", "clamp"), "!clamp")

    def test_null_transform_no_op(self):
        # ReactOS gdiplus brush.c 514-516 and graphicspath.c 1299-1300.
        # A null matrix was accepted with a valid brush / empty path.
        for name, receiver in [("MultiplyLineTransform", "brush"), ("TransformPath", "path")]:
            self.assertEqual(self.clause(name, "==>", "ensures"),
                             f"result.0@ == 0 ==> !{receiver}.is_null_logic()")
            self.assertNotIn("!matrix.is_null_logic()", str(self.clauses["Gdip" + name]))
        self.assertIn("!matrix.is_null_logic()", self.clause("TransformRegion", "==>", "ensures"))

    def test_signed_counts_and_geometry(self):
        fixtures = {
            "AddPathBeziers": {4, 7, 10}, "DrawBeziersI": {4, 7, 10},
            "WarpPath": {3, 4}, "DrawImagePointsRectI": {3},
            "EnumerateMetafileDestPoints": {3}, "SetPenCompoundArray": {2, 4, 6, 8, 10},
        }
        for name, allowed in fixtures.items():
            [term] = [t for k, t in self.clauses["Gdip" + name]
                      if k == "requires" and "count@" in t and "buffer(" not in t]
            self.assertEqual(allowed, {i for i in range(-1, 11) if arithmetic(term, count=i)})
        term = self.clause("DrawCurve3I", "numberofsegments")
        for a, b, good in [(0, 5, True), (2, 3, True), (3, 3, False), (0, 0, False),
                           (-1, 4, False), (2**31 - 1, 2**31 - 1, False)]:
            self.assertEqual(good, arithmetic(term, count=6, offset=a, numberofsegments=b))
        term = self.clause("SetStringFormatMeasurableCharacterRanges", "0 <=")
        self.assertEqual({i for i in range(-1, 35) if arithmetic(term, rangecount=i)}, set(range(33)))

    def test_nonwrapping_ranges_and_codec_layout(self):
        # Use native ctypes alignment for the two GUIDs, four UINTs and seven pointers.
        class Codec(ctypes.Structure):
            _fields_ = [("ids", ctypes.c_uint32 * 8), ("labels", ctypes.c_void_p * 5),
                        ("fields", ctypes.c_uint32 * 4), ("sig", ctypes.c_void_p * 2)]
        for bits in (32, 64):
            maximum = 2**bits - 1
            for addr, size, good in [(0, 0, True), (0, 1, False), (maximum, 1, True),
                                     (maximum - 7, 8, True), (maximum - 7, 9, False), (1, -1, False)]:
                self.assertEqual(good, arithmetic(model("buffer"), address=addr, bytes=size, maximum=maximum))
            stride = {32: 76, 64: 104}[bits]
            if bits == 8 * ctypes.sizeof(ctypes.c_void_p):
                self.assertEqual(ctypes.sizeof(Codec), stride)
            for size, good in [(3 * stride - 1, False), (3 * stride, True), (3 * stride + 1, True)]:
                self.assertEqual(good, arithmetic(model("codec_table"), count=3, bytes=size, bits=bits))

    def test_modes_and_reserved_bits(self):
        self.assertEqual({1, 2, 3, 5, 6, 7}, {i for i in range(32) if arithmetic(model("lock_mode"), flags=i)})
        known = [int(x) for x in re.findall(r": StringFormatFlags = StringFormatFlags\((-?\d+)\);",
                                             self.projection)]
        sign, formula = model("string_format").split("; ")
        self.assertEqual(sign, "let low = if flags@ < 0 { flags@ + 2147483648 } else { flags@ }")
        for i in range(32):
            flag = ctypes.c_int32(1 << i).value
            self.assertEqual(flag in known, arithmetic(formula, low=flag & 0x7fff_ffff))
        for name, key, expected in [("SetLineWrapMode", "wrapmode", {0, 1, 2, 3}),
                                    ("SetTextureWrapMode", "wrapmode", {0, 1, 2, 3, 4}),
                                    ("SetPenDashCap197819", "dashcap", {0, 2, 3})]:
            term = self.clause(name, key)
            self.assertEqual(expected, {i for i in range(-1, 6) if arithmetic(term, **{key: i})})
        term = self.clause("SetImageAttributesGamma", "r#type").replace("r#type", "category")
        self.assertEqual(set(range(5)), {i for i in range(-1, 8) if arithmetic(term, category=i)})

    def test_pixel_formats(self):
        # Reconstruct the SDK layout from component widths and flag sets.
        index, gdi, alpha, premul, extended, canonical = (1 << n for n in range(16, 22))
        flags = [index | gdi] * 3 + [extended, gdi, gdi, gdi | alpha, gdi, gdi,
                                    gdi | alpha | canonical, gdi | alpha | premul, extended,
                                    extended | alpha | canonical, extended | alpha | premul, 0]
        widths = [1, 4, 8, 16, 16, 16, 16, 24, 32, 32, 32, 48, 64, 64, 32]
        expected = {i | (bits << 8) | f for i, (bits, f) in enumerate(zip(widths, flags), start=1)}
        formula = model("pixel_format")
        self.assertEqual(expected, {int(v, 16) for v in re.findall(r"0x[0-9a-f]+", formula)})
        for value in expected:
            self.assertTrue(arithmetic(formula, format=value))
            self.assertFalse(arithmetic(formula, format=value | (1 << 24)))
        self.assertFalse(arithmetic(formula, format=0))
        self.assertIn("format@ == 0 ||", self.clause("CloneBitmapAreaI", "pixel_format"))
        self.assertNotIn("format@ == 0 ||", self.clause("CreateBitmapFromScan0", "pixel_format"))

    def test_histogram_and_alpha_matrix(self):
        self.assertIn("histogram(format, numberofentries, channel0, channel1, channel2, channel3)",
                      self.clause("BitmapGetHistogram", "histogram"))
        formula = model("histogram")
        self.assertIn("entries@ == 256 && buffer(ch0.addr_logic(), 1024)", formula)
        conditions = re.findall(r"if (format\.0@ <= \d)", formula)
        self.assertEqual(len(conditions), 2)
        for selector, expected in enumerate([4, 4, 3, 1, 1, 1, 1, 1]):
            two_more, fourth = (arithmetic(c, format=selector) for c in conditions)
            self.assertEqual(expected, 1 + 2 * two_more + fourth)
        self.assertIn("ch1.is_null_logic() && ch2.is_null_logic()", formula)
        self.assertIn("else { ch3.is_null_logic() }", formula)
        self.assertEqual(self.clause("SetImageAttributesColorMatrix", "graymatrix"),
                         "enableflag && flags.0@ == 2 ==> !graymatrix.is_null_logic()")

    def test_mutable_slice_conversions(self):
        for name, arg, ty in [("GetPathTypes", "types", "i32"), ("GetRegionData", "buffer", "u32"),
                              ("GetFontCollectionFamilyList", "gpfamilies", "i32")]:
            self.assertEqual(self.clause(name, arg), f"(*{arg})@.len() <= {ty}::MAX@")
            self.assertEqual(self.clause(name, ".len()", "ensures"), f"(^{arg})@.len() == (*{arg})@.len()")
        self.assertIn("None => true, Some(b) => result@ <= (*b)@.len()",
                      self.clause("EmfToWmfBits", "match", "ensures"))
        self.assertIn("(^name)@[i]@ == 0", self.clause("GetFamilyName", "exists", "ensures"))


if __name__ == "__main__":
    unittest.main()
