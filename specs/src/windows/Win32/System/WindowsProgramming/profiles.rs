win32_spec! {
    mod windows.Win32.System.WindowsProgramming {
        #[requires(match out { None => false, Some(b) => 2 <= (*b)@.len() && (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => false,
            Some(b) => (^b)@.len() == (*b)@.len() && result@ < (^b)@.len(),
        })]
        unsafe fn GetProfileSectionA<P0: Param<PCSTR>>(
            application: P0, out: Option<&mut [u8]>,
        ) -> u32;

        #[requires(match out { None => false, Some(b) => 2 <= (*b)@.len() && (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => false,
            Some(b) => (^b)@.len() == (*b)@.len() && result@ < (^b)@.len(),
        })]
        unsafe fn GetProfileSectionW<P0: Param<PCWSTR>>(
            application: P0, out: Option<&mut [u16]>,
        ) -> u32;

        #[requires(match out { None => false, Some(b) => 2 <= (*b)@.len() && (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => false,
            Some(b) => (^b)@.len() == (*b)@.len() && result@ < (^b)@.len(),
        })]
        unsafe fn GetPrivateProfileSectionA<P0: Param<PCSTR>, P3: Param<PCSTR>>(
            application: P0, out: Option<&mut [u8]>, file: P3,
        ) -> u32;

        #[requires(match out { None => false, Some(b) => 2 <= (*b)@.len() && (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => false,
            Some(b) => (^b)@.len() == (*b)@.len() && result@ < (^b)@.len(),
        })]
        unsafe fn GetPrivateProfileSectionW<P0: Param<PCWSTR>, P3: Param<PCWSTR>>(
            application: P0, out: Option<&mut [u16]>, file: P3,
        ) -> u32;

        #[requires(match out { None => false, Some(b) => 2 <= (*b)@.len() && (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => false,
            Some(b) => (^b)@.len() == (*b)@.len() && result@ < (^b)@.len(),
        })]
        unsafe fn GetPrivateProfileSectionNamesA<P2: Param<PCSTR>>(
            out: Option<&mut [u8]>, file: P2,
        ) -> u32;

        #[requires(match out { None => false, Some(b) => 2 <= (*b)@.len() && (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => false,
            Some(b) => (^b)@.len() == (*b)@.len() && result@ < (^b)@.len(),
        })]
        unsafe fn GetPrivateProfileSectionNamesW<P2: Param<PCWSTR>>(
            out: Option<&mut [u16]>, file: P2,
        ) -> u32;

        #[requires(match out { None => false, Some(b) => 2 <= (*b)@.len() && (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => false,
            Some(b) => (^b)@.len() == (*b)@.len() && result@ < (^b)@.len(),
        })]
        unsafe fn GetProfileStringA<P0: Param<PCSTR>, P1: Param<PCSTR>, P2: Param<PCSTR>>(
            application: P0, key: P1, fallback: P2, out: Option<&mut [u8]>,
        ) -> u32;

        #[requires(match out { None => false, Some(b) => 2 <= (*b)@.len() && (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => false,
            Some(b) => (^b)@.len() == (*b)@.len() && result@ < (^b)@.len(),
        })]
        unsafe fn GetProfileStringW<P0: Param<PCWSTR>, P1: Param<PCWSTR>, P2: Param<PCWSTR>>(
            application: P0, key: P1, fallback: P2, out: Option<&mut [u16]>,
        ) -> u32;

        #[requires(match out { None => false, Some(b) => 2 <= (*b)@.len() && (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => false,
            Some(b) => (^b)@.len() == (*b)@.len() && result@ < (^b)@.len(),
        })]
        unsafe fn GetPrivateProfileStringA<P0: Param<PCSTR>, P1: Param<PCSTR>, P2: Param<PCSTR>, P5: Param<PCSTR>>(
            application: P0, key: P1, fallback: P2, out: Option<&mut [u8]>, file: P5,
        ) -> u32;

        #[requires(match out { None => false, Some(b) => 2 <= (*b)@.len() && (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => false,
            Some(b) => (^b)@.len() == (*b)@.len() && result@ < (^b)@.len(),
        })]
        unsafe fn GetPrivateProfileStringW<P0: Param<PCWSTR>, P1: Param<PCWSTR>, P2: Param<PCWSTR>, P5: Param<PCWSTR>>(
            application: P0, key: P1, fallback: P2, out: Option<&mut [u16]>, file: P5,
        ) -> u32;
    }
}
