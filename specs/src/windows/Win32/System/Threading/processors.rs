win32_spec! {
    mod windows.Win32.System.Threading {
        // One group holds at most 64 logical processors. ALL_PROCESSOR_GROUPS selects every group.
        #[ensures(group@ < windows::Win32::System::Threading::ALL_PROCESSOR_GROUPS@
            ==> result@ <= windows::Win32::System::SystemServices::MAXIMUM_PROCESSORS@)]
        #[ensures(group@ == windows::Win32::System::Threading::ALL_PROCESSOR_GROUPS@ ==> result@ > 0)]
        unsafe fn GetActiveProcessorCount(group: u16) -> u32;

        #[ensures(group@ < windows::Win32::System::Threading::ALL_PROCESSOR_GROUPS@
            ==> result@ <= windows::Win32::System::SystemServices::MAXIMUM_PROCESSORS@)]
        #[ensures(group@ == windows::Win32::System::Threading::ALL_PROCESSOR_GROUPS@ ==> result@ > 0)]
        unsafe fn GetMaximumProcessorCount(group: u16) -> u32;

        #[ensures(result@ > 0)]
        unsafe fn GetActiveProcessorGroupCount() -> u16;

        #[ensures(result@ > 0)]
        unsafe fn GetMaximumProcessorGroupCount() -> u16;

        #[ensures(result@ < windows::Win32::System::SystemServices::MAXIMUM_PROCESSORS@)]
        unsafe fn GetCurrentProcessorNumber() -> u32;
    }
}
