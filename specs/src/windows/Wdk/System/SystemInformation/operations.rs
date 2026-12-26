win32_spec! {
    mod windows.Wdk.System.SystemInformation {
        #[requires(systeminformationlength@ == 0 || (!systeminformation.is_null_logic() && systeminformation.addr_logic()@ + systeminformationlength@ <= usize::MAX@ + 1))]
        #[ensures(systeminformationclass.0@ == 0 ==> result.0@ <= 0)]
        #[ensures(systeminformationclass.0@ == 0 && systeminformationlength@ == 0 ==> result.0@ < 0)]
        unsafe fn NtQuerySystemInformation(
            systeminformationclass: windows::Wdk::System::SystemInformation::SYSTEM_INFORMATION_CLASS,
            systeminformation: *mut core::ffi::c_void,
            systeminformationlength: u32,
            returnlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!systemtime.is_null_logic())]
        #[requires(systemtime.addr_logic()@ + 8 <= usize::MAX@ + 1)]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtQuerySystemTime(
            systemtime: *mut i64,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!maximumtime.is_null_logic())]
        #[requires(!minimumtime.is_null_logic())]
        #[requires(!currenttime.is_null_logic())]
        #[requires(maximumtime.addr_logic() != minimumtime.addr_logic())]
        #[requires(currenttime.addr_logic() != maximumtime.addr_logic() && currenttime.addr_logic() != minimumtime.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtQueryTimerResolution(
            maximumtime: *mut u32,
            minimumtime: *mut u32,
            currenttime: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(systeminformationlength@ == 0 || (!systeminformation.is_null_logic() && systeminformation.addr_logic()@ + systeminformationlength@ <= usize::MAX@ + 1))]
        #[ensures(systeminformationclass.0@ == 0 ==> result.0@ <= 0)]
        #[ensures(systeminformationclass.0@ == 0 && systeminformationlength@ == 0 ==> result.0@ < 0)]
        unsafe fn ZwQuerySystemInformation(
            systeminformationclass: windows::Wdk::System::SystemInformation::SYSTEM_INFORMATION_CLASS,
            systeminformation: *mut core::ffi::c_void,
            systeminformationlength: u32,
            returnlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!systemtime.is_null_logic())]
        #[requires(systemtime.addr_logic()@ + 8 <= usize::MAX@ + 1)]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwQuerySystemTime(
            systemtime: *mut i64,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!maximumtime.is_null_logic())]
        #[requires(!minimumtime.is_null_logic())]
        #[requires(!currenttime.is_null_logic())]
        #[requires(maximumtime.addr_logic() != minimumtime.addr_logic())]
        #[requires(currenttime.addr_logic() != maximumtime.addr_logic() && currenttime.addr_logic() != minimumtime.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwQueryTimerResolution(
            maximumtime: *mut u32,
            minimumtime: *mut u32,
            currenttime: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;
    }
}
