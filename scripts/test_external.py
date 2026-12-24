"""Negative controls for downstream Coma attachment, independent of the verifier."""
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location("check_external", Path(__file__).with_name("check-external.py"))
check = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check)

API = {"id": "windows::Win32::Networking::WinSock::recv",
       "contract": "specs/src/external/network/winsock.rs",
       "requires": ["bound"], "ensures": ["count", "length"]}
GOAL = """
let%span ssrc = "/work/specs/src/external/network/winsock.rs" 1 4 1 13
let recv (socket: t_SOCKET) =
{[@expl:recv requires] [%#ssrc] bound}
  any
  [ return (result: Int32.t) ->
  {[@expl:recv ensures] ([@expl:recv ensures #0] [%#ssrc] count)
      /\\ ([@expl:recv ensures #1] [%#ssrc] length)}
  (! return {result}) ]
let probe_6 (socket: t_SOCKET) = [ s0 = recv [%#slib] {socket} ]
"""


class AttachmentTests(unittest.TestCase):
    def test_outer_label_is_not_an_extra_clause(self):
        check.inspect_goal(GOAL, "probe_6", API)

    def test_missing_duplicated_or_misattributed_clauses_rejected(self):
        for old, new in [
            ("recv requires", "recv precondition"),
            ("recv ensures #1", "recv ensures #0"),
            ("recv ensures #1", "other ensures #1"),
            ("network/winsock.rs", "network/other.rs"),
            ("s0 = recv", "s0 = send"),
            ("let recv", "let send"),
            ("let probe_6", "let probe_60"),
        ]:
            with self.subTest(old=old, new=new), self.assertRaises(ValueError):
                check.inspect_goal(GOAL.replace(old, new), "probe_6", API)

    def test_generic_callee(self):
        body = GOAL.replace("let recv", "let f_GetDriveTypeW_P0").replace(
            "s0 = recv", "s0 = f_GetDriveTypeW_P0").replace("recv ", "GetDriveTypeW ")
        body = body.replace("let probe_6", "let probe_6_P0")
        check.inspect_goal(body, "probe_6", dict(API, id="windows::Win32::Storage::FileSystem::GetDriveTypeW"))


if __name__ == "__main__":
    unittest.main()
