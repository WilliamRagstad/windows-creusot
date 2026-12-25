win32_spec! {
    mod windows.Win32.Globalization {
        #[ensures(result@ > 0)]
        unsafe fn GetACP() -> u32;

        #[ensures(result@ > 0)]
        unsafe fn GetOEMCP() -> u32;

        #[requires(name@.len() > 0 && name@.len() <= i32::MAX@)]
        #[ensures(result@ >= 0 && result@ <= windows::Win32::System::SystemServices::LOCALE_NAME_MAX_LENGTH@)]
        #[ensures(result@ <= name@.len())]
        #[ensures(name@.len() >= windows::Win32::System::SystemServices::LOCALE_NAME_MAX_LENGTH@
            ==> result@ > 0)]
        #[ensures(result@ > 0 ==> crate::models::wide::terminated(name, result@))]
        unsafe fn GetSystemDefaultLocaleName(name: &mut [u16]) -> i32;

        #[requires(name@.len() > 0 && name@.len() <= i32::MAX@)]
        #[ensures(result@ >= 0 && result@ <= windows::Win32::System::SystemServices::LOCALE_NAME_MAX_LENGTH@)]
        #[ensures(result@ <= name@.len())]
        #[ensures(name@.len() >= windows::Win32::System::SystemServices::LOCALE_NAME_MAX_LENGTH@
            ==> result@ > 0)]
        #[ensures(result@ > 0 ==> crate::models::wide::terminated(name, result@))]
        unsafe fn GetUserDefaultLocaleName(name: &mut [u16]) -> i32;

        #[requires(locale@ == windows::Win32::Globalization::LOCALE_USER_DEFAULT@ && kind@ == windows::Win32::Globalization::LOCALE_SNAME@)]
        #[requires((match name { None => 0, Some(b) => (*b)@.len() }) <= i32::MAX@)]
        #[ensures(result@ >= 0 && result@ <= windows::Win32::System::SystemServices::LOCALE_NAME_MAX_LENGTH@)]
        #[ensures((match name { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> result@ <= (match name { None => 0, Some(b) => (*b)@.len() }))]
        #[ensures(result@ > 0 && (match name { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> crate::models::wide::terminated_output(name, result@))]
        unsafe fn GetLocaleInfoW(locale: u32, kind: u32, name: Option<&mut [u16]>) -> i32;
    }
}
