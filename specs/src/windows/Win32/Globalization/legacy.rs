win32_spec! {
    mod windows.Win32.Globalization {
        // An error can leave the destination unterminated.
        #[requires(0 < (*dst)@.len() && (*dst)@.len() <= 2147483647)]
        #[ensures((^dst)@.len() == (*dst)@.len())]
        #[ensures(!result.0.is_null_logic() ==>
            exists<i: Int> 0 <= i && i < (^dst)@.len() && (^dst)@[i]@ == 0)]
        unsafe fn lstrcpynA<P1: Param<PCSTR>>(dst: &mut [u8], src: P1) -> PSTR;

        #[requires(0 < (*dst)@.len() && (*dst)@.len() <= 2147483647)]
        #[ensures((^dst)@.len() == (*dst)@.len())]
        #[ensures(!result.0.is_null_logic() ==>
            exists<i: Int> 0 <= i && i < (^dst)@.len() && (^dst)@[i]@ == 0)]
        unsafe fn lstrcpynW<P1: Param<PCWSTR>>(dst: &mut [u16], src: P1) -> PWSTR;
    }
}
