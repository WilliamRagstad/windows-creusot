win32_spec! {
    mod windows.Win32.Security.Cryptography {
        // CERT_STORE_CREATE_NEW_FLAG and CERT_STORE_OPEN_EXISTING_FLAG conflict.
        #[requires((dwflags.0 & 0x6000u32) != 0x6000u32)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CertOpenStore<P0: windows::core::Param<windows::core::PCSTR>>(
            lpszstoreprovider: P0,
            dwencodingtype: CERT_QUERY_ENCODING_TYPE,
            hcryptprov: Option<HCRYPTPROV_LEGACY>,
            dwflags: CERT_OPEN_STORE_FLAGS,
            pvpara: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<HCERTSTORE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CertOpenSystemStoreA<P1: windows::core::Param<windows::core::PCSTR>>(
            hprov: Option<HCRYPTPROV_LEGACY>,
            szsubsystemprotocol: P1,
        ) -> windows::core::Result<HCERTSTORE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CertOpenSystemStoreW<P1: windows::core::Param<windows::core::PCWSTR>>(
            hprov: Option<HCRYPTPROV_LEGACY>,
            szsubsystemprotocol: P1,
        ) -> windows::core::Result<HCERTSTORE>;

        #[requires(match hcryptprov { Some(h) => h.0@ == 0, None => true })]
        #[requires(pbsignedblob@.len() <= u32::MAX@)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        #[ensures(pbsignedblob@.len() == 0 ==> match result { Ok(_) => false, Err(_) => true })]
        unsafe fn CryptGetMessageCertificates(
            dwmsgandcertencodingtype: u32,
            hcryptprov: Option<HCRYPTPROV_LEGACY>,
            dwflags: u32,
            pbsignedblob: &[u8],
        ) -> windows::core::Result<HCERTSTORE>;

        #[requires(!ppfx.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn PFXImportCertStore<P1: windows::core::Param<windows::core::PCWSTR>>(
            ppfx: *const CRYPT_INTEGER_BLOB,
            szpassword: P1,
            dwflags: CRYPT_KEY_FLAGS,
        ) -> windows::core::Result<HCERTSTORE>;
    }
}
