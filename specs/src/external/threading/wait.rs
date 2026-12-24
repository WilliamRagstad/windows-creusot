win32_spec! {
    mod windows.Win32.System.Threading {
        /// Object, abandoned mutex, timeout or failure. No progress guarantee.
        #[ensures(result.0@ == 0 || result.0@ == 128 || result.0@ == 258 || result.0@ == 4294967295)]
        unsafe fn WaitForSingleObject(handle: HANDLE, timeout: u32) -> WAIT_EVENT;

        #[ensures(result.0@ == 0 || result.0@ == 128 || (alertable && result.0@ == 192)
            || result.0@ == 258 || result.0@ == 4294967295)]
        unsafe fn WaitForSingleObjectEx(handle: HANDLE, timeout: u32, alertable: bool) -> WAIT_EVENT;

        /// Validate both indexed ranges, including when waiting for all objects.
        #[requires(0 < handles@.len() && handles@.len() <= 64)]
        #[ensures(result.0@ < handles@.len()
            || (128 <= result.0@ && result.0@ < 128 + handles@.len())
            || result.0@ == 258 || result.0@ == 4294967295)]
        unsafe fn WaitForMultipleObjects(handles: &[HANDLE], all: bool, timeout: u32) -> WAIT_EVENT;

        #[requires(0 < handles@.len() && handles@.len() <= 64)]
        #[ensures(result.0@ < handles@.len()
            || (128 <= result.0@ && result.0@ < 128 + handles@.len())
            || (alertable && result.0@ == 192) || result.0@ == 258 || result.0@ == 4294967295)]
        unsafe fn WaitForMultipleObjectsEx(
            handles: &[HANDLE],
            all: bool,
            timeout: u32,
            alertable: bool,
        ) -> WAIT_EVENT;

        /// Signaling and waiting need not be atomic.
        #[ensures(result.0@ == 0 || result.0@ == 128 || (alertable && result.0@ == 192)
            || result.0@ == 258 || result.0@ == 4294967295)]
        unsafe fn SignalObjectAndWait(
            signal: HANDLE,
            wait: HANDLE,
            timeout: u32,
            alertable: bool,
        ) -> WAIT_EVENT;

        #[ensures(result@ == 0 || (alertable && result@ == 192))]
        unsafe fn SleepEx(timeout: u32, alertable: bool) -> u32;

        #[ensures(result@ == 0 || result@ == 258 || result@ == 4294967295)]
        unsafe fn WaitForInputIdle(process: HANDLE, timeout: u32) -> u32;
    }
}
