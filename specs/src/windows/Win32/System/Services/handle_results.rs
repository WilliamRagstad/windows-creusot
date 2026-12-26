win32_spec! {
    mod windows.Win32.System.Services {
        #[requires(dwstarttype.0@ <= 4 && dwerrorcontrol.0@ <= 3)]
        #[requires(!hscmanager.0.is_null_logic() && hscmanager.0.addr_logic() != usize::MAX)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateServiceA<
            P1: windows::core::Param<windows::core::PCSTR>,
            P2: windows::core::Param<windows::core::PCSTR>,
            P7: windows::core::Param<windows::core::PCSTR>,
            P8: windows::core::Param<windows::core::PCSTR>,
            P10: windows::core::Param<windows::core::PCSTR>,
            P11: windows::core::Param<windows::core::PCSTR>,
            P12: windows::core::Param<windows::core::PCSTR>,
        >(
            hscmanager: SC_HANDLE,
            lpservicename: P1,
            lpdisplayname: P2,
            dwdesiredaccess: u32,
            dwservicetype: ENUM_SERVICE_TYPE,
            dwstarttype: SERVICE_START_TYPE,
            dwerrorcontrol: SERVICE_ERROR,
            lpbinarypathname: P7,
            lploadordergroup: P8,
            lpdwtagid: Option<*mut u32>,
            lpdependencies: P10,
            lpservicestartname: P11,
            lppassword: P12,
        ) -> windows::core::Result<SC_HANDLE>;

        #[requires(dwstarttype.0@ <= 4 && dwerrorcontrol.0@ <= 3)]
        #[requires(!hscmanager.0.is_null_logic() && hscmanager.0.addr_logic() != usize::MAX)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateServiceW<
            P1: windows::core::Param<windows::core::PCWSTR>,
            P2: windows::core::Param<windows::core::PCWSTR>,
            P7: windows::core::Param<windows::core::PCWSTR>,
            P8: windows::core::Param<windows::core::PCWSTR>,
            P10: windows::core::Param<windows::core::PCWSTR>,
            P11: windows::core::Param<windows::core::PCWSTR>,
            P12: windows::core::Param<windows::core::PCWSTR>,
        >(
            hscmanager: SC_HANDLE,
            lpservicename: P1,
            lpdisplayname: P2,
            dwdesiredaccess: u32,
            dwservicetype: ENUM_SERVICE_TYPE,
            dwstarttype: SERVICE_START_TYPE,
            dwerrorcontrol: SERVICE_ERROR,
            lpbinarypathname: P7,
            lploadordergroup: P8,
            lpdwtagid: Option<*mut u32>,
            lpdependencies: P10,
            lpservicestartname: P11,
            lppassword: P12,
        ) -> windows::core::Result<SC_HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenSCManagerA<
            P0: windows::core::Param<windows::core::PCSTR>,
            P1: windows::core::Param<windows::core::PCSTR>,
        >(
            lpmachinename: P0,
            lpdatabasename: P1,
            dwdesiredaccess: u32,
        ) -> windows::core::Result<SC_HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenSCManagerW<
            P0: windows::core::Param<windows::core::PCWSTR>,
            P1: windows::core::Param<windows::core::PCWSTR>,
        >(
            lpmachinename: P0,
            lpdatabasename: P1,
            dwdesiredaccess: u32,
        ) -> windows::core::Result<SC_HANDLE>;

        #[requires(!hscmanager.0.is_null_logic() && hscmanager.0.addr_logic() != usize::MAX)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenServiceA<P1: windows::core::Param<windows::core::PCSTR>>(
            hscmanager: SC_HANDLE,
            lpservicename: P1,
            dwdesiredaccess: u32,
        ) -> windows::core::Result<SC_HANDLE>;

        #[requires(!hscmanager.0.is_null_logic() && hscmanager.0.addr_logic() != usize::MAX)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenServiceW<P1: windows::core::Param<windows::core::PCWSTR>>(
            hscmanager: SC_HANDLE,
            lpservicename: P1,
            dwdesiredaccess: u32,
        ) -> windows::core::Result<SC_HANDLE>;

        #[requires(match lphandlerproc { Some(_) => true, None => false })]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn RegisterServiceCtrlHandlerA<P0: windows::core::Param<windows::core::PCSTR>>(
            lpservicename: P0,
            lphandlerproc: LPHANDLER_FUNCTION,
        ) -> windows::core::Result<SERVICE_STATUS_HANDLE>;

        #[requires(match lphandlerproc { Some(_) => true, None => false })]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn RegisterServiceCtrlHandlerExA<P0: windows::core::Param<windows::core::PCSTR>>(
            lpservicename: P0,
            lphandlerproc: LPHANDLER_FUNCTION_EX,
            lpcontext: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<SERVICE_STATUS_HANDLE>;

        #[requires(match lphandlerproc { Some(_) => true, None => false })]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn RegisterServiceCtrlHandlerExW<P0: windows::core::Param<windows::core::PCWSTR>>(
            lpservicename: P0,
            lphandlerproc: LPHANDLER_FUNCTION_EX,
            lpcontext: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<SERVICE_STATUS_HANDLE>;

        #[requires(match lphandlerproc { Some(_) => true, None => false })]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn RegisterServiceCtrlHandlerW<P0: windows::core::Param<windows::core::PCWSTR>>(
            lpservicename: P0,
            lphandlerproc: LPHANDLER_FUNCTION,
        ) -> windows::core::Result<SERVICE_STATUS_HANDLE>;
    }
}
