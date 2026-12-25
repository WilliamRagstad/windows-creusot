win32_spec! {
    mod windows.Win32.System.Threading {
        /// A named create can open an existing object with different state.
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateEventW<P3: Param<PCWSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            manual_reset: bool,
            initial_state: bool,
            name: P3,
        ) -> windows::core::Result<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn OpenEventW<P2: Param<PCWSTR>>(
            access: SYNCHRONIZATION_ACCESS_RIGHTS,
            inherit: bool,
            name: P2,
        ) -> windows::core::Result<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateMutexW<P2: Param<PCWSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            initial_owner: bool,
            name: P2,
        ) -> windows::core::Result<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn OpenMutexW<P2: Param<PCWSTR>>(
            access: SYNCHRONIZATION_ACCESS_RIGHTS,
            inherit: bool,
            name: P2,
        ) -> windows::core::Result<HANDLE>;

        #[requires(maximum@ > 0 && 0 <= initial@ && initial@ <= maximum@)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateSemaphoreW<P3: Param<PCWSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            initial: i32,
            maximum: i32,
            name: P3,
        ) -> windows::core::Result<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn OpenSemaphoreW<P2: Param<PCWSTR>>(
            access: SYNCHRONIZATION_ACCESS_RIGHTS,
            inherit: bool,
            name: P2,
        ) -> windows::core::Result<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateWaitableTimerW<P2: Param<PCWSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            manual_reset: bool,
            name: P2,
        ) -> windows::core::Result<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn OpenWaitableTimerW<P2: Param<PCWSTR>>(
            access: SYNCHRONIZATION_ACCESS_RIGHTS,
            inherit: bool,
            name: P2,
        ) -> windows::core::Result<HANDLE>;

        /// A timer queue has its own deletion API.
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateTimerQueue() -> windows::core::Result<HANDLE>;
    }
}
