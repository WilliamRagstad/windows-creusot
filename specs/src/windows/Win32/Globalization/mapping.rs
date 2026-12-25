win32_spec! {
    mod windows.Win32.Globalization {
        // Only lower and upper case mapping. The caller supplies writable capacity.
        #[requires(flags == LCMAP_LOWERCASE || flags == LCMAP_UPPERCASE)]
        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(capacity@ >= 0)]
        #[requires(match dst { None => capacity@ == 0, Some(p) => !p.0.is_null_logic() })]
        #[ensures(result@ >= 0)]
        #[ensures(capacity@ > 0 ==> result@ <= capacity@)]
        unsafe fn LCMapStringA(
            locale: u32, flags: u32, src: &[u8], dst: Option<PSTR>, capacity: i32
        ) -> i32;

        #[requires(flags == LCMAP_LOWERCASE || flags == LCMAP_UPPERCASE)]
        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(capacity@ >= 0)]
        #[requires(match dst { None => capacity@ == 0, Some(p) => !p.0.is_null_logic() })]
        #[ensures(result@ >= 0)]
        #[ensures(capacity@ > 0 ==> result@ <= capacity@)]
        unsafe fn LCMapStringW(
            locale: u32, flags: u32, src: &[u16], dst: Option<PWSTR>, capacity: i32
        ) -> i32;

        #[requires(flags == LCMAP_LOWERCASE || flags == LCMAP_UPPERCASE)]
        #[requires(0 < src@.len() && src@.len() <= i32::MAX@)]
        #[requires(match dst { None => true, Some(b) => (*b)@.len() <= i32::MAX@ })]
        #[requires(version == None && reserved == None && sort.0@ == 0)]
        #[ensures(result@ >= 0)]
        #[ensures(match dst {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() && ((*b)@.len() == 0 || result@ <= (*b)@.len()),
        })]
        unsafe fn LCMapStringEx<P0: Param<PCWSTR>>(
            locale: P0, flags: u32, src: &[u16], dst: Option<&mut [u16]>,
            version: Option<*const NLSVERSIONINFO>, reserved: Option<*const core::ffi::c_void>,
            sort: LPARAM
        ) -> i32;
    }
}
