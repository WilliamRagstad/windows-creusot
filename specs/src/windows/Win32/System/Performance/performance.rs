win32_spec! {
    mod windows.Win32.System.Performance {
        // Windows XP and later, given valid, writable LARGE_INTEGER storage.
        #[requires(!counter.is_null_logic())]
        #[ensures(match result { Ok(_) => true, Err(_) => false })]
        unsafe fn QueryPerformanceCounter(counter: *mut i64) -> WinResult<()>;

        #[requires(!frequency.is_null_logic())]
        #[ensures(match result { Ok(_) => true, Err(_) => false })]
        unsafe fn QueryPerformanceFrequency(frequency: *mut i64) -> WinResult<()>;
    }
}
