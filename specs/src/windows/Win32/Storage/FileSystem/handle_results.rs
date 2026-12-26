win32_spec! {
    mod windows.Win32.Storage.FileSystem {
        #[requires(!transactionhandle.0.is_null_logic() && transactionhandle.0.addr_logic() != usize::MAX)]
        #[requires(!resourcemanagerhandle.0.is_null_logic() && resourcemanagerhandle.0.addr_logic() != usize::MAX)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateEnlistment(
            lpenlistmentattributes: *mut Security::SECURITY_ATTRIBUTES,
            resourcemanagerhandle: Foundation::HANDLE,
            transactionhandle: Foundation::HANDLE,
            notificationmask: u32,
            createoptions: u32,
            enlistmentkey: *mut core::ffi::c_void,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires((dwsharemode.0 & 7u32) == dwsharemode.0)]
        #[requires(fcreatedisposition.0@ == 1 || fcreatedisposition.0@ == 3 || fcreatedisposition.0@ == 4)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateLogFile<P0: windows::core::Param<windows::core::PCWSTR>>(
            pszlogfilename: P0,
            fdesiredaccess: u32,
            dwsharemode: FILE_SHARE_MODE,
            psalogfile: *mut Security::SECURITY_ATTRIBUTES,
            fcreatedisposition: FILE_CREATION_DISPOSITION,
            fflagsandattributes: FILE_FLAGS_AND_ATTRIBUTES,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!resourcemanagerid.is_null_logic())]
        #[requires(!tmhandle.0.is_null_logic() && tmhandle.0.addr_logic() != usize::MAX)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateResourceManager<P4: windows::core::Param<windows::core::PCWSTR>>(
            lpresourcemanagerattributes: *mut Security::SECURITY_ATTRIBUTES,
            resourcemanagerid: *mut windows::core::GUID,
            createoptions: u32,
            tmhandle: Foundation::HANDLE,
            description: P4,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(uow.is_null_logic() && createoptions@ <= 1)]
        #[requires(isolationlevel@ == 0 && isolationflags@ == 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateTransaction<P6: windows::core::Param<windows::core::PCWSTR>>(
            lptransactionattributes: *mut Security::SECURITY_ATTRIBUTES,
            uow: *mut windows::core::GUID,
            createoptions: u32,
            isolationlevel: u32,
            isolationflags: u32,
            timeout: u32,
            description: P6,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(commitstrength@ == 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateTransactionManager<P1: windows::core::Param<windows::core::PCWSTR>>(
            lptransactionattributes: *mut Security::SECURITY_ATTRIBUTES,
            logfilename: P1,
            createoptions: u32,
            commitstrength: u32,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!enlistmentid.is_null_logic())]
        #[requires(!resourcemanagerhandle.0.is_null_logic() && resourcemanagerhandle.0.addr_logic() != usize::MAX)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenEnlistment(
            dwdesiredaccess: u32,
            resourcemanagerhandle: Foundation::HANDLE,
            enlistmentid: *mut windows::core::GUID,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!resourcemanagerid.is_null_logic())]
        #[requires(!tmhandle.0.is_null_logic() && tmhandle.0.addr_logic() != usize::MAX)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenResourceManager(
            dwdesiredaccess: u32,
            tmhandle: Foundation::HANDLE,
            resourcemanagerid: *mut windows::core::GUID,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!transactionid.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenTransaction(
            dwdesiredaccess: u32,
            transactionid: *mut windows::core::GUID,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(openoptions@ == 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenTransactionManager<P0: windows::core::Param<windows::core::PCWSTR>>(
            logfilename: P0,
            desiredaccess: u32,
            openoptions: u32,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!transactionmanagerid.is_null_logic())]
        #[requires(openoptions@ == 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenTransactionManagerById(
            transactionmanagerid: *const windows::core::GUID,
            desiredaccess: u32,
            openoptions: u32,
        ) -> windows::core::Result<Foundation::HANDLE>;
    }
}
