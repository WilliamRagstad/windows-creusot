"""Portable controls and optional audit of the pinned network bindings."""

import os
from pathlib import Path
import unittest

import projection_network as net


def wrapper(name):
    gate, args, result = net.IMPORTS[name]
    native = args.replace(": bool", ": windows_core::BOOL").replace(": ", " : ")
    actual = []
    for field in args.split(", ") if args else []:
        arg, ty = field.split(": ")
        if ty.startswith("*mut"):
            arg += " as _"
        if ty == "bool":
            arg += ".into()"
        actual.append(arg)
    return (gate, f"unsafe fn {name}({args}) -> {result}",
            f'windows_core::link!("{net.GATES[gate]}" "system" fn {name}({native}) -> {result});\n'
            f'    unsafe {{ {name}({", ".join(actual)}) }}')


class NetworkRules(unittest.TestCase):
    def test_exact_import(self):
        for name in net.IMPORTS:
            gate, sig, body = wrapper(name)
            self.assertNotEqual(net.clauses(gate, sig, body), ([], []), name)
            self.assertEqual(net.clauses("other", sig, body), ([], []))
            self.assertEqual(net.clauses(gate, sig + "x", body), ([], []))
            for old, new in ((".dll", ".so"), ('"system"', '"C"'), (name, "Other")):
                self.assertEqual(net.clauses(gate, sig, body.replace(old, new)), ([], []))
        gate, sig, body = wrapper("McastEnumerateScopes")
        for old, new in (("requery.into()", "requery"), ("windows_core::BOOL", "bool"),
                         ("pscopelen as _", "pscopecount as _")):
            self.assertEqual(net.clauses(gate, sig, body.replace(old, new)), ([], []))

    def test_scope_size_query(self):
        pre, post = net.clauses(*wrapper("McastEnumerateScopes"))
        self.assertIn("addrfamily@ == 2 || addrfamily@ == 23", pre)
        self.assertTrue(all(x.startswith("pscopelist.is_null_logic() ||") for x in pre if "pscopelist" in x))
        for cell in ["pscopelen", "pscopecount"]:
            self.assertTrue(any(f"!{cell}.is_null_logic()" in x and f"{cell}.addr_logic()@ + 4" in x for x in pre))
        self.assertEqual(post, ["pscopelist.is_null_logic() ==> result@ != 234"])

    def test_descriptor_sizes_and_results(self):
        for name, ty in [("Netbios", "NCB"), ("McastGenUID", "MCAST_CLIENT_UID")]:
            pre, post = net.clauses(*wrapper(name))
            self.assertIn(f"size_of_logic::<{ty}>()", pre[0])
            self.assertFalse(post)
        pre, _ = net.clauses(*wrapper("McastRequestAddress"))
        self.assertIn("addrfamily@ == 2 || addrfamily@ == 23", pre)
        self.assertEqual(sum(" <= p" in x for x in pre), 6)  # 4 distinct descriptors
        self.assertEqual(net.clauses(net.MULTICAST, "unsafe fn McastApiCleanup()",
            'windows_core::link!("dhcpcsvc.dll" "system" fn McastApiCleanup()); unsafe { McastApiCleanup() }'),
            ([], []))

    def test_wnv_nullable(self):
        pre, post = net.clauses(*wrapper("WnvOpen"))
        self.assertFalse(pre)
        self.assertEqual(post, ["result.0.addr_logic()@ != usize::MAX@"])
        pre, post = net.clauses(*wrapper("WnvRequestNotification"))
        self.assertIn("!wnvhandle.0.is_null_logic() && wnvhandle.0.addr_logic()@ != usize::MAX@", pre)
        self.assertTrue(any("windows::Win32::System::IO::OVERLAPPED" in x for x in pre))
        self.assertTrue(all(x.startswith("overlapped.is_null_logic() ||") for x in pre if "overlapped" in x))
        self.assertFalse(post)


@unittest.skipUnless(os.getenv("WINDOWS_NETWORK_RS"), "set WINDOWS_NETWORK_RS to src/Windows/Win32/NetworkManagement")
class PinnedBindings(unittest.TestCase):
    def test_all_direct_calls(self):
        from projection import FUNC
        root = Path(os.environ["WINDOWS_NETWORK_RS"])
        covered, skipped = set(), set()
        for gate in net.GATES:
            source = (root / gate.split("_")[-1] / "mod.rs").read_text(encoding="utf-8")
            for m in FUNC.finditer(source):
                if not m["i"]:
                    pre, post = net.clauses(gate, m["sig"], m["body"])
                    (covered if pre or post else skipped).add(m["name"])
        self.assertEqual(covered, set(net.IMPORTS))
        self.assertEqual(skipped, {"McastApiCleanup"})
        winsock = (root.parent / "Networking/WinSock/mod.rs").read_text(encoding="utf-8")
        self.assertIn("AF_INET: ADDRESS_FAMILY = ADDRESS_FAMILY(2);", winsock)
        self.assertIn("AF_INET6: ADDRESS_FAMILY = ADDRESS_FAMILY(23);", winsock)
        foundation = (root.parent / "Foundation/mod.rs").read_text(encoding="utf-8")
        self.assertIn("ERROR_MORE_DATA: WIN32_ERROR = WIN32_ERROR(234);", foundation)
        self.assertIn("INVALID_HANDLE_VALUE: HANDLE = HANDLE(-1 as _);", foundation)


if __name__ == "__main__":
    unittest.main()
