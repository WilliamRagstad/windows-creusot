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
        #[ensures(result@ == 0 || result@ == 32 || result@ == 64 || result@ == 128
            || result@ == 256 || result@ == 16384 || result@ == 32768)]
        unsafe fn GetPriorityClass(process: HANDLE) -> u32;

        /// Include intermediate realtime priorities and THREAD_PRIORITY_ERROR_RETURN.
        #[ensures((-15 <= result@ && result@ <= 15) || result@ == 2147483647)]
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
