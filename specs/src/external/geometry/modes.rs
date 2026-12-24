win32_spec! {
    mod windows.Win32.Graphics.Gdi {
        // Each getter reports the current mode. Setters return the previous mode.
        // Both contracts allow zero on failure.
        #[ensures(0 <= result@ && result@ <= 2)]
        unsafe fn GetArcDirection(dc: HDC) -> i32;

        #[requires(1 <= mode.0@ && mode.0@ <= 2)]
        #[ensures(0 <= result@ && result@ <= 2)]
        unsafe fn SetArcDirection(dc: HDC, mode: ARC_DIRECTION) -> i32;

        #[ensures(0 <= result@ && result@ <= 2)]
        unsafe fn GetBkMode(dc: HDC) -> i32;

        #[requires(1 <= mode.0@ && mode.0@ <= 2)]
        #[ensures(0 <= result@ && result@ <= 2)]
        unsafe fn SetBkMode(dc: HDC, mode: BACKGROUND_MODE) -> i32;

        #[ensures(0 <= result@ && result@ <= 2)]
        unsafe fn GetGraphicsMode(dc: HDC) -> i32;

        #[requires(1 <= mode.0@ && mode.0@ <= 2)]
        #[ensures(0 <= result@ && result@ <= 2)]
        unsafe fn SetGraphicsMode(dc: HDC, mode: GRAPHICS_MODE) -> i32;

        #[ensures(0 <= result@ && result@ <= 2)]
        unsafe fn GetPolyFillMode(dc: HDC) -> i32;

        #[requires(1 <= mode.0@ && mode.0@ <= 2)]
        #[ensures(0 <= result@ && result@ <= 2)]
        unsafe fn SetPolyFillMode(dc: HDC, mode: CREATE_POLYGON_RGN_MODE) -> i32;

        #[ensures(0 <= result.0@ && result.0@ <= 8)]
        unsafe fn GetMapMode(dc: HDC) -> HDC_MAP_MODE;

        #[requires(1 <= mode.0@ && mode.0@ <= 8)]
        #[ensures(0 <= result@ && result@ <= 8)]
        unsafe fn SetMapMode(dc: HDC, mode: HDC_MAP_MODE) -> i32;

        #[ensures(0 <= result.0@ && result.0@ <= 16)]
        unsafe fn GetROP2(dc: HDC) -> R2_MODE;

        #[requires(1 <= mode.0@ && mode.0@ <= 16)]
        #[ensures(0 <= result@ && result@ <= 16)]
        unsafe fn SetROP2(dc: HDC, mode: R2_MODE) -> i32;

        #[ensures(0 <= result@ && result@ <= 4)]
        unsafe fn GetStretchBltMode(dc: HDC) -> i32;

        #[requires(1 <= mode.0@ && mode.0@ <= 4)]
        #[ensures(0 <= result@ && result@ <= 4)]
        unsafe fn SetStretchBltMode(dc: HDC, mode: STRETCH_BLT_MODE) -> i32;
    }
}
