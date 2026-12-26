win32_spec! {
    mod windows.Win32.System.ApplicationInstallationAndServicing {
        #[requires(!pactctx.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateActCtxA(pactctx: *const ACTCTXA) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!pactctx.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateActCtxW(pactctx: *const ACTCTXW) -> windows::core::Result<Foundation::HANDLE>;
    }
}
