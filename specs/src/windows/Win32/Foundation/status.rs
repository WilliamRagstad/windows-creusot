win32_spec! {
    mod windows.Win32.Foundation {
        // Selected status projections only. The caller observes a signed NTSTATUS.
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_SUCCESS.0@
            ==> result@ == windows::Win32::Foundation::NO_ERROR.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_PENDING.0@
            ==> result@ == windows::Win32::Foundation::ERROR_IO_PENDING.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_BUFFER_OVERFLOW.0@
            ==> result@ == windows::Win32::Foundation::ERROR_MORE_DATA.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_NO_MORE_FILES.0@
            ==> result@ == windows::Win32::Foundation::ERROR_NO_MORE_FILES.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_UNSUCCESSFUL.0@
            ==> result@ == windows::Win32::Foundation::ERROR_GEN_FAILURE.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_NOT_IMPLEMENTED.0@
            ==> result@ == windows::Win32::Foundation::ERROR_INVALID_FUNCTION.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_INVALID_HANDLE.0@
            ==> result@ == windows::Win32::Foundation::ERROR_INVALID_HANDLE.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_INVALID_PARAMETER.0@
            ==> result@ == windows::Win32::Foundation::ERROR_INVALID_PARAMETER.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_NO_SUCH_FILE.0@
            ==> result@ == windows::Win32::Foundation::ERROR_FILE_NOT_FOUND.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_END_OF_FILE.0@
            ==> result@ == windows::Win32::Foundation::ERROR_HANDLE_EOF.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_NO_MEMORY.0@
            ==> result@ == windows::Win32::Foundation::ERROR_NOT_ENOUGH_MEMORY.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_ACCESS_DENIED.0@
            ==> result@ == windows::Win32::Foundation::ERROR_ACCESS_DENIED.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_PRIVILEGE_NOT_HELD.0@
            ==> result@ == windows::Win32::Foundation::ERROR_PRIVILEGE_NOT_HELD.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_BUFFER_TOO_SMALL.0@
            ==> result@ == windows::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_OBJECT_NAME_NOT_FOUND.0@
            ==> result@ == windows::Win32::Foundation::ERROR_FILE_NOT_FOUND.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_OBJECT_NAME_COLLISION.0@
            ==> result@ == windows::Win32::Foundation::ERROR_ALREADY_EXISTS.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_OBJECT_PATH_NOT_FOUND.0@
            ==> result@ == windows::Win32::Foundation::ERROR_PATH_NOT_FOUND.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_SHARING_VIOLATION.0@
            ==> result@ == windows::Win32::Foundation::ERROR_SHARING_VIOLATION.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_DISK_FULL.0@
            ==> result@ == windows::Win32::Foundation::ERROR_DISK_FULL.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_FILE_LOCK_CONFLICT.0@
            ==> result@ == windows::Win32::Foundation::ERROR_LOCK_VIOLATION.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_NOT_SUPPORTED.0@
            ==> result@ == windows::Win32::Foundation::ERROR_NOT_SUPPORTED.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_PIPE_BROKEN.0@
            ==> result@ == windows::Win32::Foundation::ERROR_BROKEN_PIPE.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_DIRECTORY_NOT_EMPTY.0@
            ==> result@ == windows::Win32::Foundation::ERROR_DIR_NOT_EMPTY.0@)]
        #[ensures(status.0@ == windows::Win32::Foundation::STATUS_CANCELLED.0@
            ==> result@ == windows::Win32::Foundation::ERROR_OPERATION_ABORTED.0@)]
        unsafe fn RtlNtStatusToDosError(status: NTSTATUS) -> u32;
    }
}
