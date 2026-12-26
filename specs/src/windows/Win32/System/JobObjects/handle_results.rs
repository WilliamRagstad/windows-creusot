win32_spec! {
    mod windows.Win32.System.JobObjects {
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateJobObjectA<P1: windows::core::Param<windows::core::PCSTR>>(
            lpjobattributes: Option<*const Security::SECURITY_ATTRIBUTES>,
            lpname: P1,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateJobObjectW<P1: windows::core::Param<windows::core::PCWSTR>>(
            lpjobattributes: Option<*const Security::SECURITY_ATTRIBUTES>,
            lpname: P1,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenJobObjectA<P2: windows::core::Param<windows::core::PCSTR>>(
            dwdesiredaccess: u32,
            binherithandle: bool,
            lpname: P2,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenJobObjectW<P2: windows::core::Param<windows::core::PCWSTR>>(
            dwdesiredaccess: u32,
            binherithandle: bool,
            lpname: P2,
        ) -> windows::core::Result<Foundation::HANDLE>;
    }
}
