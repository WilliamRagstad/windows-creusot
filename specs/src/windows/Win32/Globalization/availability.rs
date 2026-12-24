win32_spec! {
    mod windows.Win32.Globalization {
        #[ensures(result@ >= 0)]
        unsafe fn ubrk_countAvailable() -> i32;

        #[ensures(result@ >= 0)]
        unsafe fn ucal_countAvailable() -> i32;

        #[ensures(result@ >= 0)]
        unsafe fn ucnv_countAvailable() -> i32;

        #[ensures(result@ >= 0)]
        unsafe fn ucol_countAvailable() -> i32;

        #[ensures(result@ >= 0)]
        unsafe fn udat_countAvailable() -> i32;

        #[ensures(result@ >= 0)]
        unsafe fn uloc_countAvailable() -> i32;

        #[ensures(result@ >= 0)]
        unsafe fn unum_countAvailable() -> i32;
    }
}
