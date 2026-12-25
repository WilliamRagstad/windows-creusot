"""Small projection fragments covering the census format and feature checks."""
import csv
from io import StringIO
from pathlib import Path
import runpy
import tempfile
import unittest

survey = runpy.run_path(str(Path(__file__).with_name("survey-windows.py")))
measure = survey["measure"]


class ProjectionCensus(unittest.TestCase):
    def test_inherent_members_only_and_direct_or_aliased_async_results(self):
        counts, _ = measure("""pub type Load = windows_future::IAsyncOperation<u32>;
pub use windows_future::IAsyncAction;
windows_core::imp::define_winrt_interface!(ILoader, ILoader_Vtbl, 1, b"ILoader");
impl ILoader {
    pub fn Create() -> windows_core::Result<Self> {
    }
    pub fn Load(&self) -> windows_core::Result<Load> {
    }
    pub fn Save<P0>(&self, arg: P0) -> windows_core::Result<windows_future::IAsyncAction>
    where
        P0: SomeTrait,
    {
    }
    fn hidden(&self) {}
}
pub struct ILoader_Vtbl {
    pub Save: unsafe extern "system" fn(i32),
}
impl ILoader_Vtbl {
    pub const fn new<Identity, const OFFSET: isize>() -> Self {
    }
}
pub trait ILoader_Impl {
    fn Load(&self) -> windows_core::Result<Load>;
}
""", "WinRT")
        self.assertEqual(counts, {"aliases": 1, "reexports": 1, "interfaces": 1,
                                  "instance_methods": 2, "associated_functions": 1,
                                  "result_members": 3, "async_members": 2, "flags": 0})

    def test_named_variants_do_not_hide_flag_implementations(self):
        code = """pub struct Mode(pub u32);
impl Mode {
    pub const All: Self = Self(u32::MAX);
}
impl Mode {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for Mode {
    fn bitor(self, rhs: Self) -> Self {
    }
}
"""
        counts, _ = measure(code, "Win32")
        self.assertEqual(counts["associated_constants"], 1)
        self.assertEqual(counts["wrappers"], 1)
        self.assertEqual(counts["flags"], 1)
        self.assertEqual(counts["instance_methods"], 1)
        with self.assertRaisesRegex(ValueError, "BitOr"):
            measure(code.replace("BitOr", "BitXor"), "Win32")

    def test_wrapped_and_raw_identifier_members(self):
        counts, _ = measure("""impl Calls {
    pub unsafe fn r#type(
        &self,
        id: u32,
    ) -> windows_core::Result<u32> {
    }
}
""", "Win32")
        self.assertEqual(counts["instance_methods"], 1)
        self.assertEqual(counts["result_members"], 1)

    def test_driver_links_exclude_nested_cleanup(self):
        source = """pub unsafe fn Open() -> u32 {
    windows_core::link!("test.dll" "system" fn Open() -> u32);
}
impl windows_core::Free for Handle {
    unsafe fn free(&mut self) {
        windows_core::link!("test.dll" "system" fn Close() -> u32);
    }
}
"""
        counts, links = measure(source, "Wdk")
        self.assertEqual(counts["free_functions"], 1)
        self.assertEqual(links, {"test.dll": 1})
        with self.assertRaisesRegex(ValueError, "import"):
            measure('pub unsafe fn Open() {\n}', "Wdk")
        # A duplicate in one wrapper cannot compensate for a missing import in another.
        with self.assertRaisesRegex(ValueError, "import"):
            measure(source.replace('    windows_core::link!', '    windows_core::link!("duplicate.dll");\n'
                                   '    windows_core::link!') + 'pub unsafe fn Another() {\n}', "Wdk")

    def test_projected_enum_must_have_matching_metadata(self):
        enum = 'pub struct Mode(pub u32);\n'
        with self.assertRaisesRegex(ValueError, "enum metadata"):
            measure(enum, "WinRT")
        counts, _ = measure(enum + 'impl windows_core::RuntimeType for Mode {\n'
                            '    const SIGNATURE: Buffer = Buffer::from_slice(b"enum(Mode;u4)");\n}', "WinRT")
        self.assertEqual(counts["enums"], 1)
        self.assertEqual(counts["wrappers"], 0)

    def test_cargo_gates_files_and_parent_edges_must_agree(self):
        with tempfile.TemporaryDirectory() as work:
            root = Path(work)
            (root / "Wdk" / "System").mkdir(parents=True)
            (root / "mod.rs").write_text('#[cfg(feature = "Wdk")]\npub mod Wdk;')
            (root / "Wdk/mod.rs").write_text('#[cfg(feature = "Wdk_System")]\npub mod System;')
            (root / "Wdk/System/mod.rs").write_text('pub const SIZE: usize = 1;')
            features = {"Wdk": [], "Wdk_System": ["Wdk"]}
            census = survey["census"]
            rows, _ = census(root, features)
            report = list(csv.DictReader(StringIO(survey["csv_table"](rows))))
            self.assertEqual([r["namespace"] for r in report], ["windows::Wdk", "windows::Wdk::System"])
            self.assertEqual([r["constants"] for r in report], ["0", "1"])
            with self.assertRaisesRegex(ValueError, "detached"):
                census(root, dict(features, Wdk_System=[]))
            with self.assertRaisesRegex(ValueError, "differ"):
                census(root, dict(features, Wdk_Missing=["Wdk"]))
            (root / "Wdk/mod.rs").write_text('#[cfg(feature = "Other")]\npub mod System;')
            with self.assertRaisesRegex(ValueError, "module gate drift"):
                census(root, features)
