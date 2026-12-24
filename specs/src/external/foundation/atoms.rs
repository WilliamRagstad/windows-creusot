win32_spec! {
    mod windows.Win32.System.DataExchange {
        /// Failure returns the local atom itself. Integer atoms are ignored.
        #[ensures(result@ == 0 || result == atom)]
        #[ensures(1 <= atom@ && atom@ <= 49151 ==> result@ == 0)]
        unsafe fn DeleteAtom(atom: u16) -> u16;

        /// The global API returns zero even if the operation failed.
        #[ensures(result@ == 0)]
        unsafe fn GlobalDeleteAtom(atom: u16) -> u16;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 2147483647)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ < (^out)@.len())]
        #[ensures(0 < result@ && 1 <= atom@ && atom@ <= 49151 ==> (^out)@[0]@ == 35)]
        unsafe fn GetAtomNameA(atom: u16, out: &mut [u8]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 2147483647)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ < (^out)@.len())]
        #[ensures(0 < result@ && 1 <= atom@ && atom@ <= 49151 ==> (^out)@[0]@ == 35)]
        unsafe fn GetAtomNameW(atom: u16, out: &mut [u16]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 2147483647)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ < (^out)@.len())]
        #[ensures(0 < result@ && 1 <= atom@ && atom@ <= 49151 ==> (^out)@[0]@ == 35)]
        unsafe fn GlobalGetAtomNameA(atom: u16, out: &mut [u8]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 2147483647)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ < (^out)@.len())]
        #[ensures(0 < result@ && 1 <= atom@ && atom@ <= 49151 ==> (^out)@[0]@ == 35)]
        unsafe fn GlobalGetAtomNameW(atom: u16, out: &mut [u16]) -> u32;
    }
}
