win32_spec! {
    mod windows.Win32.Media {
        // Callers must still balance each successful request with timeEndPeriod.
        #[ensures(result == TIMERR_NOERROR || result == TIMERR_NOCANDO)]
        unsafe fn timeBeginPeriod(period: u32) -> u32;

        #[ensures(result == TIMERR_NOERROR || result == TIMERR_NOCANDO)]
        unsafe fn timeEndPeriod(period: u32) -> u32;
    }
}
