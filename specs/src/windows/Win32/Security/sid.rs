win32_spec! {
    mod windows.Win32.Security {
        // Two one-byte fields and the 6-byte identifier authority precede the DWORDs.
        #[requires(count@ <= 15)]
        #[ensures(result@ == 8 + 4 * count@)]
        unsafe fn GetSidLengthRequired(count: u8) -> u32;
    }
}
