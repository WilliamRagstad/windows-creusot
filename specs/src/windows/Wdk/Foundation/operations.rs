win32_spec! {
    mod windows.Wdk.Foundation {
        /// Retire a closable kernel object handle on success. Pseudo-handles have a distinct lifetime.
        #[requires(!handle.0.is_null_logic())]
        #[requires(handle.0.addr_logic() != usize::MAX)]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtClose(
            handle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::output_extent(objectinformation, objectinformationlength))]
        #[ensures(result.0@ <= 0)]
        #[ensures((objectinformationclass.0@ == 0 || objectinformationclass.0@ == 2) && objectinformationlength@ == 0 ==> result.0@ < 0)]
        unsafe fn NtQueryObject(
            handle: Option<windows::Win32::Foundation::HANDLE>,
            objectinformationclass: windows::Wdk::Foundation::OBJECT_INFORMATION_CLASS,
            objectinformation: Option<*mut core::ffi::c_void>,
            objectinformationlength: u32,
            returnlength: Option<*mut u32>,
        ) -> windows::Win32::Foundation::NTSTATUS;
    }
}
