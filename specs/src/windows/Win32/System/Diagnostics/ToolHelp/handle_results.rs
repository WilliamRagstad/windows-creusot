win32_spec! {
    mod windows.Win32.System.Diagnostics.ToolHelp {
        #[requires((dwflags.0 & 0x8000001fu32) == dwflags.0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateToolhelp32Snapshot(
            dwflags: CREATE_TOOLHELP_SNAPSHOT_FLAGS,
            th32processid: u32,
        ) -> windows::core::Result<Foundation::HANDLE>;
    }
}
