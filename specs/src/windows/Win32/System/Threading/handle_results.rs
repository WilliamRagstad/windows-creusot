win32_spec! {
    mod windows.Win32.System.Threading {
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateBoundaryDescriptorA<P0: windows::core::Param<windows::core::PCSTR>>(
            name: P0,
            flags: u32,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!lpboundarydescriptor.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreatePrivateNamespaceA<P2: windows::core::Param<windows::core::PCSTR>>(
            lpprivatenamespaceattributes: Option<*const Security::SECURITY_ATTRIBUTES>,
            lpboundarydescriptor: *const core::ffi::c_void,
            lpaliasprefix: P2,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires((dwcreationflags & 0x10004u32) == dwcreationflags)]
        #[requires(match lpstartaddress { Some(_) => true, None => false })]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateRemoteThread(
            hprocess: Foundation::HANDLE,
            lpthreadattributes: Option<*const Security::SECURITY_ATTRIBUTES>,
            dwstacksize: usize,
            lpstartaddress: LPTHREAD_START_ROUTINE,
            lpparameter: Option<*const core::ffi::c_void>,
            dwcreationflags: u32,
            lpthreadid: Option<*mut u32>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires((dwcreationflags & 0x10004u32) == dwcreationflags)]
        #[requires(match lpstartaddress { Some(_) => true, None => false })]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateRemoteThreadEx(
            hprocess: Foundation::HANDLE,
            lpthreadattributes: Option<*const Security::SECURITY_ATTRIBUTES>,
            dwstacksize: usize,
            lpstartaddress: LPTHREAD_START_ROUTINE,
            lpparameter: Option<*const core::ffi::c_void>,
            dwcreationflags: u32,
            lpattributelist: Option<LPPROC_THREAD_ATTRIBUTE_LIST>,
            lpthreadid: Option<*mut u32>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires((dwcreationflags.0 & 0x10004u32) == dwcreationflags.0)]
        #[requires(match lpstartaddress { Some(_) => true, None => false })]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateThread(
            lpthreadattributes: Option<*const Security::SECURITY_ATTRIBUTES>,
            dwstacksize: usize,
            lpstartaddress: LPTHREAD_START_ROUTINE,
            lpparameter: Option<*const core::ffi::c_void>,
            dwcreationflags: THREAD_CREATION_FLAGS,
            lpthreadid: Option<*mut u32>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(reserved == None)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn CreateThreadpool(
            reserved: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<PTP_POOL>;

        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn CreateThreadpoolCleanupGroup() -> windows::core::Result<PTP_CLEANUP_GROUP>;

        #[requires(!fl.0.is_null_logic() && fl.0.addr_logic() != usize::MAX)]
        #[requires(match pfnio { Some(_) => true, None => false })]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn CreateThreadpoolIo(
            fl: Foundation::HANDLE,
            pfnio: PTP_WIN32_IO_CALLBACK,
            pv: Option<*mut core::ffi::c_void>,
            pcbe: Option<*const TP_CALLBACK_ENVIRON_V3>,
        ) -> windows::core::Result<PTP_IO>;

        #[requires(match pfnti { Some(_) => true, None => false })]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn CreateThreadpoolTimer(
            pfnti: PTP_TIMER_CALLBACK,
            pv: Option<*mut core::ffi::c_void>,
            pcbe: Option<*const TP_CALLBACK_ENVIRON_V3>,
        ) -> windows::core::Result<PTP_TIMER>;

        #[requires(match pfnwa { Some(_) => true, None => false })]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn CreateThreadpoolWait(
            pfnwa: PTP_WAIT_CALLBACK,
            pv: Option<*mut core::ffi::c_void>,
            pcbe: Option<*const TP_CALLBACK_ENVIRON_V3>,
        ) -> windows::core::Result<PTP_WAIT>;

        #[requires(match pfnwk { Some(_) => true, None => false })]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn CreateThreadpoolWork(
            pfnwk: PTP_WORK_CALLBACK,
            pv: Option<*mut core::ffi::c_void>,
            pcbe: Option<*const TP_CALLBACK_ENVIRON_V3>,
        ) -> windows::core::Result<PTP_WORK>;
    }
}
