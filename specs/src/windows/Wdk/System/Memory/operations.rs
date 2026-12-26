win32_spec! {
    mod windows.Wdk.System.Memory {
        /// Permit image relocation and other informational map statuses. Mapping is synchronous.
        #[requires(!sectionhandle.0.is_null_logic())]
        #[requires(!processhandle.0.is_null_logic())]
        #[requires(!baseaddress.is_null_logic())]
        #[requires(!viewsize.is_null_logic())]
        #[requires(baseaddress.addr_logic() != viewsize.addr_logic())]
        #[requires(inheritdisposition.0@ == 1 || inheritdisposition.0@ == 2)]
        #[ensures(result.0@ <= 0 || result.0@ >= 0x40000000)]
        unsafe fn NtMapViewOfSection(
            sectionhandle: windows::Win32::Foundation::HANDLE,
            processhandle: windows::Win32::Foundation::HANDLE,
            baseaddress: *mut *mut core::ffi::c_void,
            zerobits: usize,
            commitsize: usize,
            sectionoffset: Option<*mut i64>,
            viewsize: *mut usize,
            inheritdisposition: windows::Wdk::System::Memory::SECTION_INHERIT,
            allocationtype: u32,
            win32protect: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!sectionhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(sectionhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtOpenSection(
            sectionhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// The address may be interior. A successful unmap revokes the whole containing view.
        #[requires(!processhandle.0.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtUnmapViewOfSection(
            processhandle: windows::Win32::Foundation::HANDLE,
            baseaddress: Option<*const core::ffi::c_void>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Permit image relocation and other informational map statuses. Mapping is synchronous.
        #[requires(!sectionhandle.0.is_null_logic())]
        #[requires(!processhandle.0.is_null_logic())]
        #[requires(!baseaddress.is_null_logic())]
        #[requires(!viewsize.is_null_logic())]
        #[requires(baseaddress.addr_logic() != viewsize.addr_logic())]
        #[requires(inheritdisposition.0@ == 1 || inheritdisposition.0@ == 2)]
        #[ensures(result.0@ <= 0 || result.0@ >= 0x40000000)]
        unsafe fn ZwMapViewOfSection(
            sectionhandle: windows::Win32::Foundation::HANDLE,
            processhandle: windows::Win32::Foundation::HANDLE,
            baseaddress: *mut *mut core::ffi::c_void,
            zerobits: usize,
            commitsize: usize,
            sectionoffset: Option<*mut i64>,
            viewsize: *mut usize,
            inheritdisposition: windows::Wdk::System::Memory::SECTION_INHERIT,
            allocationtype: u32,
            win32protect: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!sectionhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(sectionhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwOpenSection(
            sectionhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// The address may be interior. A successful unmap revokes the whole containing view.
        #[requires(!processhandle.0.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwUnmapViewOfSection(
            processhandle: windows::Win32::Foundation::HANDLE,
            baseaddress: Option<*const core::ffi::c_void>,
        ) -> windows::Win32::Foundation::NTSTATUS;
    }
}
