win32_spec! {
    mod windows.Win32.Globalization {
        // LOCALE_RETURN_NUMBER stores a DWORD in four bytes or two wide units.
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= (*b)@.len()),
        })]
        #[ensures((kind & LOCALE_RETURN_NUMBER) != 0u32 ==> match dst {
            None => true,
            Some(b) => (*b)@.len() > 0 ==> result@ == 0 || result@ == 4,
        })]
        unsafe fn GetLocaleInfoA(locale: u32, kind: u32, dst: Option<&mut [u8]>) -> i32;

        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= (*b)@.len()),
        })]
        #[ensures((kind & LOCALE_RETURN_NUMBER) != 0u32 ==> match dst {
            None => true,
            Some(b) => (*b)@.len() > 0 ==> result@ == 0 || result@ == 2,
        })]
        unsafe fn GetLocaleInfoEx<P0: Param<PCWSTR>>(locale: P0, kind: u32, dst: Option<&mut [u16]>) -> i32;

        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && 0 < (*b)@.len() ==>
                    result@ <= (*b)@.len() && (^b)@[result@ - 1]@ == 0),
        })]
        unsafe fn ResolveLocaleName<P0: Param<PCWSTR>>(locale: P0, dst: Option<&mut [u16]>) -> i32;

        #[requires(flags@ == 0 || flags == GSS_ALLOW_INHERITED_COMMON)]
        #[requires(count@ >= -1)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && 0 < (*b)@.len() ==>
                    result@ <= (*b)@.len() && (^b)@[result@ - 1]@ == 0),
        })]
        // A written list consists of four-letter codes followed by semicolons (U+003B, decimal 59) and a final NUL.
        #[ensures(match dst {
            None => true,
            Some(b) => 0 < result@ && 0 < (*b)@.len() ==>
                result@ % 5 == 1 &&
                    (forall<i: Int> 0 <= i && 5 * i + 4 < result@ - 1 ==>
                        (^b)@[5 * i + 4]@ == 59),
        })]
        unsafe fn GetStringScripts<P1: Param<PCWSTR>>(
            flags: u32, text: P1, count: i32, dst: Option<&mut [u16]>
        ) -> i32;

        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= (*b)@.len()),
        })]
        unsafe fn GetGeoInfoA(
            location: i32, kind: SYSGEOTYPE, dst: Option<&mut [u8]>, language: u16
        ) -> i32;

        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= (*b)@.len()),
        })]
        unsafe fn GetGeoInfoW(
            location: i32, kind: SYSGEOTYPE, dst: Option<&mut [u16]>, language: u16
        ) -> i32;

        // Ex documents bytes, while the binding counts u16 elements. Use the byte bound.
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= 2 * (*b)@.len()),
        })]
        unsafe fn GetGeoInfoEx<P0: Param<PCWSTR>>(
            location: P0, kind: SYSGEOTYPE, dst: Option<&mut [u16]>
        ) -> i32;

        #[requires((*dst)@.len() <= i32::MAX@)]
        #[ensures(result@ >= 0)]
        #[ensures((^dst)@.len() == (*dst)@.len())]
        #[ensures((*dst)@.len() > 0 ==> result@ <= (*dst)@.len())]
        unsafe fn GetUserDefaultGeoName(dst: &mut [u16]) -> i32;
    }
}
