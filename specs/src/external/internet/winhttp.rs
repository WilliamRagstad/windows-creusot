win32_spec! {
    mod windows.Win32.Networking.WinHttp {
        #[requires(!time.is_null_logic())]
        #[ensures(match result { Ok(_) => exists<i: Int> 0 < i && i < 62 && (^text)@[i]@ == 0, Err(_) => true })]
        unsafe fn WinHttpTimeFromSystemTime(time: *const SYSTEMTIME, text: &mut [u16; 62]) -> WinResult<()>;
    }
}
