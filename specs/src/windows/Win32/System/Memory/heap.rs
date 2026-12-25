win32_spec! {
    mod windows.Win32.System.Memory {
        /// The process heap is borrowed. Never pass it to HeapDestroy.
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn GetProcessHeap() -> windows::core::Result<HANDLE>;

        #[requires(maximum@ == 0 || initial@ <= maximum@)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn HeapCreate(options: HEAP_FLAGS, initial: usize, maximum: usize)
            -> windows::core::Result<HANDLE>;

        /// MEMORY_ALLOCATION_ALIGNMENT is twice the native word size on Win32 and Win64.
        /// Valid heap and synchronization remain caller obligations. No dereference
        /// permission follows from a successful return.
        #[requires(!heap.0.is_null_logic() && heap.0.addr_logic() != usize::MAX)]
        #[requires((flags.0 & (HEAP_NO_SERIALIZE.0 | HEAP_GENERATE_EXCEPTIONS.0
            | HEAP_ZERO_MEMORY.0)) == flags.0)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % (2 * (usize::BITS@ / u8::BITS@)) == 0
            && result.addr_logic()@ + bytes@ <= usize::MAX@ + 1)]
        unsafe fn HeapAlloc(heap: HANDLE, flags: HEAP_FLAGS, bytes: usize) -> *mut core::ffi::c_void;

        /// The old block must be live and belong to this heap.
        /// An in-place operation preserves the address, never a borrow.
        #[requires(!heap.0.is_null_logic() && heap.0.addr_logic() != usize::MAX)]
        #[requires((flags.0 & (HEAP_NO_SERIALIZE.0 | HEAP_GENERATE_EXCEPTIONS.0
            | HEAP_ZERO_MEMORY.0 | HEAP_REALLOC_IN_PLACE_ONLY.0)) == flags.0)]
        #[requires(match ptr { Some(p) => !p.is_null_logic(), None => false })]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % (2 * (usize::BITS@ / u8::BITS@)) == 0
            && result.addr_logic()@ + bytes@ <= usize::MAX@ + 1)]
        #[ensures(!result.is_null_logic() && (flags.0 & HEAP_REALLOC_IN_PLACE_ONLY.0) != 0u32 ==>
            match ptr { Some(p) => result.addr_logic() == p.addr_logic(), None => false })]
        unsafe fn HeapReAlloc(
            heap: HANDLE,
            flags: HEAP_FLAGS,
            ptr: Option<*const core::ffi::c_void>,
            bytes: usize,
        ) -> *mut core::ffi::c_void;

        /// Movable global allocations may have size zero and be discarded.
        /// Only fixed blocks expose the documented eight-byte aligned address.
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        #[ensures(match result {
            Ok(h) => (flags.0 & GMEM_MOVEABLE.0) == GMEM_FIXED.0 ==>
                h.0.addr_logic()@ + bytes@ <= usize::MAX@ + 1
                && h.0.addr_logic()@ % 8 == 0,
            Err(_) => true,
        })]
        unsafe fn GlobalAlloc(flags: GLOBAL_ALLOC_FLAGS, bytes: usize) -> windows::core::Result<HGLOBAL>;

        #[requires(!ptr.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn GlobalHandle(ptr: *const core::ffi::c_void) -> windows::core::Result<HGLOBAL>;

        /// The old address may change. Re-establish permissions after success.
        #[requires(!mem.0.is_null_logic() && mem.0.addr_logic() != usize::MAX)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn GlobalReAlloc(mem: HGLOBAL, bytes: usize, flags: u32) -> windows::core::Result<HGLOBAL>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        #[ensures(match result {
            Ok(h) => (flags.0 & LMEM_MOVEABLE.0) == LMEM_FIXED.0 ==>
                h.0.addr_logic()@ + bytes@ <= usize::MAX@ + 1,
            Err(_) => true,
        })]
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
