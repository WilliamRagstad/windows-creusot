win32_spec! {
    mod windows.Win32.Networking.WinInet {
        #[requires(!time.is_null_logic() && format@ == 0)]
        #[requires(30 <= (*text)@.len() && (*text)@.len() <= 4294967295)]
        #[ensures((^text)@.len() == (*text)@.len())]
        #[ensures(match result {
            Ok(_) => exists<i: Int> 0 < i && i < (^text)@.len() && (^text)@[i]@ == 0,
            Err(_) => true,
        })]
        unsafe fn InternetTimeFromSystemTime(time: *const SYSTEMTIME, format: u32, text: &mut [u8]) -> WinResult<()>;

        #[requires(!time.is_null_logic() && format@ == 0)]
        #[requires(30 <= (*text)@.len() && (*text)@.len() <= 4294967295)]
        #[ensures((^text)@.len() == (*text)@.len())]
        #[ensures(match result {
            Ok(_) => exists<i: Int> 0 < i && i < (^text)@.len() && (^text)@[i]@ == 0,
            Err(_) => true,
        })]
        unsafe fn InternetTimeFromSystemTimeA(time: *const SYSTEMTIME, format: u32, text: &mut [u8]) -> WinResult<()>;
    }
}
