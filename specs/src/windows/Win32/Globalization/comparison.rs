win32_spec! {
    mod windows.Win32.Globalization {
        #[requires(0 < left@.len() && left@.len() <= i32::MAX@)]
        #[requires(0 < right@.len() && right@.len() <= i32::MAX@)]
        #[ensures(0 <= result.0@ && result.0@ <= CSTR_GREATER_THAN.0@)]
        #[ensures(left@ == right@ ==> result.0@ == 0 || result.0 == CSTR_EQUAL.0)]
        unsafe fn CompareStringA(
            locale: u32, flags: u32, left: &[i8], right: &[i8]
        ) -> COMPARESTRING_RESULT;

        #[requires(0 < left@.len() && left@.len() <= i32::MAX@)]
        #[requires(0 < right@.len() && right@.len() <= i32::MAX@)]
        #[ensures(0 <= result.0@ && result.0@ <= CSTR_GREATER_THAN.0@)]
        #[ensures(left@ == right@ ==> result.0@ == 0 || result.0 == CSTR_EQUAL.0)]
        unsafe fn CompareStringW(
            locale: u32, flags: u32, left: &[u16], right: &[u16]
        ) -> COMPARESTRING_RESULT;

        #[requires(0 < left@.len() && left@.len() <= i32::MAX@)]
        #[requires(0 < right@.len() && right@.len() <= i32::MAX@)]
        #[requires(version == None && reserved == None && sort == None)]
        #[ensures(0 <= result.0@ && result.0@ <= CSTR_GREATER_THAN.0@)]
        #[ensures(left@ == right@ ==> result.0@ == 0 || result.0 == CSTR_EQUAL.0)]
        unsafe fn CompareStringEx<P0: Param<PCWSTR>>(
            locale: P0, flags: COMPARE_STRING_FLAGS, left: &[u16], right: &[u16],
            version: Option<*const NLSVERSIONINFO>, reserved: Option<*const core::ffi::c_void>,
            sort: Option<LPARAM>
        ) -> COMPARESTRING_RESULT;

        #[requires(0 < left@.len() && left@.len() <= i32::MAX@)]
        #[requires(0 < right@.len() && right@.len() <= i32::MAX@)]
        #[ensures(0 <= result.0@ && result.0@ <= CSTR_GREATER_THAN.0@)]
        #[ensures(left@ == right@ ==> result.0@ == 0 || result.0 == CSTR_EQUAL.0)]
        #[ensures(!ignore_case && result.0 == CSTR_EQUAL.0 ==> left@ == right@)]
        // A proper prefix sorts before its extension under binary comparison.
        #[ensures(!ignore_case && result.0@ != 0 && left@.len() < right@.len()
            && left@ == right@.subsequence(0, left@.len())
            ==> result.0 == windows::Win32::Globalization::CSTR_LESS_THAN.0)]
        #[ensures(!ignore_case && result.0@ != 0 && right@.len() < left@.len()
            && right@ == left@.subsequence(0, right@.len())
            ==> result.0 == CSTR_GREATER_THAN.0)]
        unsafe fn CompareStringOrdinal(
            left: &[u16], right: &[u16], ignore_case: bool
        ) -> COMPARESTRING_RESULT;

        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(0 < value@.len() && value@.len() <= i32::MAX@)]
        #[requires(flags == FIND_STARTSWITH || flags == FIND_ENDSWITH ||
            flags == FIND_FROMSTART || flags == FIND_FROMEND)]
        #[ensures(result@ == -1 || (0 <= result@ && result@ + value@.len() <= src@.len()))]
        #[ensures(flags == FIND_STARTSWITH && result@ >= 0 ==> result@ == 0)]
        #[ensures(flags == FIND_ENDSWITH && result@ >= 0 ==> result@ + value@.len() == src@.len())]
        #[ensures(!ignore_case && result@ >= 0 ==>
            forall<i: Int> 0 <= i && i < value@.len() ==> src@[result@ + i] == value@[i])]
        // No other exact match may precede the returned one in search order.
        #[ensures(!ignore_case && result@ >= 0 && flags == FIND_FROMSTART ==>
            forall<i: Int> 0 <= i && i < result@ ==>
                src@.subsequence(i, i + value@.len()) != value@)]
        #[ensures(!ignore_case && result@ >= 0 && flags == FIND_FROMEND ==>
            forall<i: Int> result@ < i && i + value@.len() <= src@.len() ==>
                src@.subsequence(i, i + value@.len()) != value@)]
        unsafe fn FindStringOrdinal(
            flags: u32, src: &[u16], value: &[u16], ignore_case: bool
        ) -> i32;

        // Linguistic matches can have a different size or no weighted code units.
        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(0 < value@.len() && value@.len() <= i32::MAX@)]
        #[requires(found == None)]
        #[ensures(-1 <= result@ && result@ <= src@.len())]
        unsafe fn FindNLSString(
            locale: u32, flags: u32, src: &[u16], value: &[u16], found: Option<*mut i32>
        ) -> i32;

        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(0 < value@.len() && value@.len() <= i32::MAX@)]
        #[requires(found == None)]
        #[requires(version == None && reserved == None && sort.0@ == 0)]
        #[ensures(-1 <= result@ && result@ <= src@.len())]
        unsafe fn FindNLSStringEx<P0: Param<PCWSTR>>(
            locale: P0, flags: u32, src: &[u16], value: &[u16], found: Option<*mut i32>,
            version: Option<*const NLSVERSIONINFO>, reserved: Option<*const core::ffi::c_void>,
            sort: LPARAM
        ) -> i32;
    }
}
