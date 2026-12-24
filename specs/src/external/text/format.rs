win32_spec! {
    mod windows.Win32.Globalization {
        #[requires(format == None)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && 0 < (*b)@.len() ==>
                    result@ <= (*b)@.len() && (^b)@[result@ - 1]@ == 0),
        })]
        unsafe fn GetCurrencyFormatA<P2: Param<PCSTR>>(
            locale: u32, flags: u32, value: P2, format: Option<*const CURRENCYFMTA>,
            dst: Option<&mut [u8]>
        ) -> i32;

        #[requires(format == None)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && 0 < (*b)@.len() ==>
                    result@ <= (*b)@.len() && (^b)@[result@ - 1]@ == 0),
        })]
        unsafe fn GetCurrencyFormatW<P2: Param<PCWSTR>>(
            locale: u32, flags: u32, value: P2, format: Option<*const CURRENCYFMTW>,
            dst: Option<&mut [u16]>
        ) -> i32;

        #[requires(format == None)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && 0 < (*b)@.len() ==>
                    result@ <= (*b)@.len() && (^b)@[result@ - 1]@ == 0),
        })]
        unsafe fn GetCurrencyFormatEx<P0: Param<PCWSTR>, P2: Param<PCWSTR>>(
            locale: P0, flags: u32, value: P2, format: Option<*const CURRENCYFMTW>,
            dst: Option<&mut [u16]>
        ) -> i32;

        #[requires(format == None)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && 0 < (*b)@.len() ==>
                    result@ <= (*b)@.len() && (^b)@[result@ - 1]@ == 0),
        })]
        unsafe fn GetNumberFormatA<P2: Param<PCSTR>>(
            locale: u32, flags: u32, value: P2, format: Option<*const NUMBERFMTA>,
            dst: Option<&mut [u8]>
        ) -> i32;

        #[requires(format == None)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && 0 < (*b)@.len() ==>
                    result@ <= (*b)@.len() && (^b)@[result@ - 1]@ == 0),
        })]
        unsafe fn GetNumberFormatW<P2: Param<PCWSTR>>(
            locale: u32, flags: u32, value: P2, format: Option<*const NUMBERFMTW>,
            dst: Option<&mut [u16]>
        ) -> i32;

        #[requires(format == None)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= 2147483647 })]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && 0 < (*b)@.len() ==>
                    result@ <= (*b)@.len() && (^b)@[result@ - 1]@ == 0),
        })]
        unsafe fn GetNumberFormatEx<P0: Param<PCWSTR>, P2: Param<PCWSTR>>(
            locale: P0, flags: u32, value: P2, format: Option<*const NUMBERFMTW>,
            dst: Option<&mut [u16]>
        ) -> i32;
    }
}
