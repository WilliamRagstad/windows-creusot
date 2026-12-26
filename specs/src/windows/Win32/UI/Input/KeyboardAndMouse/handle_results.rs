win32_spec! {
    mod windows.Win32.UI.Input.KeyboardAndMouse {
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn ActivateKeyboardLayout(
            hkl: HKL,
            flags: ACTIVATE_KEYBOARD_LAYOUT_FLAGS,
        ) -> windows::core::Result<HKL>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadKeyboardLayoutA<P0: windows::core::Param<windows::core::PCSTR>>(
            pwszklid: P0,
            flags: ACTIVATE_KEYBOARD_LAYOUT_FLAGS,
        ) -> windows::core::Result<HKL>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadKeyboardLayoutW<P0: windows::core::Param<windows::core::PCWSTR>>(
            pwszklid: P0,
            flags: ACTIVATE_KEYBOARD_LAYOUT_FLAGS,
        ) -> windows::core::Result<HKL>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn SetActiveWindow(hwnd: Foundation::HWND) -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn SetFocus(hwnd: Option<Foundation::HWND>) -> windows::core::Result<Foundation::HWND>;
    }
}
