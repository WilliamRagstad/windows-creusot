"""Small synthetic fixtures for the SAL review tool, independent of the SDK."""
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location(
    "sal", Path(__file__).with_name("sal-candidates.py")
)
sal = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sal)


def sample(output="_Out_writes_to_opt_(room,return)", guard=True):
    return ["WINBASEAPI", *(["_Success_(return != 0)"] if guard else []),
            "int", "WINAPI", "Sample(",
            f"    {output} LPWSTR text,", "    _In_ int room);"]


class SalCandidates(unittest.TestCase):
    def test_return_count_keeps_query_and_success_guard(self):
        record = sal.declaration(sample(), "Sample")
        self.assertEqual(record["lines"], [1, 7])
        self.assertEqual(record["success_guard"]["line"], 2)
        self.assertEqual(record["inputs"][0]["line"], 7)
        out, = record["outputs"]
        self.assertEqual(out["capacity_u16"], "room")
        self.assertTrue(out["optional"])
        self.assertEqual(out["initialized_u16"], {
            "when": "success && text != NULL && room > 0", "count": "return",
        })

    def test_no_invented_initialized_count(self):
        for lines in (sample(guard=False), sample("_Out_writes_opt_(room)")):
            out, = sal.declaration(lines, "Sample")["outputs"]
            self.assertNotIn("initialized_u16", out)

    def test_skip_nls_conditional_and_unresolved_sizes(self):
        for token in ("_In_NLS_string_(room)", "_Out_writes_opt_(unknown)",
                      "_Out_writes_to_opt_(room,other)", "_Out_writes_opt_(room+1)"):
            lines = sample(token)
            lines.insert(2, "_When_(x, _Post_equal_to_(9))")
            record = sal.declaration(lines, "Sample")
            self.assertEqual(record["outputs"], [])
            self.assertEqual([x["line"] for x in record["skipped"]], [3, 7])

    def test_byte_and_wide_outputs_are_not_interchangeable(self):
        lines = sample("_Out_writes_bytes_to_opt_(room,return)")
        self.assertFalse(sal.declaration(lines, "Sample")["outputs"])
        lines[-2] = lines[-2].replace("LPWSTR", "LPSTR")
        out, = sal.declaration(lines, "Sample")["outputs"]
        self.assertEqual(out["capacity_bytes"], "room")
        self.assertEqual(out["initialized_bytes"]["count"], "return")
        self.assertNotIn("capacity_u16", out)

    def test_terminator_needs_strict_capacity_guard(self):
        lines = sample("_Out_writes_to_opt_(room,return + 1)")
        lines[-1] = "    _In_ DWORD room);"
        for guard in ("return != 0", "return != 0 && return <= room",
                      "return != 0 && return < other"):
            lines[1] = f"_Success_({guard})"
            out, = sal.declaration(lines, "Sample")["outputs"]
            self.assertEqual(out["declared_count_u16"], "return + 1")
            self.assertNotIn("initialized_u16", out)
        lines[1] = "_Success_(return != 0 && return < room)"
        out, = sal.declaration(lines, "Sample")["outputs"]
        self.assertEqual(out["initialized_u16"]["count"], "return + 1")

    def test_winsock_count_and_optional_buffers(self):
        lines = ["WINSOCK_API_LINKAGE", "int", "WSAAPI", "Sample(",
                 "_In_reads_bytes_opt_(n) const char FAR * src,",
                 "_Out_writes_bytes_to_(n, return) __out_data_source(NETWORK) char FAR * dst,",
                 "_In_ int n", ");"]
        record = sal.declaration(lines, "Sample")
        self.assertEqual(record["inputs"][0]["reads_bytes"], "n")
        self.assertTrue(record["inputs"][0]["optional"])
        self.assertEqual(record["skipped"], [{"kind": "__out_data_source", "line": 6}])
        out, = record["outputs"]
        self.assertEqual(out["declared_count_bytes"], "return")
        self.assertFalse(out["optional"])
        self.assertNotIn("initialized_bytes", out)

    def test_allocation_and_release_stay_conditional(self):
        lines = ["WINBASEAPI", "_Success_(return != NULL)", "_Post_writable_byte_size_(size)",
                 "HLOCAL", "WINAPI", "Sample(", "_In_ SIZE_T size", ");"]
        record = sal.declaration(lines, "Sample")
        self.assertEqual(record["post_writable_bytes"],
                         {"line": 3, "when": "success", "count": "size"})
        lines[1] = "_Ret_maybenull_"
        self.assertNotIn("post_writable_bytes", sal.declaration(lines, "Sample"))
        lines = ["WINBASEAPI", "_Success_(return==0)", "HLOCAL", "WINAPI", "Sample(",
                 "_Frees_ptr_opt_ HLOCAL block", ");"]
        record = sal.declaration(lines, "Sample")
        self.assertEqual(record["success_guard"]["predicate"], "return==0")
        self.assertTrue(record["release_parameters"][0]["optional"])

    def test_review_inventory_has_unique_projected_counterparts(self):
        native = sal.OUTPUT.with_name("bindings.json")
        external = sal.OUTPUT.with_name("external.json")
        names = [entry["id"].rsplit("::", 1)[-1] for path in (native, external)
                 for entry in json.loads(path.read_text())["apis"]]
        records = json.loads(sal.OUTPUT.read_text())["records"]
        self.assertEqual(len(records), len({r["api"] for r in records}))
        for r in records:
            self.assertEqual(names.count(r["api"]), 1, r["api"])
            counts = {p["name"] for p in r["inputs"] if p["type"] in sal.COUNT_TYPES}
            for p in r["outputs"] + r["inputs"]:
                for unit in ("bytes", "u16"):
                    for key in ("capacity_", "reads_"):
                        if key + unit in p:
                            self.assertIn(p[key + unit], counts)
                    if "initialized_" + unit in p:
                        self.assertIsNotNone(r["success_guard"])

    def test_winsock_records_input_only(self):
        lines = ["WINSOCK_API_LINKAGE", "u_short", "WSAAPI", "Swap(",
                 "_In_ u_short n", ");"]
        record = sal.declaration(lines, "Swap")
        self.assertEqual(record["inputs"], [{"line": 5, "name": "n", "type": "u_short"}])
        self.assertFalse(record["outputs"])
        self.assertIsNone(record["success_guard"])

    def test_fail_on_ambiguous_or_unparseable_declaration(self):
        for lines in ([], sample() * 2, sample()[:-1], sample()[:-1] + ["garbage);"]):
            with self.assertRaises(ValueError):
                sal.declaration(lines, "Sample")

    def test_snapshot_is_reproducible_and_pinned(self):
        data = "\n".join(sample()).encode()
        snapshot = {"sample.h": (hashlib.sha256(data).hexdigest(), ["Sample"])}
        with tempfile.TemporaryDirectory() as tmp, patch.object(sal, "SNAPSHOT", snapshot):
            path = Path(tmp) / "sample.h"
            path.write_bytes(data)
            first = sal.render(sal.extract(path.parent))
            path.write_bytes(data.replace(b"\n", b"\r\n"))
            self.assertEqual(first, sal.render(sal.extract(path.parent)))
            path.write_bytes(data + b"\n")
            with self.assertRaisesRegex(ValueError, "pinned SDK"):
                sal.extract(path.parent)

    def test_checked_in_records_are_review_only_and_linked(self):
        content = sal.OUTPUT.read_bytes()
        recorded = json.loads(content)
        self.assertEqual(recorded["schema"], "windows-creusot/sal/2")
        self.assertEqual(recorded["status"], "candidate-only")
        self.assertEqual(recorded["revision"], sal.REVISION)
        self.assertEqual(content, sal.render(recorded))
        by_name = {n: path for path, (_, names) in sal.SNAPSHOT.items() for n in names}
        self.assertEqual([r["api"] for r in recorded["records"]], sorted(by_name))
        for record in recorded["records"]:
            start, end = record["lines"]
            self.assertIn(f"/{sal.REVISION}/{sal.UM}/{by_name[record['api']]}#L{start}-L{end}",
                          record["source"])
            for part in ("inputs", "outputs", "skipped"):
                self.assertTrue(all(start <= p["line"] <= end for p in record[part]))


if __name__ == "__main__":
    unittest.main()
