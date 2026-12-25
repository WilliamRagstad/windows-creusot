win32_spec! {
    mod windows.Win32.Foundation {
        /// A null native result is success, including the null input.
        #[ensures(match mem { None => result.0.is_null_logic(), Some(h) => result.0.is_null_logic() || result == h })]
        unsafe fn LocalFree(mem: Option<HLOCAL>) -> HLOCAL;

        /// The projection rejects NULL, even though native GlobalFree returns NULL on success.
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        #[ensures(match result { Ok(h) => mem == Some(h), Err(_) => true })]
        unsafe fn GlobalFree(mem: Option<HGLOBAL>) -> WinResult<HGLOBAL>;
    }
}
