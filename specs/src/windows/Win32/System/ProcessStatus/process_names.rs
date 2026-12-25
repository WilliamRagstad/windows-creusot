win32_spec! {
    mod windows.Win32.System.ProcessStatus {
        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn GetModuleBaseNameA(process: HANDLE, module: Option<HMODULE>, out: &mut [u8]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn GetModuleBaseNameW(process: HANDLE, module: Option<HMODULE>, out: &mut [u16]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn K32GetModuleBaseNameA(process: HANDLE, module: Option<HMODULE>, out: &mut [u8]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn K32GetModuleBaseNameW(process: HANDLE, module: Option<HMODULE>, out: &mut [u16]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn GetModuleFileNameExA(process: Option<HANDLE>, module: Option<HMODULE>, out: &mut [u8]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn GetModuleFileNameExW(process: Option<HANDLE>, module: Option<HMODULE>, out: &mut [u16]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn K32GetModuleFileNameExA(process: Option<HANDLE>, module: Option<HMODULE>, out: &mut [u8]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn K32GetModuleFileNameExW(process: Option<HANDLE>, module: Option<HMODULE>, out: &mut [u16]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn GetMappedFileNameA(process: HANDLE, address: *const core::ffi::c_void, out: &mut [u8]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn GetMappedFileNameW(process: HANDLE, address: *const core::ffi::c_void, out: &mut [u16]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn K32GetMappedFileNameA(process: HANDLE, address: *const core::ffi::c_void, out: &mut [u8]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn K32GetMappedFileNameW(process: HANDLE, address: *const core::ffi::c_void, out: &mut [u16]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn GetProcessImageFileNameA(process: HANDLE, out: &mut [u8]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn GetProcessImageFileNameW(process: HANDLE, out: &mut [u16]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn K32GetProcessImageFileNameA(process: HANDLE, out: &mut [u8]) -> u32;

        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(result@ <= (^out)@.len())]
        unsafe fn K32GetProcessImageFileNameW(process: HANDLE, out: &mut [u16]) -> u32;
    }
}
