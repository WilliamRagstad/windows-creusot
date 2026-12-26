win32_spec! {
    mod windows.Win32.System.Diagnostics.Debug {
        #[requires(!debugfilepath.0.is_null_logic())]
        #[requires(debugfilepath.0.addr_logic()@ + Foundation::MAX_PATH@ + 1 <= usize::MAX@ + 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn FindDebugInfoFile<
            P0: windows::core::Param<windows::core::PCSTR>,
            P1: windows::core::Param<windows::core::PCSTR>,
        >(
            filename: P0,
            symbolpath: P1,
            debugfilepath: windows::core::PSTR,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!debugfilepath.0.is_null_logic())]
        #[requires(debugfilepath.0.addr_logic()@ + Foundation::MAX_PATH@ + 1 <= usize::MAX@ + 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn FindDebugInfoFileEx<
            P0: windows::core::Param<windows::core::PCSTR>,
            P1: windows::core::Param<windows::core::PCSTR>,
        >(
            filename: P0,
            symbolpath: P1,
            debugfilepath: windows::core::PSTR,
            callback: PFIND_DEBUG_FILE_CALLBACK,
            callerdata: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!debugfilepath.0.is_null_logic())]
        #[requires(debugfilepath.0.addr_logic()@ + (Foundation::MAX_PATH@ + 1) * 2 <= usize::MAX@ + 1)]
        #[requires(debugfilepath.0.addr_logic()@ % 2 == 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn FindDebugInfoFileExW<
            P0: windows::core::Param<windows::core::PCWSTR>,
            P1: windows::core::Param<windows::core::PCWSTR>,
        >(
            filename: P0,
            symbolpath: P1,
            debugfilepath: windows::core::PWSTR,
            callback: PFIND_DEBUG_FILE_CALLBACKW,
            callerdata: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!imagefilepath.0.is_null_logic())]
        #[requires(imagefilepath.0.addr_logic()@ + Foundation::MAX_PATH@ + 1 <= usize::MAX@ + 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn FindExecutableImage<
            P0: windows::core::Param<windows::core::PCSTR>,
            P1: windows::core::Param<windows::core::PCSTR>,
        >(
            filename: P0,
            symbolpath: P1,
            imagefilepath: windows::core::PSTR,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!imagefilepath.0.is_null_logic())]
        #[requires(imagefilepath.0.addr_logic()@ + Foundation::MAX_PATH@ + 1 <= usize::MAX@ + 1)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn FindExecutableImageEx<
            P0: windows::core::Param<windows::core::PCSTR>,
            P1: windows::core::Param<windows::core::PCSTR>,
        >(
            filename: P0,
            symbolpath: P1,
            imagefilepath: windows::core::PSTR,
            callback: PFIND_EXE_FILE_CALLBACK,
            callerdata: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!imagefilepath.0.is_null_logic())]
        #[requires(imagefilepath.0.addr_logic()@ + (Foundation::MAX_PATH@ + 1) * 2 <= usize::MAX@ + 1)]
        #[requires(imagefilepath.0.addr_logic()@ % 2 == 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn FindExecutableImageExW<
            P0: windows::core::Param<windows::core::PCWSTR>,
            P1: windows::core::Param<windows::core::PCWSTR>,
        >(
            filename: P0,
            symbolpath: P1,
            imagefilepath: windows::core::PWSTR,
            callback: PFIND_EXE_FILE_CALLBACKW,
            callerdata: *const core::ffi::c_void,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!debugfilepath.0.is_null_logic())]
        #[requires(debugfilepath.0.addr_logic()@ + Foundation::MAX_PATH@ + 1 <= usize::MAX@ + 1)]
        #[requires(!hprocess.0.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SymFindDebugInfoFile<P1: windows::core::Param<windows::core::PCSTR>>(
            hprocess: Foundation::HANDLE,
            filename: P1,
            debugfilepath: windows::core::PSTR,
            callback: PFIND_DEBUG_FILE_CALLBACK,
            callerdata: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!debugfilepath.0.is_null_logic())]
        #[requires(debugfilepath.0.addr_logic()@ + (Foundation::MAX_PATH@ + 1) * 2 <= usize::MAX@ + 1)]
        #[requires(debugfilepath.0.addr_logic()@ % 2 == 0)]
        #[requires(!hprocess.0.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SymFindDebugInfoFileW<P1: windows::core::Param<windows::core::PCWSTR>>(
            hprocess: Foundation::HANDLE,
            filename: P1,
            debugfilepath: windows::core::PWSTR,
            callback: PFIND_DEBUG_FILE_CALLBACKW,
            callerdata: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!imagefilepath.0.is_null_logic())]
        #[requires(imagefilepath.0.addr_logic()@ + Foundation::MAX_PATH@ + 1 <= usize::MAX@ + 1)]
        #[requires(!hprocess.0.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SymFindExecutableImage<P1: windows::core::Param<windows::core::PCSTR>>(
            hprocess: Foundation::HANDLE,
            filename: P1,
            imagefilepath: windows::core::PSTR,
            callback: PFIND_EXE_FILE_CALLBACK,
            callerdata: *const core::ffi::c_void,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!imagefilepath.0.is_null_logic())]
        #[requires(imagefilepath.0.addr_logic()@ + (Foundation::MAX_PATH@ + 1) * 2 <= usize::MAX@ + 1)]
        #[requires(imagefilepath.0.addr_logic()@ % 2 == 0)]
        #[requires(!hprocess.0.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn SymFindExecutableImageW<P1: windows::core::Param<windows::core::PCWSTR>>(
            hprocess: Foundation::HANDLE,
            filename: P1,
            imagefilepath: windows::core::PWSTR,
            callback: PFIND_EXE_FILE_CALLBACKW,
            callerdata: *const core::ffi::c_void,
        ) -> windows::core::Result<Foundation::HANDLE>;
    }
}
