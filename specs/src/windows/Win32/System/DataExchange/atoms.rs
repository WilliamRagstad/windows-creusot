win32_spec! {
    mod windows.Win32.System.DataExchange {
        /// Failure returns the local atom itself. Integer atoms are ignored.
        #[ensures(result@ == 0 || result == atom)]
        #[ensures(1 <= atom@ && atom@ < MAXINTATOM@ ==> result@ == 0)]
        unsafe fn DeleteAtom(atom: u16) -> u16;

        /// The global API returns zero even if the operation failed.
        #[ensures(result@ == 0)]
        unsafe fn GlobalDeleteAtom(atom: u16) -> u16;

        // Integer atom names begin with the number sign (U+0023, decimal 35) in both APIs.
        #[requires(0 < (*out)@.len() && (*out)@.len() <= i32::MAX@)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ < (^out)@.len())]
        #[ensures(0 < result@ && 1 <= atom@ && atom@ < MAXINTATOM@ ==> (^out)@[0]@ == 35)]
        unsafe fn GetAtomNameA(atom: u16, out: &mut [u8]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= i32::MAX@)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ < (^out)@.len())]
        #[ensures(0 < result@ && 1 <= atom@ && atom@ < MAXINTATOM@ ==> (^out)@[0]@ == 35)]
        unsafe fn GetAtomNameW(atom: u16, out: &mut [u16]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= i32::MAX@)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ < (^out)@.len())]
        #[ensures(0 < result@ && 1 <= atom@ && atom@ < MAXINTATOM@ ==> (^out)@[0]@ == 35)]
        unsafe fn GlobalGetAtomNameA(atom: u16, out: &mut [u8]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= i32::MAX@)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ < (^out)@.len())]
        #[ensures(0 < result@ && 1 <= atom@ && atom@ < MAXINTATOM@ ==> (^out)@[0]@ == 35)]
        unsafe fn GlobalGetAtomNameW(atom: u16, out: &mut [u16]) -> u32;
    }
}
