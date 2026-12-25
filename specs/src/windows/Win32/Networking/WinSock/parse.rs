win32_spec! {
    mod windows.Win32.Networking.WinSock {
        // STATUS_SUCCESS or STATUS_INVALID_PARAMETER. The simple parsers can
        // accept a prefix, so success does not imply full consumption.
        #[requires(!end.is_null_logic() && !address.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlEthernetStringToAddressA<P0: Param<PCSTR>>(
            text: P0, end: *mut PCSTR, address: *mut DL_EUI48,
        ) -> i32;

        #[requires(strict@ <= 1 && !end.is_null_logic() && !address.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlIpv4StringToAddressA<P0: Param<PCSTR>>(
            text: P0, strict: u8, end: *mut PCSTR, address: *mut IN_ADDR,
        ) -> i32;

        #[requires(strict@ <= 1 && !address.is_null_logic() && !port.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlIpv4StringToAddressExA<P0: Param<PCSTR>>(
            text: P0, strict: u8, address: *mut IN_ADDR, port: *mut u16,
        ) -> i32;

        #[requires(!end.is_null_logic() && !address.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlIpv6StringToAddressA<P0: Param<PCSTR>>(
            text: P0, end: *mut PCSTR, address: *mut IN6_ADDR,
        ) -> i32;

        #[requires(!address.is_null_logic() && !scope.is_null_logic() && !port.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlIpv6StringToAddressExA<P0: Param<PCSTR>>(
            text: P0, address: *mut IN6_ADDR, scope: *mut u32, port: *mut u16,
        ) -> i32;

        #[requires(!end.is_null_logic() && !address.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlEthernetStringToAddressW<P0: Param<PCWSTR>>(
            text: P0, end: *mut PCWSTR, address: *mut DL_EUI48,
        ) -> i32;

        #[requires(strict@ <= 1 && !end.is_null_logic() && !address.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlIpv4StringToAddressW<P0: Param<PCWSTR>>(
            text: P0, strict: u8, end: *mut PCWSTR, address: *mut IN_ADDR,
        ) -> i32;

        #[requires(strict@ <= 1 && !address.is_null_logic() && !port.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlIpv4StringToAddressExW<P0: Param<PCWSTR>>(
            text: P0, strict: u8, address: *mut IN_ADDR, port: *mut u16,
        ) -> i32;

        #[requires(!end.is_null_logic() && !address.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlIpv6StringToAddressW<P0: Param<PCWSTR>>(
            text: P0, end: *mut PCWSTR, address: *mut IN6_ADDR,
        ) -> i32;

        #[requires(!address.is_null_logic() && !scope.is_null_logic() && !port.is_null_logic())]
        #[ensures(result@ == STATUS_SUCCESS.0@ || result@ == STATUS_INVALID_PARAMETER.0@)]
        unsafe fn RtlIpv6StringToAddressExW<P0: Param<PCWSTR>>(
            text: P0, address: *mut IN6_ADDR, scope: *mut u32, port: *mut u16,
        ) -> i32;
    }
}
