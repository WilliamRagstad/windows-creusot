win32_spec! {
    mod windows.Win32.System.Ole {
        // A direct integer conversion succeeds exactly when the result fits.
        // Match the projected Result, without assuming the internal error representation.
        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarI2FromI1(x: i8) -> WinResult<i16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < i16::MIN@ || x@ > i16::MAX@ })]
        unsafe fn VarI2FromI4(x: i32) -> WinResult<i16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < i16::MIN@ || x@ > i16::MAX@ })]
        unsafe fn VarI2FromI8(x: i64) -> WinResult<i16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarI2FromUI1(x: u8) -> WinResult<i16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ > i16::MAX@ })]
        unsafe fn VarI2FromUI2(x: u16) -> WinResult<i16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ > i16::MAX@ })]
        unsafe fn VarI2FromUI4(x: u32) -> WinResult<i16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ > i16::MAX@ })]
        unsafe fn VarI2FromUI8(x: u64) -> WinResult<i16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarI4FromI1(x: i8) -> WinResult<i32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarI4FromI2(x: i16) -> WinResult<i32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < i32::MIN@ || x@ > i32::MAX@ })]
        unsafe fn VarI4FromI8(x: i64) -> WinResult<i32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarI4FromUI1(x: u8) -> WinResult<i32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarI4FromUI2(x: u16) -> WinResult<i32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ > i32::MAX@ })]
        unsafe fn VarI4FromUI4(x: u32) -> WinResult<i32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ > i32::MAX@ })]
        unsafe fn VarI4FromUI8(x: u64) -> WinResult<i32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarI8FromI1(x: i8) -> WinResult<i64>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarI8FromI2(x: i16) -> WinResult<i64>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarI8FromUI1(x: u8) -> WinResult<i64>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarI8FromUI2(x: u16) -> WinResult<i64>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarI8FromUI4(x: u32) -> WinResult<i64>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ > i64::MAX@ })]
        unsafe fn VarI8FromUI8(x: u64) -> WinResult<i64>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u8::MIN@ })]
        unsafe fn VarUI1FromI1(x: i8) -> WinResult<u8>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u8::MIN@ || x@ > u8::MAX@ })]
        unsafe fn VarUI1FromI2(x: i16) -> WinResult<u8>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u8::MIN@ || x@ > u8::MAX@ })]
        unsafe fn VarUI1FromI4(x: i32) -> WinResult<u8>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u8::MIN@ || x@ > u8::MAX@ })]
        unsafe fn VarUI1FromI8(x: i64) -> WinResult<u8>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ > u8::MAX@ })]
        unsafe fn VarUI1FromUI2(x: u16) -> WinResult<u8>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ > u8::MAX@ })]
        unsafe fn VarUI1FromUI4(x: u32) -> WinResult<u8>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ > u8::MAX@ })]
        unsafe fn VarUI1FromUI8(x: u64) -> WinResult<u8>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u16::MIN@ })]
        unsafe fn VarUI2FromI1(x: i8) -> WinResult<u16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u16::MIN@ })]
        unsafe fn VarUI2FromI2(x: i16) -> WinResult<u16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u16::MIN@ || x@ > u16::MAX@ })]
        unsafe fn VarUI2FromI4(x: i32) -> WinResult<u16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u16::MIN@ || x@ > u16::MAX@ })]
        unsafe fn VarUI2FromI8(x: i64) -> WinResult<u16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarUI2FromUI1(x: u8) -> WinResult<u16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ > u16::MAX@ })]
        unsafe fn VarUI2FromUI4(x: u32) -> WinResult<u16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ > u16::MAX@ })]
        unsafe fn VarUI2FromUI8(x: u64) -> WinResult<u16>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u32::MIN@ })]
        unsafe fn VarUI4FromI1(x: i8) -> WinResult<u32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u32::MIN@ })]
        unsafe fn VarUI4FromI2(x: i16) -> WinResult<u32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u32::MIN@ })]
        unsafe fn VarUI4FromI4(x: i32) -> WinResult<u32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u32::MIN@ || x@ > u32::MAX@ })]
        unsafe fn VarUI4FromI8(x: i64) -> WinResult<u32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarUI4FromUI1(x: u8) -> WinResult<u32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarUI4FromUI2(x: u16) -> WinResult<u32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ > u32::MAX@ })]
        unsafe fn VarUI4FromUI8(x: u64) -> WinResult<u32>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u64::MIN@ })]
        unsafe fn VarUI8FromI1(x: i8) -> WinResult<u64>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u64::MIN@ })]
        unsafe fn VarUI8FromI2(x: i16) -> WinResult<u64>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => x@ < u64::MIN@ })]
        unsafe fn VarUI8FromI8(x: i64) -> WinResult<u64>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarUI8FromUI1(x: u8) -> WinResult<u64>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarUI8FromUI2(x: u16) -> WinResult<u64>;

        #[ensures(match result { Ok(y) => y@ == x@, Err(_) => false })]
        unsafe fn VarUI8FromUI4(x: u32) -> WinResult<u64>;

        // Automation encodes truth as -1, unlike Win32 BOOL.
        #[ensures(match result { Ok(b) => (x@ == 0 && b.0@ == windows::Win32::Foundation::VARIANT_FALSE.0@)
            || (x@ != 0 && b.0@ == windows::Win32::Foundation::VARIANT_TRUE.0@), Err(_) => false })]
        unsafe fn VarBoolFromI1(x: i8) -> WinResult<VARIANT_BOOL>;

        #[ensures(match result { Ok(b) => (x@ == 0 && b.0@ == windows::Win32::Foundation::VARIANT_FALSE.0@)
            || (x@ != 0 && b.0@ == windows::Win32::Foundation::VARIANT_TRUE.0@), Err(_) => false })]
        unsafe fn VarBoolFromI2(x: i16) -> WinResult<VARIANT_BOOL>;

        #[ensures(match result { Ok(b) => (x@ == 0 && b.0@ == windows::Win32::Foundation::VARIANT_FALSE.0@)
            || (x@ != 0 && b.0@ == windows::Win32::Foundation::VARIANT_TRUE.0@), Err(_) => false })]
        unsafe fn VarBoolFromI4(x: i32) -> WinResult<VARIANT_BOOL>;

        #[ensures(match result { Ok(b) => (x@ == 0 && b.0@ == windows::Win32::Foundation::VARIANT_FALSE.0@)
            || (x@ != 0 && b.0@ == windows::Win32::Foundation::VARIANT_TRUE.0@), Err(_) => false })]
        unsafe fn VarBoolFromI8(x: i64) -> WinResult<VARIANT_BOOL>;

        #[ensures(match result { Ok(b) => (x@ == 0 && b.0@ == windows::Win32::Foundation::VARIANT_FALSE.0@)
            || (x@ != 0 && b.0@ == windows::Win32::Foundation::VARIANT_TRUE.0@), Err(_) => false })]
        unsafe fn VarBoolFromUI1(x: u8) -> WinResult<VARIANT_BOOL>;

        #[ensures(match result { Ok(b) => (x@ == 0 && b.0@ == windows::Win32::Foundation::VARIANT_FALSE.0@)
            || (x@ != 0 && b.0@ == windows::Win32::Foundation::VARIANT_TRUE.0@), Err(_) => false })]
        unsafe fn VarBoolFromUI2(x: u16) -> WinResult<VARIANT_BOOL>;

        #[ensures(match result { Ok(b) => (x@ == 0 && b.0@ == windows::Win32::Foundation::VARIANT_FALSE.0@)
            || (x@ != 0 && b.0@ == windows::Win32::Foundation::VARIANT_TRUE.0@), Err(_) => false })]
        unsafe fn VarBoolFromUI4(x: u32) -> WinResult<VARIANT_BOOL>;

        #[ensures(match result { Ok(b) => (x@ == 0 && b.0@ == windows::Win32::Foundation::VARIANT_FALSE.0@)
            || (x@ != 0 && b.0@ == windows::Win32::Foundation::VARIANT_TRUE.0@), Err(_) => false })]
        unsafe fn VarBoolFromUI8(x: u64) -> WinResult<VARIANT_BOOL>;
    }
}
