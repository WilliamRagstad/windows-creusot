win32_spec! {
    mod windows.Win32.Devices.DeviceAndDriverInstallation {
        #[requires(!deviceinfodata.is_null_logic())]
        #[requires(deviceinfoset.0@ != 0 && deviceinfoset.0@ != -1)]
        #[requires(scope@ == 1 || scope@ == 2)]
        #[requires(keytype@ == 1 || keytype@ == 2)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SetupDiCreateDevRegKeyA<P6: windows::core::Param<windows::core::PCSTR>>(
            deviceinfoset: HDEVINFO,
            deviceinfodata: *const SP_DEVINFO_DATA,
            scope: u32,
            hwprofile: u32,
            keytype: u32,
            infhandle: Option<*const core::ffi::c_void>,
            infsectionname: P6,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires(!deviceinfodata.is_null_logic())]
        #[requires(deviceinfoset.0@ != 0 && deviceinfoset.0@ != -1)]
        #[requires(scope@ == 1 || scope@ == 2)]
        #[requires(keytype@ == 1 || keytype@ == 2)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SetupDiCreateDevRegKeyW<P6: windows::core::Param<windows::core::PCWSTR>>(
            deviceinfoset: HDEVINFO,
            deviceinfodata: *const SP_DEVINFO_DATA,
            scope: u32,
            hwprofile: u32,
            keytype: u32,
            infhandle: Option<*const core::ffi::c_void>,
            infsectionname: P6,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[ensures(match result { Ok(h) => !(h.0@ == 0 || h.0@ == -1), Err(_) => true })]
        unsafe fn SetupDiCreateDeviceInfoList(
            classguid: Option<*const windows::core::GUID>,
            hwndparent: Option<Foundation::HWND>,
        ) -> windows::core::Result<HDEVINFO>;

        #[requires(reserved == None)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0 || h.0@ == -1), Err(_) => true })]
        unsafe fn SetupDiCreateDeviceInfoListExA<P2: windows::core::Param<windows::core::PCSTR>>(
            classguid: Option<*const windows::core::GUID>,
            hwndparent: Option<Foundation::HWND>,
            machinename: P2,
            reserved: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<HDEVINFO>;

        #[requires(reserved == None)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0 || h.0@ == -1), Err(_) => true })]
        unsafe fn SetupDiCreateDeviceInfoListExW<P2: windows::core::Param<windows::core::PCWSTR>>(
            classguid: Option<*const windows::core::GUID>,
            hwndparent: Option<Foundation::HWND>,
            machinename: P2,
            reserved: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<HDEVINFO>;

        #[requires(!deviceinterfacedata.is_null_logic())]
        #[requires(match reserved { Some(v) => v@ == 0, None => true })]
        #[requires(deviceinfoset.0@ != 0 && deviceinfoset.0@ != -1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SetupDiCreateDeviceInterfaceRegKeyA<P5: windows::core::Param<windows::core::PCSTR>>(
            deviceinfoset: HDEVINFO,
            deviceinterfacedata: *const SP_DEVICE_INTERFACE_DATA,
            reserved: Option<u32>,
            samdesired: u32,
            infhandle: Option<*const core::ffi::c_void>,
            infsectionname: P5,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires(!deviceinterfacedata.is_null_logic())]
        #[requires(match reserved { Some(v) => v@ == 0, None => true })]
        #[requires(deviceinfoset.0@ != 0 && deviceinfoset.0@ != -1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SetupDiCreateDeviceInterfaceRegKeyW<P5: windows::core::Param<windows::core::PCWSTR>>(
            deviceinfoset: HDEVINFO,
            deviceinterfacedata: *const SP_DEVICE_INTERFACE_DATA,
            reserved: Option<u32>,
            samdesired: u32,
            infhandle: Option<*const core::ffi::c_void>,
            infsectionname: P5,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires((flags.0 & 4u32) != 0u32 || match classguid { Some(g) => !g.is_null_logic(), None => false })]
        #[requires((flags.0 & 0x1fu32) == flags.0)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0 || h.0@ == -1), Err(_) => true })]
        unsafe fn SetupDiGetClassDevsA<P1: windows::core::Param<windows::core::PCSTR>>(
            classguid: Option<*const windows::core::GUID>,
            enumerator: P1,
            hwndparent: Option<Foundation::HWND>,
            flags: SETUP_DI_GET_CLASS_DEVS_FLAGS,
        ) -> windows::core::Result<HDEVINFO>;

        #[requires(reserved == None)]
        #[requires((flags.0 & 4u32) != 0u32 || match classguid { Some(g) => !g.is_null_logic(), None => false })]
        #[requires((flags.0 & 0x1fu32) == flags.0)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0 || h.0@ == -1), Err(_) => true })]
        unsafe fn SetupDiGetClassDevsExA<
            P1: windows::core::Param<windows::core::PCSTR>,
            P5: windows::core::Param<windows::core::PCSTR>,
        >(
            classguid: Option<*const windows::core::GUID>,
            enumerator: P1,
            hwndparent: Option<Foundation::HWND>,
            flags: SETUP_DI_GET_CLASS_DEVS_FLAGS,
            deviceinfoset: Option<HDEVINFO>,
            machinename: P5,
            reserved: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<HDEVINFO>;

        #[requires(reserved == None)]
        #[requires((flags.0 & 4u32) != 0u32 || match classguid { Some(g) => !g.is_null_logic(), None => false })]
        #[requires((flags.0 & 0x1fu32) == flags.0)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0 || h.0@ == -1), Err(_) => true })]
        unsafe fn SetupDiGetClassDevsExW<
            P1: windows::core::Param<windows::core::PCWSTR>,
            P5: windows::core::Param<windows::core::PCWSTR>,
        >(
            classguid: Option<*const windows::core::GUID>,
            enumerator: P1,
            hwndparent: Option<Foundation::HWND>,
            flags: SETUP_DI_GET_CLASS_DEVS_FLAGS,
            deviceinfoset: Option<HDEVINFO>,
            machinename: P5,
            reserved: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<HDEVINFO>;

        #[requires((flags.0 & 4u32) != 0u32 || match classguid { Some(g) => !g.is_null_logic(), None => false })]
        #[requires((flags.0 & 0x1fu32) == flags.0)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0 || h.0@ == -1), Err(_) => true })]
        unsafe fn SetupDiGetClassDevsW<P1: windows::core::Param<windows::core::PCWSTR>>(
            classguid: Option<*const windows::core::GUID>,
            enumerator: P1,
            hwndparent: Option<Foundation::HWND>,
            flags: SETUP_DI_GET_CLASS_DEVS_FLAGS,
        ) -> windows::core::Result<HDEVINFO>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SetupDiOpenClassRegKey(
            classguid: Option<*const windows::core::GUID>,
            samdesired: u32,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires(reserved == None)]
        #[requires(flags@ == 1 || flags@ == 2)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SetupDiOpenClassRegKeyExA<P3: windows::core::Param<windows::core::PCSTR>>(
            classguid: Option<*const windows::core::GUID>,
            samdesired: u32,
            flags: u32,
            machinename: P3,
            reserved: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires(reserved == None)]
        #[requires(flags@ == 1 || flags@ == 2)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SetupDiOpenClassRegKeyExW<P3: windows::core::Param<windows::core::PCWSTR>>(
            classguid: Option<*const windows::core::GUID>,
            samdesired: u32,
            flags: u32,
            machinename: P3,
            reserved: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires(!deviceinfodata.is_null_logic())]
        #[requires(deviceinfoset.0@ != 0 && deviceinfoset.0@ != -1)]
        #[requires(scope@ == 1 || scope@ == 2)]
        #[requires(keytype@ == 1 || keytype@ == 2)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SetupDiOpenDevRegKey(
            deviceinfoset: HDEVINFO,
            deviceinfodata: *const SP_DEVINFO_DATA,
            scope: u32,
            hwprofile: u32,
            keytype: u32,
            samdesired: u32,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires(!deviceinterfacedata.is_null_logic())]
        #[requires(match reserved { Some(v) => v@ == 0, None => true })]
        #[requires(deviceinfoset.0@ != 0 && deviceinfoset.0@ != -1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SetupDiOpenDeviceInterfaceRegKey(
            deviceinfoset: HDEVINFO,
            deviceinterfacedata: *const SP_DEVICE_INTERFACE_DATA,
            reserved: Option<u32>,
            samdesired: u32,
        ) -> windows::core::Result<System::Registry::HKEY>;
    }
}
