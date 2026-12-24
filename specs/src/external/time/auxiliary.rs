win32_spec! {
    mod windows.Win32.System.WindowsProgramming {
        // Some platforms have no auxiliary counter.
        #[ensures(match result { Ok(hz) => hz@ > 0, Err(_) => true })]
        unsafe fn QueryAuxiliaryCounterFrequency() -> WinResult<u64>;
    }
}
