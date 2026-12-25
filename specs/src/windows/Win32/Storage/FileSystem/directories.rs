win32_spec! {
    mod windows.Win32.Storage.FileSystem {
        // A successful length excludes NUL. The required size of a larger buffer includes it.
        #[requires((match dst { None => 0, Some(b) => (*b)@.len() }) <= u32::MAX@)]
        #[ensures((match dst { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> result@ != (match dst { None => 0, Some(b) => (*b)@.len() }))]
        #[ensures(0 < result@ && result@ < (match dst { None => 0, Some(b) => (*b)@.len() })
            ==> crate::models::wide::temp_path_written(dst, result@))]
        unsafe fn GetTempPathW(dst: Option<&mut [u16]>) -> u32;

        /// One bit per drive letter A through Z. Zero also covers failure.
        #[ensures(result@ < 67108864)]
        unsafe fn GetLogicalDrives() -> u32;
    }
}
