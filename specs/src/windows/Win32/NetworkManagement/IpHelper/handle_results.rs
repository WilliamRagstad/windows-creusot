win32_spec! {
    mod windows.Win32.NetworkManagement.IpHelper {
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn Icmp6CreateFile() -> windows::core::Result<Foundation::HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn IcmpCreateFile() -> windows::core::Result<Foundation::HANDLE>;
    }
}
