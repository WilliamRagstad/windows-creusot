"""Small system API profiles must be attached only to their own imports."""
import os
from pathlib import Path
import unittest

from projection import FUNC
from projection_system import GATES, clauses


class SystemRules(unittest.TestCase):
    def test_unknown_ceip_policy_and_noncanonical_bools(self):
        signature = "unsafe fn CeipIsOptedIn() -> windows_core::BOOL"
        body = ('windows_core::link!("kernel32.dll" "system" fn CeipIsOptedIn() -> windows_core::BOOL); '
                'unsafe { CeipIsOptedIn() }')
        gate = "Win32_System_Diagnostics_Ceip"
        pre, post = clauses(gate, signature, body)
        self.assertEqual(pre, [])
        self.assertIn("(result.0@ != 0) == (consent && available)", post[0])
        self.assertIn("None => true", post[0])
        self.assertFalse(any(clauses(gate, signature, body.replace("kernel32", "other"))))

    def test_simple_mapi_is_not_extended_mapi(self):
        sig = "unsafe fn MAPIFreeBuffer(pv: *mut core::ffi::c_void) -> u32"
        body = ('windows_core::link!("mapi32.dll" "system" fn MAPIFreeBuffer(pv : *mut core::ffi::c_void) -> u32); '
                'unsafe { MAPIFreeBuffer(pv as _) }')
        pre, post = clauses("Win32_System_Mapi", sig, body)
        self.assertEqual(pre, ["!pv.is_null_logic()"])
        self.assertEqual(post, ["result@ == SUCCESS_SUCCESS@ || result@ == MAPI_E_FAILURE@"])
        self.assertFalse(any(clauses("Win32_System_Mapi", sig.replace("u32", "i32"), body)))
        self.assertFalse(any(clauses("Win32_System_Mapi", sig, body.replace("pv as _", "other as _"))))

    @unittest.skipUnless(os.getenv("WINDOWS_CRATE"), "set WINDOWS_CRATE for the full binding audit")
    def test_pin(self):
        source = Path(os.environ["WINDOWS_CRATE"]) / "src/Windows"
        checked = []
        for gate in GATES:
            for m in FUNC.finditer(source.joinpath(*gate.split("_"), "mod.rs").read_text()):
                if m["i"]:
                    continue
                sig = " ".join(m["sig"].split())
                pre, post = clauses(gate, sig, m["body"])
                self.assertTrue(pre or post)
                checked.append(m["name"])
                if m["name"] == "MSChapSrvChangePassword":
                    self.assertIn("lmoldpresent@ != 0 ==> ", " ".join(pre))
                    wrong = m["body"].replace("lmoldowfpassword, lmnewowfpassword",
                                              "lmnewowfpassword, lmoldowfpassword")
                    self.assertFalse(any(clauses(gate, sig, wrong)))
        self.assertCountEqual(checked, ["CeipIsOptedIn", "MAPIFreeBuffer",
                                        "MSChapSrvChangePassword", "MSChapSrvChangePassword2"])


if __name__ == "__main__":
    unittest.main()
