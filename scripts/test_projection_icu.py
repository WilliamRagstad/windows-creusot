"""Portable ICU projection fixtures and optional pinned SDK cross-check."""

from collections import defaultdict
from hashlib import sha256
import os
from pathlib import Path
import re
import unittest

import projection_icu as icu


def wrapper(name, params, args):
    return (
        f"unsafe fn {name}({params}) -> i32",
        f'windows_core::link!("icuuc.dll" "C" fn {name}({params}) -> i32);\n'
        f"unsafe {{ {name}({args}) }}",
    )


class IcuRules(unittest.TestCase):
    def test_exact_status_cell(self):
        for status in ("perrorcode", "status", "ec", "err", "errorcode"):
            sig, body = wrapper("ufmt", f"{status}: *mut UErrorCode", status + " as _")
            self.assertEqual(icu.clauses(sig, body), ([
                f"!{status}.is_null_logic()",
                f"{status}.addr_logic()@ % 4 == 0",
                f"{status}.addr_logic()@ + 4 <= usize::MAX@ + 1",
            ], []))

    def test_no_match_on_drift(self):
        sig, body = wrapper("ufmt", "err: *mut UErrorCode", "err as _")
        for old, new in (("icuuc.dll", "custom.dll"), ("ufmt", "another"),
                         ("*mut", "*const"), ("err as _", "other as _"),
                         ('"C"', '"system"')):
            self.assertEqual(icu.clauses(sig, body.replace(old, new)), ([], []))
        self.assertEqual(icu.clauses(sig.replace("*mut", "*const"), body), ([], []))

    def test_variadic_status_and_indirect_length(self):
        # The projected Rust wrapper omits the native trailing ellipsis.
        sig, body = wrapper("u_formatMessage", "pattern: *const u16, patternlength: i32, "
                            "status: *mut UErrorCode", "pattern, patternlength, status as _")
        body = body.replace("UErrorCode)", "UErrorCode, ...)")
        pre, _ = icu.clauses(sig, body)
        self.assertIn("0 <= patternlength@", pre)
        indirect = body.replace("patternlength, status as _", "otherlength, status as _")
        pre, _ = icu.clauses(sig, indirect)
        self.assertEqual(len(pre), 3)
        self.assertIn("!status.is_null_logic()", pre)

    def test_spans_and_renamed_result(self):
        pre, post = icu.clauses(*wrapper(
            "example", "src: *const u16, length: i32, result: *mut u16, "
            "resultlength: i32, status: *mut UErrorCode",
            "src, length, result as _, resultlength, status as _"))
        self.assertFalse(post)
        self.assertEqual(len(pre), 11)
        self.assertIn("0 <= length@", pre)
        self.assertIn("length@ > 0 ==> !src.is_null_logic() && src.addr_logic()@ % 2 == 0", pre)
        self.assertIn("arg_result.addr_logic()@ + 2 * resultlength@ <= usize::MAX@ + 1", pre)
        self.assertIn("length@ > 0 ==> (src.addr_logic()@ + 2 * length@ <= status.addr_logic()@"
                      " || status.addr_logic()@ + 4 <= src.addr_logic()@)", pre)

    def test_append_capacity_and_offsets(self):
        pre, _ = icu.clauses(*wrapper(
            "unorm2_append", "first: *mut u16, firstlength: i32, firstcapacity: i32, "
            "second: *const u16, secondlength: i32, perrorcode: *mut UErrorCode",
            "first as _, firstlength, firstcapacity, second, secondlength, perrorcode as _"))
        self.assertIn("firstlength@ <= firstcapacity@", pre)
        self.assertIn("first.addr_logic()@ + 2 * firstcapacity@ <= usize::MAX@ + 1", pre)
        self.assertIn("0 <= secondlength@", pre)
        self.assertIn("first.addr_logic()@ + 2 * firstcapacity@ <= second.addr_logic()@ || "
                      "second.addr_logic()@ + 2 * secondlength@ <= first.addr_logic()@", pre)
        pre, _ = icu.clauses(*wrapper(
            "example", "sourcelimit: *const u16, offsetindex: i32, err: *mut UErrorCode",
            "sourcelimit, offsetindex, err"))
        self.assertEqual(len(pre), 3)


@unittest.skipUnless(os.getenv("ICU_HEADER") and os.getenv("WINDOWS_GLOBALIZATION_RS"),
                     "set ICU_HEADER and WINDOWS_GLOBALIZATION_RS for SDK verification")
class SdkProjection(unittest.TestCase):
    def test_native_declarations(self):
        from projection import FUNC, dedicated

        raw = Path(os.environ["ICU_HEADER"]).read_bytes()
        self.assertEqual(sha256(raw).hexdigest(),
                         "b6bc444570b0f74b34c071c012fd85eba00d8f88d44e8dd1d1e1088e42ef3754")
        header = re.sub(r"/\*.*?\*/|//[^\n]*", "", raw.decode(), flags=re.S)
        source = Path(os.environ["WINDOWS_GLOBALIZATION_RS"]).read_text()
        reviewed = dedicated()
        rows = {}
        for match in FUNC.finditer(source):
            name = match["name"]
            if match["i"] or "windows::Win32::Globalization::" + name in reviewed:
                continue
            signature = " ".join(match["sig"].split())
            pre, post = icu.clauses(signature, match["body"])
            self.assertEqual(bool(pre), "*mut UErrorCode" in signature, name)
            self.assertFalse(post, name)
            if pre:
                rows[name] = (icu._params(icu._PUBLIC.match(signature)[2]), pre)
        self.assertEqual(len(rows), 586)
        self.assertEqual(sum(len(pre) > 3 for _, pre in rows.values()), 169)
        self.assertEqual(sum(len(pre) for _, pre in rows.values()), 2633)
        declarations = defaultdict(list)
        pattern = r"\b(" + "|".join(rows) + r")\s*\(([^;{}]*?)\)\s*;"
        for name, params in re.findall(pattern, header):
            declarations[name].append([p.strip() for p in params.split(",") if p.strip() != "..."])
        count = 0
        for name, (params, pre) in rows.items():
            status = next(i for i, (_, ty) in enumerate(params) if ty == "*mut UErrorCode")
            spans = []
            for i, (arg, ty) in enumerate(params):
                if ty not in ("*const u16", "*mut u16"):
                    continue
                var = "arg_result" if arg == "result" else arg
                if any(f"!{var}.is_null_logic()" in c for c in pre):
                    spans.append(i)
            count += len(spans)
            self.assertTrue(any(
                len(c) == len(params) and re.search(r"\bUErrorCode\s*\*", c[status])
                and all(re.search(r"\b(?:UChar|uint16_t)\s*\*", c[i])
                        and re.search(r"\bint32_t\b", c[i + 1]) for i in spans)
                for c in declarations[name]), name)
        self.assertEqual(count, 217)


if __name__ == "__main__":
    unittest.main()
