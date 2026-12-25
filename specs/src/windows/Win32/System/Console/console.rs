win32_spec! {
    mod windows.Win32.System.Console {
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn GetStdHandle(which: STD_HANDLE) -> WinResult<HANDLE>;

        #[requires(flags@ == 1 && reserved == None)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateConsoleScreenBuffer(
            access: u32,
            share: u32,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            flags: u32,
            reserved: Option<*const core::ffi::c_void>,
        ) -> WinResult<HANDLE>;

        #[requires(0 < (*title)@.len() && (*title)@.len() <= 4294967295)]
        #[ensures((^title)@.len() == (*title)@.len())]
        #[ensures(result@ > 0 ==> exists<i: Int> 0 <= i && i < (^title)@.len() && (^title)@[i]@ == 0)]
        unsafe fn GetConsoleTitleA(title: &mut [u8]) -> u32;

        #[requires(0 < (*title)@.len() && (*title)@.len() <= 4294967295)]
        #[ensures((^title)@.len() == (*title)@.len())]
        #[ensures(result@ > 0 ==> exists<i: Int> 0 <= i && i < (^title)@.len() && (^title)@[i]@ == 0)]
        unsafe fn GetConsoleTitleW(title: &mut [u16]) -> u32;

        #[requires(0 < (*title)@.len() && (*title)@.len() <= 4294967295)]
        #[ensures((^title)@.len() == (*title)@.len())]
        #[ensures(result@ > 0 ==> exists<i: Int> 0 <= i && i < (^title)@.len() && (^title)@[i]@ == 0)]
        unsafe fn GetConsoleOriginalTitleA(title: &mut [u8]) -> u32;

        #[requires(0 < (*title)@.len() && (*title)@.len() <= 4294967295)]
        #[ensures((^title)@.len() == (*title)@.len())]
        #[ensures(result@ > 0 ==> exists<i: Int> 0 <= i && i < (^title)@.len() && (^title)@[i]@ == 0)]
        unsafe fn GetConsoleOriginalTitleW(title: &mut [u16]) -> u32;
    }
}
