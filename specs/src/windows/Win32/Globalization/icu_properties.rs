win32_spec! {
    mod windows.Win32.Globalization {
        // Add one modulus before extracting a field of the signed collation element.
        #[ensures(result@ == ((order@ + 4294967296) / 65536) % 65536)]
        unsafe fn ucol_primaryOrder(order: i32) -> i32;

        #[ensures(result@ == ((order@ + 4294967296) / 256) % 256)]
        unsafe fn ucol_secondaryOrder(order: i32) -> i32;

        #[ensures(result@ == (order@ + 4294967296) % 256)]
        unsafe fn ucol_tertiaryOrder(order: i32) -> i32;

        // Alphabetic, ASCII_Hex_Digit, Lowercase, Noncharacter_Code_Point, Uppercase and White_Space.
        #[requires(0 <= c@ && c@ <= 0x10ffff)]
        #[ensures(which.0@ < 0 || which.0@ >= 4096 ==> result@ == 0)]
        #[ensures(c@ <= 127 && which.0@ == 0 ==>
            (result@ != 0) == ((65 <= c@ && c@ <= 90) || (97 <= c@ && c@ <= 122)))]
        #[ensures(which.0@ == 1 ==>
            (result@ != 0) == ((48 <= c@ && c@ <= 57) || (65 <= c@ && c@ <= 70) || (97 <= c@ && c@ <= 102)))]
        #[ensures(c@ <= 127 && which.0@ == 22 ==> (result@ != 0) == (97 <= c@ && c@ <= 122))]
        #[ensures(which.0@ == 24 ==>
            (result@ != 0) == ((0xfdd0 <= c@ && c@ <= 0xfdef) || c@ % 65536 >= 65534))]
        #[ensures(c@ <= 127 && which.0@ == 30 ==> (result@ != 0) == (65 <= c@ && c@ <= 90))]
        #[ensures(which.0@ == 31 ==> (result@ != 0) == ((9 <= c@ && c@ <= 13) || c@ == 32 || c@ == 0x85 || c@ == 0xa0
                || c@ == 0x1680 || (0x2000 <= c@ && c@ <= 0x200a) || c@ == 0x2028
                || c@ == 0x2029 || c@ == 0x202f || c@ == 0x205f || c@ == 0x3000))]
        unsafe fn u_hasBinaryProperty(c: i32, which: icu::UProperty) -> i8;

        #[requires((0 <= which.0@ && which.0@ <= 43) || which.0@ == 4096 || which.0@ == 4098
            || which.0@ == 4101 || which.0@ == 4105 || which.0@ == 4117)]
        #[ensures(result@ == 0)]
        unsafe fn u_getIntPropertyMinValue(which: icu::UProperty) -> i32;

        // Stable binary properties, bidi class, combining class, general category,
        // numeric type and bidi paired bracket type.
        #[requires((0 <= which.0@ && which.0@ <= 43) || which.0@ == 4096 || which.0@ == 4098
            || which.0@ == 4101 || which.0@ == 4105 || which.0@ == 4117)]
        #[ensures(which.0@ <= 43 ==> result@ == 1)]
        #[ensures(which.0@ == 4096 ==> result@ == 22)]
        #[ensures(which.0@ == 4098 ==> result@ == 255)]
        #[ensures(which.0@ == 4101 ==> result@ == 29)]
        #[ensures(which.0@ == 4105 ==> result@ == 3)]
        #[ensures(which.0@ == 4117 ==> result@ == 2)]
        unsafe fn u_getIntPropertyMaxValue(which: icu::UProperty) -> i32;

        #[requires(0 <= c@ && c@ <= 0x10ffff)]
        #[requires((0 <= which.0@ && which.0@ <= 43) || which.0@ == 4096 || which.0@ == 4098
            || which.0@ == 4101 || which.0@ == 4105 || which.0@ == 4117)]
        #[ensures(0 <= result@)]
        #[ensures(which.0@ <= 43 ==> result@ <= 1)]
        #[ensures(
            (c@ <= 127 && which.0@ == 0 ==>
                (result@ == 1) == ((65 <= c@ && c@ <= 90) || (97 <= c@ && c@ <= 122)))
            && (which.0@ == 1 ==>
                (result@ == 1) == ((48 <= c@ && c@ <= 57) || (65 <= c@ && c@ <= 70) || (97 <= c@ && c@ <= 102)))
            && (c@ <= 127 && which.0@ == 22 ==> (result@ == 1) == (97 <= c@ && c@ <= 122)))]
        #[ensures(
            (which.0@ == 24 ==>
                (result@ == 1) == ((0xfdd0 <= c@ && c@ <= 0xfdef) || c@ % 65536 >= 65534))
            && (c@ <= 127 && which.0@ == 30 ==> (result@ == 1) == (65 <= c@ && c@ <= 90))
            && (which.0@ == 31 ==> (result@ == 1) == ((9 <= c@ && c@ <= 13) || c@ == 32 || c@ == 0x85 || c@ == 0xa0
                    || c@ == 0x1680 || (0x2000 <= c@ && c@ <= 0x200a) || c@ == 0x2028
                    || c@ == 0x2029 || c@ == 0x202f || c@ == 0x205f || c@ == 0x3000)))]
        #[ensures(
            (which.0@ == 4096 ==> result@ <= 22)
            && (which.0@ == 4098 ==> result@ <= 255)
            && (which.0@ == 4101 ==> result@ <= 29)
            && (which.0@ == 4105 ==> result@ <= 3)
            && (which.0@ == 4117 ==> result@ <= 2))]
        #[ensures(
            (which.0@ == 4098 && c@ <= 127 ==> result@ == 0)
            && (which.0@ == 4105 && c@ <= 127 ==>
                result@ == (if 48 <= c@ && c@ <= 57 { 1 } else { 0 })))]
        #[ensures(
            (which.0@ == 4101 && (c@ <= 31 || c@ == 127) ==> result@ == 15)
            && (which.0@ == 4101 && (c@ == 32) ==> result@ == 12)
            && (which.0@ == 4101 && (c@ == 36) ==> result@ == 25)
            && (which.0@ == 4101 && (c@ == 40 || c@ == 91 || c@ == 123) ==> result@ == 20)
            && (which.0@ == 4101 && (c@ == 41 || c@ == 93 || c@ == 125) ==> result@ == 21))]
        #[ensures(
            (which.0@ == 4101 && (c@ == 43 || (60 <= c@ && c@ <= 62) || c@ == 124 || c@ == 126) ==>
                result@ == 24)
            && (which.0@ == 4101 && (c@ == 45) ==> result@ == 19)
            && (which.0@ == 4101 && (48 <= c@ && c@ <= 57) ==> result@ == 9)
            && (which.0@ == 4101 && (65 <= c@ && c@ <= 90) ==> result@ == 1)
            && (which.0@ == 4101 && (97 <= c@ && c@ <= 122) ==> result@ == 2))]
        #[ensures(
            (which.0@ == 4101 && (c@ == 94 || c@ == 96) ==> result@ == 26)
            && (which.0@ == 4101 && (c@ == 95) ==> result@ == 22)
            && (which.0@ == 4101 && ((33 <= c@ && c@ <= 35) || (37 <= c@ && c@ <= 39) || c@ == 42 || c@ == 44
                || c@ == 46 || c@ == 47 || c@ == 58 || c@ == 59 || c@ == 63 || c@ == 64 || c@ == 92) ==> result@ == 23))]
        unsafe fn u_getIntPropertyValue(c: i32, which: icu::UProperty) -> i32;

        #[requires(0 <= c@ && c@ <= 0x10ffff)]
        #[ensures(0 <= result.0@ && result.0@ <= 22)]
        #[ensures(c@ <= 8 || (14 <= c@ && c@ <= 27) || c@ == 127 ==> result.0@ == 18)]
        #[ensures(c@ == 9 || c@ == 11 || c@ == 31 ==> result.0@ == 8)]
        #[ensures(c@ == 10 || c@ == 13 || (28 <= c@ && c@ <= 30) ==> result.0@ == 7)]
        #[ensures(c@ == 12 || c@ == 32 ==> result.0@ == 9)]
        #[ensures(35 <= c@ && c@ <= 37 ==> result.0@ == 4)]
        #[ensures(c@ == 43 || c@ == 45 ==> result.0@ == 3)]
        #[ensures(c@ == 44 || c@ == 46 || c@ == 47 || c@ == 58 ==> result.0@ == 6)]
        #[ensures(48 <= c@ && c@ <= 57 ==> result.0@ == 2)]
        #[ensures((65 <= c@ && c@ <= 90) || (97 <= c@ && c@ <= 122) ==> result.0@ == 0)]
        #[ensures(c@ == 33 || c@ == 34 || (38 <= c@ && c@ <= 42) || (59 <= c@ && c@ <= 64)
            || (91 <= c@ && c@ <= 96) || (123 <= c@ && c@ <= 126) ==> result.0@ == 10)]
        unsafe fn u_charDirection(c: i32) -> icu::UCharDirection;

        #[requires(0 <= c@ && c@ <= 0x10ffff)]
        #[ensures(0 <= result.0@)]
        #[ensures(0 <= c@ && c@ <= 0x7f ==> result.0@ == 1)]
        #[ensures(0x80 <= c@ && c@ <= 0xff ==> result.0@ == 2)]
        #[ensures(0x100 <= c@ && c@ <= 0x17f ==> result.0@ == 3)]
        #[ensures(0x180 <= c@ && c@ <= 0x24f ==> result.0@ == 4)]
        #[ensures(0x4e00 <= c@ && c@ <= 0x9fff ==> result.0@ == 71)]
        #[ensures(0xd800 <= c@ && c@ <= 0xdb7f ==> result.0@ == 75)]
        #[ensures(0xdb80 <= c@ && c@ <= 0xdbff ==> result.0@ == 76)]
        #[ensures(0xdc00 <= c@ && c@ <= 0xdfff ==> result.0@ == 77)]
        #[ensures(0xe000 <= c@ && c@ <= 0xf8ff ==> result.0@ == 78)]
        #[ensures(0xfff0 <= c@ && c@ <= 0xffff ==> result.0@ == 86)]
        unsafe fn ublock_getCode(c: i32) -> icu::UBlockCode;

        #[requires(0 <= namechoice.0@ && namechoice.0@ <= 1)]
        #[requires(property.0@ == 0 || property.0@ == 1 || property.0@ == 22 || property.0@ == 24
            || property.0@ == 30 || property.0@ == 31 || property.0@ == 4101)]
        #[ensures(!result.0.is_null_logic())]
        unsafe fn u_getPropertyName(
            property: icu::UProperty,
            namechoice: icu::UPropertyNameChoice,
        ) -> windows::core::PCSTR;

        #[requires(0 <= code.0@ && code.0@ <= 15)]
        #[ensures(!result.0.is_null_logic())]
        unsafe fn u_errorName(code: icu::UErrorCode) -> windows::core::PCSTR;

        // Arabic, Cyrillic, Devanagari, Greek, Han, Hangul, Hebrew, Hiragana, Katakana, Latin.
        #[requires(script.0@ == 2
            || script.0@ == 8
            || script.0@ == 10
            || script.0@ == 14
            || script.0@ == 17
            || script.0@ == 18
            || script.0@ == 19
            || script.0@ == 20
            || script.0@ == 22
            || script.0@ == 25)]
        #[ensures((result@ != 0) == (script.0@ == 8 || script.0@ == 14 || script.0@ == 25))]
        unsafe fn uscript_isCased(script: icu::UScriptCode) -> i8;

        #[requires(script.0@ == 2
            || script.0@ == 8
            || script.0@ == 10
            || script.0@ == 14
            || script.0@ == 17
            || script.0@ == 18
            || script.0@ == 19
            || script.0@ == 20
            || script.0@ == 22
            || script.0@ == 25)]
        #[ensures((result@ != 0) == (script.0@ == 2 || script.0@ == 19))]
        unsafe fn uscript_isRightToLeft(script: icu::UScriptCode) -> i8;

        #[requires(script.0@ == 2
            || script.0@ == 8
            || script.0@ == 10
            || script.0@ == 14
            || script.0@ == 17
            || script.0@ == 18
            || script.0@ == 19
            || script.0@ == 20
            || script.0@ == 22
            || script.0@ == 25)]
        #[ensures((result@ != 0) == (script.0@ == 17 || script.0@ == 20 || script.0@ == 22))]
        unsafe fn uscript_breaksBetweenLetters(script: icu::UScriptCode) -> i8;

        #[requires(script.0@ == 2
            || script.0@ == 8
            || script.0@ == 10
            || script.0@ == 14
            || script.0@ == 17
            || script.0@ == 18
            || script.0@ == 19
            || script.0@ == 20
            || script.0@ == 22
            || script.0@ == 25)]
        #[ensures(result.0@ == 5)]
        unsafe fn uscript_getUsage(script: icu::UScriptCode) -> icu::UScriptUsage;

        #[requires(scriptcode.0@ == 2
            || scriptcode.0@ == 8
            || scriptcode.0@ == 10
            || scriptcode.0@ == 14
            || scriptcode.0@ == 17
            || scriptcode.0@ == 18
            || scriptcode.0@ == 19
            || scriptcode.0@ == 20
            || scriptcode.0@ == 22
            || scriptcode.0@ == 25)]
        #[ensures(!result.0.is_null_logic())]
        unsafe fn uscript_getName(scriptcode: icu::UScriptCode) -> windows::core::PCSTR;

        #[requires(scriptcode.0@ == 2
            || scriptcode.0@ == 8
            || scriptcode.0@ == 10
            || scriptcode.0@ == 14
            || scriptcode.0@ == 17
            || scriptcode.0@ == 18
            || scriptcode.0@ == 19
            || scriptcode.0@ == 20
            || scriptcode.0@ == 22
            || scriptcode.0@ == 25)]
        #[ensures(!result.0.is_null_logic())]
        unsafe fn uscript_getShortName(scriptcode: icu::UScriptCode) -> windows::core::PCSTR;

        #[requires(0 <= c@ && c@ <= 0x10ffff)]
        #[requires(sc.0@ == 2
            || sc.0@ == 8
            || sc.0@ == 10
            || sc.0@ == 14
            || sc.0@ == 17
            || sc.0@ == 18
            || sc.0@ == 19
            || sc.0@ == 20
            || sc.0@ == 22
            || sc.0@ == 25)]
        #[ensures((65 <= c@ && c@ <= 90) || (97 <= c@ && c@ <= 122) ==>
            (result@ != 0) == (sc.0@ == 25))]
        unsafe fn uscript_hasScript(c: i32, sc: icu::UScriptCode) -> i8;

        #[requires(!map.is_null_logic())]
        #[requires(0 <= option.0@ && option.0@ <= 2)]
        #[requires(filter.is_null_logic() && context.is_null_logic())]
        #[requires(pvalue.addr_logic()@ % 4 == 0 && pvalue.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[ensures(start@ < 0 || start@ > 0x10ffff ==> result@ == -1)]
        #[ensures(0 <= start@ && start@ <= 0x10ffff ==> start@ <= result@ && result@ <= 0x10ffff)]
        #[ensures(option.0@ == 1 && 0xd800 <= start@ && start@ <= 0xdbff ==> result@ >= 0xdbff)]
        #[ensures(option.0@ == 2 && 0xd800 <= start@ && start@ <= 0xdfff ==> result@ >= 0xdfff)]
        unsafe fn ucpmap_getRange(
            map: *const icu::UCPMap,
            start: i32,
            option: icu::UCPMapRangeOption,
            surrogatevalue: u32,
            filter: *mut icu::UCPMapValueFilter,
            context: *const core::ffi::c_void,
            pvalue: *mut u32,
        ) -> i32;

        #[requires(!trie.is_null_logic())]
        #[requires(0 <= option.0@ && option.0@ <= 2)]
        #[requires(filter.is_null_logic() && context.is_null_logic())]
        #[requires(pvalue.addr_logic()@ % 4 == 0 && pvalue.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[ensures(start@ < 0 || start@ > 0x10ffff ==> result@ == -1)]
        #[ensures(0 <= start@ && start@ <= 0x10ffff ==> start@ <= result@ && result@ <= 0x10ffff)]
        #[ensures(option.0@ == 1 && 0xd800 <= start@ && start@ <= 0xdbff ==> result@ >= 0xdbff)]
        #[ensures(option.0@ == 2 && 0xd800 <= start@ && start@ <= 0xdfff ==> result@ >= 0xdfff)]
        unsafe fn ucptrie_getRange(
            trie: *const icu::UCPTrie,
            start: i32,
            option: icu::UCPMapRangeOption,
            surrogatevalue: u32,
            filter: *mut icu::UCPMapValueFilter,
            context: *const core::ffi::c_void,
            pvalue: *mut u32,
        ) -> i32;

        #[requires(!trie.is_null_logic())]
        #[requires(0 <= option.0@ && option.0@ <= 2)]
        #[requires(filter.is_null_logic() && context.is_null_logic())]
        #[requires(pvalue.addr_logic()@ % 4 == 0 && pvalue.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[ensures(start@ < 0 || start@ > 0x10ffff ==> result@ == -1)]
        #[ensures(0 <= start@ && start@ <= 0x10ffff ==> start@ <= result@ && result@ <= 0x10ffff)]
        #[ensures(option.0@ == 1 && 0xd800 <= start@ && start@ <= 0xdbff ==> result@ >= 0xdbff)]
        #[ensures(option.0@ == 2 && 0xd800 <= start@ && start@ <= 0xdfff ==> result@ >= 0xdfff)]
        unsafe fn umutablecptrie_getRange(
            trie: *const icu::UMutableCPTrie,
            start: i32,
            option: icu::UCPMapRangeOption,
            surrogatevalue: u32,
            filter: *mut icu::UCPMapValueFilter,
            context: *const core::ffi::c_void,
            pvalue: *mut u32,
        ) -> i32;

        #[requires(!set.is_null_logic())]
        #[requires(0 <= c@ && c@ <= 0x10ffff)]
        #[ensures(-1 <= result@ && result@ <= c@)]
        unsafe fn uset_indexOf(set: *const icu::USet, c: i32) -> i32;

        #[requires(!set.is_null_logic())]
        #[ensures(result@ == -1 || (0 <= charindex@ && charindex@ <= result@ && result@ <= 0x10ffff))]
        unsafe fn uset_charAt(set: *const icu::USet, charindex: i32) -> i32;

        #[requires(!set.is_null_logic())]
        #[ensures(result@ >= 0)]
        unsafe fn uset_size(set: *const icu::USet) -> i32;

        #[requires(!set.is_null_logic())]
        #[ensures(result@ >= 0)]
        unsafe fn uset_getItemCount(set: *const icu::USet) -> i32;

        #[requires(!set.is_null_logic())]
        #[ensures(0 <= result@ && result@ <= 0x88000)]
        unsafe fn uset_getSerializedRangeCount(set: *const icu::USerializedSet) -> i32;

        #[requires(!set1.is_null_logic() && !set2.is_null_logic())]
        #[ensures(set1 == set2 ==> result@ != 0)]
        unsafe fn uset_equals(set1: *const icu::USet, set2: *const icu::USet) -> i8;

        #[requires(!set1.is_null_logic() && !set2.is_null_logic())]
        #[ensures(set1 == set2 ==> result@ != 0)]
        unsafe fn uset_containsAll(set1: *const icu::USet, set2: *const icu::USet) -> i8;

        #[requires(!set.is_null_logic())]
        #[requires(!str.is_null_logic() && str.addr_logic()@ % 2 == 0)]
        #[requires(strlen@ >= -1)]
        #[requires(str.addr_logic()@ + 2 * strlen@ <= usize::MAX@ + 1)]
        #[ensures(strlen@ == 0 ==> result@ != 0)]
        unsafe fn uset_containsAllCodePoints(
            set: *const icu::USet,
            str: *const u16,
            strlen: i32,
        ) -> i8;

        #[requires(!set.is_null_logic())]
        #[requires(0 <= spancondition.0@ && spancondition.0@ <= 2)]
        #[requires(length@ >= -1)]
        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(s.addr_logic()@ + 2 * length@ <= usize::MAX@ + 1)]
        #[ensures(0 <= result@)]
        #[ensures(length@ >= 0 ==> result@ <= length@)]
        unsafe fn uset_span(
            set: *const icu::USet,
            s: *const u16,
            length: i32,
            spancondition: icu::USetSpanCondition,
        ) -> i32;

        #[requires(!set.is_null_logic())]
        #[requires(0 <= spancondition.0@ && spancondition.0@ <= 2)]
        #[requires(length@ >= -1)]
        #[requires(!s.is_null_logic() && s.addr_logic()@ % 2 == 0)]
        #[requires(s.addr_logic()@ + 2 * length@ <= usize::MAX@ + 1)]
        #[ensures(0 <= result@)]
        #[ensures(length@ >= 0 ==> result@ <= length@)]
        unsafe fn uset_spanBack(
            set: *const icu::USet,
            s: *const u16,
            length: i32,
            spancondition: icu::USetSpanCondition,
        ) -> i32;

        #[requires(!set.is_null_logic())]
        #[requires(0 <= spancondition.0@ && spancondition.0@ <= 2)]
        #[requires(length@ >= -1)]
        #[ensures(0 <= result@)]
        #[ensures(length@ >= 0 ==> result@ <= length@)]
        unsafe fn uset_spanUTF8<P1: windows::core::Param<windows::core::PCSTR>>(
            set: *const icu::USet,
            s: P1,
            length: i32,
            spancondition: icu::USetSpanCondition,
        ) -> i32;

        #[requires(!set.is_null_logic())]
        #[requires(0 <= spancondition.0@ && spancondition.0@ <= 2)]
        #[requires(length@ >= -1)]
        #[ensures(0 <= result@)]
        #[ensures(length@ >= 0 ==> result@ <= length@)]
        unsafe fn uset_spanBackUTF8<P1: windows::core::Param<windows::core::PCSTR>>(
            set: *const icu::USet,
            s: P1,
            length: i32,
            spancondition: icu::USetSpanCondition,
        ) -> i32;

        #[requires(!bi.is_null_logic())]
        #[ensures(result@ == 0)]
        unsafe fn ubrk_first(bi: *mut icu::UBreakIterator) -> i32;

        #[requires(!bi.is_null_logic())]
        #[ensures(result@ >= 0)]
        unsafe fn ubrk_last(bi: *mut icu::UBreakIterator) -> i32;

        #[requires(!bi.is_null_logic())]
        #[ensures(result@ >= -1)]
        unsafe fn ubrk_current(bi: *const icu::UBreakIterator) -> i32;

        #[requires(!bi.is_null_logic())]
        #[ensures(result@ == -1 || result@ > 0)]
        unsafe fn ubrk_next(bi: *mut icu::UBreakIterator) -> i32;

        #[requires(!bi.is_null_logic())]
        #[ensures(result@ >= -1)]
        unsafe fn ubrk_previous(bi: *mut icu::UBreakIterator) -> i32;

        #[requires(!bi.is_null_logic())]
        #[requires(offset@ >= 0)]
        #[ensures(result@ == -1 || (0 <= result@ && result@ < offset@))]
        unsafe fn ubrk_preceding(bi: *mut icu::UBreakIterator, offset: i32) -> i32;

        #[requires(!bi.is_null_logic())]
        #[requires(offset@ >= 0)]
        #[ensures(result@ == -1 || result@ > offset@)]
        unsafe fn ubrk_following(bi: *mut icu::UBreakIterator, offset: i32) -> i32;

        #[requires(!bi.is_null_logic())]
        #[requires(offset@ >= 0)]
        #[ensures(offset@ == 0 ==> result@ != 0)]
        unsafe fn ubrk_isBoundary(bi: *mut icu::UBreakIterator, offset: i32) -> i8;
    }
}
