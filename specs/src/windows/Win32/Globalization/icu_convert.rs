win32_spec! {
    mod windows.Win32.Globalization {
        // A failed conversion can return null. Explicit zero capacity permits preflight.
        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic()@ % 4 == 0
            && pdestlength.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic() != perrorcode.addr_logic())]
        #[ensures(result.is_null_logic() || result == dest)]
        unsafe fn u_strFromUTF8<P3: windows::core::Param<windows::core::PCSTR>>(
            dest: *mut u16,
            destcapacity: i32,
            pdestlength: *mut i32,
            src: P3,
            srclength: i32,
            perrorcode: *mut icu::UErrorCode,
        ) -> *mut u16;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic()@ % 4 == 0
            && pdestlength.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic() != perrorcode.addr_logic())]
        #[requires(subchar@ == -1 || (0 <= subchar@ && subchar@ <= 0x10ffff
            && (subchar@ < 0xd800 || subchar@ > 0xdfff)))]
        #[requires(pnumsubstitutions.addr_logic()@ % 4 == 0
            && pnumsubstitutions.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(!pnumsubstitutions.is_null_logic() ==>
            pnumsubstitutions.addr_logic() != perrorcode.addr_logic() && pnumsubstitutions != pdestlength)]
        #[requires(srclength@ * 2 <= i32::MAX@)]
        #[ensures(result.is_null_logic() || result == dest)]
        unsafe fn u_strFromUTF8WithSub<P3: windows::core::Param<windows::core::PCSTR>>(
            dest: *mut u16,
            destcapacity: i32,
            pdestlength: *mut i32,
            src: P3,
            srclength: i32,
            subchar: i32,
            pnumsubstitutions: *mut i32,
            perrorcode: *mut icu::UErrorCode,
        ) -> *mut u16;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic()@ % 4 == 0
            && pdestlength.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic() != perrorcode.addr_logic())]
        #[requires(srclength@ >= 0 ==> destcapacity@ >= srclength@)]
        #[ensures(result.is_null_logic() || result == dest)]
        unsafe fn u_strFromUTF8Lenient<P3: windows::core::Param<windows::core::PCSTR>>(
            dest: *mut u16,
            destcapacity: i32,
            pdestlength: *mut i32,
            src: P3,
            srclength: i32,
            perrorcode: *mut icu::UErrorCode,
        ) -> *mut u16;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic()@ % 4 == 0
            && pdestlength.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic() != perrorcode.addr_logic())]
        #[requires(subchar@ == -1 || (0 <= subchar@ && subchar@ <= 0x10ffff
            && (subchar@ < 0xd800 || subchar@ > 0xdfff)))]
        #[requires(pnumsubstitutions.addr_logic()@ % 4 == 0
            && pnumsubstitutions.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(!pnumsubstitutions.is_null_logic() ==>
            pnumsubstitutions.addr_logic() != perrorcode.addr_logic() && pnumsubstitutions != pdestlength)]
        #[requires(srclength@ * 2 <= i32::MAX@)]
        #[ensures(result.is_null_logic() || result == dest)]
        unsafe fn u_strFromJavaModifiedUTF8WithSub<P3: windows::core::Param<windows::core::PCSTR>>(
            dest: *mut u16,
            destcapacity: i32,
            pdestlength: *mut i32,
            src: P3,
            srclength: i32,
            subchar: i32,
            pnumsubstitutions: *mut i32,
            perrorcode: *mut icu::UErrorCode,
        ) -> *mut u16;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic()@ % 4 == 0
            && pdestlength.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic() != perrorcode.addr_logic())]
        #[ensures(result.is_null_logic() || result == dest)]
        unsafe fn u_strFromWCS<P3: windows::core::Param<windows::core::PCWSTR>>(
            dest: *mut u16,
            destcapacity: i32,
            pdestlength: *mut i32,
            src: P3,
            srclength: i32,
            perrorcode: *mut icu::UErrorCode,
        ) -> *mut u16;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic()@ % 4 == 0
            && pdestlength.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic() != perrorcode.addr_logic())]
        #[requires(!src.is_null_logic() && src.addr_logic()@ % 4 == 0)]
        #[requires(src.addr_logic()@ + 4 * srclength@ <= usize::MAX@ + 1)]
        #[requires(srclength@ > 0 && destcapacity@ > 0 ==>
            dest.addr_logic()@ + 2 * destcapacity@ <= src.addr_logic()@
            || src.addr_logic()@ + 4 * srclength@ <= dest.addr_logic()@)]
        #[requires(srclength@ * 2 <= i32::MAX@)]
        #[ensures(result.is_null_logic() || result == dest)]
        unsafe fn u_strFromUTF32(
            dest: *mut u16,
            destcapacity: i32,
            pdestlength: *mut i32,
            src: *const i32,
            srclength: i32,
            perrorcode: *mut icu::UErrorCode,
        ) -> *mut u16;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic()@ % 4 == 0
            && pdestlength.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic() != perrorcode.addr_logic())]
        #[requires(!src.is_null_logic() && src.addr_logic()@ % 4 == 0)]
        #[requires(src.addr_logic()@ + 4 * srclength@ <= usize::MAX@ + 1)]
        #[requires(srclength@ > 0 && destcapacity@ > 0 ==>
            dest.addr_logic()@ + 2 * destcapacity@ <= src.addr_logic()@
            || src.addr_logic()@ + 4 * srclength@ <= dest.addr_logic()@)]
        #[requires(subchar@ == -1 || (0 <= subchar@ && subchar@ <= 0x10ffff
            && (subchar@ < 0xd800 || subchar@ > 0xdfff)))]
        #[requires(pnumsubstitutions.addr_logic()@ % 4 == 0
            && pnumsubstitutions.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(!pnumsubstitutions.is_null_logic() ==>
            pnumsubstitutions.addr_logic() != perrorcode.addr_logic() && pnumsubstitutions != pdestlength)]
        #[requires(srclength@ * 2 <= i32::MAX@)]
        #[ensures(result.is_null_logic() || result == dest)]
        unsafe fn u_strFromUTF32WithSub(
            dest: *mut u16,
            destcapacity: i32,
            pdestlength: *mut i32,
            src: *const i32,
            srclength: i32,
            subchar: i32,
            pnumsubstitutions: *mut i32,
            perrorcode: *mut icu::UErrorCode,
        ) -> *mut u16;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 4 == 0)]
        #[requires(dest.addr_logic()@ + 4 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic()@ % 4 == 0
            && pdestlength.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic() != perrorcode.addr_logic())]
        #[requires(!src.is_null_logic() && src.addr_logic()@ % 2 == 0)]
        #[requires(src.addr_logic()@ + 2 * srclength@ <= usize::MAX@ + 1)]
        #[requires(srclength@ > 0 && destcapacity@ > 0 ==>
            dest.addr_logic()@ + 4 * destcapacity@ <= src.addr_logic()@
            || src.addr_logic()@ + 2 * srclength@ <= dest.addr_logic()@)]
        #[ensures(result.is_null_logic() || result == dest)]
        unsafe fn u_strToUTF32(
            dest: *mut i32,
            destcapacity: i32,
            pdestlength: *mut i32,
            src: *const u16,
            srclength: i32,
            perrorcode: *mut icu::UErrorCode,
        ) -> *mut i32;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 4 == 0)]
        #[requires(dest.addr_logic()@ + 4 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic()@ % 4 == 0
            && pdestlength.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(pdestlength.addr_logic() != perrorcode.addr_logic())]
        #[requires(!src.is_null_logic() && src.addr_logic()@ % 2 == 0)]
        #[requires(src.addr_logic()@ + 2 * srclength@ <= usize::MAX@ + 1)]
        #[requires(srclength@ > 0 && destcapacity@ > 0 ==>
            dest.addr_logic()@ + 4 * destcapacity@ <= src.addr_logic()@
            || src.addr_logic()@ + 2 * srclength@ <= dest.addr_logic()@)]
        #[requires(subchar@ == -1 || (0 <= subchar@ && subchar@ <= 0x10ffff
            && (subchar@ < 0xd800 || subchar@ > 0xdfff)))]
        #[requires(pnumsubstitutions.addr_logic()@ % 4 == 0
            && pnumsubstitutions.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(!pnumsubstitutions.is_null_logic() ==>
            pnumsubstitutions.addr_logic() != perrorcode.addr_logic() && pnumsubstitutions != pdestlength)]
        #[ensures(result.is_null_logic() || result == dest)]
        unsafe fn u_strToUTF32WithSub(
            dest: *mut i32,
            destcapacity: i32,
            pdestlength: *mut i32,
            src: *const u16,
            srclength: i32,
            subchar: i32,
            pnumsubstitutions: *mut i32,
            perrorcode: *mut icu::UErrorCode,
        ) -> *mut i32;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1 && srclength@ * 3 <= i32::MAX@)]
        #[requires(!src.is_null_logic() && src.addr_logic()@ % 2 == 0)]
        #[requires(src.addr_logic()@ + 2 * srclength@ <= usize::MAX@ + 1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[ensures(result@ >= 0)]
        #[ensures(srclength@ == 0 ==> result@ == 0)]
        unsafe fn u_strToUpper<P4: windows::core::Param<windows::core::PCSTR>>(
            dest: *mut u16,
            destcapacity: i32,
            src: *const u16,
            srclength: i32,
            locale: P4,
            perrorcode: *mut icu::UErrorCode,
        ) -> i32;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1 && srclength@ * 3 <= i32::MAX@)]
        #[requires(!src.is_null_logic() && src.addr_logic()@ % 2 == 0)]
        #[requires(src.addr_logic()@ + 2 * srclength@ <= usize::MAX@ + 1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[ensures(result@ >= 0)]
        #[ensures(srclength@ == 0 ==> result@ == 0)]
        unsafe fn u_strToLower<P4: windows::core::Param<windows::core::PCSTR>>(
            dest: *mut u16,
            destcapacity: i32,
            src: *const u16,
            srclength: i32,
            locale: P4,
            perrorcode: *mut icu::UErrorCode,
        ) -> i32;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1 && srclength@ * 3 <= i32::MAX@)]
        #[requires(!src.is_null_logic() && src.addr_logic()@ % 2 == 0)]
        #[requires(src.addr_logic()@ + 2 * srclength@ <= usize::MAX@ + 1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(titleiter.is_null_logic())]
        #[ensures(result@ >= 0)]
        #[ensures(srclength@ == 0 ==> result@ == 0)]
        unsafe fn u_strToTitle<P5: windows::core::Param<windows::core::PCSTR>>(
            dest: *mut u16,
            destcapacity: i32,
            src: *const u16,
            srclength: i32,
            titleiter: *mut icu::UBreakIterator,
            locale: P5,
            perrorcode: *mut icu::UErrorCode,
        ) -> i32;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(srclength@ >= -1 && srclength@ * 3 <= i32::MAX@)]
        #[requires(!src.is_null_logic() && src.addr_logic()@ % 2 == 0)]
        #[requires(src.addr_logic()@ + 2 * srclength@ <= usize::MAX@ + 1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(options@ <= 1)]
        #[ensures(result@ >= 0)]
        #[ensures(srclength@ == 0 ==> result@ == 0)]
        unsafe fn u_strFoldCase(
            dest: *mut u16,
            destcapacity: i32,
            src: *const u16,
            srclength: i32,
            options: u32,
            perrorcode: *mut icu::UErrorCode,
        ) -> i32;

        #[requires(0 <= c@ && c@ <= 0x10ffff)]
        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[ensures(result@ >= 0)]
        #[ensures(c@ <= 127 ==> result@ == 0)]
        unsafe fn u_getFC_NFKC_Closure(
            c: i32,
            dest: *mut u16,
            destcapacity: i32,
            perrorcode: *mut icu::UErrorCode,
        ) -> i32;

        #[requires(0 <= destcapacity@)]
        #[requires(destcapacity@ > 0 ==> !dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * destcapacity@ <= usize::MAX@ + 1)]
        #[ensures(result@ >= 0)]
        unsafe fn u_unescape<P0: windows::core::Param<windows::core::PCSTR>>(
            src: P0,
            dest: *mut u16,
            destcapacity: i32,
        ) -> i32;

        #[requires(charat != None)]
        #[requires(!offset.is_null_logic()
            && offset.addr_logic()@ % 4 == 0
            && offset.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(length@ > 0)]
        #[ensures(result@ == -1 || (0 <= result@ && result@ <= 0x10ffff))]
        unsafe fn u_unescapeAt(
            charat: icu::UNESCAPE_CHAR_AT,
            offset: *mut i32,
            length: i32,
            context: *mut core::ffi::c_void,
        ) -> i32;
    }
}
