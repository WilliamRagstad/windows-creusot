win32_spec! {
    mod windows.Win32.NetworkManagement.IpHelper {
        // A legacy-compatible interface index uses the low 24 bits.
        #[ensures(result@ == ifindex@ % 16777216)]
        unsafe fn GetFriendlyIfIndex(ifindex: u32) -> u32;
    }
}
