win32_spec! {
    mod windows.Win32.Storage.FileSystem {
        // A successful length excludes NUL. The required size of a larger buffer includes it.
        #[requires((match dst { None => 0, Some(b) => (*b)@.len() }) <= 4294967295)]
        #[ensures((match dst { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> result@ != (match dst { None => 0, Some(b) => (*b)@.len() }))]
        unsafe fn GetTempPathW(dst: Option<&mut [u16]>) -> u32;

        /// One bit per drive letter A through Z. Zero also covers failure.
        #[ensures(result@ < 67108864)]
        unsafe fn GetLogicalDrives() -> u32;
    }
}
