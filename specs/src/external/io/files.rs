win32_spec! {
    mod windows.Win32.Storage.FileSystem {
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateFileA<P0: Param<PCSTR>>(
            file: P0,
            access: u32,
            share: FILE_SHARE_MODE,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            disposition: FILE_CREATION_DISPOSITION,
            flags: FILE_FLAGS_AND_ATTRIBUTES,
            template: Option<HANDLE>,
        ) -> WinResult<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateFile2<P0: Param<PCWSTR>>(
            file: P0,
            access: u32,
            share: FILE_SHARE_MODE,
            disposition: FILE_CREATION_DISPOSITION,
            extended: Option<*const CREATEFILE2_EXTENDED_PARAMETERS>,
        ) -> WinResult<HANDLE>;

        #[requires(reserved == None)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateFileTransactedA<P0: Param<PCSTR>>(
            file: P0,
            access: u32,
            share: FILE_SHARE_MODE,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            disposition: FILE_CREATION_DISPOSITION,
            flags: FILE_FLAGS_AND_ATTRIBUTES,
            template: Option<HANDLE>,
            transaction: HANDLE,
            version: Option<*const TXFS_MINIVERSION>,
            reserved: Option<*const core::ffi::c_void>,
        ) -> WinResult<HANDLE>;

        #[requires(reserved == None)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateFileTransactedW<P0: Param<PCWSTR>>(
            file: P0,
            access: u32,
            share: FILE_SHARE_MODE,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
            disposition: FILE_CREATION_DISPOSITION,
            flags: FILE_FLAGS_AND_ATTRIBUTES,
            template: Option<HANDLE>,
            transaction: HANDLE,
            version: Option<*const TXFS_MINIVERSION>,
            reserved: Option<*const core::ffi::c_void>,
        ) -> WinResult<HANDLE>;

        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindFirstChangeNotificationA<P0: Param<PCSTR>>(
            path: P0,
            subtree: bool,
            filter: FILE_NOTIFY_CHANGE,
        ) -> WinResult<HANDLE>;

        #[requires(!data.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindFirstFileA<P0: Param<PCSTR>>(
            file: P0,
            data: *mut WIN32_FIND_DATAA,
        ) -> WinResult<HANDLE>;

        #[requires(filter == None)]
        #[requires(!data.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindFirstFileExA<P0: Param<PCSTR>>(
            file: P0,
            level: FINDEX_INFO_LEVELS,
            data: *mut core::ffi::c_void,
            search: FINDEX_SEARCH_OPS,
            filter: Option<*const core::ffi::c_void>,
            flags: FIND_FIRST_EX_FLAGS,
        ) -> WinResult<HANDLE>;

        #[requires(filter == None)]
        #[requires(!data.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindFirstFileExW<P0: Param<PCWSTR>>(
            file: P0,
            level: FINDEX_INFO_LEVELS,
            data: *mut core::ffi::c_void,
            search: FINDEX_SEARCH_OPS,
            filter: Option<*const core::ffi::c_void>,
            flags: FIND_FIRST_EX_FLAGS,
        ) -> WinResult<HANDLE>;

        #[requires(filter == None)]
        #[requires(!data.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindFirstFileTransactedA<P0: Param<PCSTR>>(
            file: P0,
            level: FINDEX_INFO_LEVELS,
            data: *mut core::ffi::c_void,
            search: FINDEX_SEARCH_OPS,
            filter: Option<*const core::ffi::c_void>,
            flags: u32,
            transaction: HANDLE,
        ) -> WinResult<HANDLE>;

        #[requires(filter == None)]
        #[requires(!data.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindFirstFileTransactedW<P0: Param<PCWSTR>>(
            file: P0,
            level: FINDEX_INFO_LEVELS,
            data: *mut core::ffi::c_void,
            search: FINDEX_SEARCH_OPS,
            filter: Option<*const core::ffi::c_void>,
            flags: u32,
            transaction: HANDLE,
        ) -> WinResult<HANDLE>;

        #[requires(flags@ == 0 && !length.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindFirstFileNameW<P0: Param<PCWSTR>>(
            file: P0,
            flags: u32,
            length: *mut u32,
            name: PWSTR,
        ) -> WinResult<HANDLE>;

        #[requires(flags@ == 0 && !length.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindFirstFileNameTransactedW<P0: Param<PCWSTR>>(
            file: P0,
            flags: u32,
            length: *mut u32,
            name: PWSTR,
            transaction: Option<HANDLE>,
        ) -> WinResult<HANDLE>;

        #[requires(match flags { None => true, Some(bits) => bits@ == 0 })]
        #[requires(!data.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindFirstStreamW<P0: Param<PCWSTR>>(
            file: P0,
            level: STREAM_INFO_LEVELS,
            data: *mut core::ffi::c_void,
            flags: Option<u32>,
        ) -> WinResult<HANDLE>;

        #[requires(match flags { None => true, Some(bits) => bits@ == 0 })]
        #[requires(!data.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindFirstStreamTransactedW<P0: Param<PCWSTR>>(
            file: P0,
            level: STREAM_INFO_LEVELS,
            data: *mut core::ffi::c_void,
            flags: Option<u32>,
            transaction: HANDLE,
        ) -> WinResult<HANDLE>;
    }
}
