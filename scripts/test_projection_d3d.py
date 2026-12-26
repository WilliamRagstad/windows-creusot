"""Mutation and accounting checks for projected Direct3D contracts."""
import unittest
from projection_d3d import clauses, limit
import projection


class Direct3DRules(unittest.TestCase):
    def test_slot_range_is_relational(self):
        parameters = "startslot: u32, ppconstantbuffers: Option<&[Option<ID3D11Buffer>]>"
        array = "ppconstantbuffers.as_deref().map_or(0, |slice| slice.len().try_into().unwrap())"
        capacity = "D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT"
        pre = limit(parameters, ["startslot", array], capacity, True)
        self.assertEqual(pre, [
            f"startslot@ < {capacity}@",
            f"match ppconstantbuffers {{ Some(s) => startslot@ + (*s)@.len() <= {capacity}@, None => true }}"])
        self.assertFalse(limit(parameters, ["startslot", "numbuffers"], capacity, True))
        self.assertFalse(limit(parameters, [array, "startslot"], capacity, True))
        self.assertFalse(limit(parameters, ["startslot", array.replace("0,", "1,")], capacity, True))

    def test_root_extent_and_offset_are_in_different_units(self):
        args = "rootparameterindex, num32bitvaluestoset, psrcdata, destoffsetin32bitvalues"
        name = "SetGraphicsRoot32BitConstants"
        body = f"(windows_core::Interface::vtable(self).{name})(windows_core::Interface::as_raw(self), {args});"
        sig = (f"unsafe fn {name}(&self, rootparameterindex: u32, num32bitvaluestoset: u32, "
               "psrcdata: *const core::ffi::c_void, destoffsetin32bitvalues: u32)")
        pre, post = clauses("Win32_Graphics_Direct3D12", "ID3D12GraphicsCommandList", name, sig, body)
        self.assertEqual(len(pre), 3)
        self.assertIn("destoffsetin32bitvalues@ + num32bitvaluestoset@ <=", pre[1])
        self.assertIn("num32bitvaluestoset@ * 4 <=", pre[2])
        self.assertFalse(post)
        self.assertEqual(clauses("Win32_Graphics_Direct3D12", "Unrelated", name, sig, body), ([], []))

    def test_owner_and_slot_checked_before_asserting_a_range(self):
        row = dict(family="Win32", feature="Win32_Graphics_Direct3D11",
                   namespace="windows::Win32::Graphics::Direct3D11",
                   free_functions=0, instance_methods=1, associated_functions=0, wrappers=0, enums=0)
        source = """impl ID3D11DeviceContext {
    pub unsafe fn GetType(&self) -> D3D11_DEVICE_CONTEXT_TYPE {
        unsafe { (windows_core::Interface::vtable(self).GetType)(windows_core::Interface::as_raw(self)) }
    }
}
"""
        text, _, c = projection.generate_module(source, row, set(), [], {})
        self.assertEqual(c["bounded"], 1)
        self.assertEqual(c["result_clauses"], 1)
        self.assertEqual(c["inputs"], 0)
        self.assertIn("#[ensures(result.0@ == 0 || result.0@ == 1)]", text)
        for target in [source.replace(".GetType)", ".Other)"), source.replace("DeviceContext", "Other")]:
            _, _, c = projection.generate_module(target, row, set(), [], {})
            self.assertEqual(c["unmodeled"], 1)
            self.assertEqual(c["bounded"], 0)


if __name__ == "__main__":
    unittest.main()
