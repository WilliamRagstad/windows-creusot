win32_spec! {
    mod windows.Win32.System.GroupPolicy {
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn EnterCriticalPolicySection(bmachine: bool) -> windows::core::Result<Foundation::HANDLE>;
    }
}
