win32_spec! {
    mod windows.Win32.Networking.WinSock {
        #[requires(family@ == AF_INET.0@ || family@ == AF_INET6.0@)]
        #[requires(!out.is_null_logic())]
        #[ensures(result@ == SOCKET_ERROR@ || result@ == 0 || result@ == 1)]
        unsafe fn inet_pton<P1: Param<PCSTR>>(
            family: i32, text: P1, out: *mut core::ffi::c_void,
        ) -> i32;

        #[requires(family@ == AF_INET.0@ || family@ == AF_INET6.0@)]
        #[requires(!address.is_null_logic() && 0 < (*text)@.len())]
        #[ensures((^text)@.len() == (*text)@.len())]
        #[ensures(!result.0.is_null_logic() ==>
            exists<i: Int> 0 < i && i < (^text)@.len() && (^text)@[i]@ == 0)]
        unsafe fn inet_ntop(
            family: i32, address: *const core::ffi::c_void, text: &mut [u8],
        ) -> PCSTR;

        #[requires(!address.is_null_logic() && len@ > 0 && info == None)]
        #[requires(!text.0.is_null_logic() && !capacity.is_null_logic())]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        unsafe fn WSAAddressToStringA(
            address: *const SOCKADDR, len: u32, info: Option<*const WSAPROTOCOL_INFOA>,
            text: PSTR, capacity: *mut u32,
        ) -> i32;

        #[requires((family@ == AF_INET.0@ || family@ == AF_INET6.0@) && info == None)]
        #[requires(!address.is_null_logic() && !len.is_null_logic())]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        unsafe fn WSAStringToAddressA<P0: Param<PCSTR>>(
            text: P0, family: i32, info: Option<*const WSAPROTOCOL_INFOA>,
            address: *mut SOCKADDR, len: *mut i32,
        ) -> i32;

        #[requires(family@ == AF_INET.0@ || family@ == AF_INET6.0@)]
        #[requires(!out.is_null_logic())]
        #[ensures(result@ == SOCKET_ERROR@ || result@ == 0 || result@ == 1)]
        unsafe fn InetPtonW<P1: Param<PCWSTR>>(
            family: i32, text: P1, out: *mut core::ffi::c_void,
        ) -> i32;

        #[requires(family@ == AF_INET.0@ || family@ == AF_INET6.0@)]
        #[requires(!address.is_null_logic() && 0 < (*text)@.len())]
        #[ensures((^text)@.len() == (*text)@.len())]
        #[ensures(!result.0.is_null_logic() ==>
            exists<i: Int> 0 < i && i < (^text)@.len() && (^text)@[i]@ == 0)]
        unsafe fn InetNtopW(
            family: i32, address: *const core::ffi::c_void, text: &mut [u16],
        ) -> PCWSTR;

        #[requires(!address.is_null_logic() && len@ > 0 && info == None)]
        #[requires(!text.0.is_null_logic() && !capacity.is_null_logic())]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        unsafe fn WSAAddressToStringW(
            address: *const SOCKADDR, len: u32, info: Option<*const WSAPROTOCOL_INFOW>,
            text: PWSTR, capacity: *mut u32,
        ) -> i32;

        #[requires((family@ == AF_INET.0@ || family@ == AF_INET6.0@) && info == None)]
        #[requires(!address.is_null_logic() && !len.is_null_logic())]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        unsafe fn WSAStringToAddressW<P0: Param<PCWSTR>>(
            text: P0, family: i32, info: Option<*const WSAPROTOCOL_INFOW>,
            address: *mut SOCKADDR, len: *mut i32,
        ) -> i32;
    }
}
