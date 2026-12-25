win32_spec! {
    mod windows.Win32.System.Mailslots {
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateMailslotA<P0: Param<PCSTR>>(
            name: P0,
            maximum: u32,
            timeout: u32,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
        ) -> WinResult<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateMailslotW<P0: Param<PCWSTR>>(
            name: P0,
            maximum: u32,
            timeout: u32,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
        ) -> WinResult<HANDLE>;
    }
}
