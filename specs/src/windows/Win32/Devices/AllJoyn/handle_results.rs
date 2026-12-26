win32_spec! {
    mod windows.Win32.Devices.AllJoyn {
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn AllJoynConnectToBus<P0: windows::core::Param<windows::core::PCWSTR>>(
            connectionspec: P0,
        ) -> windows::core::Result<Foundation::HANDLE>;
    }
}
