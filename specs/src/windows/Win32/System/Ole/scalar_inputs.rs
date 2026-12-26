win32_spec! {
    mod windows.Win32.System.Ole {
        // Canonical VARIANT_TRUE is -1. Unsigned conversions yield all ones.
        // Assume available Automation services as for the other scalar conversions.
        #[requires(x.0@ == 0 || x.0@ == -1)]
        #[ensures(match result { Ok(y) => y@ == x.0@, Err(_) => false })]
        unsafe fn VarI2FromBool(x: VARIANT_BOOL) -> windows::core::Result<i16>;

        #[requires(x.0@ == 0 || x.0@ == -1)]
        #[ensures(match result { Ok(y) => y@ == x.0@, Err(_) => false })]
        unsafe fn VarI4FromBool(x: VARIANT_BOOL) -> windows::core::Result<i32>;

        #[requires(x.0@ == 0 || x.0@ == -1)]
        #[ensures(match result { Ok(y) => y@ == x.0@, Err(_) => false })]
        unsafe fn VarI8FromBool(x: VARIANT_BOOL) -> windows::core::Result<i64>;

        #[requires(x.0@ == 0 || x.0@ == -1)]
        #[ensures(match result { Ok(y) => y@ == (if x.0@ == 0 { 0 } else { u8::MAX@ }), Err(_) => false })]
        unsafe fn VarUI1FromBool(x: VARIANT_BOOL) -> windows::core::Result<u8>;

        #[requires(x.0@ == 0 || x.0@ == -1)]
        #[ensures(match result { Ok(y) => y@ == (if x.0@ == 0 { 0 } else { u16::MAX@ }), Err(_) => false })]
        unsafe fn VarUI2FromBool(x: VARIANT_BOOL) -> windows::core::Result<u16>;

        #[requires(x.0@ == 0 || x.0@ == -1)]
        #[ensures(match result { Ok(y) => y@ == (if x.0@ == 0 { 0 } else { u32::MAX@ }), Err(_) => false })]
        unsafe fn VarUI4FromBool(x: VARIANT_BOOL) -> windows::core::Result<u32>;

        #[requires(x.0@ == 0 || x.0@ == -1)]
        #[ensures(match result { Ok(y) => y@ == (if x.0@ == 0 { 0 } else { u64::MAX@ }), Err(_) => false })]
        unsafe fn VarUI8FromBool(x: VARIANT_BOOL) -> windows::core::Result<u64>;

        // The native output is an i8*. The projection exposes a raw PSTR.
        // A writable byte and its lifetime remain the caller's responsibility.
        #[requires(x.0@ == 0 || x.0@ == -1)]
        #[requires(!out.0.is_null_logic())]
        #[ensures(match result { Ok(_) => true, Err(_) => false })]
        unsafe fn VarI1FromBool(x: VARIANT_BOOL, out: windows::core::PSTR) -> windows::core::Result<()>;

        #[requires(!out.0.is_null_logic())]
        #[ensures((match result { Ok(_) => true, Err(_) => false }) == (i8::MIN@ <= x@ && x@ <= i8::MAX@))]
        unsafe fn VarI1FromI2(x: i16, out: windows::core::PSTR) -> windows::core::Result<()>;

        #[requires(!out.0.is_null_logic())]
        #[ensures((match result { Ok(_) => true, Err(_) => false }) == (i8::MIN@ <= x@ && x@ <= i8::MAX@))]
        unsafe fn VarI1FromI4(x: i32, out: windows::core::PSTR) -> windows::core::Result<()>;

        #[requires(!out.0.is_null_logic())]
        #[ensures((match result { Ok(_) => true, Err(_) => false }) == (i8::MIN@ <= x@ && x@ <= i8::MAX@))]
        unsafe fn VarI1FromI8(x: i64, out: windows::core::PSTR) -> windows::core::Result<()>;

        #[requires(!out.0.is_null_logic())]
        #[ensures((match result { Ok(_) => true, Err(_) => false }) == (x@ <= i8::MAX@))]
        unsafe fn VarI1FromUI1(x: u8, out: windows::core::PSTR) -> windows::core::Result<()>;

        #[requires(!out.0.is_null_logic())]
        #[ensures((match result { Ok(_) => true, Err(_) => false }) == (x@ <= i8::MAX@))]
        unsafe fn VarI1FromUI2(x: u16, out: windows::core::PSTR) -> windows::core::Result<()>;

        #[requires(!out.0.is_null_logic())]
        #[ensures((match result { Ok(_) => true, Err(_) => false }) == (x@ <= i8::MAX@))]
        unsafe fn VarI1FromUI4(x: u32, out: windows::core::PSTR) -> windows::core::Result<()>;

        #[requires(!out.0.is_null_logic())]
        #[ensures((match result { Ok(_) => true, Err(_) => false }) == (x@ <= i8::MAX@))]
        unsafe fn VarI1FromUI8(x: u64, out: windows::core::PSTR) -> windows::core::Result<()>;
    }
}
