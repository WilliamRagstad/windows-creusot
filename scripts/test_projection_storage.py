"""Contract and drift checks for the two Storage projection profiles."""

from hashlib import sha256
import os
from pathlib import Path
import unittest

import projection_storage as storage


DESTROY = "unsafe fn FCIDestroy(hfci: *const core::ffi::c_void) -> windows_core::BOOL"
DESTROY_BODY = (
    'windows_core::link!("cabinet.dll" "C" fn FCIDestroy('
    'hfci : *const core::ffi::c_void) -> windows_core::BOOL);\n'
    'unsafe { FCIDestroy(hfci) }'
)
MOVE = ("unsafe fn NetDfsMove<P0, P1>(olddfsentrypath: P0, newdfsentrypath: P1, flags: u32) -> u32 "
        "where P0: windows_core::Param<windows_core::PCWSTR>, P1: windows_core::Param<windows_core::PCWSTR>,")
MOVE_BODY = (
    'windows_core::link!("netapi32.dll" "system" fn NetDfsMove(olddfsentrypath : windows_core::PCWSTR, '
    'newdfsentrypath : windows_core::PCWSTR, flags : u32) -> u32);\n'
    'unsafe { NetDfsMove(olddfsentrypath.param().abi(), newdfsentrypath.param().abi(), flags) }'
)


class StorageDomains(unittest.TestCase):
    def test_move_status_and_flags(self):
        self.assertEqual(storage.clauses(storage.DFS, MOVE, MOVE_BODY),
                         (["flags@ <= 1"], ["result@ / 536870912 % 2 == 0"]))
        for value in (0, 5, 234, 0x1fffffff, 0x20000000, 0x80000000, 0xffffffff):
            self.assertEqual(value // 536870912 % 2 == 0, not value & (1 << 29))

    def test_no_guessing_from_names(self):
        for drift in (MOVE_BODY.replace("netapi32", "custom"), MOVE_BODY.replace("flags)", "0)"),
                      MOVE_BODY.replace("system", "C"), MOVE_BODY.replace("PCWSTR", "PCSTR")):
            self.assertEqual(storage.clauses(storage.DFS, MOVE, drift), ([], []))
        self.assertEqual(storage.clauses(storage.CAB, MOVE, MOVE_BODY), ([], []))
        self.assertEqual(storage.clauses(storage.DFS, MOVE.replace("u32", "i32"), MOVE_BODY), ([], []))

    def test_enum_and_set_levels(self):
        pre, _ = storage._dfs("Enum")
        self.assertIn("entriesread.addr_logic()@ + 4 <= resumehandle.addr_logic()@ || "
                      "resumehandle.addr_logic()@ + 4 <= entriesread.addr_logic()@", pre)
        self.assertIn("buffer.addr_logic()@ % 8 == 0", pre)
        for op in ("SetInfo", "SetClientInfo"):
            pre, _ = storage._dfs(op)
            self.assertIn("level@ == 101 || level@ == 102", pre)
            self.assertIn("buffer.addr_logic()@ + 4 <= usize::MAX@ + 1", pre)

    def test_cabinet_contexts_and_callbacks(self):
        self.assertEqual(storage.clauses(storage.CAB, DESTROY, DESTROY_BODY),
                         (["!hfci.is_null_logic()"], []))
        pre, post = storage._cabinet("FDICopy", [("pfnfdin", "PFNFDINOTIFY"), ("pfnfdid", "PFNFDIDECRYPT")])
        self.assertFalse(post)
        self.assertIn("match pfnfdin { Some(_) => true, None => false }", pre)
        self.assertIn("match pfnfdid { Some(_) => false, None => true }", pre)
        self.assertIn("flags@ == 0", pre)
        pre, _ = storage._cabinet("FCICreate", [])
        self.assertIn("pccab.addr_logic()@ + 804 <= usize::MAX@ + 1", pre)
        self.assertIn("perf.addr_logic()@ + 12 <= usize::MAX@ + 1", pre)

    @unittest.skipUnless(os.getenv("WINDOWS_CRATE"), "set WINDOWS_CRATE for the full binding audit")
    def test_locked_public_signatures(self):
        from projection import FUNC
        root = Path(os.environ["WINDOWS_CRATE"]) / "src/Windows/Win32/Storage"
        # Pin the complete public signatures independently of the direct-forwarding guard.
        expected = {
            storage.DFS: (22, 80, 22, "789f5c3dec519a4bf82acba8e89336da2058be3525b6c5e5c9c82e228334ee3f"),
            storage.CAB: (10, 48, 0, "420c2e6176a28fb3609346b9479d75e3e95e81365235b315604cf3bad5efd071"),
        }
        for gate, (count, requires, ensures, digest) in expected.items():
            source = (root / gate.split("_")[-1] / "mod.rs").read_text()
            rows = {" ".join(m["sig"].split()): m["body"] for m in FUNC.finditer(source) if not m["i"]}
            self.assertEqual(len(rows), count)
            self.assertEqual(sha256("\n".join(sorted(rows)).encode()).hexdigest(), digest)
            total = [0, 0]
            for sig, body in rows.items():
                pre, post = storage.clauses(gate, sig, body)
                self.assertTrue(pre or post, sig)
                total[0] += len(pre)
                total[1] += len(post)
            self.assertEqual(total, [requires, ensures])


if __name__ == "__main__":
    unittest.main()
