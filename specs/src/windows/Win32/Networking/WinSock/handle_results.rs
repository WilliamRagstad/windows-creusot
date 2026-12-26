win32_spec! {
    mod windows.Win32.Networking.WinSock {
        #[requires(addr == None || match addrlen { Some(p) => !p.is_null_logic(), None => false })]
        #[ensures(match result { Ok(h) => !(h.0 == usize::MAX), Err(_) => true })]
        #[ensures(s.0 == usize::MAX ==> match result { Ok(_) => false, Err(_) => true })]
        unsafe fn WSAAccept(
            s: SOCKET,
            addr: Option<*mut SOCKADDR>,
            addrlen: Option<*mut i32>,
            lpfncondition: LPCONDITIONPROC,
            dwcallbackdata: Option<usize>,
        ) -> windows::core::Result<SOCKET>;

        // All six WSAAsyncGet calls retain the output buffer beyond return.
        // Reserve it through terminal evidence as in models::win32_lease.
        #[requires(!hwnd.0.is_null_logic())]
        #[requires(0 < (*buf)@.len() && (*buf)@.len() <= i32::MAX@)]
        #[requires(addr@.len() == 4 && kind@ == 2)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        #[ensures((^buf)@.len() == (*buf)@.len())]
        unsafe fn WSAAsyncGetHostByAddr(
            hwnd: Foundation::HWND,
            wmsg: u32,
            addr: &[u8],
            kind: i32,
            buf: &mut [u8],
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!hwnd.0.is_null_logic())]
        #[requires(0 < (*buf)@.len() && (*buf)@.len() <= i32::MAX@)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        #[ensures((^buf)@.len() == (*buf)@.len())]
        unsafe fn WSAAsyncGetHostByName<P2: windows::core::Param<windows::core::PCSTR>>(
            hwnd: Foundation::HWND,
            wmsg: u32,
            name: P2,
            buf: &mut [u8],
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!hwnd.0.is_null_logic())]
        #[requires(0 < (*buf)@.len() && (*buf)@.len() <= i32::MAX@)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        #[ensures((^buf)@.len() == (*buf)@.len())]
        unsafe fn WSAAsyncGetProtoByName<P2: windows::core::Param<windows::core::PCSTR>>(
            hwnd: Foundation::HWND,
            wmsg: u32,
            name: P2,
            buf: &mut [u8],
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!hwnd.0.is_null_logic())]
        #[requires(0 < (*buf)@.len() && (*buf)@.len() <= i32::MAX@)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        #[ensures((^buf)@.len() == (*buf)@.len())]
        unsafe fn WSAAsyncGetProtoByNumber(
            hwnd: Foundation::HWND,
            wmsg: u32,
            number: i32,
            buf: &mut [u8],
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!hwnd.0.is_null_logic())]
        #[requires(0 < (*buf)@.len() && (*buf)@.len() <= i32::MAX@)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        #[ensures((^buf)@.len() == (*buf)@.len())]
        unsafe fn WSAAsyncGetServByName<
            P2: windows::core::Param<windows::core::PCSTR>,
            P3: windows::core::Param<windows::core::PCSTR>,
        >(
            hwnd: Foundation::HWND,
            wmsg: u32,
            name: P2,
            proto: P3,
            buf: &mut [u8],
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!hwnd.0.is_null_logic())]
        #[requires(0 < (*buf)@.len() && (*buf)@.len() <= i32::MAX@)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        #[ensures((^buf)@.len() == (*buf)@.len())]
        unsafe fn WSAAsyncGetServByPort<P3: windows::core::Param<windows::core::PCSTR>>(
            hwnd: Foundation::HWND,
            wmsg: u32,
            port: i32,
            proto: P3,
            buf: &mut [u8],
        ) -> windows::core::Result<Foundation::HANDLE>;
    }
}
