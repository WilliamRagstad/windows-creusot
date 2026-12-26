win32_spec! {
    mod windows.Win32.System.RemoteDesktop {
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn WTSVirtualChannelOpen<P2: windows::core::Param<windows::core::PCSTR>>(
            hserver: Option<Foundation::HANDLE>,
            sessionid: u32,
            pvirtualname: P2,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn WTSVirtualChannelOpenEx<P1: windows::core::Param<windows::core::PCSTR>>(
            sessionid: u32,
            pvirtualname: P1,
            flags: u32,
        ) -> windows::core::Result<Foundation::HANDLE>;
    }
}
