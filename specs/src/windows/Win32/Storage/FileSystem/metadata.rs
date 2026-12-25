win32_spec! {
    mod windows.Win32.Storage.FileSystem {
        /// Both FILETIME records must remain readable and stable.
        #[requires(!left.is_null_logic() && !right.is_null_logic())]
        #[ensures(-1 <= result@ && result@ <= 1)]
        #[ensures(left == right ==> result@ == 0)]
        unsafe fn CompareFileTime(left: *const FILETIME, right: *const FILETIME) -> i32;

        /// Unknown, disk, character, pipe or the reserved remote value.
        #[ensures(result.0@ <= 3 || result.0@ == 32768)]
        unsafe fn GetFileType(file: HANDLE) -> FILE_TYPE;

        /// DRIVE_UNKNOWN through DRIVE_RAMDISK, including DRIVE_NO_ROOT_DIR.
        #[ensures(result@ <= 6)]
        unsafe fn GetDriveTypeW<P0: Param<PCWSTR>>(root: P0) -> u32;

        #[ensures(result@ <= 6)]
        unsafe fn GetDriveTypeA<P0: Param<PCSTR>>(root: P0) -> u32;

        /// Documented attribute sets use FILE_ATTRIBUTE_NORMAL alone.
        /// Exempt INVALID_FILE_ATTRIBUTES, which has every bit set.
        #[ensures(result == u32::MAX || result@ == 128 || (result & 128u32) == 0u32)]
        unsafe fn GetFileAttributesW<P0: Param<PCWSTR>>(path: P0) -> u32;

        #[ensures(result == u32::MAX || result@ == 128 || (result & 128u32) == 0u32)]
        unsafe fn GetFileAttributesA<P0: Param<PCSTR>>(path: P0) -> u32;
    }
}
