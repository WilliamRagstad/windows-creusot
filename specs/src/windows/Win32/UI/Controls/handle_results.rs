win32_spec! {
    mod windows.Win32.UI.Controls {
        #[requires(0 <= inummaps@ && (inummaps@ > 0 ==> lpcolormap != None))]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateMappedBitmap(
            hinstance: Foundation::HINSTANCE,
            idbitmap: isize,
            wflags: u32,
            lpcolormap: Option<*const COLORMAP>,
            inummaps: i32,
        ) -> windows::core::Result<Graphics::Gdi::HBITMAP>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn CreateStatusWindowA<P1: windows::core::Param<windows::core::PCSTR>>(
            style: i32,
            lpsztext: P1,
            hwndparent: Foundation::HWND,
            wid: u32,
        ) -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn CreateStatusWindowW<P1: windows::core::Param<windows::core::PCWSTR>>(
            style: i32,
            lpsztext: P1,
            hwndparent: Foundation::HWND,
            wid: u32,
        ) -> windows::core::Result<Foundation::HWND>;

        #[requires((pointertype.0@ == 2 && 1 <= maxcount@ && maxcount@ <= 256) || (pointertype.0@ == 3 && maxcount@ == 1))]
        #[requires(1 <= mode.0@ && mode.0@ <= 3)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateSyntheticPointerDevice(
            pointertype: WindowsAndMessaging::POINTER_INPUT_TYPE,
            maxcount: u32,
            mode: POINTER_FEEDBACK_MODE,
        ) -> windows::core::Result<HSYNTHETICPOINTERDEVICE>;

        #[requires(0 <= inumbuttons@ && 0 <= nbitmaps@)]
        #[requires(inumbuttons@ > 0 ==> !lpbuttons.is_null_logic())]
        #[requires(!hwnd.0.is_null_logic())]
        #[requires(ustructsize@ == (if usize::BITS@ == 64 { 32 } else { 20 }))]
        #[requires(lpbuttons.addr_logic()@ + inumbuttons@ * ustructsize@ <= usize::MAX@ + 1)]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn CreateToolbarEx(
            hwnd: Foundation::HWND,
            ws: u32,
            wid: u32,
            nbitmaps: i32,
            hbminst: Foundation::HINSTANCE,
            wbmid: usize,
            lpbuttons: *mut TBBUTTON,
            inumbuttons: i32,
            dxbutton: i32,
            dybutton: i32,
            dxbitmap: i32,
            dybitmap: i32,
            ustructsize: u32,
        ) -> windows::core::Result<Foundation::HWND>;
    }
}
