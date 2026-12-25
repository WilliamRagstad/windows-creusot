win32_spec! {
    mod windows.Win32.System.Com {
        /// Every success, including S_FALSE, needs a matching CoUninitialize.
        #[requires(reserved == None)]
        #[ensures(result.0@ < 0 || result.0@ == 0 || result.0@ == 1)]
        unsafe fn CoInitialize(reserved: Option<*const core::ffi::c_void>) -> HRESULT;

        /// COINIT uses bits 1, 2 and 3. Failures include RPC_E_CHANGED_MODE.
        #[requires(reserved == None)]
        #[requires(mode.0@ >= 0 && mode.0@ <= 14 && mode.0@ % 2 == 0)]
        #[ensures(result.0@ < 0 || result.0@ == 0 || result.0@ == 1)]
        unsafe fn CoInitializeEx(reserved: Option<*const core::ffi::c_void>, mode: COINIT) -> HRESULT;
    }
}
