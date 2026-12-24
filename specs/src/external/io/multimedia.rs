win32_spec! {
    mod windows.Win32.System.Threading {
        #[requires(!index.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn AvSetMmThreadCharacteristicsA<P0: Param<PCSTR>>(
            name: P0,
            index: *mut u32,
        ) -> WinResult<HANDLE>;

        #[requires(!index.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn AvSetMmThreadCharacteristicsW<P0: Param<PCWSTR>>(
            name: P0,
            index: *mut u32,
        ) -> WinResult<HANDLE>;

        #[requires(!index.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn AvSetMmMaxThreadCharacteristicsA<P0: Param<PCSTR>, P1: Param<PCSTR>>(
            first: P0,
            second: P1,
            index: *mut u32,
        ) -> WinResult<HANDLE>;

        #[requires(!index.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn AvSetMmMaxThreadCharacteristicsW<P0: Param<PCWSTR>, P1: Param<PCWSTR>>(
            first: P0,
            second: P1,
            index: *mut u32,
        ) -> WinResult<HANDLE>;
    }
}
