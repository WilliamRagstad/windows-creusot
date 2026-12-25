win32_spec! {
    mod windows.Win32.Networking.WinSock {
        // WSAStartup returns errors directly. Never infer the negotiated version.
        #[requires(!data.is_null_logic())]
        #[ensures(result@ == 0 || result@ == WSAEFAULT.0@ || result@ == WSAEINPROGRESS.0@
            || result@ == WSAEPROCLIM.0@ || result@ == WSASYSNOTREADY.0@
            || result@ == WSAVERNOTSUPPORTED.0@)]
        unsafe fn WSAStartup(version: u16, data: *mut WSADATA) -> i32;

        #[requires(!address.is_null_logic() && len@ > 0)]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn bind(s: SOCKET, address: *const SOCKADDR, len: i32) -> i32;

        #[requires(!address.is_null_logic() && len@ > 0)]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn connect(s: SOCKET, address: *const SOCKADDR, len: i32) -> i32;

        // Only the simple form without auxiliary data or quality-of-service arguments.
        #[requires(!address.is_null_logic() && len@ > 0)]
        #[requires(caller == None && callee == None && sqos == None && gqos == None)]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn WSAConnect(
            s: SOCKET, address: *const SOCKADDR, len: i32, caller: Option<*const WSABUF>,
            callee: Option<*mut WSABUF>, sqos: Option<*const QOS>, gqos: Option<*const QOS>,
        ) -> i32;

        #[requires(address == None && len == None)]
        #[ensures(match result { Ok(peer) => peer.0 != INVALID_SOCKET.0, Err(_) => true })]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> match result { Err(_) => true, Ok(_) => false })]
        unsafe fn accept(s: SOCKET, address: Option<*mut SOCKADDR>, len: Option<*mut i32>)
            -> WinResult<SOCKET>;

        #[requires(!address.is_null_logic() && len@ > 0)]
        #[requires(caller == None && callee == None && sqos == None && gqos == None)]
        #[ensures(match result { Ok(leaf) => leaf.0 != INVALID_SOCKET.0, Err(_) => true })]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> match result { Err(_) => true, Ok(_) => false })]
        unsafe fn WSAJoinLeaf(
            s: SOCKET, address: *const SOCKADDR, len: i32, caller: Option<*const WSABUF>,
            callee: Option<*mut WSABUF>, sqos: Option<*const QOS>, gqos: Option<*const QOS>,
            flags: u32,
        ) -> WinResult<SOCKET>;

        #[requires(!address.is_null_logic() && !len.is_null_logic())]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn getpeername(s: SOCKET, address: *mut SOCKADDR, len: *mut i32) -> i32;

        #[requires(!address.is_null_logic() && !len.is_null_logic())]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn getsockname(s: SOCKET, address: *mut SOCKADDR, len: *mut i32) -> i32;

        #[requires(!value.0.is_null_logic() && !len.is_null_logic())]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        // SO_OPENTYPE can operate on thread state without a socket.
        #[ensures(s.0 == INVALID_SOCKET.0 && !(level == SOL_SOCKET && option == SO_OPENTYPE)
            ==> result@ == SOCKET_ERROR@)]
        unsafe fn getsockopt(s: SOCKET, level: i32, option: i32, value: PSTR, len: *mut i32) -> i32;

        #[requires(!arg.is_null_logic())]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn ioctlsocket(s: SOCKET, command: i32, arg: *mut u32) -> i32;

        #[requires(!info.is_null_logic())]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn WSADuplicateSocketA(s: SOCKET, pid: u32, info: *mut WSAPROTOCOL_INFOA) -> i32;

        #[requires(!info.is_null_logic())]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn WSADuplicateSocketW(s: SOCKET, pid: u32, info: *mut WSAPROTOCOL_INFOW) -> i32;
    }
}
