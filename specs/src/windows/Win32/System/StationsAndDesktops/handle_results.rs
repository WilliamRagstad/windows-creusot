win32_spec! {
    mod windows.Win32.System.StationsAndDesktops {
        #[requires(pdevmode == None)]
        #[requires((dwdesiredaccess & 0x2u32) != 0u32 || (dwdesiredaccess & 0xf0000000u32) != 0u32)]
        #[requires(dwflags.0@ <= 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateDesktopA<
            P0: windows::core::Param<windows::core::PCSTR>,
            P1: windows::core::Param<windows::core::PCSTR>,
        >(
            lpszdesktop: P0,
            lpszdevice: P1,
            pdevmode: Option<*const Graphics::Gdi::DEVMODEA>,
            dwflags: DESKTOP_CONTROL_FLAGS,
            dwdesiredaccess: u32,
            lpsa: Option<*const Security::SECURITY_ATTRIBUTES>,
        ) -> windows::core::Result<HDESK>;

        #[requires(pvoid == None)]
        #[requires(pdevmode == None)]
        #[requires((dwdesiredaccess & 0x2u32) != 0u32 || (dwdesiredaccess & 0xf0000000u32) != 0u32)]
        #[requires(dwflags.0@ <= 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateDesktopExA<
            P0: windows::core::Param<windows::core::PCSTR>,
            P1: windows::core::Param<windows::core::PCSTR>,
        >(
            lpszdesktop: P0,
            lpszdevice: P1,
            pdevmode: Option<*const Graphics::Gdi::DEVMODEA>,
            dwflags: DESKTOP_CONTROL_FLAGS,
            dwdesiredaccess: u32,
            lpsa: Option<*const Security::SECURITY_ATTRIBUTES>,
            ulheapsize: u32,
            pvoid: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<HDESK>;

        #[requires(pvoid == None)]
        #[requires(pdevmode == None)]
        #[requires((dwdesiredaccess & 0x2u32) != 0u32 || (dwdesiredaccess & 0xf0000000u32) != 0u32)]
        #[requires(dwflags.0@ <= 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateDesktopExW<
            P0: windows::core::Param<windows::core::PCWSTR>,
            P1: windows::core::Param<windows::core::PCWSTR>,
        >(
            lpszdesktop: P0,
            lpszdevice: P1,
            pdevmode: Option<*const Graphics::Gdi::DEVMODEW>,
            dwflags: DESKTOP_CONTROL_FLAGS,
            dwdesiredaccess: u32,
            lpsa: Option<*const Security::SECURITY_ATTRIBUTES>,
            ulheapsize: u32,
            pvoid: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<HDESK>;

        #[requires(pdevmode == None)]
        #[requires((dwdesiredaccess & 0x2u32) != 0u32 || (dwdesiredaccess & 0xf0000000u32) != 0u32)]
        #[requires(dwflags.0@ <= 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateDesktopW<
            P0: windows::core::Param<windows::core::PCWSTR>,
            P1: windows::core::Param<windows::core::PCWSTR>,
        >(
            lpszdesktop: P0,
            lpszdevice: P1,
            pdevmode: Option<*const Graphics::Gdi::DEVMODEW>,
            dwflags: DESKTOP_CONTROL_FLAGS,
            dwdesiredaccess: u32,
            lpsa: Option<*const Security::SECURITY_ATTRIBUTES>,
        ) -> windows::core::Result<HDESK>;

        #[requires(dwflags@ == 0 || dwflags@ == 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateWindowStationA<P0: windows::core::Param<windows::core::PCSTR>>(
            lpwinsta: P0,
            dwflags: u32,
            dwdesiredaccess: u32,
            lpsa: Option<*const Security::SECURITY_ATTRIBUTES>,
        ) -> windows::core::Result<HWINSTA>;

        #[requires(dwflags@ == 0 || dwflags@ == 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateWindowStationW<P0: windows::core::Param<windows::core::PCWSTR>>(
            lpwinsta: P0,
            dwflags: u32,
            dwdesiredaccess: u32,
            lpsa: Option<*const Security::SECURITY_ATTRIBUTES>,
        ) -> windows::core::Result<HWINSTA>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn GetProcessWindowStation() -> windows::core::Result<HWINSTA>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn GetThreadDesktop(dwthreadid: u32) -> windows::core::Result<HDESK>;

        #[requires(dwflags.0@ <= 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenDesktopA<P0: windows::core::Param<windows::core::PCSTR>>(
            lpszdesktop: P0,
            dwflags: DESKTOP_CONTROL_FLAGS,
            finherit: bool,
            dwdesiredaccess: u32,
        ) -> windows::core::Result<HDESK>;

        #[requires(dwflags.0@ <= 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenDesktopW<P0: windows::core::Param<windows::core::PCWSTR>>(
            lpszdesktop: P0,
            dwflags: DESKTOP_CONTROL_FLAGS,
            finherit: bool,
            dwdesiredaccess: u32,
        ) -> windows::core::Result<HDESK>;

        #[requires(dwflags.0@ <= 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenInputDesktop(
            dwflags: DESKTOP_CONTROL_FLAGS,
            finherit: bool,
            dwdesiredaccess: DESKTOP_ACCESS_FLAGS,
        ) -> windows::core::Result<HDESK>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenWindowStationA<P0: windows::core::Param<windows::core::PCSTR>>(
            lpszwinsta: P0,
            finherit: bool,
            dwdesiredaccess: u32,
        ) -> windows::core::Result<HWINSTA>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenWindowStationW<P0: windows::core::Param<windows::core::PCWSTR>>(
            lpszwinsta: P0,
            finherit: bool,
            dwdesiredaccess: u32,
        ) -> windows::core::Result<HWINSTA>;
    }
}
