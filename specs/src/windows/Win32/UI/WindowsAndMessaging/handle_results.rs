win32_spec! {
    mod windows.Win32.UI.WindowsAndMessaging {
        #[requires(nnumwindows@ >= 0)]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn BeginDeferWindowPos(nnumwindows: i32) -> windows::core::Result<HDWP>;

        #[requires(!hicon.0.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CopyIcon(hicon: HICON) -> windows::core::Result<HICON>;

        #[requires(kind.0@ <= 2)]
        #[requires(!h.0.is_null_logic() && h.0.addr_logic() != usize::MAX)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CopyImage(
            h: Foundation::HANDLE,
            kind: GDI_IMAGE_TYPE,
            cx: i32,
            cy: i32,
            flags: IMAGE_FLAGS,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(paccel@.len() <= i32::MAX@)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        #[ensures(match result { Ok(_) => 1 <= paccel@.len() && paccel@.len() <= 32767, Err(_) => true })]
        unsafe fn CreateAcceleratorTableA(paccel: &[ACCEL]) -> windows::core::Result<HACCEL>;

        #[requires(paccel@.len() <= i32::MAX@)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        #[ensures(match result { Ok(_) => 1 <= paccel@.len() && paccel@.len() <= 32767, Err(_) => true })]
        unsafe fn CreateAcceleratorTableW(paccel: &[ACCEL]) -> windows::core::Result<HACCEL>;

        #[requires(!pvandplane.is_null_logic())]
        #[requires(!pvxorplane.is_null_logic())]
        #[requires(0 < nwidth@ && 0 < nheight@)]
        #[requires(0 <= xhotspot@ && xhotspot@ < nwidth@ && 0 <= yhotspot@ && yhotspot@ < nheight@)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateCursor(
            hinst: Option<Foundation::HINSTANCE>,
            xhotspot: i32,
            yhotspot: i32,
            nwidth: i32,
            nheight: i32,
            pvandplane: *const core::ffi::c_void,
            pvxorplane: *const core::ffi::c_void,
        ) -> windows::core::Result<HCURSOR>;

        #[requires(!lptemplate.is_null_logic())]
        #[requires(lptemplate.addr_logic()@ % 4 == 0)]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn CreateDialogIndirectParamA(
            hinstance: Option<Foundation::HINSTANCE>,
            lptemplate: *const DLGTEMPLATE,
            hwndparent: Option<Foundation::HWND>,
            lpdialogfunc: DLGPROC,
            dwinitparam: Foundation::LPARAM,
        ) -> windows::core::Result<Foundation::HWND>;

        #[requires(!lptemplate.is_null_logic())]
        #[requires(lptemplate.addr_logic()@ % 4 == 0)]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn CreateDialogIndirectParamW(
            hinstance: Option<Foundation::HINSTANCE>,
            lptemplate: *const DLGTEMPLATE,
            hwndparent: Option<Foundation::HWND>,
            lpdialogfunc: DLGPROC,
            dwinitparam: Foundation::LPARAM,
        ) -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn CreateDialogParamA<P1: windows::core::Param<windows::core::PCSTR>>(
            hinstance: Option<Foundation::HINSTANCE>,
            lptemplatename: P1,
            hwndparent: Option<Foundation::HWND>,
            lpdialogfunc: DLGPROC,
            dwinitparam: Foundation::LPARAM,
        ) -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn CreateDialogParamW<P1: windows::core::Param<windows::core::PCWSTR>>(
            hinstance: Option<Foundation::HINSTANCE>,
            lptemplatename: P1,
            hwndparent: Option<Foundation::HWND>,
            lpdialogfunc: DLGPROC,
            dwinitparam: Foundation::LPARAM,
        ) -> windows::core::Result<Foundation::HWND>;

        #[requires(!lpbandbits.is_null_logic())]
        #[requires(!lpbxorbits.is_null_logic())]
        #[requires(0 < nwidth@ && 0 < nheight@)]
        #[requires(cplanes@ > 0 && cbitspixel@ > 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateIcon(
            hinstance: Option<Foundation::HINSTANCE>,
            nwidth: i32,
            nheight: i32,
            cplanes: u8,
            cbitspixel: u8,
            lpbandbits: *const u8,
            lpbxorbits: *const u8,
        ) -> windows::core::Result<HICON>;

        #[requires(0 < presbits@.len() && presbits@.len() <= u32::MAX@)]
        #[requires(0x00020000 <= dwver@ && dwver@ <= 0x00030000)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateIconFromResource(
            presbits: &[u8],
            ficon: bool,
            dwver: u32,
        ) -> windows::core::Result<HICON>;

        #[requires(0 < presbits@.len() && presbits@.len() <= u32::MAX@)]
        #[requires(0x00020000 <= dwver@ && dwver@ <= 0x00030000)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateIconFromResourceEx(
            presbits: &[u8],
            ficon: bool,
            dwver: u32,
            cxdesired: i32,
            cydesired: i32,
            flags: IMAGE_FLAGS,
        ) -> windows::core::Result<HICON>;

        #[requires(!piconinfo.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateIconIndirect(piconinfo: *const ICONINFO) -> windows::core::Result<HICON>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn CreateMDIWindowA<
            P0: windows::core::Param<windows::core::PCSTR>,
            P1: windows::core::Param<windows::core::PCSTR>,
        >(
            lpclassname: P0,
            lpwindowname: P1,
            dwstyle: WINDOW_STYLE,
            x: i32,
            y: i32,
            nwidth: i32,
            nheight: i32,
            hwndparent: Option<Foundation::HWND>,
            hinstance: Option<Foundation::HINSTANCE>,
            lparam: Foundation::LPARAM,
        ) -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn CreateMDIWindowW<
            P0: windows::core::Param<windows::core::PCWSTR>,
            P1: windows::core::Param<windows::core::PCWSTR>,
        >(
            lpclassname: P0,
            lpwindowname: P1,
            dwstyle: WINDOW_STYLE,
            x: i32,
            y: i32,
            nwidth: i32,
            nheight: i32,
            hwndparent: Option<Foundation::HWND>,
            hinstance: Option<Foundation::HINSTANCE>,
            lparam: Foundation::LPARAM,
        ) -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateMenu() -> windows::core::Result<HMENU>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreatePopupMenu() -> windows::core::Result<HMENU>;

        #[requires((dwstyle.0 & 0xc0000000u32) != 0xc0000000u32)]
        #[requires((dwstyle.0 & 0x40000000u32) != 0u32 ==>
            match hwndparent { Some(parent) => !parent.0.is_null_logic(), None => false })]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn CreateWindowExA<
            P1: windows::core::Param<windows::core::PCSTR>,
            P2: windows::core::Param<windows::core::PCSTR>,
        >(
            dwexstyle: WINDOW_EX_STYLE,
            lpclassname: P1,
            lpwindowname: P2,
            dwstyle: WINDOW_STYLE,
            x: i32,
            y: i32,
            nwidth: i32,
            nheight: i32,
            hwndparent: Option<Foundation::HWND>,
            hmenu: Option<HMENU>,
            hinstance: Option<Foundation::HINSTANCE>,
            lpparam: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<Foundation::HWND>;

        #[requires((dwstyle.0 & 0xc0000000u32) != 0xc0000000u32)]
        #[requires((dwstyle.0 & 0x40000000u32) != 0u32 ==>
            match hwndparent { Some(parent) => !parent.0.is_null_logic(), None => false })]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn CreateWindowExW<
            P1: windows::core::Param<windows::core::PCWSTR>,
            P2: windows::core::Param<windows::core::PCWSTR>,
        >(
            dwexstyle: WINDOW_EX_STYLE,
            lpclassname: P1,
            lpwindowname: P2,
            dwstyle: WINDOW_STYLE,
            x: i32,
            y: i32,
            nwidth: i32,
            nheight: i32,
            hwndparent: Option<Foundation::HWND>,
            hmenu: Option<HMENU>,
            hinstance: Option<Foundation::HINSTANCE>,
            lpparam: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<Foundation::HWND>;

        #[requires(!hwinposinfo.0.is_null_logic())]
        #[requires(!hwnd.0.is_null_logic())]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn DeferWindowPos(
            hwinposinfo: HDWP,
            hwnd: Foundation::HWND,
            hwndinsertafter: Option<Foundation::HWND>,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            uflags: SET_WINDOW_POS_FLAGS,
        ) -> windows::core::Result<HDWP>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn FindWindowA<
            P0: windows::core::Param<windows::core::PCSTR>,
            P1: windows::core::Param<windows::core::PCSTR>,
        >(
            lpclassname: P0,
            lpwindowname: P1,
        ) -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn FindWindowExA<
            P2: windows::core::Param<windows::core::PCSTR>,
            P3: windows::core::Param<windows::core::PCSTR>,
        >(
            hwndparent: Option<Foundation::HWND>,
            hwndchildafter: Option<Foundation::HWND>,
            lpszclass: P2,
            lpszwindow: P3,
        ) -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn FindWindowExW<
            P2: windows::core::Param<windows::core::PCWSTR>,
            P3: windows::core::Param<windows::core::PCWSTR>,
        >(
            hwndparent: Option<Foundation::HWND>,
            hwndchildafter: Option<Foundation::HWND>,
            lpszclass: P2,
            lpszwindow: P3,
        ) -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn FindWindowW<
            P0: windows::core::Param<windows::core::PCWSTR>,
            P1: windows::core::Param<windows::core::PCWSTR>,
        >(
            lpclassname: P0,
            lpwindowname: P1,
        ) -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn GetDlgItem(
            hdlg: Option<Foundation::HWND>,
            niddlgitem: i32,
        ) -> windows::core::Result<Foundation::HWND>;

        #[requires(!hdlg.0.is_null_logic())]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn GetNextDlgGroupItem(
            hdlg: Foundation::HWND,
            hctl: Option<Foundation::HWND>,
            bprevious: bool,
        ) -> windows::core::Result<Foundation::HWND>;

        #[requires(!hdlg.0.is_null_logic())]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn GetNextDlgTabItem(
            hdlg: Foundation::HWND,
            hctl: Option<Foundation::HWND>,
            bprevious: bool,
        ) -> windows::core::Result<Foundation::HWND>;

        #[requires(!hwnd.0.is_null_logic())]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn GetParent(hwnd: Foundation::HWND) -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn GetTopWindow(hwnd: Option<Foundation::HWND>) -> windows::core::Result<Foundation::HWND>;

        #[requires(ucmd.0@ <= 6)]
        #[requires(!hwnd.0.is_null_logic())]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn GetWindow(
            hwnd: Foundation::HWND,
            ucmd: GET_WINDOW_CMD,
        ) -> windows::core::Result<Foundation::HWND>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadAcceleratorsA<P1: windows::core::Param<windows::core::PCSTR>>(
            hinstance: Option<Foundation::HINSTANCE>,
            lptablename: P1,
        ) -> windows::core::Result<HACCEL>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadAcceleratorsW<P1: windows::core::Param<windows::core::PCWSTR>>(
            hinstance: Option<Foundation::HINSTANCE>,
            lptablename: P1,
        ) -> windows::core::Result<HACCEL>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadCursorA<P1: windows::core::Param<windows::core::PCSTR>>(
            hinstance: Option<Foundation::HINSTANCE>,
            lpcursorname: P1,
        ) -> windows::core::Result<HCURSOR>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadCursorFromFileA<P0: windows::core::Param<windows::core::PCSTR>>(
            lpfilename: P0,
        ) -> windows::core::Result<HCURSOR>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadCursorFromFileW<P0: windows::core::Param<windows::core::PCWSTR>>(
            lpfilename: P0,
        ) -> windows::core::Result<HCURSOR>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadCursorW<P1: windows::core::Param<windows::core::PCWSTR>>(
            hinstance: Option<Foundation::HINSTANCE>,
            lpcursorname: P1,
        ) -> windows::core::Result<HCURSOR>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadIconA<P1: windows::core::Param<windows::core::PCSTR>>(
            hinstance: Option<Foundation::HINSTANCE>,
            lpiconname: P1,
        ) -> windows::core::Result<HICON>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadIconW<P1: windows::core::Param<windows::core::PCWSTR>>(
            hinstance: Option<Foundation::HINSTANCE>,
            lpiconname: P1,
        ) -> windows::core::Result<HICON>;

        #[requires(kind.0@ <= 2)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadImageA<P1: windows::core::Param<windows::core::PCSTR>>(
            hinst: Option<Foundation::HINSTANCE>,
            name: P1,
            kind: GDI_IMAGE_TYPE,
            cx: i32,
            cy: i32,
            fuload: IMAGE_FLAGS,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(kind.0@ <= 2)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadImageW<P1: windows::core::Param<windows::core::PCWSTR>>(
            hinst: Option<Foundation::HINSTANCE>,
            name: P1,
            kind: GDI_IMAGE_TYPE,
            cx: i32,
            cy: i32,
            fuload: IMAGE_FLAGS,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadMenuA<P1: windows::core::Param<windows::core::PCSTR>>(
            hinstance: Option<Foundation::HINSTANCE>,
            lpmenuname: P1,
        ) -> windows::core::Result<HMENU>;

        #[requires(!lpmenutemplate.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadMenuIndirectA(lpmenutemplate: *const core::ffi::c_void) -> windows::core::Result<HMENU>;

        #[requires(!lpmenutemplate.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadMenuIndirectW(lpmenutemplate: *const core::ffi::c_void) -> windows::core::Result<HMENU>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn LoadMenuW<P1: windows::core::Param<windows::core::PCWSTR>>(
            hinstance: Option<Foundation::HINSTANCE>,
            lpmenuname: P1,
        ) -> windows::core::Result<HMENU>;

        #[requires(!notificationfilter.is_null_logic())]
        #[requires((flags.0 & 5u32) == flags.0)]
        #[requires(!hrecipient.0.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn RegisterDeviceNotificationA(
            hrecipient: Foundation::HANDLE,
            notificationfilter: *const core::ffi::c_void,
            flags: REGISTER_NOTIFICATION_FLAGS,
        ) -> windows::core::Result<HDEVNOTIFY>;

        #[requires(!notificationfilter.is_null_logic())]
        #[requires((flags.0 & 5u32) == flags.0)]
        #[requires(!hrecipient.0.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn RegisterDeviceNotificationW(
            hrecipient: Foundation::HANDLE,
            notificationfilter: *const core::ffi::c_void,
            flags: REGISTER_NOTIFICATION_FLAGS,
        ) -> windows::core::Result<HDEVNOTIFY>;

        #[requires(!hwnd.0.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn RemovePropA<P1: windows::core::Param<windows::core::PCSTR>>(
            hwnd: Foundation::HWND,
            lpstring: P1,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!hwnd.0.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn RemovePropW<P1: windows::core::Param<windows::core::PCWSTR>>(
            hwnd: Foundation::HWND,
            lpstring: P1,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!hwndchild.0.is_null_logic())]
        #[ensures(match result { Ok(h) => !(h.0.is_null_logic()), Err(_) => true })]
        unsafe fn SetParent(
            hwndchild: Foundation::HWND,
            hwndnewparent: Option<Foundation::HWND>,
        ) -> windows::core::Result<Foundation::HWND>;

        #[requires(match lpfn { Some(_) => true, None => false })]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SetWindowsHookExA(
            idhook: WINDOWS_HOOK_ID,
            lpfn: HOOKPROC,
            hmod: Option<Foundation::HINSTANCE>,
            dwthreadid: u32,
        ) -> windows::core::Result<HHOOK>;

        #[requires(match lpfn { Some(_) => true, None => false })]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SetWindowsHookExW(
            idhook: WINDOWS_HOOK_ID,
            lpfn: HOOKPROC,
            hmod: Option<Foundation::HINSTANCE>,
            dwthreadid: u32,
        ) -> windows::core::Result<HHOOK>;
    }
}
