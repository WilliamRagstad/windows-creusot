"""Negative controls for external rules on the locked Rust projection."""
import copy
import unittest

import projection as p
import projection_inputs as inputs
import projection_values as values


class ProjectionTests(unittest.TestCase):
    def test_return_type_is_not_evidence(self):
        sig = "fn sample() -> windows_core::Result<()>"
        self.assertIsNone(p.classify(sig, "helper().ok()", True))
        self.assertIsNone(p.classify(sig, "some_api().ok()", False))
        self.assertIsNone(p.classify(sig, "windows_core::Interface::vtable(self); other()?; x.ok()", True))
        self.assertIsNone(p.classify("fn sample() -> bool", "x.ok()", True))

    def test_bindings_can_produce_success_code_errors(self):
        sig = "fn sample() -> windows_core::Result<I>"
        base = "(windows_core::Interface::vtable(self).Sample)()"
        self.assertEqual(p.classify(sig, base + ".ok()", True), "hresult")
        self.assertEqual(p.classify(sig, base + "\n    .ok()", True), "hresult")
        self.assertEqual(p.classify(sig, base + ".and_then(|| windows_core::imp::from_abi(x))", True),
                         "interface")
        self.assertEqual(p.classify(sig, "windows_core::imp::from_abi(" + base + ")", True), "nullable")
        self.assertEqual(p.classify(sig, "Self::IActivationFactory(|f| f.ActivateInstance::<Self>())", True),
                         "interface")
        body = 'windows_core::link!("test.dll" "system" fn Test() -> windows_core::BOOL); Test().ok()'
        self.assertEqual(p.classify(sig, body, False), "last_error")
        self.assertEqual(p.classify(sig, body.replace("BOOL", "HRESULT"), False), "hresult")

    def test_binders_do_not_change_pointer_mutability(self):
        sig = "unsafe fn sample(mut p: *mut u8, mut q: &mut [u8], result: u32)"
        self.assertEqual(p.normalize(sig, ["windows"], set()).split(),
                         "unsafe fn sample( p: *mut u8, q: &mut [u8], arg_result: u32)".split())

    def test_cfg_and_unknown_declarations_remain_visible(self):
        row = dict(family="Win32", namespace="windows::Win32::Test", feature="Win32_Test",
                   free_functions=2, associated_functions=0, instance_methods=0, wrappers=0, enums=0)
        source = """pub unsafe fn Test() -> i32 {
    0
}
#[cfg(target_arch = "aarch64")]
pub unsafe fn Other() -> windows_core::Result<()> {
    windows_core::link!("test.dll" "system" fn Other() -> windows_core::HRESULT);
    Other().ok()
}
"""
        gaps = []
        _, _, counts = p.generate_module(source, row, set(), gaps, {})
        self.assertEqual(gaps, ["windows::Win32::Test::Test", "windows::Win32::Test::Other"])
        self.assertEqual(counts["unmodeled"], 2)
        with self.assertRaises(ValueError):
            p.generate_module(source, dict(row, free_functions=3), set(), [], {})


class NativeInputs(unittest.TestCase):
    def setUp(self):
        self.raw = dict(dll="Example.DLL", entry="Fill", parameters=[
            dict(index=0, name="Data", reserved=False, required_pointer=True,
                 buffer=dict(index=1, count="Size", units="elements")),
            dict(index=1, name="Size", reserved=False, required_pointer=False, buffer=None),
        ])
        self.sig = "unsafe fn Fill(data: *mut u16, size: u32)"
        self.body = 'windows_core::link!("example.dll" "system" fn Fill(data : *mut u16, size : u32));'

    def check(self, sig=None, body=None):
        return inputs.clauses(inputs.index([self.raw]), sig or self.sig, body or self.body)

    def test_byte_and_element_counts(self):
        self.assertEqual(self.check(), [
            "size@ > 0 ==> (!data.is_null_logic() && data.addr_logic()@ + size@ * 2 <= usize::MAX@ + 1)"])
        self.raw["parameters"][0]["buffer"]["units"] = "bytes"
        self.assertIn("size@ * 1", self.check()[0])
        self.assertFalse(self.check(self.sig.replace("u32", "i32")))
        self.assertFalse(self.check(self.sig.replace("*mut u16", "Option<*mut u16>")))

    def test_ambiguous_mismatched_and_optional(self):
        self.assertEqual(inputs.index([self.raw, copy.deepcopy(self.raw)]), {})
        self.assertFalse(self.check(body=self.body.replace("example", "other")))
        self.assertFalse(self.check(body=self.body.replace("Fill", "Read")))
        self.assertFalse(self.check(body=self.body.replace("data", "new_param")))
        self.assertFalse(self.check(body=self.body * 2))
        self.raw["parameters"][0]["required_pointer"] = False
        self.assertFalse(self.check())
        self.raw["parameters"][0]["reserved"] = True
        self.assertEqual(self.check(self.sig.replace("*mut u16", "Option<*mut u16>")), ["data == None"])

    def test_fallible_conversion_must_be_present(self):
        sig = "unsafe fn Fill(data: &mut [u16])"
        self.assertFalse(self.check(sig))
        self.assertEqual(self.check(sig, self.body + "Fill(x, data.len().try_into().unwrap())"),
                         ["(*data)@.len() <= u32::MAX@"])
        self.raw["parameters"][0]["buffer"]["count"] = "Other"
        with self.assertRaises(ValueError):
            self.check()

    def test_positional_abi_lengths_keep_width_and_signedness(self):
        tables = inputs.vtables('''pub struct IO_Vtbl {
    pub Fill: unsafe extern "system" fn(*mut core::ffi::c_void, i32, u16) -> windows_core::HRESULT,
}
''')
        sig = "unsafe fn Fill(&self, a: &[u8], mut b: Option<&mut [u16]>)"
        call = ("(windows_core::Interface::vtable(self).Fill)(p, a.len().try_into().unwrap(), "
                "b.as_deref().map_or(0, |slice| slice.len().try_into().unwrap())).ok()")
        self.assertEqual(inputs.slice_bounds(tables, "IO", "Fill", sig, call), [
            "(*a)@.len() <= i32::MAX@",
            "match b { Some(s) => (*s)@.len() <= u16::MAX@, None => true }"])
        self.assertEqual(inputs.call_arguments("x, f(a,b), y,\n)"), ["x", "f(a,b)", "y"])
        self.assertFalse(inputs.slice_bounds(tables, "Other", "Fill", sig, call))
        self.assertFalse(inputs.slice_bounds(tables, "IO", "Fill", sig, call.replace("(p,", "(p, x,")))

    def test_pointer_sized_identity_is_not_a_contract(self):
        sig = "unsafe fn Fill(data: &mut [u16])"
        body = self.body.replace("u32", "usize") + "Fill(x, data.len().try_into().unwrap())"
        self.assertFalse(self.check(sig, body))
        self.assertFalse(inputs.slice_bounds({}, None, "Fill", sig, body))

    def test_unknown_width_and_context_are_not_assumed(self):
        self.assertFalse(self.check(self.sig.replace("u16", "Node")))
        self.raw["parameters"][0]["buffer"] = None
        self.assertFalse(self.check(self.sig.replace("u16", "core::ffi::c_void")))
        self.assertEqual(self.check(), ["!data.is_null_logic()"])


class TypeDomains(unittest.TestCase):
    def test_aliases_gaps_and_unknown_literals(self):
        src = """pub struct Choice(pub i32);
pub const A: Choice = Choice(-1);
pub const B: Choice = Choice(0);
pub const C: Choice = Choice(2);
pub const Alias: Choice = Choice(0);
"""
        rows = values.domains(src)["Choice"]
        self.assertEqual(len(rows), 4)
        self.assertEqual(values.intervals(v for _, v in rows), [(-1, 0), (2, 2)])
        self.assertEqual(values.domains(src + "pub const X: Choice = Choice(1 << 2);"), {})

    def test_release_validation_requires_real_guard_and_call(self):
        body = """
    #[inline] unsafe fn free(&mut self) {
        if !self.is_invalid() {
            windows_core::link!("demo.dll" "system" fn Release(p: u32));
            unsafe { Release(self.0); }
        }
    }
"""
        self.assertEqual(values.release(body), ("demo.dll", "Release", "self.0"))
        for bad in [body.replace("!", "", 1), body.replace("Release(self", "Delete(self"),
                    body.replace("self.0", "0"), body.replace("Release(self.0);", "self.0 = 0;")]:
            with self.assertRaises(ValueError):
                values.release(bad)


if __name__ == "__main__":
    unittest.main()
