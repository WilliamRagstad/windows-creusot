win32_spec! {
    mod windows.Win32.Globalization {
        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[ensures(0 <= result@)]
        #[ensures(s.addr_logic()@ + 2 * (result@ + 1) <= usize::MAX@ + 1)]
        unsafe fn u_strlen(s: *const u16) -> i32;

        // Each code point occupies one or two UTF-16 code units. A counted NUL is data.
        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(length@ >= -1)]
        #[requires(s.addr_logic()@ + 2 * length@ <= usize::MAX@ + 1)]
        #[ensures(0 <= result@)]
        #[ensures(length@ >= 0 ==> result@ <= length@ && length@ <= 2 * result@)]
        #[ensures(length@ == -1 ==> s.addr_logic()@ + 2 * (result@ + 1) <= usize::MAX@ + 1)]
        unsafe fn u_countChar32(s: *const u16, length: i32) -> i32;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(length@ >= -1)]
        #[requires(s.addr_logic()@ + 2 * length@ <= usize::MAX@ + 1)]
        #[ensures(number@ < 0 ==> result@ != 0)]
        #[ensures(length@ >= 0 && length@ <= number@ ==> result@ == 0)]
        #[ensures(length@ >= 0 && 2 * number@ < length@ ==> result@ != 0)]
        unsafe fn u_strHasMoreChar32Than(s: *const u16, length: i32, number: i32) -> i8;

        // Require disjoint ranges for copy. The move operation permits overlap.
        #[requires(!dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[requires(count@ > 0 ==> !src.is_null_logic() && src.addr_logic()@ % 2 == 0)]
        #[requires(src.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[requires(count@ > 0 ==> dest.addr_logic()@ + 2 * count@ <= src.addr_logic()@
            || src.addr_logic()@ + 2 * count@ <= dest.addr_logic()@)]
        #[ensures(result == dest)]
        unsafe fn u_memcpy(dest: *mut u16, src: *const u16, count: i32) -> *mut u16;

        #[requires(!dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[requires(count@ > 0 ==> !src.is_null_logic() && src.addr_logic()@ % 2 == 0)]
        #[requires(src.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[ensures(result == dest)]
        unsafe fn u_memmove(dest: *mut u16, src: *const u16, count: i32) -> *mut u16;

        #[requires(!dest.is_null_logic() && dest.addr_logic()@ % 2 == 0)]
        #[requires(dest.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[requires(count@ >= 0)]
        #[ensures(result == dest)]
        unsafe fn u_memset(dest: *mut u16, c: u16, count: i32) -> *mut u16;

        #[requires(!dst.is_null_logic() && dst.addr_logic()@ % 2 == 0)]
        #[requires(!src.is_null_logic() && src.addr_logic()@ % 2 == 0)]
        #[requires(dst.addr_logic() != src.addr_logic())]
        #[ensures(result == dst)]
        unsafe fn u_strcpy(dst: *mut u16, src: *const u16) -> *mut u16;

        #[requires(!dst.is_null_logic() && dst.addr_logic()@ % 2 == 0)]
        #[requires(n@ > 0 ==> !src.is_null_logic() && src.addr_logic()@ % 2 == 0)]
        #[requires(n@ > 0 ==> dst.addr_logic() != src.addr_logic())]
        #[requires(dst.addr_logic()@ + 2 * n@ <= usize::MAX@ + 1)]
        #[ensures(result == dst)]
        unsafe fn u_strncpy(dst: *mut u16, src: *const u16, n: i32) -> *mut u16;

        #[requires(!dst.is_null_logic() && dst.addr_logic()@ % 2 == 0)]
        #[requires(!src.is_null_logic() && src.addr_logic()@ % 2 == 0)]
        #[requires(dst.addr_logic() != src.addr_logic())]
        #[ensures(result == dst)]
        unsafe fn u_strcat(dst: *mut u16, src: *const u16) -> *mut u16;

        #[requires(!dst.is_null_logic() && dst.addr_logic()@ % 2 == 0)]
        #[requires(n@ > 0 ==> !src.is_null_logic() && src.addr_logic()@ % 2 == 0)]
        #[requires(n@ > 0 ==> dst.addr_logic() != src.addr_logic())]
        #[ensures(result == dst)]
        unsafe fn u_strncat(dst: *mut u16, src: *const u16, n: i32) -> *mut u16;

        #[requires(!s1.is_null_logic() && s1.addr_logic()@ % 2 == 0)]
        #[requires(!s2.is_null_logic() && s2.addr_logic()@ % 2 == 0)]
        #[ensures(s1 == s2 ==> result@ == 0)]
        unsafe fn u_strcmp(s1: *const u16, s2: *const u16) -> i32;

        #[requires(!s1.is_null_logic() && s1.addr_logic()@ % 2 == 0)]
        #[requires(!s2.is_null_logic() && s2.addr_logic()@ % 2 == 0)]
        #[ensures(s1 == s2 ==> result@ == 0)]
        unsafe fn u_strcmpCodePointOrder(s1: *const u16, s2: *const u16) -> i32;

        #[requires(!ucs1.is_null_logic() && ucs1.addr_logic()@ % 2 == 0)]
        #[requires(!ucs2.is_null_logic() && ucs2.addr_logic()@ % 2 == 0)]
        #[requires(n@ >= 0)]
        #[ensures(ucs1 == ucs2 || n@ == 0 ==> result@ == 0)]
        unsafe fn u_strncmp(ucs1: *const u16, ucs2: *const u16, n: i32) -> i32;

        #[requires(!s1.is_null_logic() && s1.addr_logic()@ % 2 == 0)]
        #[requires(!s2.is_null_logic() && s2.addr_logic()@ % 2 == 0)]
        #[requires(n@ >= 0)]
        #[ensures(s1 == s2 || n@ == 0 ==> result@ == 0)]
        unsafe fn u_strncmpCodePointOrder(s1: *const u16, s2: *const u16, n: i32) -> i32;

        #[requires(!s1.is_null_logic() && s1.addr_logic()@ % 2 == 0)]
        #[requires(!s2.is_null_logic() && s2.addr_logic()@ % 2 == 0)]
        #[requires((options & 0x8001u32) == options)]
        #[ensures(s1 == s2 ==> result@ == 0)]
        unsafe fn u_strcasecmp(s1: *const u16, s2: *const u16, options: u32) -> i32;

        #[requires(!s1.is_null_logic() && s1.addr_logic()@ % 2 == 0)]
        #[requires(!s2.is_null_logic() && s2.addr_logic()@ % 2 == 0)]
        #[requires((options & 0x8001u32) == options)]
        #[requires(n@ >= 0)]
        #[ensures(s1 == s2 || n@ == 0 ==> result@ == 0)]
        unsafe fn u_strncasecmp(s1: *const u16, s2: *const u16, n: i32, options: u32) -> i32;

        #[requires(!buf1.is_null_logic() && buf1.addr_logic()@ % 2 == 0)]
        #[requires(!buf2.is_null_logic() && buf2.addr_logic()@ % 2 == 0)]
        #[requires(count@ >= 0)]
        #[requires(buf1.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[requires(buf2.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[ensures(buf1 == buf2 || count@ == 0 ==> result@ == 0)]
        unsafe fn u_memcmp(buf1: *const u16, buf2: *const u16, count: i32) -> i32;

        #[requires(!s1.is_null_logic() && s1.addr_logic()@ % 2 == 0)]
        #[requires(!s2.is_null_logic() && s2.addr_logic()@ % 2 == 0)]
        #[requires(count@ >= 0)]
        #[requires(s1.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[requires(s2.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[ensures(s1 == s2 || count@ == 0 ==> result@ == 0)]
        unsafe fn u_memcmpCodePointOrder(s1: *const u16, s2: *const u16, count: i32) -> i32;

        #[requires(!s1.is_null_logic() && s1.addr_logic()@ % 2 == 0)]
        #[requires(!s2.is_null_logic() && s2.addr_logic()@ % 2 == 0)]
        #[requires((options & 0x8001u32) == options)]
        #[requires(length@ >= 0)]
        #[requires(s1.addr_logic()@ + 2 * length@ <= usize::MAX@ + 1)]
        #[requires(s2.addr_logic()@ + 2 * length@ <= usize::MAX@ + 1)]
        #[ensures(s1 == s2 || length@ == 0 ==> result@ == 0)]
        unsafe fn u_memcasecmp(s1: *const u16, s2: *const u16, length: i32, options: u32) -> i32;

        #[requires(!s1.is_null_logic() && s1.addr_logic()@ % 2 == 0)]
        #[requires(!s2.is_null_logic() && s2.addr_logic()@ % 2 == 0)]
        #[requires(codepointorder@ == 0 || codepointorder@ == 1)]
        #[requires(length1@ >= -1 && length2@ >= -1)]
        #[requires(s1.addr_logic()@ + 2 * length1@ <= usize::MAX@ + 1)]
        #[requires(s2.addr_logic()@ + 2 * length2@ <= usize::MAX@ + 1)]
        #[ensures(length1@ == length2@ && (s1 == s2 || length1@ == 0) ==> result@ == 0)]
        #[ensures(length1@ == 0 && length2@ > 0 ==> result@ < 0)]
        #[ensures(length2@ == 0 && length1@ > 0 ==> result@ > 0)]
        unsafe fn u_strCompare(
            s1: *const u16,
            length1: i32,
            s2: *const u16,
            length2: i32,
            codepointorder: i8,
        ) -> i32;

        #[requires(!s1.is_null_logic() && s1.addr_logic()@ % 2 == 0)]
        #[requires(!s2.is_null_logic() && s2.addr_logic()@ % 2 == 0)]
        #[requires((options & 0x8001u32) == options)]
        #[requires(!perrorcode.is_null_logic()
            && perrorcode.addr_logic()@ % 4 == 0
            && perrorcode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(length1@ >= -1 && length2@ >= -1)]
        #[requires(s1.addr_logic()@ + 2 * length1@ <= usize::MAX@ + 1)]
        #[requires(s2.addr_logic()@ + 2 * length2@ <= usize::MAX@ + 1)]
        #[ensures(length1@ == length2@ && (s1 == s2 || length1@ == 0) ==> result@ == 0)]
        unsafe fn u_strCaseCompare(
            s1: *const u16,
            length1: i32,
            s2: *const u16,
            length2: i32,
            options: u32,
            perrorcode: *mut icu::UErrorCode,
        ) -> i32;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(count@ >= 0)]
        #[requires(s.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && s.addr_logic()@ <= result.addr_logic()@)]
        #[ensures(!result.is_null_logic() ==> result.addr_logic()@ + 2 <= s.addr_logic()@ + 2 * count@)]
        #[ensures(count@ == 0 ==> result.is_null_logic())]
        unsafe fn u_memchr(s: *const u16, c: u16, count: i32) -> *mut u16;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(count@ >= 0)]
        #[requires(s.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && s.addr_logic()@ <= result.addr_logic()@)]
        #[ensures(!result.is_null_logic() ==> result.addr_logic()@ + 2 <= s.addr_logic()@ + 2 * count@)]
        #[ensures(count@ == 0 ==> result.is_null_logic())]
        unsafe fn u_memrchr(s: *const u16, c: u16, count: i32) -> *mut u16;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(0 <= c@ && c@ <= 0x10ffff)]
        #[requires(count@ >= 0)]
        #[requires(s.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && s.addr_logic()@ <= result.addr_logic()@)]
        #[ensures(!result.is_null_logic() ==> result.addr_logic()@ + 2 <= s.addr_logic()@ + 2 * count@)]
        #[ensures(count@ == 0 ==> result.is_null_logic())]
        #[ensures(c@ > 0xffff && !result.is_null_logic() ==>
            result.addr_logic()@ + 4 <= s.addr_logic()@ + 2 * count@)]
        unsafe fn u_memchr32(s: *const u16, c: i32, count: i32) -> *mut u16;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(0 <= c@ && c@ <= 0x10ffff)]
        #[requires(count@ >= 0)]
        #[requires(s.addr_logic()@ + 2 * count@ <= usize::MAX@ + 1)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && s.addr_logic()@ <= result.addr_logic()@)]
        #[ensures(!result.is_null_logic() ==> result.addr_logic()@ + 2 <= s.addr_logic()@ + 2 * count@)]
        #[ensures(count@ == 0 ==> result.is_null_logic())]
        #[ensures(c@ > 0xffff && !result.is_null_logic() ==>
            result.addr_logic()@ + 4 <= s.addr_logic()@ + 2 * count@)]
        unsafe fn u_memrchr32(s: *const u16, c: i32, count: i32) -> *mut u16;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && s.addr_logic()@ <= result.addr_logic()@)]
        #[ensures(c@ == 0 ==> !result.is_null_logic())]
        unsafe fn u_strchr(s: *const u16, c: u16) -> *mut u16;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && s.addr_logic()@ <= result.addr_logic()@)]
        #[ensures(c@ == 0 ==> !result.is_null_logic())]
        unsafe fn u_strrchr(s: *const u16, c: u16) -> *mut u16;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(0 <= c@ && c@ <= 0x10ffff)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && s.addr_logic()@ <= result.addr_logic()@)]
        #[ensures(c@ == 0 ==> !result.is_null_logic())]
        unsafe fn u_strchr32(s: *const u16, c: i32) -> *mut u16;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(0 <= c@ && c@ <= 0x10ffff)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && s.addr_logic()@ <= result.addr_logic()@)]
        #[ensures(c@ == 0 ==> !result.is_null_logic())]
        unsafe fn u_strrchr32(s: *const u16, c: i32) -> *mut u16;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(length@ >= -1)]
        #[requires(s.addr_logic()@ + 2 * length@ <= usize::MAX@ + 1)]
        #[requires(!substring.is_null_logic() && substring.addr_logic()@ % 2 == 0)]
        #[requires(sublength@ >= -1)]
        #[requires(substring.addr_logic()@ + 2 * sublength@ <= usize::MAX@ + 1)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && s.addr_logic()@ <= result.addr_logic()@)]
        #[ensures(sublength@ == 0 ==> result.addr_logic() == s.addr_logic())]
        #[ensures(length@ >= 0 && sublength@ > length@ ==> result.is_null_logic())]
        #[ensures(length@ >= 0 && sublength@ >= 0 && !result.is_null_logic() ==>
            result.addr_logic()@ + 2 * sublength@ <= s.addr_logic()@ + 2 * length@)]
        #[ensures(s == substring && length@ == sublength@ ==> result.addr_logic() == s.addr_logic())]
        unsafe fn u_strFindFirst(
            s: *const u16,
            length: i32,
            substring: *const u16,
            sublength: i32,
        ) -> *mut u16;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(length@ >= -1)]
        #[requires(s.addr_logic()@ + 2 * length@ <= usize::MAX@ + 1)]
        #[requires(!substring.is_null_logic() && substring.addr_logic()@ % 2 == 0)]
        #[requires(sublength@ >= -1)]
        #[requires(substring.addr_logic()@ + 2 * sublength@ <= usize::MAX@ + 1)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && s.addr_logic()@ <= result.addr_logic()@)]
        #[ensures(sublength@ == 0 ==> result.addr_logic() == s.addr_logic())]
        #[ensures(length@ >= 0 && sublength@ > length@ ==> result.is_null_logic())]
        #[ensures(length@ >= 0 && sublength@ >= 0 && !result.is_null_logic() ==>
            result.addr_logic()@ + 2 * sublength@ <= s.addr_logic()@ + 2 * length@)]
        #[ensures(s == substring && length@ == sublength@ ==> result.addr_logic() == s.addr_logic())]
        unsafe fn u_strFindLast(
            s: *const u16,
            length: i32,
            substring: *const u16,
            sublength: i32,
        ) -> *mut u16;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(!substring.is_null_logic() && substring.addr_logic()@ % 2 == 0)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && s.addr_logic()@ <= result.addr_logic()@)]
        #[ensures(s == substring ==> result.addr_logic() == s.addr_logic())]
        unsafe fn u_strstr(s: *const u16, substring: *const u16) -> *mut u16;

        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(!substring.is_null_logic() && substring.addr_logic()@ % 2 == 0)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && s.addr_logic()@ <= result.addr_logic()@)]
        #[ensures(s == substring ==> result.addr_logic() == s.addr_logic())]
        unsafe fn u_strrstr(s: *const u16, substring: *const u16) -> *mut u16;

        #[requires(!string.is_null_logic() && string.addr_logic()@ % 2 == 0)]
        #[requires(!matchset.is_null_logic() && matchset.addr_logic()@ % 2 == 0)]
        #[ensures(!result.is_null_logic() ==>
            result.addr_logic()@ % 2 == 0 && string.addr_logic()@ <= result.addr_logic()@)]
        unsafe fn u_strpbrk(string: *const u16, matchset: *const u16) -> *mut u16;

        #[requires(!string.is_null_logic() && string.addr_logic()@ % 2 == 0)]
        #[requires(!matchset.is_null_logic() && matchset.addr_logic()@ % 2 == 0)]
        #[ensures(0 <= result@)]
        #[ensures(string.addr_logic()@ + 2 * (result@ + 1) <= usize::MAX@ + 1)]
        #[ensures(string == matchset ==> result@ == 0)]
        unsafe fn u_strcspn(string: *const u16, matchset: *const u16) -> i32;

        #[requires(!string.is_null_logic() && string.addr_logic()@ % 2 == 0)]
        #[requires(!matchset.is_null_logic() && matchset.addr_logic()@ % 2 == 0)]
        #[ensures(0 <= result@)]
        #[ensures(string.addr_logic()@ + 2 * (result@ + 1) <= usize::MAX@ + 1)]
        unsafe fn u_strspn(string: *const u16, matchset: *const u16) -> i32;
    }
}
