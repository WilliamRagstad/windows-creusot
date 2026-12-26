win32_spec! {
    mod windows.Win32.Security.Credentials {
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SCardAccessStartedEvent() -> windows::core::Result<Foundation::HANDLE>;
    }
}
