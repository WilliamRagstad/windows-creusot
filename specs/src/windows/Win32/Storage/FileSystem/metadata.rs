win32_spec! {
    mod windows.Win32.Storage.FileSystem {
        /// Both FILETIME records must remain readable and stable.
        #[requires(!left.is_null_logic() && !right.is_null_logic())]
        #[ensures(-1 <= result@ && result@ <= 1)]
        #[ensures(left == right ==> result@ == 0)]
        unsafe fn CompareFileTime(left: *const FILETIME, right: *const FILETIME) -> i32;

        /// Unknown, disk, character, pipe or the reserved remote value.
        #[ensures(result.0@ <= FILE_TYPE_PIPE.0@ || result.0@ == FILE_TYPE_REMOTE.0@)]
        unsafe fn GetFileType(file: HANDLE) -> FILE_TYPE;

        /// DRIVE_UNKNOWN through DRIVE_RAMDISK, including DRIVE_NO_ROOT_DIR.
        #[ensures(result@ <= DRIVE_RAMDISK@)]
        unsafe fn GetDriveTypeW<P0: Param<PCWSTR>>(root: P0) -> u32;

        #[ensures(result@ <= DRIVE_RAMDISK@)]
        unsafe fn GetDriveTypeA<P0: Param<PCSTR>>(root: P0) -> u32;

        /// Documented attribute sets use FILE_ATTRIBUTE_NORMAL alone.
        /// Exempt INVALID_FILE_ATTRIBUTES, which has every bit set.
        #[ensures(result == INVALID_FILE_ATTRIBUTES || result == FILE_ATTRIBUTE_NORMAL.0
            || (result & FILE_ATTRIBUTE_NORMAL.0) == 0u32)]
        unsafe fn GetFileAttributesW<P0: Param<PCWSTR>>(path: P0) -> u32;

        #[ensures(result == INVALID_FILE_ATTRIBUTES || result == FILE_ATTRIBUTE_NORMAL.0
            || (result & FILE_ATTRIBUTE_NORMAL.0) == 0u32)]
        unsafe fn GetFileAttributesA<P0: Param<PCSTR>>(path: P0) -> u32;
    }
}
