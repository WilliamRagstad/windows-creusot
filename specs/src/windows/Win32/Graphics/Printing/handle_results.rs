win32_spec! {
    mod windows.Win32.Graphics.Printing {
        #[requires(!pprinter.is_null_logic())]
        #[requires(level@ == 2)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn AddPrinterA<P0: windows::core::Param<windows::core::PCSTR>>(
            pname: P0,
            level: u32,
            pprinter: *const u8,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!pprinter.is_null_logic())]
        #[requires(level@ == 2)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn AddPrinterW<P0: windows::core::Param<windows::core::PCWSTR>>(
            pname: P0,
            level: u32,
            pprinter: *const u8,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!hprinter.Value.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn GetSpoolFileHandle(hprinter: PRINTER_HANDLE) -> windows::core::Result<Foundation::HANDLE>;
    }
}
