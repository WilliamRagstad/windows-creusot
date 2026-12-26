win32_spec! {
    mod windows.Win32.System.AddressBook {
        // MAPI treats FILETIME as a pair of words of an unsigned 64-bit integer.
        // Add one modulus before subtraction so the dividend stays nonnegative.
        #[ensures(result.dwLowDateTime@ + result.dwHighDateTime@ * 4294967296 ==
            (x.dwLowDateTime@ + x.dwHighDateTime@ * 4294967296
                + y.dwLowDateTime@ + y.dwHighDateTime@ * 4294967296) % (u64::MAX@ + 1))]
        unsafe fn FtAddFt(x: FILETIME, y: FILETIME) -> FILETIME;

        #[ensures(result.dwLowDateTime@ + result.dwHighDateTime@ * 4294967296 ==
            (u64::MAX@ + 1 + x.dwLowDateTime@ + x.dwHighDateTime@ * 4294967296
                - y.dwLowDateTime@ - y.dwHighDateTime@ * 4294967296) % (u64::MAX@ + 1))]
        unsafe fn FtSubFt(x: FILETIME, y: FILETIME) -> FILETIME;

        #[ensures(result.dwLowDateTime@ + result.dwHighDateTime@ * 4294967296 ==
            (u64::MAX@ + 1 - x.dwLowDateTime@ - x.dwHighDateTime@ * 4294967296) % (u64::MAX@ + 1))]
        unsafe fn FtNegFt(x: FILETIME) -> FILETIME;

        #[ensures(result.dwLowDateTime@ + result.dwHighDateTime@ * 4294967296 ==
            (x@ * (y.dwLowDateTime@ + y.dwHighDateTime@ * 4294967296)) % (u64::MAX@ + 1))]
        unsafe fn FtMulDw(x: u32, y: FILETIME) -> FILETIME;

        #[ensures(result.dwLowDateTime@ + result.dwHighDateTime@ * 4294967296 == x@ * y@)]
        unsafe fn FtMulDwDw(x: u32, y: u32) -> FILETIME;
    }
}
