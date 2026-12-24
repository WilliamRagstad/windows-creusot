win32_spec! {
    mod windows.Win32.System.Threading {
        // One group holds at most 64 logical processors. 0xFFFF selects every group.
        #[ensures(group@ < 65535 ==> result@ <= 64)]
        #[ensures(group@ == 65535 ==> result@ > 0)]
        unsafe fn GetActiveProcessorCount(group: u16) -> u32;

        #[ensures(group@ < 65535 ==> result@ <= 64)]
        #[ensures(group@ == 65535 ==> result@ > 0)]
        unsafe fn GetMaximumProcessorCount(group: u16) -> u32;

        #[ensures(result@ > 0)]
        unsafe fn GetActiveProcessorGroupCount() -> u16;

        #[ensures(result@ > 0)]
        unsafe fn GetMaximumProcessorGroupCount() -> u16;

        #[ensures(result@ < 64)]
        unsafe fn GetCurrentProcessorNumber() -> u32;
    }
}
