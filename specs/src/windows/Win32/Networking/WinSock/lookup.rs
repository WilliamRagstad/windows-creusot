win32_spec! {
    mod windows.Win32.Networking.WinSock {
        #[requires(!len.is_null_logic() && !providers.is_null_logic())]
        #[ensures(result@ >= SOCKET_ERROR@)]
        unsafe fn WSAEnumNameSpaceProvidersA(len: *mut u32, providers: *mut WSANAMESPACE_INFOA) -> i32;

        #[requires(filter == None && !len.is_null_logic())]
        #[ensures(result@ >= SOCKET_ERROR@)]
        unsafe fn WSAEnumProtocolsA(
            filter: Option<*const i32>, protocols: Option<*mut WSAPROTOCOL_INFOA>, len: *mut u32,
        ) -> i32;

        // Only query the host name. A successful answer is a terminated string.
        #[requires(!address.is_null_logic() && len.0@ > 0 && service == None)]
        #[requires(match node { None => false, Some(b) => 0 < (*b)@.len() && (*b)@.len() <= u32::MAX@ })]
        #[ensures(match node { None => false, Some(b) =>
            (^b)@.len() == (*b)@.len() &&
            (result@ == 0 ==> exists<i: Int> 0 <= i && i < (^b)@.len() && (^b)@[i]@ == 0) })]
        unsafe fn getnameinfo(
            address: *const SOCKADDR, len: socklen_t, node: Option<&mut [u8]>,
            service: Option<&mut [u8]>, flags: i32,
        ) -> i32;

        #[requires(!len.is_null_logic() && !providers.is_null_logic())]
        #[ensures(result@ >= SOCKET_ERROR@)]
        unsafe fn WSAEnumNameSpaceProvidersW(len: *mut u32, providers: *mut WSANAMESPACE_INFOW) -> i32;

        #[requires(filter == None && !len.is_null_logic())]
        #[ensures(result@ >= SOCKET_ERROR@)]
        unsafe fn WSAEnumProtocolsW(
            filter: Option<*const i32>, protocols: Option<*mut WSAPROTOCOL_INFOW>, len: *mut u32,
        ) -> i32;

        // Only query the host name. A successful answer is a terminated string.
        #[requires(!address.is_null_logic() && len.0@ > 0 && service == None)]
        #[requires(match node { None => false, Some(b) => 0 < (*b)@.len() && (*b)@.len() <= u32::MAX@ })]
        #[ensures(match node { None => false, Some(b) =>
            (^b)@.len() == (*b)@.len() &&
            (result@ == 0 ==> exists<i: Int> 0 <= i && i < (^b)@.len() && (^b)@[i]@ == 0) })]
        unsafe fn GetNameInfoW(
            address: *const SOCKADDR, len: socklen_t, node: Option<&mut [u16]>,
            service: Option<&mut [u16]>, flags: i32,
        ) -> i32;
    }
}
