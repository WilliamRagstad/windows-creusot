win32_spec! {
    mod windows.Win32.Networking.WinSock {
        /// Host to network byte order on little-endian Windows.
        #[ensures(result@ == (n@ % 256) * 256 + n@ / 256)]
        unsafe fn htons(n: u16) -> u16;

        /// Network to host byte order on little-endian Windows.
        #[ensures(result@ == (n@ % 256) * 256 + n@ / 256)]
        unsafe fn ntohs(n: u16) -> u16;

        /// Reverse four octets, interpreting each as an unsigned integer.
        #[ensures(result@ == (n@ % 256) * 16777216 + ((n@ / 256) % 256) * 65536
            + ((n@ / 65536) % 256) * 256 + n@ / 16777216)]
        unsafe fn htonl(n: u32) -> u32;

        /// Reverse four octets, interpreting each as an unsigned integer.
        #[ensures(result@ == (n@ % 256) * 16777216 + ((n@ / 256) % 256) * 65536
            + ((n@ / 65536) % 256) * 256 + n@ / 16777216)]
        unsafe fn ntohl(n: u32) -> u32;
    }
}
