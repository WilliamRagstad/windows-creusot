win32_spec! {
    mod windows.Win32.Globalization {
        // A zero length is a sizing query. Otherwise the projected i32
        // count includes the terminator and cannot exceed the slice capacity.
        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match out { None => true, Some(b) => (*b)@.len() == 0 || result@ <= (*b)@.len() })]
        unsafe fn GetDateFormatA<P3: Param<PCSTR>>(
            locale: u32, flags: u32, time: Option<*const SYSTEMTIME>,
            format: P3, out: Option<&mut [u8]>
        ) -> i32;

        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match out { None => true, Some(b) => (*b)@.len() == 0 || result@ <= (*b)@.len() })]
        unsafe fn GetDateFormatW<P3: Param<PCWSTR>>(
            locale: u32, flags: u32, time: Option<*const SYSTEMTIME>,
            format: P3, out: Option<&mut [u16]>
        ) -> i32;

        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match out { None => true, Some(b) => (*b)@.len() == 0 || result@ <= (*b)@.len() })]
        unsafe fn GetDateFormatEx<P0: Param<PCWSTR>, P3: Param<PCWSTR>, P6: Param<PCWSTR>>(
            locale: P0, flags: ENUM_DATE_FORMATS_FLAGS, time: Option<*const SYSTEMTIME>,
            format: P3, out: Option<&mut [u16]>, calendar: P6
        ) -> i32;

        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match out { None => true, Some(b) => (*b)@.len() == 0 || result@ <= (*b)@.len() })]
        unsafe fn GetTimeFormatA<P3: Param<PCSTR>>(
            locale: u32, flags: u32, time: Option<*const SYSTEMTIME>,
            format: P3, out: Option<&mut [u8]>
        ) -> i32;

        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match out { None => true, Some(b) => (*b)@.len() == 0 || result@ <= (*b)@.len() })]
        unsafe fn GetTimeFormatW<P3: Param<PCWSTR>>(
            locale: u32, flags: u32, time: Option<*const SYSTEMTIME>,
            format: P3, out: Option<&mut [u16]>
        ) -> i32;

        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match out { None => true, Some(b) => (*b)@.len() == 0 || result@ <= (*b)@.len() })]
        unsafe fn GetTimeFormatEx<P0: Param<PCWSTR>, P3: Param<PCWSTR>>(
            locale: P0, flags: TIME_FORMAT_FLAGS, time: Option<*const SYSTEMTIME>,
            format: P3, out: Option<&mut [u16]>
        ) -> i32;

        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match out { None => true, Some(b) => (*b)@.len() == 0 || result@ <= (*b)@.len() })]
        unsafe fn GetDurationFormat<P4: Param<PCWSTR>>(
            locale: u32, flags: u32, time: Option<*const SYSTEMTIME>,
            ticks: u64, format: P4, out: Option<&mut [u16]>
        ) -> i32;

        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match out { None => true, Some(b) => (*b)@.len() == 0 || result@ <= (*b)@.len() })]
        unsafe fn GetDurationFormatEx<P0: Param<PCWSTR>, P4: Param<PCWSTR>>(
            locale: P0, flags: u32, time: Option<*const SYSTEMTIME>,
            ticks: u64, format: P4, out: Option<&mut [u16]>
        ) -> i32;
    }
}
