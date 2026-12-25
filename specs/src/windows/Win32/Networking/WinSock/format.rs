win32_spec! {
    mod windows.Win32.Networking.WinSock {
        #[requires(!address.is_null_logic())]
        #[ensures(exists<i: Int> 0 < i && i < (*text)@.len() && (^text)@[i]@ == 0)]
        unsafe fn RtlEthernetAddressToStringA(address: *const DL_EUI48, text: &mut [u8; 18]) -> PSTR;

        #[requires(!address.is_null_logic())]
        #[ensures(exists<i: Int> 0 < i && i < (*text)@.len() && (^text)@[i]@ == 0)]
        unsafe fn RtlIpv4AddressToStringA(address: *const IN_ADDR, text: &mut [u8; 16]) -> PSTR;

        #[requires(!address.is_null_logic())]
        #[ensures(exists<i: Int> 0 < i && i < (*text)@.len() && (^text)@[i]@ == 0)]
        unsafe fn RtlIpv6AddressToStringA(address: *const IN6_ADDR, text: &mut [u8; 46]) -> PSTR;

        #[requires(!address.is_null_logic() && !text.0.is_null_logic() && !len.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlIpv4AddressToStringExA(
            address: *const IN_ADDR, port: u16, text: PSTR, len: *mut u32,
        ) -> i32;

        #[requires(!address.is_null_logic() && !text.0.is_null_logic() && !len.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlIpv6AddressToStringExA(
            address: *const IN6_ADDR, scope: u32, port: u16, text: PSTR, len: *mut u32,
        ) -> i32;

        #[requires(!address.is_null_logic())]
        #[ensures(exists<i: Int> 0 < i && i < (*text)@.len() && (^text)@[i]@ == 0)]
        unsafe fn RtlEthernetAddressToStringW(address: *const DL_EUI48, text: &mut [u16; 18]) -> PWSTR;

        #[requires(!address.is_null_logic())]
        #[ensures(exists<i: Int> 0 < i && i < (*text)@.len() && (^text)@[i]@ == 0)]
        unsafe fn RtlIpv4AddressToStringW(address: *const IN_ADDR, text: &mut [u16; 16]) -> PWSTR;

        #[requires(!address.is_null_logic())]
        #[ensures(exists<i: Int> 0 < i && i < (*text)@.len() && (^text)@[i]@ == 0)]
        unsafe fn RtlIpv6AddressToStringW(address: *const IN6_ADDR, text: &mut [u16; 46]) -> PWSTR;

        #[requires(!address.is_null_logic() && !text.0.is_null_logic() && !len.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlIpv4AddressToStringExW(
            address: *const IN_ADDR, port: u16, text: PWSTR, len: *mut u32,
        ) -> i32;

        #[requires(!address.is_null_logic() && !text.0.is_null_logic() && !len.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlIpv6AddressToStringExW(
            address: *const IN6_ADDR, scope: u32, port: u16, text: PWSTR, len: *mut u32,
        ) -> i32;
    }
}
