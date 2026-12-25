win32_spec! {
    mod windows.Win32.Networking.WinInet {
        #[requires(!time.is_null_logic() && format == INTERNET_RFC1123_FORMAT)]
        #[requires(INTERNET_RFC1123_BUFSIZE@ <= (*text)@.len() && (*text)@.len() <= u32::MAX@)]
        #[ensures((^text)@.len() == (*text)@.len())]
        #[ensures(match result {
            Ok(_) => exists<i: Int> 0 < i && i < (^text)@.len() && (^text)@[i]@ == 0,
            Err(_) => true,
        })]
        unsafe fn InternetTimeFromSystemTime(time: *const SYSTEMTIME, format: u32, text: &mut [u8]) -> WinResult<()>;

        #[requires(!time.is_null_logic() && format == INTERNET_RFC1123_FORMAT)]
        #[requires(INTERNET_RFC1123_BUFSIZE@ <= (*text)@.len() && (*text)@.len() <= u32::MAX@)]
        #[ensures((^text)@.len() == (*text)@.len())]
        #[ensures(match result {
            Ok(_) => exists<i: Int> 0 < i && i < (^text)@.len() && (^text)@[i]@ == 0,
            Err(_) => true,
        })]
        unsafe fn InternetTimeFromSystemTimeA(time: *const SYSTEMTIME, format: u32, text: &mut [u8]) -> WinResult<()>;
    }
}
