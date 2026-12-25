win32_spec! {
    mod windows.Win32.Networking.WinSock {
        #[requires(buf@.len() <= 2147483647)]
        #[requires(!address.is_null_logic() && len@ > 0)]
        #[ensures(-1 <= result@ && result@ <= buf@.len())]
        unsafe fn sendto(s: SOCKET, buf: &[u8], flags: i32, address: *const SOCKADDR, len: i32) -> i32;

        // Suppress peer-address output. The binding narrows slice lengths to int.
        #[requires((*buf)@.len() <= 2147483647)]
        #[requires(address == None && len == None)]
        #[ensures(-1 <= result@ && result@ <= (*buf)@.len())]
        #[ensures((^buf)@.len() == (*buf)@.len())]
        unsafe fn recvfrom(
            s: SOCKET, buf: &mut [u8], flags: i32, address: Option<*mut SOCKADDR>,
            len: Option<*mut i32>,
        ) -> i32;

        #[requires((*buf)@.len() <= 2147483647 && !flags.is_null_logic())]
        #[ensures(-1 <= result@ && result@ <= (*buf)@.len())]
        #[ensures((^buf)@.len() == (*buf)@.len())]
        unsafe fn WSARecvEx(s: SOCKET, buf: &mut [u8], flags: *mut i32) -> i32;

        #[requires(data == None)]
        #[ensures(result@ == 0 || result@ == -1)]
        unsafe fn WSASendDisconnect(s: SOCKET, data: Option<*const WSABUF>) -> i32;

        #[requires(data == None)]
        #[ensures(result@ == 0 || result@ == -1)]
        unsafe fn WSARecvDisconnect(s: SOCKET, data: Option<*const WSABUF>) -> i32;

        // Provider byte order is socket-dependent. No assertion about pointed-to bytes.
        #[requires(!output.is_null_logic())]
        #[ensures(result@ == 0 || result@ == -1)]
        unsafe fn WSAHtonl(s: SOCKET, value: u32, output: *mut u32) -> i32;

        #[requires(!output.is_null_logic())]
        #[ensures(result@ == 0 || result@ == -1)]
        unsafe fn WSAHtons(s: SOCKET, value: u16, output: *mut u16) -> i32;

        #[requires(!output.is_null_logic())]
        #[ensures(result@ == 0 || result@ == -1)]
        unsafe fn WSANtohl(s: SOCKET, value: u32, output: *mut u32) -> i32;

        #[requires(!output.is_null_logic())]
        #[ensures(result@ == 0 || result@ == -1)]
        unsafe fn WSANtohs(s: SOCKET, value: u16, output: *mut u16) -> i32;
    }
}
