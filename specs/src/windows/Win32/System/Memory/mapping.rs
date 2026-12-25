win32_spec! {
    mod windows.Win32.System.Memory {
        /// A pagefile-backed section needs an explicit nonzero maximum.
        #[requires(!file.0.is_null_logic())]
        #[requires(file.0.addr_logic() == usize::MAX ==> size_high@ > 0 || size_low@ > 0)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateFileMappingA<P5: Param<PCSTR>>(
            file: HANDLE,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            protect: PAGE_PROTECTION_FLAGS,
            size_high: u32,
            size_low: u32,
            name: P5,
        ) -> WinResult<HANDLE>;

        #[requires(!file.0.is_null_logic())]
        #[requires(file.0.addr_logic() == usize::MAX ==> size_high@ > 0 || size_low@ > 0)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateFileMappingW<P5: Param<PCWSTR>>(
            file: HANDLE,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            protect: PAGE_PROTECTION_FLAGS,
            size_high: u32,
            size_low: u32,
            name: P5,
        ) -> WinResult<HANDLE>;

        #[requires(!file.0.is_null_logic())]
        #[requires(file.0.addr_logic() == usize::MAX ==> size_high@ > 0 || size_low@ > 0)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateFileMappingNumaA<P5: Param<PCSTR>>(
            file: HANDLE,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            protect: PAGE_PROTECTION_FLAGS,
            size_high: u32,
            size_low: u32,
            name: P5,
            node: u32,
        ) -> WinResult<HANDLE>;

        #[requires(!file.0.is_null_logic())]
        #[requires(file.0.addr_logic() == usize::MAX ==> size_high@ > 0 || size_low@ > 0)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateFileMappingNumaW<P5: Param<PCWSTR>>(
            file: HANDLE,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            protect: PAGE_PROTECTION_FLAGS,
            size_high: u32,
            size_low: u32,
            name: P5,
            node: u32,
        ) -> WinResult<HANDLE>;

        #[requires(!file.0.is_null_logic())]
        #[requires(file.0.addr_logic() == usize::MAX ==> maximum@ > 0)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateFileMappingFromApp<P4: Param<PCWSTR>>(
            file: HANDLE,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            protect: PAGE_PROTECTION_FLAGS,
            maximum: u64,
            name: P4,
        ) -> WinResult<HANDLE>;

        #[requires(match extended { None => true, Some(args) => (*args)@.len() <= u32::MAX@ })]
        #[requires(!file.0.is_null_logic())]
        #[requires(file.0.addr_logic() == usize::MAX ==> maximum@ > 0)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateFileMapping2<P6: Param<PCWSTR>>(
            file: HANDLE,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            access: u32,
            protect: PAGE_PROTECTION_FLAGS,
            allocation: u32,
            maximum: u64,
            name: P6,
            extended: Option<&mut [MEM_EXTENDED_PARAMETER]>,
        ) -> WinResult<HANDLE>;

        // The total may exceed capacity. Only the returned prefix contains heap handles.
        #[requires(0 < (*heaps)@.len() && (*heaps)@.len() <= u32::MAX@)]
        #[ensures((^heaps)@.len() == (*heaps)@.len())]
        #[ensures(forall<i: Int> 0 <= i && i < result@ && i < (^heaps)@.len() ==>
            !(^heaps)@[i].0.is_null_logic() && (^heaps)@[i].0.addr_logic() != usize::MAX)]
        unsafe fn GetProcessHeaps(heaps: &mut [HANDLE]) -> u32;
    }
}
