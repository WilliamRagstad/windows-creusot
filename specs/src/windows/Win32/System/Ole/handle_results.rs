win32_spec! {
    mod windows.Win32.System.Ole {
        #[requires(!hicon.0.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OleMetafilePictFromIconAndLabel<
            P1: windows::core::Param<windows::core::PCWSTR>,
            P2: windows::core::Param<windows::core::PCWSTR>,
        >(
            hicon: UI::WindowsAndMessaging::HICON,
            lpszlabel: P1,
            lpszsourcefile: P2,
            iiconindex: u32,
        ) -> windows::core::Result<Foundation::HGLOBAL>;
    }
}
