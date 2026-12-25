win32_spec! {
    mod windows.Win32.System.Environment {
        // A successful length excludes NUL. The required size of a larger buffer includes it.
        #[requires((match dst { None => 0, Some(b) => (*b)@.len() }) <= u32::MAX@)]
        #[ensures((match dst { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> result@ != (match dst { None => 0, Some(b) => (*b)@.len() }))]
        #[ensures(0 < result@ && result@ < (match dst { None => 0, Some(b) => (*b)@.len() })
            ==> crate::models::wide::path_written(dst, result@))]
        unsafe fn GetCurrentDirectoryW(dst: Option<&mut [u16]>) -> u32;
    }
}
