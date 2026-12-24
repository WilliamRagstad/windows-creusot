win32_spec! {
    mod windows.Win32.System.LibraryLoader {
        #[ensures(match result { Ok(h) => !h.0.is_null_logic(), Err(_) => true })]
        unsafe fn GetModuleHandleA<P0: Param<PCSTR>>(name: P0) -> WinResult<HMODULE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic(), Err(_) => true })]
        unsafe fn LoadLibraryA<P0: Param<PCSTR>>(name: P0) -> WinResult<HMODULE>;

        #[requires(file == None)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic(), Err(_) => true })]
        unsafe fn LoadLibraryExA<P0: Param<PCSTR>>(
            name: P0, file: Option<HANDLE>, flags: LOAD_LIBRARY_FLAGS,
        ) -> WinResult<HMODULE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic(), Err(_) => true })]
        unsafe fn GetModuleHandleW<P0: Param<PCWSTR>>(name: P0) -> WinResult<HMODULE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic(), Err(_) => true })]
        unsafe fn LoadLibraryW<P0: Param<PCWSTR>>(name: P0) -> WinResult<HMODULE>;

        #[requires(file == None)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic(), Err(_) => true })]
        unsafe fn LoadLibraryExW<P0: Param<PCWSTR>>(
            name: P0, file: Option<HANDLE>, flags: LOAD_LIBRARY_FLAGS,
        ) -> WinResult<HMODULE>;

        #[requires(reserved == None || reserved == Some(0u32))]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic(), Err(_) => true })]
        unsafe fn LoadPackagedLibrary<P0: Param<PCWSTR>>(name: P0, reserved: Option<u32>) -> WinResult<HMODULE>;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        #[ensures(0 < result@ && result@ < (^out)@.len() ==> (^out)@[result@]@ == 0)]
        unsafe fn GetModuleFileNameA(module: Option<HMODULE>, out: &mut [u8]) -> u32;

        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && result@ < (^b)@.len() ==> (^b)@[result@]@ == 0),
        })]
        unsafe fn GetDllDirectoryA(out: Option<&mut [u8]>) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        #[ensures(0 < result@ && result@ < (^out)@.len() ==> (^out)@[result@]@ == 0)]
        unsafe fn GetModuleFileNameW(module: Option<HMODULE>, out: &mut [u16]) -> u32;

        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && result@ < (^b)@.len() ==> (^b)@[result@]@ == 0),
        })]
        unsafe fn GetDllDirectoryW(out: Option<&mut [u16]>) -> u32;
    }
}
