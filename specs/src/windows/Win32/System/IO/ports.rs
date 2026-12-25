win32_spec! {
    mod windows.Win32.System.IO {
        #[requires(file.0.addr_logic() == usize::MAX ==> existing == None)]
        #[requires(match existing { Some(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, None => true })]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        #[ensures(match (existing, result) { (Some(old), Ok(port)) => old == port, _ => true })]
        unsafe fn CreateIoCompletionPort(
            file: HANDLE,
            existing: Option<HANDLE>,
            key: usize,
            concurrency: u32,
        ) -> WinResult<HANDLE>;
    }
}
