win32_spec! {
    mod windows.Win32.Globalization {
        #[ensures(result@ > 0)]
        unsafe fn GetACP() -> u32;

        #[ensures(result@ > 0)]
        unsafe fn GetOEMCP() -> u32;

        #[requires(name@.len() > 0 && name@.len() <= 2147483647)]
        #[ensures(result@ >= 0 && result@ <= 85)]
        #[ensures(result@ <= name@.len())]
        unsafe fn GetSystemDefaultLocaleName(name: &mut [u16]) -> i32;

        #[requires(name@.len() > 0 && name@.len() <= 2147483647)]
        #[ensures(result@ >= 0 && result@ <= 85)]
        #[ensures(result@ <= name@.len())]
        unsafe fn GetUserDefaultLocaleName(name: &mut [u16]) -> i32;

        #[requires(locale@ == 1024 && kind@ == 92)]
        #[requires((match name { None => 0, Some(b) => (*b)@.len() }) <= 2147483647)]
        #[ensures(result@ >= 0 && result@ <= 85)]
        #[ensures((match name { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> result@ <= (match name { None => 0, Some(b) => (*b)@.len() }))]
        unsafe fn GetLocaleInfoW(locale: u32, kind: u32, name: Option<&mut [u16]>) -> i32;
    }
}
