win32_spec! {
    mod windows.Win32.Networking.WinSock {
        /// The binding maps INVALID_SOCKET to Err. Zero is not excluded.
        #[ensures(match result { Ok(s) => s.0 != INVALID_SOCKET.0, Err(_) => true })]
        unsafe fn socket(family: i32, kind: WINSOCK_SOCKET_TYPE, protocol: i32) -> WinResult<SOCKET>;

        // Restrict both overloads to no caller-provided protocol descriptor.
        #[requires(info == None)]
        #[ensures(match result { Ok(s) => s.0 != INVALID_SOCKET.0, Err(_) => true })]
        unsafe fn WSASocketA(
            family: i32, kind: i32, protocol: i32, info: Option<*const WSAPROTOCOL_INFOA>,
            group: u32, flags: u32,
        ) -> WinResult<SOCKET>;

        #[requires(info == None)]
        #[ensures(match result { Ok(s) => s.0 != INVALID_SOCKET.0, Err(_) => true })]
        unsafe fn WSASocketW(
            family: i32, kind: i32, protocol: i32, info: Option<*const WSAPROTOCOL_INFOW>,
            group: u32, flags: u32,
        ) -> WinResult<SOCKET>;

        #[ensures(match result { Ok(event) => event.0 != WSA_INVALID_EVENT.0, Err(_) => true })]
        unsafe fn WSACreateEvent() -> WinResult<WSAEVENT>;

        /// A successful call can transfer fewer bytes than requested.
        #[requires(buf@.len() <= i32::MAX@)]
        #[ensures(SOCKET_ERROR@ <= result@ && result@ <= buf@.len())]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn send(s: SOCKET, buf: &[u8], flags: SEND_RECV_FLAGS) -> i32;

        #[requires((*buf)@.len() <= i32::MAX@)]
        #[ensures(SOCKET_ERROR@ <= result@ && result@ <= (*buf)@.len())]
        #[ensures((^buf)@.len() == (*buf)@.len())]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        #[ensures((flags.0 & MSG_WAITALL.0) != 0i32 && (flags.0 & (MSG_PEEK.0 | MSG_OOB.0)) != 0i32
            ==> result@ == SOCKET_ERROR@)]
        unsafe fn recv(s: SOCKET, buf: &mut [u8], flags: SEND_RECV_FLAGS) -> i32;

        /// The terminator is guaranteed only on success.
        #[requires(0 < (*name)@.len() && (*name)@.len() <= i32::MAX@)]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures((^name)@.len() == (*name)@.len())]
        #[ensures(result@ == 0 ==> exists<i: Int> 0 <= i && i < (^name)@.len() && (^name)@[i]@ == 0)]
        unsafe fn gethostname(name: &mut [u8]) -> i32;

        #[requires(0 < (*name)@.len() && (*name)@.len() <= i32::MAX@)]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures((^name)@.len() == (*name)@.len())]
        #[ensures(result@ == 0 ==> exists<i: Int> 0 <= i && i < (^name)@.len() && (^name)@[i]@ == 0)]
        unsafe fn GetHostNameW(name: &mut [u16]) -> i32;

        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn listen(s: SOCKET, backlog: i32) -> i32;

        #[requires(SD_RECEIVE.0@ <= how.0@ && how.0@ <= SD_BOTH.0@)]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn shutdown(s: SOCKET, how: WINSOCK_SHUTDOWN_HOW) -> i32;

        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn closesocket(s: SOCKET) -> i32;

        /// The caller still supplies a valid representation for the selected option.
        #[requires((match value { None => 0, Some(bytes) => bytes@.len() }) <= i32::MAX@)]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        // SO_OPENTYPE can operate on thread state without a socket.
        #[ensures(s.0 == INVALID_SOCKET.0 && !(level == SOL_SOCKET && option == SO_OPENTYPE)
            ==> result@ == SOCKET_ERROR@)]
        unsafe fn setsockopt(s: SOCKET, level: i32, option: i32, value: Option<&[u8]>) -> i32;

        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn WSAEventSelect(s: SOCKET, event: Option<WSAEVENT>, mask: i32) -> i32;

        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        unsafe fn WSACleanup() -> i32;
    }
}
