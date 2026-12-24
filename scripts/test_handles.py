"""Sentinel drift and source attribution regression tests."""
from pathlib import Path
import runpy
import tempfile
import unittest

CHECK = runpy.run_path(str(Path(__file__).with_name("check-handles.py")))
SOURCE = """#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SOCKET(pub usize);
impl SOCKET {
    pub fn is_invalid(&self) -> bool {
        self.0 == -1 as _
    }
}
"""


def parse(source):
    return list(CHECK["parse"]("Win32_Networking_WinSock", source))


class SentinelTests(unittest.TestCase):
    def test_socket_is_not_a_null_handle(self):
        [row] = parse(SOURCE)
        self.assertEqual(row["ensures"], "self.0 == usize::MAX")
        self.assertEqual(row["path"], "windows::Win32::Networking::WinSock::SOCKET")

    def test_unreviewed_body_receiver_and_layout_are_rejected(self):
        for old, new in (("-1 as _", "42"), ("&self", "&mut self"),
                         ("transparent", "C"), ("usize", "i16")):
            with self.subTest(old=old), self.assertRaises((ValueError, SystemExit)):
                parse(SOURCE.replace(old, new))

    def test_wrong_clause_and_origin_fail(self):
        [row] = parse(SOURCE)
        goal = """let%span ssrc = "/work/specs/src/handles/catalog.rs" 3 4 3 45
let is_invalid (self: t_SOCKET) =
{[@expl:is_invalid ensures] [%#ssrc] result = (self.f0 = const_MAX)}
let check_0 (x: t_SOCKET) = [ s0 = is_invalid [%#slib] {x} ]
"""
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory)
            path = out / "check_0.coma"
            path.write_text(goal)
            CHECK["inspect"](out, [row])
            for old, new in (("const_MAX", "0"), ("catalog.rs", "other.rs"),
                             ("t_SOCKET", "t_HANDLE"), ("s0 = is_invalid", "s0 = unknown")):
                path.write_text(goal.replace(old, new))
                with self.subTest(old=old), self.assertRaises((ValueError, SystemExit)):
                    CHECK["inspect"](out, [row])
