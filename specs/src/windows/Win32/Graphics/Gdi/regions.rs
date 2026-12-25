win32_spec! {
    mod windows.Win32.Graphics.Gdi {
        // RGN_COPY ignores the second source. Aliasing a source with the destination is allowed.
        #[requires(dst != None && first != None)]
        #[requires(RGN_AND.0@ <= mode.0@ && mode.0@ <= RGN_COPY.0@
            && (mode.0 == RGN_COPY.0 || second != None))]
        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn CombineRgn(dst: Option<HRGN>, first: Option<HRGN>, second: Option<HRGN>,
            mode: RGN_COMBINE_MODE) -> GDI_REGION_TYPE;

        #[requires(RGN_AND.0@ <= mode.0@ && mode.0@ <= RGN_COPY.0@
            && (mode.0 == RGN_COPY.0 || region != None))]
        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn ExtSelectClipRgn(dc: HDC, region: Option<HRGN>, mode: RGN_COMBINE_MODE)
            -> GDI_REGION_TYPE;

        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn SelectClipRgn(dc: HDC, region: Option<HRGN>) -> GDI_REGION_TYPE;

        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn IntersectClipRect(dc: HDC, left: i32, top: i32, right: i32, bottom: i32)
            -> GDI_REGION_TYPE;

        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn ExcludeClipRect(dc: HDC, left: i32, top: i32, right: i32, bottom: i32)
            -> GDI_REGION_TYPE;

        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn OffsetClipRgn(dc: HDC, x: i32, y: i32) -> GDI_REGION_TYPE;

        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn OffsetRgn(region: HRGN, x: i32, y: i32) -> GDI_REGION_TYPE;

        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn SetMetaRgn(dc: HDC) -> GDI_REGION_TYPE;

        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn GetUpdateRgn(window: HWND, region: HRGN, erase: bool) -> GDI_REGION_TYPE;

        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn GetWindowRgn(window: HWND, region: HRGN) -> GDI_REGION_TYPE;

        #[ensures(RGN_ERROR.0@ <= result@ && result@ <= COMPLEXREGION.0@)]
        unsafe fn ExcludeUpdateRgn(dc: HDC, window: HWND) -> i32;

        // The caller must separately supply writable, aligned RECT storage.
        #[requires(!bounds.is_null_logic())]
        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn GetWindowRgnBox(window: HWND, bounds: *mut RECT) -> GDI_REGION_TYPE;

        #[requires(!bounds.is_null_logic())]
        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn GetRgnBox(region: HRGN, bounds: *mut RECT) -> GDI_REGION_TYPE;

        #[requires(!bounds.is_null_logic())]
        #[ensures(RGN_ERROR.0@ <= result.0@ && result.0@ <= COMPLEXREGION.0@)]
        unsafe fn GetClipBox(dc: HDC, bounds: *mut RECT) -> GDI_REGION_TYPE;

        // These use a different three-way result (error, absent, present).
        #[ensures(-1 <= result@ && result@ <= 1)]
        unsafe fn GetClipRgn(dc: HDC, region: HRGN) -> i32;

        #[requires(selector@ == SYSRGN@)]
        #[ensures(-1 <= result@ && result@ <= 1)]
        unsafe fn GetRandomRgn(dc: HDC, region: HRGN, selector: i32) -> i32;
    }
}
