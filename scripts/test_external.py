"""Negative controls for downstream Coma attachment, independent of the verifier."""
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location("check_external", Path(__file__).with_name("check-external.py"))
check = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check)

API = {"id": "windows::Win32::Networking::WinSock::recv",
       "contract": "specs/src/windows/Win32/Networking/WinSock/winsock.rs",
       "requires": ["bound"], "ensures": ["count", "length"]}
GOAL = """
let%span ssrc = "/work/specs/src/windows/Win32/Networking/WinSock/winsock.rs" 1 4 1 13
let recv (socket: t_SOCKET) =
{[@expl:recv requires] [%#ssrc] bound}
  any
  [ return (result: Int32.t) ->
  {[@expl:recv ensures] ([@expl:recv ensures #0] [%#ssrc] count)
      /\\ ([@expl:recv ensures #1] [%#ssrc] length)}
  (! return {result}) ]
let probe_6 (socket: t_SOCKET) = [ s0 = recv [%#slib] {socket} ]
"""


class CatalogTests(unittest.TestCase):
    api = dict(API, feature="winsock")
    files = {API["contract"]}
    features = {"all-contracts": ["winsock"], "winsock": ["network"],
                "network": ["windows/Win32_Networking_WinSock"]}

    def test_wdk_and_win32_paths_are_distinct(self):
        path = "specs/src/windows/Wdk/System/SystemServices/bit_scan.rs"
        api = dict(API, feature="bits", contract=path,
                   id="windows::Wdk::System::SystemServices::RtlFindLeastSignificantBit")
        features = {"all-contracts": ["bits"], "bits": ["windows/Wdk_System_SystemServices"]}
        check.validate_catalog([api], {path}, features)
        with self.assertRaises(ValueError):
            check.validate_catalog([api], {path}, {**features, "bits": ["windows/Win32_System_SystemServices"]})

    def test_feature_may_select_the_binding_transitively(self):
        check.validate_catalog([self.api], self.files, self.features)

    def test_duplicate_missing_and_misplaced_declarations_rejected(self):
        mismatch = dict(self.api, id="windows::Win32::Foundation::recv")
        for apis in [[], [self.api, self.api], [mismatch]]:
            with self.subTest(apis=apis), self.assertRaises(ValueError):
                check.validate_catalog(apis, self.files, self.features)
        with self.assertRaises(ValueError):
            check.validate_catalog([self.api], self.files | {"unregistered.rs"}, self.features)

    def test_missing_aggregate_or_binding_feature_rejected(self):
        for feature in self.features:
            with self.subTest(feature=feature), self.assertRaises(ValueError):
                check.validate_catalog([self.api], self.files, {**self.features, feature: []})


class AttachmentTests(unittest.TestCase):
    def test_outer_label_is_not_an_extra_clause(self):
        check.inspect_goal(GOAL, "probe_6", API)

    def test_missing_duplicated_or_misattributed_clauses_rejected(self):
        for old, new in [
            ("recv requires", "recv precondition"),
            ("recv ensures #1", "recv ensures #0"),
            ("recv ensures #1", "other ensures #1"),
            ("WinSock/winsock.rs", "WinSock/other.rs"),
            ("/work/specs/", "/work/other-specs/"),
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
