"""Offline case index tests using synthetic table rows and pinned metadata."""
import hashlib
import importlib.util
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

spec = importlib.util.spec_from_file_location(
    "reactos", Path(__file__).with_name("reactos-evidence.py")
)
ros = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ros)


class ReactOSEvidence(unittest.TestCase):
    def test_pinned_index(self):
        index = json.loads(ros.REPORT.read_text(encoding="utf-8"))
        self.assertEqual(index, ros.snapshot())
        self.assertTrue(index["advisory_only"])
        records = index["records"]
        self.assertEqual({row["api"] for row in records}, {
            "MultiByteToWideChar", "LCIDToLocaleName", "MulDiv",
            "htons", "ntohs", "htonl", "ntohl",
            "HeapAlloc", "HeapReAlloc", "GlobalAlloc", "GlobalReAlloc",
            "GlobalLock", "GlobalUnlock", "LocalReAlloc", "LocalUnlock", "CreateFileA",
            "MapViewOfFile", "GetFinalPathNameByHandleW", "GetTempPathA",
            "GetTempPathW", "GetVolumeNameForVolumeMountPointA", "DuplicateHandle",
            "CancelIoEx", "ReleaseSemaphore", "WaitForSingleObject",
            "WaitForMultipleObjects", "IUnknown_AddRef", "CoInitializeEx",
            "setsockopt", "getsockopt", "select",
        })
        self.assertEqual({row["source"]["file"] for row in records}, set(index["sha256_lf"]))
        self.assertEqual(sum(r["role"] == "direct-case" for r in records), 4)
        for row in records:
            source = row["source"]
            self.assertEqual(source, ros.location(source["file"], *source["lines"]))
            self.assertGreater(source["lines"][0], 0)
            self.assertLessEqual(*source["lines"])
            self.assertEqual("expected_return" in row, row["role"] == "direct-case")
            self.assertTrue(row.keys().isdisjoint({"requires", "ensures"}))
            if row["role"] != "direct-case":
                self.assertTrue(row["note"])

    def test_examples_keep_their_qualifications(self):
        examples = {a: case for case in ros.RESOURCE_CASES for a in case.anchors}
        self.assertEqual(examples["HEAP_TAIL_CHECKING_ENABLED"].api, "HeapAlloc")
        self.assertEqual(examples["GlobalUnlock"].api, "GlobalLock")
        self.assertEqual(examples["is_reactos"].api, "DuplicateHandle")
        self.assertEqual(examples["ERROR_OPERATION_ABORTED"].api, "CancelIoEx")
        self.assertEqual(examples["Test_IUnknown_QueryInterface"].role, "test-double")
        # INVALID_SOCKET occurs both in successful setup and in an error test.
        for option in ("SO_OPENTYPE", "SO_PROTOCOL_INFOA"):
            self.assertIn("INVALID_SOCKET", examples[option].anchors)
        self.assertNotEqual(examples["SO_OPENTYPE"], examples["SO_PROTOCOL_INFOA"])

    def test_site_checks_calls_and_named_anchors(self):
        lines = [
            '/* Foo(x); OK */ trace("Foo(x); OK");',
            "pFoo(x); // OK",
            "check(OK);",
        ]
        ros.check_site(lines, "Foo", "sample.c", 2, 3, ("OK",))
        with self.assertRaisesRegex(ValueError, "review Foo"):
            ros.check_site(lines, "Foo", "sample.c", 1, 1)
        with self.assertRaisesRegex(ValueError, "missing OK"):
            ros.check_site(lines, "Foo", "sample.c", 1, 2, ("OK",))
        for invalid in [(0, 3), (2, 1), (2, 4)]:
            with self.assertRaisesRegex(ValueError, "invalid source range"):
                ros.check_site(lines, "Foo", "sample.c", *invalid)

    def test_query_write_short_and_encoding_failure_are_separate(self):
        cases = ros.STRICT_ROWS.values()
        self.assertIn(("6100", 0, 2, "0xBEAF"), cases)
        self.assertIn(("6100", 4, 2, "0xBEAF"), cases)
        self.assertIn(("6100", 1, 0, "ERROR_INSUFFICIENT_BUFFER"), cases)
        self.assertIn(("c000", 0, 0, "ERROR_NO_UNICODE_TRANSLATION"), cases)

    def test_reject_unsupported_shapes(self):
        sample = ('{ __LINE__, {0x000,0xA00}, 2, 0, CP_UTF8, '
                  'MB_ERR_INVALID_CHARS, "Q", 2 },')
        self.assertEqual(ros.strict_row(sample), ("5100", 0, 2, "0"))
        for bad in [sample.replace("CP_UTF8", "CP_ACP"),
                    sample.replace("MB_ERR_INVALID_CHARS", "0"),
                    sample.replace("2 },", "-1 },"),
                    sample.replace("0xA00", "0x502")]:
            with self.assertRaises(ValueError):
                ros.strict_row(bad)

    def test_digest_normalizes_crlf_and_fails_on_source_drift(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            src = root / "modules/rostests/example.c"
            src.parent.mkdir(parents=True)
            src.write_bytes(b"fixture\r\n")
            digest = hashlib.sha256(b"fixture\n").hexdigest()
            self.assertEqual(ros.read_pinned(root, "example.c", digest), ["fixture"])
            src.write_bytes(b"changed\n")
            with self.assertRaisesRegex(ValueError, "digest mismatch"):
                ros.read_pinned(root, "example.c", digest)
