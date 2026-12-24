win32_spec! {
    mod windows.Win32.System.LibraryLoader {
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn BeginUpdateResourceA<P0: Param<PCSTR>>(file: P0, delete_existing: bool) -> WinResult<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn BeginUpdateResourceW<P0: Param<PCWSTR>>(file: P0, delete_existing: bool) -> WinResult<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindResourceA<P1: Param<PCSTR>, P2: Param<PCSTR>>(
            module: Option<HMODULE>, name: P1, kind: P2,
        ) -> WinResult<HRSRC>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindResourceExA<P1: Param<PCSTR>, P2: Param<PCSTR>>(
            module: Option<HMODULE>, kind: P1, name: P2, language: u16,
        ) -> WinResult<HRSRC>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn LoadResource(module: Option<HMODULE>, info: HRSRC) -> WinResult<HGLOBAL>;

        /// Legacy compatibility export. Modern Windows retains the resource with its module.
        #[ensures(result.0@ == 0)]
        unsafe fn FreeResource(data: HGLOBAL) -> BOOL;
    }
}
