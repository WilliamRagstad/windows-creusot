"""Small projection fixtures. No network, metadata, or compiler required."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import projection_wdk as wdk


def evaluate(fn, params, actual, ret="", dll="ntoskrnl.exe", public=None):
    signature = f"unsafe fn {fn}({params if public is None else public}){ret}"
    body = (f'windows_core::link!("{dll}" "system" fn {fn}({params}){ret}); '
            f'unsafe {{ {fn}({actual}) }}')
    return wdk.clauses(signature, body)


class WdkTest(unittest.TestCase):
    def test_status(self):
        for x in range(16):
            for low in (0, (1 << 28) - 1):
                raw = (x << 28) | low
                signed = raw if raw < 1 << 31 else raw - (1 << 32)
                self.assertEqual(((signed + 2147483648) // 268435456) % 2 == 0,
                                 not bool(raw & (1 << 28)))
        _, post = evaluate("PsGetProcessExitStatus", "p: PEPROCESS", "p", " -> a::NTSTATUS")
        self.assertEqual(post, [])
        self.assertEqual(evaluate("IoIsValidIrpStatus", "status: a::NTSTATUS", "status"), ([], []))

    def test_provenance(self):
        for arg, dll in [("event", "other.dll"), ("other", "ntoskrnl.exe")]:
            self.assertEqual(evaluate("KeSetEvent", "event: *mut KEVENT", arg, dll=dll), ([], []))
        self.assertEqual(wdk.clauses("unsafe fn KeSetEvent()", "windows_core::link!();"), ([], []))

    def test_storage(self):
        self.assertIsNone(wdk.pointer_clause("Ke", "a", "*mut u8"))
        self.assertIsNone(wdk.pointer_clause("Ke", "a", "*const core::ffi::c_void"))
        self.assertEqual(wdk.pointer_clause("Ke", "a", "*mut *const core::ffi::c_void"),
                         "a.is_aligned_logic()")
        self.assertIn("None => true", wdk.pointer_clause("Ke", "a", "Option<*mut KEVENT>"))
        pre, _ = evaluate("KeInitializeEvent", "event: *mut a::KEVENT, state: u8", "event as _, state")
        self.assertEqual(pre, ["!event.is_null_logic() && event.is_aligned_logic()", "state@ <= 1"])

    def test_secondary_buffer(self):
        pre, _ = evaluate("IoAllocateMdl", "chargequota: u8, secondarybuffer: u8, irp: *mut a::IRP",
                          "chargequota, secondarybuffer, irp.unwrap_or(core::mem::zeroed()) as _",
                          public="chargequota: u8, secondarybuffer: u8, irp: Option<*mut a::IRP>")
        self.assertIn("chargequota@ == 0", pre)
        self.assertIn("secondarybuffer@ != 0 ==> match irp { None => false, Some(p) => !p.is_null_logic() }", pre)

    def test_bitmap(self):
        pre, _ = evaluate("RtlInitializeBitMap", "bitmapbuffer: *const u32, sizeofbitmap: u32",
                          "bitmapbuffer.unwrap_or(core::mem::zeroed()) as _, "
                          "sizeofbitmap.unwrap_or(core::mem::zeroed())",
                          dll="ntdll.dll", public="bitmapbuffer: Option<*const u32>, sizeofbitmap: Option<u32>")
        self.assertIn("None => true, Some(n) => n@ == 0 || match bitmapbuffer", pre[-1])
        self.assertIn("Some(p) => !p.is_null_logic() && p.addr_logic()@ + "
                      "((n@ + 31) / 32) * 4 <= usize::MAX@ + 1", pre[-1])

    def test_context(self):
        pre, post = evaluate("FltAllocateContext", "filter: PFLT_FILTER, contexttype: u16, "
                             "contextsize: usize, returnedcontext: *mut PFLT_CONTEXT",
                             "filter, contexttype, contextsize, returnedcontext as _",
                             " -> a::NTSTATUS", "fltmgr.sys")
        self.assertIn("filter.0@ != 0", pre)
        self.assertIn("0 < contextsize@ && contextsize@ <= 65535", pre)
        self.assertIn(" || ".join(f"contexttype@ == {1 << n}" for n in range(7)), pre)
        self.assertIn(wdk.status_bits("result"), post)
        self.assertIn("result.0@ == 0 ==> !returnedcontext.is_null_logic()", post)

    def test_lsn_and_cpu(self):
        self.assertEqual(evaluate("ClfsLsnCreate", "offblock: u32, crecord: u32",
                                  "offblock, crecord", dll="clfs.sys")[0],
                         ["offblock@ % 512 == 0", "crecord@ < 512"])
        self.assertEqual(wdk.clauses("unsafe fn NdisGetCurrentProcessorCpuUsage() -> u32",
            'windows_core::link!("ndis.sys" "system" fn NdisGetCurrentProcessorCpuUsage(pcpuusage: *mut u32)); '
            'NdisGetCurrentProcessorCpuUsage(&mut result__); result__'), ([], ["result@ <= 100"]))


if __name__ == "__main__":
    unittest.main()
