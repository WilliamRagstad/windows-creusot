win32_spec! {
    mod windows.Win32.Media {
        // TIMERR_NOERROR = 0, TIMERR_NOCANDO = 97.
        // Callers must still balance each successful request with timeEndPeriod.
        #[ensures(result@ == 0 || result@ == 97)]
        unsafe fn timeBeginPeriod(period: u32) -> u32;

        #[ensures(result@ == 0 || result@ == 97)]
        unsafe fn timeEndPeriod(period: u32) -> u32;
    }
}
