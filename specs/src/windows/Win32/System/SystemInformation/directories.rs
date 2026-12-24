win32_spec! {
    mod windows.Win32.System.SystemInformation {
        // A successful length excludes NUL. The required size of a larger buffer includes it.
        #[requires((match dst { None => 0, Some(b) => (*b)@.len() }) <= 4294967295)]
        #[ensures((match dst { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> result@ != (match dst { None => 0, Some(b) => (*b)@.len() }))]
        unsafe fn GetSystemDirectoryW(dst: Option<&mut [u16]>) -> u32;

        #[requires((match dst { None => 0, Some(b) => (*b)@.len() }) <= 4294967295)]
        #[ensures((match dst { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> result@ != (match dst { None => 0, Some(b) => (*b)@.len() }))]
        unsafe fn GetWindowsDirectoryW(dst: Option<&mut [u16]>) -> u32;

        #[requires((match dst { None => 0, Some(b) => (*b)@.len() }) <= 4294967295)]
        #[ensures((match dst { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> result@ != (match dst { None => 0, Some(b) => (*b)@.len() }))]
        unsafe fn GetSystemWindowsDirectoryW(dst: Option<&mut [u16]>) -> u32;

        #[requires((match dst { None => 0, Some(b) => (*b)@.len() }) <= 4294967295)]
        #[ensures((match dst { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> result@ != (match dst { None => 0, Some(b) => (*b)@.len() }))]
        unsafe fn GetSystemWow64DirectoryW(dst: Option<&mut [u16]>) -> u32;
    }
}
