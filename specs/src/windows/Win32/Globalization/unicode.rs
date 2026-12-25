win32_spec! {
    mod windows.Win32.Globalization {
        // ICU classifies code points. Only assert stable ASCII properties of UBool results.
        // The two ID-part predicates intentionally exclude historical control handling.
        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 0 && c@ <= 8)
                || (c@ >= 14 && c@ <= 27)
                || c@ == 127))]
        unsafe fn u_isIDIgnorable(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ >= 32 && c@ <= 126 ==> (result@ != 0) == ((c@ >= 48 && c@ <= 57)
                || (c@ >= 65 && c@ <= 90)
                || (c@ >= 97 && c@ <= 122)
                || c@ == 95))]
        unsafe fn u_isIDPart(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 65 && c@ <= 90) || (c@ >= 97 && c@ <= 122)))]
        unsafe fn u_isIDStart(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 0 && c@ <= 31) || c@ == 127))]
        // C1 controls extend the ASCII DEL range through U+009F.
        #[ensures(c@ >= 0x80 && c@ <= 0x9f ==> result@ != 0)]
        #[ensures(c@ >= 0xa0 ==> result@ == 0)]
        unsafe fn u_isISOControl(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ >= 32 && c@ <= 126 ==> (result@ != 0) == (c@ == 36
                || (c@ >= 48 && c@ <= 57)
                || (c@ >= 65 && c@ <= 90)
                || (c@ >= 97 && c@ <= 122)
                || c@ == 95))]
        unsafe fn u_isJavaIDPart(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == (c@ == 36
                || (c@ >= 65 && c@ <= 90)
                || (c@ >= 97 && c@ <= 122)
                || c@ == 95))]
        unsafe fn u_isJavaIDStart(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == (c@ == 32))]
        unsafe fn u_isJavaSpaceChar(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 40 && c@ <= 41)
                || c@ == 60
                || c@ == 62
                || c@ == 91
                || c@ == 93
                || c@ == 123
                || c@ == 125))]
        unsafe fn u_isMirrored(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 65 && c@ <= 90) || (c@ >= 97 && c@ <= 122)))]
        unsafe fn u_isUAlphabetic(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == (c@ >= 97 && c@ <= 122))]
        unsafe fn u_isULowercase(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == (c@ >= 65 && c@ <= 90))]
        unsafe fn u_isUUppercase(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 9 && c@ <= 13) || c@ == 32))]
        unsafe fn u_isUWhiteSpace(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 9 && c@ <= 13) || (c@ >= 28 && c@ <= 32)))]
        unsafe fn u_isWhitespace(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 48 && c@ <= 57)
                || (c@ >= 65 && c@ <= 90)
                || (c@ >= 97 && c@ <= 122)))]
        unsafe fn u_isalnum(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 65 && c@ <= 90) || (c@ >= 97 && c@ <= 122)))]
        unsafe fn u_isalpha(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 48 && c@ <= 57)
                || (c@ >= 65 && c@ <= 90)
                || (c@ >= 97 && c@ <= 122)))]
        unsafe fn u_isbase(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == (c@ == 9 || c@ == 32))]
        unsafe fn u_isblank(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 0 && c@ <= 31) || c@ == 127))]
        unsafe fn u_iscntrl(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> result@ != 0)]
        unsafe fn u_isdefined(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == (c@ >= 48 && c@ <= 57))]
        unsafe fn u_isdigit(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == (c@ >= 33 && c@ <= 126))]
        unsafe fn u_isgraph(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == (c@ >= 97 && c@ <= 122))]
        unsafe fn u_islower(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == (c@ >= 32 && c@ <= 126))]
        unsafe fn u_isprint(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 33 && c@ <= 35)
                || (c@ >= 37 && c@ <= 42)
                || (c@ >= 44 && c@ <= 47)
                || (c@ >= 58 && c@ <= 59)
                || (c@ >= 63 && c@ <= 64)
                || (c@ >= 91 && c@ <= 93)
                || c@ == 95
                || c@ == 123
                || c@ == 125))]
        unsafe fn u_ispunct(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 9 && c@ <= 13) || (c@ >= 28 && c@ <= 32)))]
        unsafe fn u_isspace(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> result@ == 0)]
        unsafe fn u_istitle(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == (c@ >= 65 && c@ <= 90))]
        unsafe fn u_isupper(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> (result@ != 0) == ((c@ >= 48 && c@ <= 57)
                || (c@ >= 65 && c@ <= 70)
                || (c@ >= 97 && c@ <= 102)))]
        unsafe fn u_isxdigit(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(result@ >= -1 && result@ <= 9)]
        #[ensures(c@ >= 48 && c@ <= 57 ==> result@ == c@ - 48)]
        #[ensures(c@ <= 127 && (c@ < 48 || c@ > 57) ==> result@ == -1)]
        #[ensures(c@ >= 0xff10 && c@ <= 0xff19 ==> result@ == c@ - 0xff10)]
        unsafe fn u_charDigitValue(c: i32) -> i32;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(result@ >= 0 && result@ <= 29)]
        #[ensures(c@ >= 48 && c@ <= 57 ==> result@ == 9)]
        #[ensures(c@ >= 65 && c@ <= 90 ==> result@ == 1)]
        #[ensures(c@ >= 97 && c@ <= 122 ==> result@ == 2)]
        unsafe fn u_charType(c: i32) -> i8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ <= 127 ==> result@ == 0)]
        unsafe fn u_getCombiningClass(c: i32) -> u8;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(result@ >= 0 && result@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ >= 65 && c@ <= 90 ==> result@ == c@ + 32)]
        #[ensures(c@ < 65 ==> result@ == c@)]
        #[ensures(c@ > 90 && c@ <= 127 ==> result@ == c@)]
        unsafe fn u_tolower(c: i32) -> i32;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(result@ >= 0 && result@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ >= 97 && c@ <= 122 ==> result@ == c@ - 32)]
        #[ensures(c@ < 97 ==> result@ == c@)]
        #[ensures(c@ > 122 && c@ <= 127 ==> result@ == c@)]
        unsafe fn u_toupper(c: i32) -> i32;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(result@ >= 0 && result@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ >= 97 && c@ <= 122 ==> result@ == c@ - 32)]
        #[ensures(c@ < 97 ==> result@ == c@)]
        #[ensures(c@ > 122 && c@ <= 127 ==> result@ == c@)]
        unsafe fn u_totitle(c: i32) -> i32;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[requires(options@ == windows::Win32::Globalization::U_FOLD_CASE_DEFAULT@)]
        #[ensures(result@ >= 0 && result@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ >= 65 && c@ <= 90 ==> result@ == c@ + 32)]
        #[ensures(c@ < 65 ==> result@ == c@)]
        #[ensures(c@ > 90 && c@ <= 127 ==> result@ == c@)]
        unsafe fn u_foldCase(c: i32, options: u32) -> i32;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(result@ >= 0 && result@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ == 40 ==> result@ == 41)]
        #[ensures(c@ == 41 ==> result@ == 40)]
        // Angle signs are mirrored but have no paired-bracket property.
        #[ensures(c@ == 60 ==> result@ == 62)]
        #[ensures(c@ == 62 ==> result@ == 60)]
        #[ensures(c@ == 91 ==> result@ == 93)]
        #[ensures(c@ == 93 ==> result@ == 91)]
        #[ensures(c@ == 123 ==> result@ == 125)]
        #[ensures(c@ == 125 ==> result@ == 123)]
        #[ensures(c@ <= 127 && c@ != 40 && c@ != 41 && c@ != 60 && c@ != 62
            && c@ != 91 && c@ != 93 && c@ != 123 && c@ != 125 ==> result@ == c@)]
        unsafe fn u_charMirror(c: i32) -> i32;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(result@ >= 0 && result@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[ensures(c@ == 40 ==> result@ == 41)]
        #[ensures(c@ == 41 ==> result@ == 40)]
        #[ensures(c@ == 91 ==> result@ == 93)]
        #[ensures(c@ == 93 ==> result@ == 91)]
        #[ensures(c@ == 123 ==> result@ == 125)]
        #[ensures(c@ == 125 ==> result@ == 123)]
        #[ensures(c@ <= 127 && c@ != 40 && c@ != 41
            && c@ != 91 && c@ != 93 && c@ != 123 && c@ != 125 ==> result@ == c@)]
        unsafe fn u_getBidiPairedBracket(c: i32) -> i32;

        #[requires(c@ >= 0 && c@ <= windows::Win32::Globalization::UCHAR_MAX_VALUE@)]
        #[requires(radix@ >= 2 && radix@ <= 36)]
        #[ensures(result@ >= -1 && result@ < radix@)]
        #[ensures(c@ >= 48 && c@ <= 57 && c@ - 48 < radix@ ==> result@ == c@ - 48)]
        #[ensures(c@ >= 48 && c@ <= 57 && c@ - 48 >= radix@ ==> result@ == -1)]
        #[ensures(c@ <= 127 && !(48 <= c@ && c@ <= 57) && !(65 <= c@ && c@ <= 90)
            && !(97 <= c@ && c@ <= 122) ==> result@ == -1)]
        // ASCII and fullwidth Latin letters represent digits 10 through 35.
        #[ensures(c@ >= 65 && c@ <= 90 ==> (c@ - 65 + 10 < radix@ && result@ == c@ - 65 + 10)
            || (c@ - 65 + 10 >= radix@ && result@ == -1))]
        #[ensures(c@ >= 97 && c@ <= 122 ==> (c@ - 97 + 10 < radix@ && result@ == c@ - 97 + 10)
            || (c@ - 97 + 10 >= radix@ && result@ == -1))]
        #[ensures(c@ >= 0xff10 && c@ <= 0xff19 ==> (c@ - 0xff10 < radix@ && result@ == c@ - 0xff10)
            || (c@ - 0xff10 >= radix@ && result@ == -1))]
        #[ensures(c@ >= 0xff21 && c@ <= 0xff3a ==> (c@ - 0xff21 + 10 < radix@ && result@ == c@ - 0xff21 + 10)
            || (c@ - 0xff21 + 10 >= radix@ && result@ == -1))]
        #[ensures(c@ >= 0xff41 && c@ <= 0xff5a ==> (c@ - 0xff41 + 10 < radix@ && result@ == c@ - 0xff41 + 10)
            || (c@ - 0xff41 + 10 >= radix@ && result@ == -1))]
        unsafe fn u_digit(c: i32, radix: i8) -> i32;

        #[requires(radix@ >= 2 && radix@ <= 36)]
        #[ensures(digit@ < 0 || digit@ >= radix@ ==> result@ == 0)]
        #[ensures(digit@ >= 0 && digit@ < 10 && digit@ < radix@ ==> result@ == digit@ + 48)]
        #[ensures(digit@ >= 10 && digit@ <= 35 && digit@ < radix@ ==> result@ == digit@ + 87)]
        unsafe fn u_forDigit(digit: i32, radix: i8) -> i32;
    }
}
