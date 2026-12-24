win32_spec! {
    mod windows.Win32.Networking.WinSock {
        // Windows ignores the first parameter. A null timeout selects a blocking call.
        #[requires(read != None || write != None || except != None)]
        #[ensures(result@ >= -1)]
        #[ensures(timeout == None ==> result@ != 0)]
        unsafe fn select(
            ignored: i32, read: Option<*mut FD_SET>, write: Option<*mut FD_SET>,
            except: Option<*mut FD_SET>, timeout: Option<*const TIMEVAL>,
        ) -> i32;

        #[requires(!fds.is_null_logic() && 0 < count@ && count@ <= 2147483647)]
        #[ensures(-1 <= result@ && result@ <= count@)]
        unsafe fn WSAPoll(fds: *mut WSAPOLLFD, count: u32, timeout: i32) -> i32;

        // The array must contain live Winsock events. It cannot contain mutexes.
        #[requires(0 < events@.len() && events@.len() <= 64)]
        #[ensures(result.0@ < events@.len() || (alertable && result.0@ == 192)
            || (timeout@ < 4294967295 && result.0@ == 258) || result.0@ == 4294967295)]
        unsafe fn WSAWaitForMultipleEvents(
            events: &[HANDLE], all: bool, timeout: u32, alertable: bool,
        ) -> WAIT_EVENT;

        #[requires(!events.is_null_logic())]
        #[ensures(result@ == 0 || result@ == -1)]
        unsafe fn WSAEnumNetworkEvents(s: SOCKET, event: WSAEVENT, events: *mut WSANETWORKEVENTS) -> i32;

        #[ensures(result@ == 0 || result@ == -1)]
        unsafe fn WSAAsyncSelect(s: SOCKET, window: HWND, message: u32, mask: i32) -> i32;

        #[ensures(result@ == 0 || result@ == -1)]
        unsafe fn WSACancelAsyncRequest(task: HANDLE) -> i32;
    }
}
