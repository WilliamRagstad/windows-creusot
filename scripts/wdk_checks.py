#!/usr/bin/env python3
"""Check WDK clauses against independent fixtures without calling native entry points."""
import ast
import datetime
import operator
import re
import runpy
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
WDK = ROOT / "specs/src/windows/Wdk"


def specs(area, filename="operations.rs"):
    """Read the selected declarations, never treating an unrecognized clause as success."""
    body = (WDK / area / filename).read_text()
    table = {}
    for part in body.split(";"):
        name = re.search(r"unsafe fn (\w+)", part)
        if name:
            clauses = re.findall(r"#\[(requires|ensures)\((.*?)\)\]", part, re.S)
            table[name[1]] = [(kind, " ".join(term.split())) for kind, term in clauses]
    return table


def arithmetic(term, values):
    """Only integer addition and multiplication in these exact output equations."""
    operators = {ast.Add: operator.add, ast.Mult: operator.mul}

    def evaluate(node):
        if isinstance(node, ast.BinOp) and type(node.op) in operators:
            return operators[type(node.op)](evaluate(node.left), evaluate(node.right))
        if isinstance(node, ast.Name):
            return values[node.id]
        if isinstance(node, ast.Constant) and type(node.value) is int:
            return node.value
        raise ValueError(f"unreviewed term {term}")

    return evaluate(ast.parse(term.replace("@", ""), mode="eval").body)


def rhs(table, name, lhs="result@"):
    [equation] = [expr for kind, expr in table[name] if kind == "ensures"]
    left, right = equation.split(" == ")
    if left != lhs:
        raise ValueError(f"unexpected projection {left}")
    return right


def sid_status(clauses, argument, value, status):
    """Check all return implications, rejecting any unexpected predicate form."""
    compare = {"<=": operator.le, ">=": operator.ge, "<": operator.lt, ">": operator.gt}
    active = []
    for kind, term in clauses:
        if kind != "ensures":
            continue
        if " ==> " in term:
            test, term = term.split(" ==> ")
            guard = re.fullmatch(argument + r"@ (<=|>=|>|<) (\d+)", test)
            if not guard:
                raise ValueError(f"unrecognized guard {test}")
            if not compare[guard[1]](value, int(guard[2])):
                continue
        accepted = set()
        for branch in term.split(" || "):
            if branch == "result.0@ == 0":
                accepted.add("STATUS_SUCCESS")
            else:
                test = re.fullmatch(r"result == windows::Win32::Foundation::(STATUS_\w+)", branch)
                if not test:
                    raise ValueError(f"unrecognized return branch {branch}")
                accepted.add(test[1])
        active.append(status in accepted)
    if not active:
        raise ValueError(f"no constraints on {argument}={value}")
    return all(active)


class WdkContracts(unittest.TestCase):
    files = specs("Storage/FileSystem")

    def test_calendar_epochs_and_full_unsigned_range(self):
        for epoch in (1970, 1980):
            term = rhs(self.files, f"RtlSecondsSince{epoch}ToTime")
            for seconds in (0, 1, 86399, 86400, 951782400, 2**31 - 1, 2**31, 2**32 - 1):
                origin = datetime.datetime(1601, 1, 1)
                stamp = datetime.datetime(epoch, 1, 1) + datetime.timedelta(seconds=seconds)
                expected = (stamp - origin) // datetime.timedelta(seconds=1) * 10_000_000
                self.assertEqual(arithmetic(term, {"seconds": seconds}), expected)
                self.assertNotEqual(arithmetic(term, {"seconds": seconds}), 0)
                self.assertNotEqual(arithmetic(term, {"seconds": seconds}), expected + 1)

    def test_sid_layout(self):
        size = rhs(self.files, "RtlLengthRequiredSid")
        location = rhs(self.files, "RtlSubAuthoritySid", "result.addr_logic()@")
        location = location.replace("sid.0.addr_logic()@", "base")
        for count in range(16):
            raw = bytes([1, count]) + (5).to_bytes(6, "big")
            raw += b"".join((0x1200 + i).to_bytes(4, "little") for i in range(count))
            self.assertEqual(arithmetic(size, {"count": count}), len(raw))
            for i in range(count):
                offset = arithmetic(location, {"index": i, "base": 4096}) - 4096
                self.assertEqual(int.from_bytes(raw[offset:offset+4], "little"), 0x1200 + i)

    def test_sid_success_and_failure_mutants(self):
        allocate = self.files["RtlAllocateAndInitializeSid"]
        initialize = self.files["RtlInitializeSid"]
        copy = self.files["RtlCopySid"]
        for count in range(256):
            self.assertEqual(sid_status(allocate, "count", count, "STATUS_SUCCESS"), count <= 8)
            self.assertEqual(sid_status(allocate, "count", count, "STATUS_INVALID_SID"), count > 8)
            self.assertEqual(sid_status(initialize, "count", count, "STATUS_SUCCESS"), count <= 15)
            self.assertEqual(sid_status(initialize, "count", count, "STATUS_INVALID_PARAMETER"),
                             count > 15)
        for capacity in range(70):
            self.assertEqual(sid_status(copy, "capacity", capacity, "STATUS_SUCCESS"), capacity >= 8)
            self.assertEqual(sid_status(copy, "capacity", capacity, "STATUS_BUFFER_TOO_SMALL"),
                             capacity < 68)

    def test_wfp_projection_and_optional_output_slots(self):
        area = "NetworkManagement/WindowsFilteringPlatform"
        table = specs(area)
        package, _ = runpy.run_path(str(ROOT / "scripts/check-bindings.py"))["packages"]()
        module = Path(package["manifest_path"]).parent / "src/Windows/Wdk" / area / "mod.rs"
        targets = dict((name, dll) for dll, name in re.findall(
            r'windows_core::link!\("([^"]+)" "system" fn (\w+)\(', module.read_text()
        ))
        self.assertEqual(set(targets) - {"FwpmFreeMemory0"}, set(table))
        for name, clauses in table.items():
            user_mode = targets[name] == "fwpuclnt.dll"
            self.assertEqual(("ensures", "crate::models::wdk::management_result(result)") in clauses,
                             user_mode, name)
            if "GetSecurityInfo" in name:
                self.assertIn(("requires", "!securitydescriptor.is_null_logic()"), clauses)
                for optional in ("sidowner", "sidgroup", "dacl", "sacl"):
                    self.assertNotIn(("requires", f"!{optional}.is_null_logic()"), clauses)
            if re.search(r"Enum\d+$", name):
                self.assertIn(("requires", "!entries.is_null_logic()"), clauses)
                self.assertTrue(any("entries.addr_logic() !=" in term for _, term in clauses))

    def test_nt_zw_pairs_and_timeout(self):
        for area in ("Memory", "Registry", "Threading", "SystemInformation"):
            table = specs("System/" + area)
            for name in table:
                if not name.startswith("Nt"):
                    continue
                companion = "Zw" + name[2:]
                if name == "NtWaitForSingleObject":
                    self.assertTrue(any("!timeout.is_null_logic()" in t for _, t in table[name]))
                    self.assertTrue(any("None => false" in t for _, t in table[companion]))
                else:
                    self.assertEqual(table[name], table[companion], name)

    def test_zero_capacity_registry_probes(self):
        table = specs("System/Registry")
        for prefix in ("Nt", "Zw"):
            for action in ("Enumerate", "Query"):
                for kind in ("Key", "ValueKey"):
                    clauses = table[prefix + action + kind]
                    self.assertIn(("ensures", "length@ == 0 ==> result.0@ < 0"), clauses)
                    self.assertTrue(any("output_extent" in term for _, term in clauses))

    def test_kernel_wait_indices(self):
        table = specs("System/SystemServices", "kernel.rs")
        wait = table["KeWaitForMultipleObjects"]
        self.assertIn(("requires", "0 < objects@.len() && objects@.len() <= 64"), wait)
        self.assertTrue(any("objects@.len() > 3 ==> match blocks" in q for _, q in wait))
        self.assertIn(("ensures", "crate::models::wdk::wait_outcome(objects@.len(), kind.0@ == 1, timeout, result)"), wait)
        model = (ROOT / "specs/src/models/wdk.rs").read_text()
        body = model.split("pub fn wait_outcome(", 1)[1].split("\n}", 1)[0]
        branches = " ".join(body.split(";", 1)[1].rsplit("}", 1)[0].split()).split(" || ")
        self.assertEqual(branches, [
            "status.0@ == 0",
            "(any && 0 < status.0@ && status.0@ < count)",
            "(128 <= status.0@ && status.0@ < 128 + count)",
            "status == windows::Win32::Foundation::STATUS_ALERTED",
            "status == windows::Win32::Foundation::STATUS_USER_APC",
            "(timed && status == windows::Win32::Foundation::STATUS_TIMEOUT)",
        ])
        for count in (1, 3, 4, 63, 64):
            ordinary = set(range(count))
            abandoned = {128 + n for n in range(count)}
            self.assertFalse(ordinary & abandoned)
            self.assertTrue(all((code & 63) < count for code in ordinary | abandoned))
            self.assertFalse({192, 257, 258} & (ordinary | abandoned))

    def test_kernel_ordering_and_conversion(self):
        kernel = specs("System/SystemServices", "kernel.rs")
        files = specs("Storage/FileSystem", "kernel.rs")
        self.assertEqual(len(kernel) + len(files), 48)
        for name in ("ClfsLsnLess", "ClfsLsnGreater", "RtlCompareUnicodeString", "RtlCompareString"):
            self.assertIn(("ensures", "first == second ==> result@ == 0"),
                          [(k, q.replace("left", "first").replace("right", "second")) for k, q in kernel[name]])
        self.assertIn(("ensures", "left == right ==> result@ != 0"), kernel["ClfsLsnEqual"])
        self.assertIn(("ensures", "result@ % 512 == 0"), kernel["ClfsLsnBlockOffset"])
        self.assertIn(("ensures", "result@ < 512"), kernel["ClfsLsnRecordSequence"])
        self.assertEqual(files["RtlRandom"], files["RtlRandomEx"])
        self.assertEqual(files["RtlRandomEx"], [
            ("requires", "!seed.is_null_logic() && seed.addr_logic()@ % 4 == 0")
        ])
        for name in ("RtlxOemStringToUnicodeSize", "RtlxAnsiStringToUnicodeSize"):
            self.assertIn(("ensures", "result@ % 2 == 0"), (kernel | files)[name])

    def test_kernel_buffer_and_descriptor_guards(self):
        kernel = specs("System/SystemServices", "kernel.rs")
        files = specs("Storage/FileSystem", "kernel.rs")
        self.assertEqual(kernel["HalGetBusDataByOffset"], kernel["HalSetBusDataByOffset"])
        self.assertIn(("ensures", "result@ <= length@"), kernel["HalGetBusDataByOffset"])
        self.assertIn(("requires", "8 <= length@ && length@ <= u16::MAX@ && length@ % 4 == 0"),
                      files["RtlCreateAcl"])
        self.assertEqual(files["RtlGetDaclSecurityDescriptor"], files["RtlGetSaclSecurityDescriptor"])
        outputs = {
            "RtlGetDaclSecurityDescriptor": "present", "RtlGetSaclSecurityDescriptor": "present",
            "RtlGetGroupSecurityDescriptor": "group", "RtlGetOwnerSecurityDescriptor": "owner",
            "RtlUnicodeStringToInteger": "value", "RtlGUIDFromString": "guid", "RtlStringFromGUID": "text",
        }
        for name, output in outputs.items():
            clauses = (files | kernel)[name]
            self.assertTrue(any(kind == "requires" and f"!{output}.is_null_logic()" in expr
                                for kind, expr in clauses), name)
            self.assertFalse(any(kind == "ensures" and f"{output}.is_null_logic()" in expr
                                 for kind, expr in clauses), name)


if __name__ == "__main__":
    unittest.main()
