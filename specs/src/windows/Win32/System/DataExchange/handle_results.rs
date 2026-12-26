win32_spec! {
    mod windows.Win32.System.DataExchange {
        // This is a loan revocable on mutation or close. See models::win32_lease.
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn GetClipboardData(uformat: u32) -> windows::core::Result<Foundation::HANDLE>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn GetClipboardOwner() -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn GetClipboardViewer() -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn GetOpenClipboardWindow() -> windows::core::Result<Foundation::HWND>;

        // A null input requests delayed rendering. Err in that path cannot
        // distinguish successful registration from native failure.
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SetClipboardData(
            uformat: u32,
            hmem: Option<Foundation::HANDLE>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!hwndnewviewer.0.is_null_logic())]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn SetClipboardViewer(
            hwndnewviewer: Foundation::HWND,
        ) -> windows::core::Result<Foundation::HWND>;
    }
}
