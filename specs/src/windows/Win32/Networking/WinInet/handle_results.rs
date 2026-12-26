win32_spec! {
    mod windows.Win32.Networking.WinInet {
        #[requires(!lpcbcacheentryinfo.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn FindFirstUrlCacheEntryA<P0: windows::core::Param<windows::core::PCSTR>>(
            lpszurlsearchpattern: P0,
            lpfirstcacheentryinfo: Option<*mut INTERNET_CACHE_ENTRY_INFOA>,
            lpcbcacheentryinfo: *mut u32,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!lpcbcacheentryinfo.is_null_logic())]
        #[requires(lpreserved == None)]
        #[requires(dwflags@ == 0)]
        #[requires(lpgroupattributes == None)]
        #[requires(lpcbgroupattributes == None)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn FindFirstUrlCacheEntryExA<P0: windows::core::Param<windows::core::PCSTR>>(
            lpszurlsearchpattern: P0,
            dwflags: u32,
            dwfilter: u32,
            groupid: i64,
            lpfirstcacheentryinfo: Option<*mut INTERNET_CACHE_ENTRY_INFOA>,
            lpcbcacheentryinfo: *mut u32,
            lpgroupattributes: Option<*const core::ffi::c_void>,
            lpcbgroupattributes: Option<*const u32>,
            lpreserved: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!lpcbcacheentryinfo.is_null_logic())]
        #[requires(lpreserved == None)]
        #[requires(dwflags@ == 0)]
        #[requires(lpgroupattributes == None)]
        #[requires(lpcbgroupattributes == None)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn FindFirstUrlCacheEntryExW<P0: windows::core::Param<windows::core::PCWSTR>>(
            lpszurlsearchpattern: P0,
            dwflags: u32,
            dwfilter: u32,
            groupid: i64,
            lpfirstcacheentryinfo: Option<*mut INTERNET_CACHE_ENTRY_INFOW>,
            lpcbcacheentryinfo: *mut u32,
            lpgroupattributes: Option<*const core::ffi::c_void>,
            lpcbgroupattributes: Option<*const u32>,
            lpreserved: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!lpcbcacheentryinfo.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn FindFirstUrlCacheEntryW<P0: windows::core::Param<windows::core::PCWSTR>>(
            lpszurlsearchpattern: P0,
            lpfirstcacheentryinfo: Option<*mut INTERNET_CACHE_ENTRY_INFOW>,
            lpcbcacheentryinfo: *mut u32,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!lpgroupid.is_null_logic())]
        #[requires(lpreserved == None)]
        #[requires(lpsearchcondition == None)]
        #[requires(match dwsearchcondition { Some(v) => v@ == 0, None => true })]
        #[requires(dwflags@ == 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn FindFirstUrlCacheGroup(
            dwflags: u32,
            dwfilter: u32,
            lpsearchcondition: Option<*const core::ffi::c_void>,
            dwsearchcondition: Option<u32>,
            lpgroupid: *mut i64,
            lpreserved: Option<*const core::ffi::c_void>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!lpcbcacheentryinfo.is_null_logic())]
        #[requires(match dwreserved { Some(v) => v@ == 0, None => true })]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn RetrieveUrlCacheEntryStreamA<P0: windows::core::Param<windows::core::PCSTR>>(
            lpszurlname: P0,
            lpcacheentryinfo: Option<*mut INTERNET_CACHE_ENTRY_INFOA>,
            lpcbcacheentryinfo: *mut u32,
            frandomread: bool,
            dwreserved: Option<u32>,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!lpcbcacheentryinfo.is_null_logic())]
        #[requires(match dwreserved { Some(v) => v@ == 0, None => true })]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn RetrieveUrlCacheEntryStreamW<P0: windows::core::Param<windows::core::PCWSTR>>(
            lpszurlname: P0,
            lpcacheentryinfo: Option<*mut INTERNET_CACHE_ENTRY_INFOW>,
            lpcbcacheentryinfo: *mut u32,
            frandomread: bool,
            dwreserved: Option<u32>,
        ) -> windows::core::Result<Foundation::HANDLE>;
    }
}
