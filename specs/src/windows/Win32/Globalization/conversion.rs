win32_spec! {
    mod windows.Win32.Globalization {
        /// Strict UTF-8 conversion with an explicit input length.
        /// A zero-length destination requests a count.
        #[requires(page@ == windows::Win32::Globalization::CP_UTF8@)]
        #[requires(flags.0@ == windows::Win32::Globalization::MB_ERR_INVALID_CHARS.0@)]
        #[requires(src@.len() > 0)]
        #[requires(src@.len() <= i32::MAX@)]
        #[requires((match dst { None => 0, Some(b) => (*b)@.len() }) <= i32::MAX@)]
        #[ensures(result@ >= 0)]
        #[ensures(
            (match dst { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> result@ <= (match dst { None => 0, Some(b) => (*b)@.len() })
        )]
        #[ensures(result@ > 0 ==> result@ <= src@.len())]
        #[ensures(crate::models::utf8::strict_count(src, dst, result@))]
        #[ensures(result@ > 0 && (match dst { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> crate::models::utf8::strict_write(src, dst, result@))]
        unsafe fn MultiByteToWideChar(
            page: u32,
            flags: MULTI_BYTE_TO_WIDE_CHAR_FLAGS,
            src: &[u8],
            dst: Option<&mut [u16]>,
        ) -> i32;

        /// Query or write the current user's default locale name.
        /// A successful count includes the terminating NUL.
        #[requires(locale@ == windows::Win32::Globalization::LOCALE_USER_DEFAULT@)]
        #[requires(options@ == 0)]
        #[requires((match name { None => 0, Some(b) => (*b)@.len() }) <= i32::MAX@)]
        #[ensures(result@ >= 0)]
        #[ensures(result@ <= windows::Win32::System::SystemServices::LOCALE_NAME_MAX_LENGTH@)]
        #[ensures(
            (match name { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> result@ <= (match name { None => 0, Some(b) => (*b)@.len() })
        )]
        #[ensures((match name { None => 0, Some(b) => (*b)@.len() }) == 0
            || (match name { None => 0, Some(b) => (*b)@.len() })
                >= windows::Win32::System::SystemServices::LOCALE_NAME_MAX_LENGTH@
            ==> result@ > 0)]
        #[ensures(result@ > 0 && (match name { None => 0, Some(b) => (*b)@.len() }) > 0
            ==> crate::models::wide::terminated_output(name, result@))]
        unsafe fn LCIDToLocaleName(
            locale: u32,
            name: Option<&mut [u16]>,
            options: u32,
        ) -> i32;
    }
}
