win32_spec! {
    mod windows.Win32.System.Memory {
        /// Both ranges must remain readable and stable during comparison.
        #[requires(!left.is_null_logic() && !right.is_null_logic())]
        #[ensures(result@ <= bytes@)]
        #[ensures(left == right ==> result@ == bytes@)]
        unsafe fn RtlCompareMemory(
            left: *const core::ffi::c_void,
            right: *const core::ffi::c_void,
            bytes: usize,
        ) -> usize;

        /// Counts bytes in the information record, independent of RegionSize.
        #[requires(!out.is_null_logic())]
        #[ensures(result@ <= capacity@)]
        unsafe fn VirtualQuery(
            address: Option<*const core::ffi::c_void>,
            out: *mut MEMORY_BASIC_INFORMATION,
            capacity: usize,
        ) -> usize;

        #[requires(!out.is_null_logic())]
        #[ensures(result@ <= capacity@)]
        unsafe fn VirtualQueryEx(
            process: HANDLE,
            address: Option<*const core::ffi::c_void>,
            out: *mut MEMORY_BASIC_INFORMATION,
            capacity: usize,
        ) -> usize;

        /// LowMemoryResourceNotification and HighMemoryResourceNotification.
        #[requires(kind.0 == LowMemoryResourceNotification.0 || kind.0 == HighMemoryResourceNotification.0)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateMemoryResourceNotification(kind: MEMORY_RESOURCE_NOTIFICATION_TYPE)
            -> windows::core::Result<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn OpenFileMappingW<P2: Param<PCWSTR>>(access: u32, inherit: bool, name: P2)
            -> windows::core::Result<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn OpenFileMappingA<P2: Param<PCSTR>>(access: u32, inherit: bool, name: P2)
            -> windows::core::Result<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn OpenFileMappingFromApp<P2: Param<PCWSTR>>(access: u32, inherit: bool, name: P2)
            -> windows::core::Result<HANDLE>;
    }
}
