win32_spec! {
    mod windows.Win32.Graphics.OpenGL {
        #[requires(!param0.0.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn wglCreateContext(param0: Gdi::HDC) -> windows::core::Result<HGLRC>;

        #[requires(!param0.0.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn wglCreateLayerContext(param0: Gdi::HDC, param1: i32) -> windows::core::Result<HGLRC>;
    }
}
