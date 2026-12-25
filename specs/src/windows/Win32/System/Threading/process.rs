win32_spec! {
    mod windows.Win32.System.Threading {
        /// Pseudo handles are interpreted in the caller's context. Do not close.
        #[ensures(!result.0.is_null_logic())]
        unsafe fn GetCurrentProcess() -> HANDLE;

        #[ensures(!result.0.is_null_logic())]
        unsafe fn GetCurrentThread() -> HANDLE;

        /// User-mode IDs may be reused after termination.
        #[ensures(result@ > 0)]
        unsafe fn GetCurrentProcessId() -> u32;

        #[ensures(result@ > 0)]
        unsafe fn GetCurrentThreadId() -> u32;

        /// Normal, idle, high, realtime, below normal, above normal or failure.
        #[ensures(result@ == 0 || result@ == NORMAL_PRIORITY_CLASS.0@ || result@ == IDLE_PRIORITY_CLASS.0@
            || result@ == HIGH_PRIORITY_CLASS.0@ || result@ == REALTIME_PRIORITY_CLASS.0@
            || result@ == BELOW_NORMAL_PRIORITY_CLASS.0@ || result@ == ABOVE_NORMAL_PRIORITY_CLASS.0@)]
        unsafe fn GetPriorityClass(process: HANDLE) -> u32;

        /// Include intermediate realtime priorities and THREAD_PRIORITY_ERROR_RETURN.
        #[ensures((THREAD_PRIORITY_IDLE.0@ <= result@ && result@ <= THREAD_PRIORITY_TIME_CRITICAL.0@)
            || result@ == THREAD_PRIORITY_ERROR_RETURN@)]
        unsafe fn GetThreadPriority(thread: HANDLE) -> i32;

        /// The System Idle Process cannot be opened through OpenProcess.
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        #[ensures(id@ == 0 ==> match result { Err(_) => true, Ok(_) => false })]
        unsafe fn OpenProcess(access: PROCESS_ACCESS_RIGHTS, inherit: bool, id: u32)
            -> windows::core::Result<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn OpenThread(access: THREAD_ACCESS_RIGHTS, inherit: bool, id: u32)
            -> windows::core::Result<HANDLE>;
    }
}
