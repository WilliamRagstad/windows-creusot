win32_spec! {
    mod windows.Win32.NetworkManagement.IpHelper {
        #[requires(!out.is_null_logic())]
        #[ensures(result.0 == NO_ERROR.0 || result.0 == ERROR_INVALID_PARAMETER.0)]
        #[ensures(prefix@ > u32::BITS@ ==> result.0 == ERROR_INVALID_PARAMETER.0)]
        unsafe fn ConvertLengthToIpv4Mask(prefix: u32, out: *mut u32) -> WIN32_ERROR;

        #[requires(!out.is_null_logic())]
        #[ensures(result.0 == NO_ERROR.0 || result.0 == ERROR_INVALID_PARAMETER.0)]
        unsafe fn ConvertIpv4MaskToLength(mask: u32, out: *mut u8) -> WIN32_ERROR;

        #[ensures(!result.0.is_null_logic() ==>
            exists<i: Int> 0 < i && i < (*name)@.len() && (^name)@[i]@ == 0)]
        unsafe fn if_indextoname(index: u32, name: &mut [u8; 256]) -> PSTR;

        #[requires(!luid.is_null_logic() && 0 < (*alias)@.len())]
        #[ensures((^alias)@.len() == (*alias)@.len())]
        #[ensures(result.0 == NO_ERROR.0 ==>
            exists<i: Int> 0 <= i && i < (^alias)@.len() && (^alias)@[i]@ == 0)]
        unsafe fn ConvertInterfaceLuidToAlias(luid: *const NET_LUID_LH, alias: &mut [u16]) -> WIN32_ERROR;

        #[requires(!luid.is_null_logic() && 0 < (*name)@.len())]
        #[ensures((^name)@.len() == (*name)@.len())]
        #[ensures(result.0 == NO_ERROR.0 ==>
            exists<i: Int> 0 <= i && i < (^name)@.len() && (^name)@[i]@ == 0)]
        unsafe fn ConvertInterfaceLuidToNameA(luid: *const NET_LUID_LH, name: &mut [u8]) -> WIN32_ERROR;

        #[requires(!luid.is_null_logic() && 0 < (*name)@.len())]
        #[ensures((^name)@.len() == (*name)@.len())]
        #[ensures(result.0 == NO_ERROR.0 ==>
            exists<i: Int> 0 <= i && i < (^name)@.len() && (^name)@[i]@ == 0)]
        unsafe fn ConvertInterfaceLuidToNameW(luid: *const NET_LUID_LH, name: &mut [u16]) -> WIN32_ERROR;
    }
}
