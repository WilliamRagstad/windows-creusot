win32_spec! {
    mod windows.Win32.Networking.WinSock {
        // Windows ignores the first parameter. A null timeout selects a blocking call.
        #[requires(read != None || write != None || except != None)]
        #[ensures(result@ >= SOCKET_ERROR@)]
        #[ensures(timeout == None ==> result@ != 0)]
        unsafe fn select(
            ignored: i32, read: Option<*mut FD_SET>, write: Option<*mut FD_SET>,
            except: Option<*mut FD_SET>, timeout: Option<*const TIMEVAL>,
        ) -> i32;

        #[requires(!fds.is_null_logic() && 0 < count@ && count@ <= i32::MAX@)]
        #[ensures(SOCKET_ERROR@ <= result@ && result@ <= count@)]
        #[ensures(timeout@ < 0 ==> result@ != 0)]
        unsafe fn WSAPoll(fds: *mut WSAPOLLFD, count: u32, timeout: i32) -> i32;

        // The array must contain live Winsock events. It cannot contain mutexes.
        #[requires(0 < events@.len() && events@.len() <= WSA_MAXIMUM_WAIT_EVENTS@)]
        #[requires(all ==> forall<i: Int, j: Int> 0 <= i && i < j && j < events@.len() ==>
            events@[i].0.addr_logic() != events@[j].0.addr_logic())]
        #[ensures(result.0@ < WSA_WAIT_EVENT_0.0@ + events@.len()
            || (alertable && result.0@ == WSA_WAIT_IO_COMPLETION.0@)
            || (timeout@ < WSA_INFINITE@ && result.0@ == WSA_WAIT_TIMEOUT@)
            || result.0@ == WSA_WAIT_FAILED@)]
        unsafe fn WSAWaitForMultipleEvents(
            events: &[HANDLE], all: bool, timeout: u32, alertable: bool,
        ) -> WAIT_EVENT;

        #[requires(!events.is_null_logic())]
        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn WSAEnumNetworkEvents(s: SOCKET, event: WSAEVENT, events: *mut WSANETWORKEVENTS) -> i32;

        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        #[ensures(s.0 == INVALID_SOCKET.0 ==> result@ == SOCKET_ERROR@)]
        unsafe fn WSAAsyncSelect(s: SOCKET, window: HWND, message: u32, mask: i32) -> i32;

        #[ensures(result@ == 0 || result@ == SOCKET_ERROR@)]
        unsafe fn WSACancelAsyncRequest(task: HANDLE) -> i32;
    }
}
