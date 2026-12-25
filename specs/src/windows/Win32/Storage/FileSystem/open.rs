win32_spec! {
    mod windows.Win32.Storage.FileSystem {
        // U+005C is the Windows backslash separator in UTF-16 and the ANSI byte string.
        /// Opening a file or device carries no guarantee about its contents.
        #[requires((share.0 & (FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0 | FILE_SHARE_DELETE.0)) == share.0)]
        #[requires(disposition.0 == CREATE_NEW.0 || disposition.0 == CREATE_ALWAYS.0
            || disposition.0 == OPEN_EXISTING.0 || disposition.0 == OPEN_ALWAYS.0
            || disposition.0 == TRUNCATE_EXISTING.0)]
        #[requires(disposition.0 == TRUNCATE_EXISTING.0 ==> (access & GENERIC_WRITE.0) != 0u32)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn CreateFileW<P0: Param<PCWSTR>>(
            path: P0,
            access: u32,
            share: FILE_SHARE_MODE,
            security: Option<*const SECURITY_ATTRIBUTES>,
            disposition: FILE_CREATION_DISPOSITION,
            flags: FILE_FLAGS_AND_ATTRIBUTES,
            template: Option<HANDLE>,
        ) -> windows::core::Result<HANDLE>;

        #[requires(!id.is_null_logic())]
        #[requires((share.0 & (FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0 | FILE_SHARE_DELETE.0)) == share.0)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn OpenFileById(
            volume: HANDLE,
            id: *const FILE_ID_DESCRIPTOR,
            access: u32,
            share: FILE_SHARE_MODE,
            security: Option<*const SECURITY_ATTRIBUTES>,
            flags: FILE_FLAGS_AND_ATTRIBUTES,
        ) -> windows::core::Result<HANDLE>;

        #[requires((share.0 & (FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0 | FILE_SHARE_DELETE.0)) == share.0)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn ReOpenFile(
            original: HANDLE,
            access: u32,
            share: FILE_SHARE_MODE,
            flags: FILE_FLAGS_AND_ATTRIBUTES,
        ) -> windows::core::Result<HANDLE>;

        /// Use FindClose to end a file search.
        #[requires(!data.is_null_logic())]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindFirstFileW<P0: Param<PCWSTR>>(pattern: P0, data: *mut WIN32_FIND_DATAW)
            -> windows::core::Result<HANDLE>;

        /// Use FindCloseChangeNotification for a change notification.
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        unsafe fn FindFirstChangeNotificationW<P0: Param<PCWSTR>>(
            path: P0,
            subtree: bool,
            filter: FILE_NOTIFY_CHANGE,
        ) -> windows::core::Result<HANDLE>;

        /// Volume enumeration returns a terminated GUID path on success.
        /// Use FindVolumeClose to retire the search handle.
        #[requires(0 < (*name)@.len() && (*name)@.len() <= u32::MAX@)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        #[ensures((^name)@.len() == (*name)@.len())]
        #[ensures(match result {
            Ok(_) => exists<i: Int> 0 < i && i < (^name)@.len() && (^name)@[i]@ == 0
                && (^name)@[0]@ == 0x005c && (^name)@[i - 1]@ == 0x005c
                && (forall<j: Int> 0 <= j && j < i ==> (^name)@[j]@ != 0),
            Err(_) => true,
        })]
        unsafe fn FindFirstVolumeW(name: &mut [u16]) -> windows::core::Result<HANDLE>;

        #[requires(0 < (*name)@.len() && (*name)@.len() <= u32::MAX@)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        #[ensures((^name)@.len() == (*name)@.len())]
        #[ensures(match result {
            Ok(_) => exists<i: Int> 0 < i && i < (^name)@.len() && (^name)@[i]@ == 0
                && (^name)@[0]@ == 0x005c && (^name)@[i - 1]@ == 0x005c
                && (forall<j: Int> 0 <= j && j < i ==> (^name)@[j]@ != 0),
            Err(_) => true,
        })]
        unsafe fn FindFirstVolumeA(name: &mut [u8]) -> windows::core::Result<HANDLE>;
    }
}
