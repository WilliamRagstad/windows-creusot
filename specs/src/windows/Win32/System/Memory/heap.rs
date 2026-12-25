win32_spec! {
    mod windows.Win32.System.Memory {
        /// The process heap is borrowed. Never pass it to HeapDestroy.
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn GetProcessHeap() -> windows::core::Result<HANDLE>;

        #[requires(maximum@ == 0 || initial@ <= maximum@)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn HeapCreate(options: HEAP_FLAGS, initial: usize, maximum: usize)
            -> windows::core::Result<HANDLE>;

        /// Movable global allocations may have size zero and be discarded.
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn GlobalAlloc(flags: GLOBAL_ALLOC_FLAGS, bytes: usize) -> windows::core::Result<HGLOBAL>;

        #[requires(!ptr.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn GlobalHandle(ptr: *const core::ffi::c_void) -> windows::core::Result<HGLOBAL>;

        /// The old address may change. Re-establish permissions after success.
        #[requires(!mem.0.is_null_logic() && mem.0.addr_logic() != usize::MAX)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn GlobalReAlloc(mem: HGLOBAL, bytes: usize, flags: u32) -> windows::core::Result<HGLOBAL>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn LocalAlloc(flags: LOCAL_ALLOC_FLAGS, bytes: usize) -> windows::core::Result<HLOCAL>;

        #[requires(!ptr.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn LocalHandle(ptr: *const core::ffi::c_void) -> windows::core::Result<HLOCAL>;

        #[requires(match mem { Some(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, None => true })]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn LocalReAlloc(mem: Option<HLOCAL>, bytes: usize, flags: u32)
            -> windows::core::Result<HLOCAL>;
    }
}
