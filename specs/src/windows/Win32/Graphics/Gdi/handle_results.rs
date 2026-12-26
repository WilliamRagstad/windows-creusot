win32_spec! {
    mod windows.Win32.Graphics.Gdi {
        #[requires(!pbmi.is_null_logic())]
        #[requires(!ppvbits.is_null_logic())]
        #[requires(usage.0@ == 0 || usage.0@ == 1)]
        #[requires(match hsection { Some(h) => h.0.is_null_logic() || offset@ % 4 == 0, None => true })]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateDIBSection(
            hdc: Option<HDC>,
            pbmi: *const BITMAPINFO,
            usage: DIB_USAGE,
            ppvbits: *mut *mut core::ffi::c_void,
            hsection: Option<Foundation::HANDLE>,
            offset: u32,
        ) -> windows::core::Result<HBITMAP>;
    }
}
