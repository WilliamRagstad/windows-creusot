win32_spec! {
    mod windows.Win32.Globalization {
        // CAL_RETURN_NUMBER selects a DWORD output in place of a string
        // buffer. Its size in output units is 4 for ANSI and 2 for Unicode.
        #[requires(if (kind & CAL_RETURN_NUMBER) == 0u32 {
            match number { None => true, Some(_) => false }
        } else {
            (match number { None => false, Some(p) => !p.is_null_logic() })
                && (match out { None => true, Some(_) => false })
        })]
        #[requires(match out { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match out { None => true, Some(b) => (*b)@.len() == 0 || result@ <= (*b)@.len() })]
        #[ensures((kind & CAL_RETURN_NUMBER) != 0u32 ==> result@ == 0 || result@ == 4)]
        unsafe fn GetCalendarInfoA(
            locale: u32, calendar: u32, kind: u32,
            out: Option<&mut [u8]>, number: Option<*mut u32>
        ) -> i32;

        #[requires(if (kind & CAL_RETURN_NUMBER) == 0u32 {
            match number { None => true, Some(_) => false }
        } else {
            (match number { None => false, Some(p) => !p.is_null_logic() })
                && (match out { None => true, Some(_) => false })
        })]
        #[requires(match out { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match out { None => true, Some(b) => (*b)@.len() == 0 || result@ <= (*b)@.len() })]
        #[ensures((kind & CAL_RETURN_NUMBER) != 0u32 ==> result@ == 0 || result@ == 2)]
        unsafe fn GetCalendarInfoW(
            locale: u32, calendar: u32, kind: u32,
            out: Option<&mut [u16]>, number: Option<*mut u32>
        ) -> i32;

        #[requires(if (kind & CAL_RETURN_NUMBER) == 0u32 {
            match number { None => true, Some(_) => false }
        } else {
            (match number { None => false, Some(p) => !p.is_null_logic() })
                && (match out { None => true, Some(_) => false })
        })]
        #[requires(match out { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[ensures(result@ >= 0)]
        #[ensures(match out { None => true, Some(b) => (*b)@.len() == 0 || result@ <= (*b)@.len() })]
        #[ensures((kind & CAL_RETURN_NUMBER) != 0u32 ==> result@ == 0 || result@ == 2)]
        unsafe fn GetCalendarInfoEx<P0: Param<PCWSTR>, P2: Param<PCWSTR>>(
            locale: P0, calendar: u32, reserved: P2,
            kind: u32, out: Option<&mut [u16]>, number: Option<*mut u32>
        ) -> i32;
    }
}
