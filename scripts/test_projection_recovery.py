"""Portable checks and an optional audit against the locked Windows sources."""
import csv
import os
from pathlib import Path
import re
import unittest

import projection_recovery as r


def rules(name):
    return r.clauses(*r.binding(name))


class RecoveryTests(unittest.TestCase):
    def test_exact_link_and_call(self):
        sig = "unsafe fn RtlFreeNonVolatileToken(nvtoken: *const core::ffi::c_void) -> u32"
        body = ('windows_core::link!("ntdll.dll" "system" fn RtlFreeNonVolatileToken('
                'nvtoken : *const core::ffi::c_void) -> u32);\n    unsafe { RtlFreeNonVolatileToken(nvtoken) }')
        self.assertIn("nvtoken.addr_logic()@ != usize::MAX@", r.clauses(r.NV, sig, body)[0])
        self.assertEqual(r.clauses(r.SR, sig, body), ([], []))
        self.assertEqual(r.clauses(r.NV, sig.replace("u32", "i32"), body), ([], []))
        for a, b in [("ntdll.dll", "other.dll"), ("system", "C"), ("*const", "*mut"),
                     ("(nvtoken)", "(other)"), ("-> u32", "-> i32")]:
            self.assertEqual(r.clauses(r.NV, sig, body.replace(a, b)), ([], []))

    def test_unsigned_statuses(self):
        self.assertEqual(len(r.BINDINGS), 10)
        for (gate, sig, body), name in r.BINDINGS.items():
            pre, post = r.clauses(gate, sig, body)
            self.assertTrue(pre, name)
            if gate == r.NV:
                allowed = {0, 0xC000000D}
                if name == "RtlGetNonVolatileToken":
                    allowed.update({0xC0000004, 0xC0000022})
                self.assertEqual(len(post), 1)
                self.assertEqual(set(post[0].split(" || ")), {f"result@ == {n}" for n in allowed})
            else:
                self.assertFalse(post, name)

    def test_flush_slice(self):
        gate, sig, body = r.binding("RtlFlushNonVolatileMemoryRanges")
        pre, _ = r.clauses(gate, sig, body)
        self.assertIn("flags@ <= 1", pre)
        self.assertIn("forall<i: Int> 0 <= i && i < nvranges@.len()", pre[-1])
        self.assertIn("nvranges@[i].BaseAddress.addr_logic()@ + nvranges@[i].Length@", pre[-1])
        self.assertEqual(r.clauses(gate, sig, body.replace("nvranges.len()", "1")), ([], []))
        self.assertEqual(rules("RtlDrainNonVolatileFlush")[0], ["!nvtoken.is_null_logic()"])

    def test_copy_and_fill(self):
        write = rules("RtlWriteNonVolatileMemory")[0]
        self.assertIn("flags@ <= 3 || flags@ == 257", write)
        self.assertIn("source.addr_logic()@ + size@ <= nvdestination.addr_logic()@ || "
                      "nvdestination.addr_logic()@ + size@ <= source.addr_logic()@", write)
        fill = rules("RtlFillNonVolatileMemory")[0]
        self.assertIn("(1 <= flags@ && flags@ <= 3) || flags@ == 257", fill)
        self.assertFalse(any("is_aligned_logic" in clause for clause in write + fill))

    def test_packed_records(self):
        for suffix, width in [("A", 64), ("W", 512)]:
            pre, _ = rules("SRSetRestorePoint" + suffix)
            self.assertIn(f"prestoreptspec.addr_logic()@ + {16 + width} <= usize::MAX@ + 1", pre[0])
            self.assertIn("psmgrstatus.addr_logic()@ + 12 <= usize::MAX@ + 1", pre[1])
            self.assertIn(" || ", pre[2])
        self.assertEqual(rules("SRRemoveRestorePoint"), (["dwrpnum@ > 0"], []))

    @unittest.skipUnless(os.getenv("WINDOWS_RECOVERY_SRC"), "set WINDOWS_RECOVERY_SRC to src/Windows")
    def test_feature_routing(self):
        from projection import ROOT, generate_module
        with (ROOT / "metadata/windows-inventory.csv").open() as f:
            rows = {r["feature"]: r for r in csv.DictReader(f)}
        for gate, expected in [(r.NV, (7, 21, 7)), (r.SR, (3, 7, 0))]:
            row = rows[gate]
            path = Path(os.environ["WINDOWS_RECOVERY_SRC"]).joinpath(*row["namespace"].split("::")[1:], "mod.rs")
            missing = []
            text, _, counts = generate_module(path.read_text(), row, set(), missing, {})
            self.assertEqual(missing, [])
            self.assertEqual((counts["domain_calls"], counts["domain_clauses"], counts["result_clauses"]), expected)
            if gate == r.NV:
                self.assertIn('#[cfg(any(target_arch = "aarch64", target_arch = "arm64ec", '
                              'target_arch = "x86_64"))]\nwin32_spec!', text)

    @unittest.skipUnless(os.getenv("WINDOWS_RECOVERY_SRC"), "set WINDOWS_RECOVERY_SRC to src/Windows")
    def test_pinned_bindings(self):
        from projection import FUNC
        paths = {r.NV: "Win32/System/Memory/NonVolatile", r.SR: "Win32/System/Restore"}
        names = set()
        for gate, path in paths.items():
            source = (Path(os.environ["WINDOWS_RECOVERY_SRC"]) / path / "mod.rs").read_text()
            for m in FUNC.finditer(source):
                if not m["i"]:
                    self.assertTrue(r.clauses(gate, " ".join(m["sig"].split()), m["body"])[0], m["name"])
                    names.add(m["name"])
        self.assertEqual(names, set(r.PARAMETERS))
        restore = (Path(os.environ["WINDOWS_RECOVERY_SRC"]) / paths[r.SR] / "mod.rs").read_text()
        self.assertEqual(len(re.findall(r"^#\[repr\(C, packed\(1\)\)\]", restore, re.M)), 4)
        self.assertIn("pub szDescription: [i8; 64]", restore)
        self.assertIn("pub szDescription: [u16; 256]", restore)


if __name__ == "__main__":
    unittest.main()
