win32_spec! {
    mod windows.Win32.Graphics.Gdi {
        // ERROR, NULLREGION, SIMPLEREGION and COMPLEXREGION are 0, 1, 2 and 3.
        // RGN_COPY ignores the second source. Aliasing a source with the destination is allowed.
        #[requires(dst != None && first != None)]
        #[requires(1 <= mode.0@ && mode.0@ <= 5 && (mode.0@ == 5 || second != None))]
        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn CombineRgn(dst: Option<HRGN>, first: Option<HRGN>, second: Option<HRGN>,
            mode: RGN_COMBINE_MODE) -> GDI_REGION_TYPE;

        #[requires(1 <= mode.0@ && mode.0@ <= 5 && (mode.0@ == 5 || region != None))]
        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn ExtSelectClipRgn(dc: HDC, region: Option<HRGN>, mode: RGN_COMBINE_MODE)
            -> GDI_REGION_TYPE;

        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn SelectClipRgn(dc: HDC, region: Option<HRGN>) -> GDI_REGION_TYPE;

        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn IntersectClipRect(dc: HDC, left: i32, top: i32, right: i32, bottom: i32)
            -> GDI_REGION_TYPE;

        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn ExcludeClipRect(dc: HDC, left: i32, top: i32, right: i32, bottom: i32)
            -> GDI_REGION_TYPE;

        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn OffsetClipRgn(dc: HDC, x: i32, y: i32) -> GDI_REGION_TYPE;

        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn OffsetRgn(region: HRGN, x: i32, y: i32) -> GDI_REGION_TYPE;

        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn SetMetaRgn(dc: HDC) -> GDI_REGION_TYPE;

        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn GetUpdateRgn(window: HWND, region: HRGN, erase: bool) -> GDI_REGION_TYPE;

        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn GetWindowRgn(window: HWND, region: HRGN) -> GDI_REGION_TYPE;

        #[ensures(0 <= result@ && result@ <= 3)]
        unsafe fn ExcludeUpdateRgn(dc: HDC, window: HWND) -> i32;

        // The caller must separately supply writable, aligned RECT storage.
        #[requires(!bounds.is_null_logic())]
        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn GetWindowRgnBox(window: HWND, bounds: *mut RECT) -> GDI_REGION_TYPE;

        #[requires(!bounds.is_null_logic())]
        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn GetRgnBox(region: HRGN, bounds: *mut RECT) -> GDI_REGION_TYPE;

        #[requires(!bounds.is_null_logic())]
        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn GetClipBox(dc: HDC, bounds: *mut RECT) -> GDI_REGION_TYPE;

        // These use a different three-way result (error, absent, present).
        #[ensures(-1 <= result@ && result@ <= 1)]
        unsafe fn GetClipRgn(dc: HDC, region: HRGN) -> i32;

        #[requires(selector@ == 4)]
        #[ensures(-1 <= result@ && result@ <= 1)]
        unsafe fn GetRandomRgn(dc: HDC, region: HRGN, selector: i32) -> i32;
    }
}
