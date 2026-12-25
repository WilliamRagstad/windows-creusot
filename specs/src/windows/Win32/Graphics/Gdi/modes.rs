win32_spec! {
    mod windows.Win32.Graphics.Gdi {
        // Each getter reports the current mode. Setters return the previous mode.
        // Both contracts allow zero on failure.
        #[ensures(0 <= result@ && result@ <= AD_CLOCKWISE.0@)]
        unsafe fn GetArcDirection(dc: HDC) -> i32;

        #[requires(AD_COUNTERCLOCKWISE.0@ <= mode.0@ && mode.0@ <= AD_CLOCKWISE.0@)]
        #[ensures(0 <= result@ && result@ <= AD_CLOCKWISE.0@)]
        unsafe fn SetArcDirection(dc: HDC, mode: ARC_DIRECTION) -> i32;

        #[ensures(0 <= result@ && result@ <= OPAQUE.0@)]
        unsafe fn GetBkMode(dc: HDC) -> i32;

        #[requires(TRANSPARENT.0@ <= mode.0@ && mode.0@ <= OPAQUE.0@)]
        #[ensures(0 <= result@ && result@ <= OPAQUE.0@)]
        unsafe fn SetBkMode(dc: HDC, mode: BACKGROUND_MODE) -> i32;

        #[ensures(0 <= result@ && result@ <= GM_ADVANCED.0@)]
        unsafe fn GetGraphicsMode(dc: HDC) -> i32;

        #[requires(GM_COMPATIBLE.0@ <= mode.0@ && mode.0@ <= GM_ADVANCED.0@)]
        #[ensures(0 <= result@ && result@ <= GM_ADVANCED.0@)]
        unsafe fn SetGraphicsMode(dc: HDC, mode: GRAPHICS_MODE) -> i32;

        #[ensures(0 <= result@ && result@ <= WINDING.0@)]
        unsafe fn GetPolyFillMode(dc: HDC) -> i32;

        #[requires(ALTERNATE.0@ <= mode.0@ && mode.0@ <= WINDING.0@)]
        #[ensures(0 <= result@ && result@ <= WINDING.0@)]
        unsafe fn SetPolyFillMode(dc: HDC, mode: CREATE_POLYGON_RGN_MODE) -> i32;

        #[ensures(0 <= result.0@ && result.0@ <= MM_ANISOTROPIC.0@)]
        unsafe fn GetMapMode(dc: HDC) -> HDC_MAP_MODE;

        #[requires(MM_TEXT.0@ <= mode.0@ && mode.0@ <= MM_ANISOTROPIC.0@)]
        #[ensures(0 <= result@ && result@ <= MM_ANISOTROPIC.0@)]
        unsafe fn SetMapMode(dc: HDC, mode: HDC_MAP_MODE) -> i32;

        #[ensures(0 <= result.0@ && result.0@ <= R2_WHITE.0@)]
        unsafe fn GetROP2(dc: HDC) -> R2_MODE;

        #[requires(R2_BLACK.0@ <= mode.0@ && mode.0@ <= R2_WHITE.0@)]
        #[ensures(0 <= result@ && result@ <= R2_WHITE.0@)]
        unsafe fn SetROP2(dc: HDC, mode: R2_MODE) -> i32;

        #[ensures(0 <= result@ && result@ <= HALFTONE.0@)]
        unsafe fn GetStretchBltMode(dc: HDC) -> i32;

        #[requires(BLACKONWHITE.0@ <= mode.0@ && mode.0@ <= HALFTONE.0@)]
        #[ensures(0 <= result@ && result@ <= HALFTONE.0@)]
        unsafe fn SetStretchBltMode(dc: HDC, mode: STRETCH_BLT_MODE) -> i32;
    }
}
