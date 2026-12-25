win32_spec! {
    mod windows.Win32.System.Threading {
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateEventA<P3: Param<PCSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            manual_reset: bool,
            initial_state: bool,
            name: P3,
        ) -> WinResult<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn OpenEventA<P2: Param<PCSTR>>(
            access: SYNCHRONIZATION_ACCESS_RIGHTS,
            inherit: bool,
            name: P2,
        ) -> WinResult<HANDLE>;

        #[requires(flags.0 <= (CREATE_EVENT_MANUAL_RESET.0 | CREATE_EVENT_INITIAL_SET.0))]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateEventExA<P1: Param<PCSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            name: P1,
            flags: CREATE_EVENT,
            access: u32,
        ) -> WinResult<HANDLE>;

        #[requires(flags.0 <= (CREATE_EVENT_MANUAL_RESET.0 | CREATE_EVENT_INITIAL_SET.0))]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateEventExW<P1: Param<PCWSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            name: P1,
            flags: CREATE_EVENT,
            access: u32,
        ) -> WinResult<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateMutexA<P2: Param<PCSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            initial_owner: bool,
            name: P2,
        ) -> WinResult<HANDLE>;

        #[requires(flags <= CREATE_MUTEX_INITIAL_OWNER)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateMutexExA<P1: Param<PCSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            name: P1,
            flags: u32,
            access: u32,
        ) -> WinResult<HANDLE>;

        #[requires(flags <= CREATE_MUTEX_INITIAL_OWNER)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateMutexExW<P1: Param<PCWSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            name: P1,
            flags: u32,
            access: u32,
        ) -> WinResult<HANDLE>;

        #[requires(maximum@ > 0 && 0 <= initial@ && initial@ <= maximum@)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateSemaphoreA<P3: Param<PCSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            initial: i32,
            maximum: i32,
            name: P3,
        ) -> WinResult<HANDLE>;

        #[requires(maximum@ > 0 && 0 <= initial@ && initial@ <= maximum@)]
        #[requires(match flags { None => true, Some(bits) => bits@ == 0 })]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateSemaphoreExA<P3: Param<PCSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            initial: i32,
            maximum: i32,
            name: P3,
            flags: Option<u32>,
            access: u32,
        ) -> WinResult<HANDLE>;

        #[requires(maximum@ > 0 && 0 <= initial@ && initial@ <= maximum@)]
        #[requires(match flags { None => true, Some(bits) => bits@ == 0 })]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateSemaphoreExW<P3: Param<PCWSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            initial: i32,
            maximum: i32,
            name: P3,
            flags: Option<u32>,
            access: u32,
        ) -> WinResult<HANDLE>;

        #[requires((flags & (CREATE_WAITABLE_TIMER_MANUAL_RESET | CREATE_WAITABLE_TIMER_HIGH_RESOLUTION)) == flags)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateWaitableTimerExW<P1: Param<PCWSTR>>(
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            name: P1,
            flags: u32,
            access: u32,
        ) -> WinResult<HANDLE>;
    }
}
