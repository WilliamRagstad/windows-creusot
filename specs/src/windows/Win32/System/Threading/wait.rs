win32_spec! {
    mod windows.Win32.System.Threading {
        /// Object, abandoned mutex, timeout or failure. No progress guarantee.
        #[ensures(result.0@ == WAIT_OBJECT_0.0@ || result.0@ == WAIT_ABANDONED.0@
            || (timeout != INFINITE && result.0@ == WAIT_TIMEOUT.0@) || result.0@ == WAIT_FAILED.0@)]
        unsafe fn WaitForSingleObject(handle: HANDLE, timeout: u32) -> WAIT_EVENT;

        #[ensures(result.0@ == WAIT_OBJECT_0.0@ || result.0@ == WAIT_ABANDONED.0@
            || (alertable && result.0@ == WAIT_IO_COMPLETION.0@)
            || (timeout != INFINITE && result.0@ == WAIT_TIMEOUT.0@) || result.0@ == WAIT_FAILED.0@)]
        unsafe fn WaitForSingleObjectEx(handle: HANDLE, timeout: u32, alertable: bool) -> WAIT_EVENT;

        /// Validate both indexed ranges, including when waiting for all objects.
        #[requires(0 < handles@.len() && handles@.len() <= MAXIMUM_WAIT_OBJECTS@)]
        #[requires(forall<i: Int, j: Int> 0 <= i && i < j && j < handles@.len() ==>
            handles@[i].0.addr_logic() != handles@[j].0.addr_logic())]
        #[ensures(result.0@ < WAIT_OBJECT_0.0@ + handles@.len()
            || (WAIT_ABANDONED_0.0@ <= result.0@ && result.0@ < WAIT_ABANDONED_0.0@ + handles@.len())
            || (timeout != INFINITE && result.0@ == WAIT_TIMEOUT.0@) || result.0@ == WAIT_FAILED.0@)]
        unsafe fn WaitForMultipleObjects(handles: &[HANDLE], all: bool, timeout: u32) -> WAIT_EVENT;

        #[requires(0 < handles@.len() && handles@.len() <= MAXIMUM_WAIT_OBJECTS@)]
        #[requires(forall<i: Int, j: Int> 0 <= i && i < j && j < handles@.len() ==>
            handles@[i].0.addr_logic() != handles@[j].0.addr_logic())]
        #[ensures(result.0@ < WAIT_OBJECT_0.0@ + handles@.len()
            || (WAIT_ABANDONED_0.0@ <= result.0@ && result.0@ < WAIT_ABANDONED_0.0@ + handles@.len())
            || (alertable && result.0@ == WAIT_IO_COMPLETION.0@)
            || (timeout != INFINITE && result.0@ == WAIT_TIMEOUT.0@) || result.0@ == WAIT_FAILED.0@)]
        unsafe fn WaitForMultipleObjectsEx(
            handles: &[HANDLE],
            all: bool,
            timeout: u32,
            alertable: bool,
        ) -> WAIT_EVENT;

        /// Signaling and waiting need not be atomic.
        #[ensures(result.0@ == WAIT_OBJECT_0.0@ || result.0@ == WAIT_ABANDONED.0@
            || (alertable && result.0@ == WAIT_IO_COMPLETION.0@)
            || (timeout != INFINITE && result.0@ == WAIT_TIMEOUT.0@) || result.0@ == WAIT_FAILED.0@)]
        unsafe fn SignalObjectAndWait(
            signal: HANDLE,
            wait: HANDLE,
            timeout: u32,
            alertable: bool,
        ) -> WAIT_EVENT;

        #[ensures((timeout != INFINITE && result@ == 0) || (alertable && result@ == WAIT_IO_COMPLETION.0@))]
        unsafe fn SleepEx(timeout: u32, alertable: bool) -> u32;

        #[ensures(result@ == 0 || (timeout != INFINITE && result@ == WAIT_TIMEOUT.0@) || result@ == WAIT_FAILED.0@)]
        unsafe fn WaitForInputIdle(process: HANDLE, timeout: u32) -> u32;
    }
}
