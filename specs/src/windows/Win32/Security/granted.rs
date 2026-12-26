win32_spec! {
    mod windows.Win32.Security {
        // Desired rights have already been mapped with MapGenericMask.
        // Empty requests satisfy All and fail Any.
        #[requires((desired & 0xf0000000u32) == 0u32)]
        #[ensures((result.0@ != 0) == ((granted & desired) == desired))]
        unsafe fn AreAllAccessesGranted(granted: u32, desired: u32) -> windows::core::BOOL;

        #[requires((desired & 0xf0000000u32) == 0u32)]
        #[ensures((result.0@ != 0) == ((granted & desired) != 0u32))]
        unsafe fn AreAnyAccessesGranted(granted: u32, desired: u32) -> windows::core::BOOL;
    }
}
