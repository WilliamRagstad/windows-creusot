win32_spec! {
    mod windows.Win32.Globalization {
        // Strict CP_UTF8. The caller must pass a null fallback through Param<PCSTR>.
        // Counts include embedded NULs. A valid surrogate pair uses four output bytes.
        #[requires(page == CP_UTF8 && flags == WC_ERR_INVALID_CHARS)]
        #[requires(used == None)]
        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= (*b)@.len()),
        })]
        #[ensures(result@ > 0 ==> src@.len() <= result@ && result@ <= 3 * src@.len())]
        #[ensures(result@ > 0 && (forall<i: Int> 0 <= i && i < src@.len() ==> src@[i]@ < 128)
            ==> result@ == src@.len() && match dst {
                None => true,
                Some(b) => (*b)@.len() == 0 ||
                    (forall<j: Int> 0 <= j && j < result@ ==> (^b)@[j]@ == src@[j]@),
            })]
        #[ensures(result@ > 0 ==>
            (exists<bytes: Seq<u8>> bytes.len() == result@ && crate::models::utf8::transcodes(bytes, src@))
            && match dst {
                None => true,
                Some(b) => (*b)@.len() == 0 ||
                    crate::models::utf8::transcodes((^b)@.subsequence(0, result@), src@),
            })]
        unsafe fn WideCharToMultiByte<P6: Param<PCSTR>>(
            page: u32, flags: u32, src: &[u16], dst: Option<&mut [u8]>,
            fallback: P6, used: Option<*mut BOOL>
        ) -> i32;

        // Sizing returns an estimate and failures can be negative.
        // A successful normalization of ASCII leaves every code unit unchanged.
        #[requires(form.0 == NormalizationC.0 || form.0 == NormalizationD.0
            || form.0 == NormalizationKC.0 || form.0 == NormalizationKD.0)]
        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= (*b)@.len()),
        })]
        #[ensures(match dst {
            None => true,
            Some(b) => 0 < result@ && (*b)@.len() > 0 &&
                (forall<i: Int> 0 <= i && i < src@.len() ==> src@[i]@ < 128) ==>
                result@ == src@.len() &&
                    (forall<j: Int> 0 <= j && j < result@ ==> (^b)@[j]@ == src@[j]@),
        })]
        unsafe fn NormalizeString(form: NORM_FORM, src: &[u16], dst: Option<&mut [u16]>) -> i32;

        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= (*b)@.len()),
        })]
        unsafe fn FoldStringA(flags: FOLD_STRING_MAP_FLAGS, src: &[u8], dst: Option<&mut [u8]>) -> i32;

        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= (*b)@.len()),
        })]
        unsafe fn FoldStringW(flags: FOLD_STRING_MAP_FLAGS, src: &[u16], dst: Option<&mut [u16]>) -> i32;

        #[requires(flags@ == 0 || flags == IDN_USE_STD3_ASCII_RULES)]
        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= (*b)@.len()),
        })]
        #[ensures(match dst {
            None => true,
            Some(b) => (*b)@.len() > 0 ==>
                forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ < 128,
        })]
        unsafe fn IdnToAscii(flags: u32, src: &[u16], dst: Option<&mut [u16]>) -> i32;

        #[requires(flags@ == 0 || flags == IDN_USE_STD3_ASCII_RULES)]
        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= (*b)@.len()),
        })]
        unsafe fn IdnToNameprepUnicode(flags: u32, src: &[u16], dst: Option<&mut [u16]>) -> i32;

        #[requires(flags@ == 0 || flags == IDN_USE_STD3_ASCII_RULES)]
        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[requires(forall<i: Int> 0 <= i && i < src@.len() ==> src@[i]@ < 128)]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= (*b)@.len()),
        })]
        unsafe fn IdnToUnicode(flags: u32, src: &[u16], dst: Option<&mut [u16]>) -> i32;
    }
}
