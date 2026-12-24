win32_spec! {
    mod windows.Win32.Foundation {
        // Selected status projections only. The caller observes a signed NTSTATUS.
        // STATUS_SUCCESS -> NO_ERROR
        #[ensures(status.0@ == 0 ==> result@ == 0)]
        // STATUS_PENDING -> ERROR_IO_PENDING
        #[ensures(status.0@ == 259 ==> result@ == 997)]
        // STATUS_BUFFER_OVERFLOW -> ERROR_MORE_DATA
        #[ensures(status.0@ == -2147483643 ==> result@ == 234)]
        // STATUS_NO_MORE_FILES -> ERROR_NO_MORE_FILES
        #[ensures(status.0@ == -2147483642 ==> result@ == 18)]
        // STATUS_UNSUCCESSFUL -> ERROR_GEN_FAILURE
        #[ensures(status.0@ == -1073741823 ==> result@ == 31)]
        // STATUS_NOT_IMPLEMENTED -> ERROR_INVALID_FUNCTION
        #[ensures(status.0@ == -1073741822 ==> result@ == 1)]
        // STATUS_INVALID_HANDLE -> ERROR_INVALID_HANDLE
        #[ensures(status.0@ == -1073741816 ==> result@ == 6)]
        // STATUS_INVALID_PARAMETER -> ERROR_INVALID_PARAMETER
        #[ensures(status.0@ == -1073741811 ==> result@ == 87)]
        // STATUS_NO_SUCH_FILE -> ERROR_FILE_NOT_FOUND
        #[ensures(status.0@ == -1073741809 ==> result@ == 2)]
        // STATUS_END_OF_FILE -> ERROR_HANDLE_EOF
        #[ensures(status.0@ == -1073741807 ==> result@ == 38)]
        // STATUS_NO_MEMORY -> ERROR_NOT_ENOUGH_MEMORY
        #[ensures(status.0@ == -1073741801 ==> result@ == 8)]
        // STATUS_ACCESS_DENIED -> ERROR_ACCESS_DENIED
        #[ensures(status.0@ == -1073741790 ==> result@ == 5)]
        // STATUS_PRIVILEGE_NOT_HELD -> ERROR_PRIVILEGE_NOT_HELD
        #[ensures(status.0@ == -1073741727 ==> result@ == 1314)]
        // STATUS_BUFFER_TOO_SMALL -> ERROR_INSUFFICIENT_BUFFER
        #[ensures(status.0@ == -1073741789 ==> result@ == 122)]
        // STATUS_OBJECT_NAME_NOT_FOUND -> ERROR_FILE_NOT_FOUND
        #[ensures(status.0@ == -1073741772 ==> result@ == 2)]
        // STATUS_OBJECT_NAME_COLLISION -> ERROR_ALREADY_EXISTS
        #[ensures(status.0@ == -1073741771 ==> result@ == 183)]
        // STATUS_OBJECT_PATH_NOT_FOUND -> ERROR_PATH_NOT_FOUND
        #[ensures(status.0@ == -1073741766 ==> result@ == 3)]
        // STATUS_SHARING_VIOLATION -> ERROR_SHARING_VIOLATION
        #[ensures(status.0@ == -1073741757 ==> result@ == 32)]
        // STATUS_DISK_FULL -> ERROR_DISK_FULL
        #[ensures(status.0@ == -1073741697 ==> result@ == 112)]
        // STATUS_FILE_LOCK_CONFLICT -> ERROR_LOCK_VIOLATION
        #[ensures(status.0@ == -1073741740 ==> result@ == 33)]
        // STATUS_NOT_SUPPORTED -> ERROR_NOT_SUPPORTED
        #[ensures(status.0@ == -1073741637 ==> result@ == 50)]
        // STATUS_PIPE_BROKEN -> ERROR_BROKEN_PIPE
        #[ensures(status.0@ == -1073741493 ==> result@ == 109)]
        // STATUS_DIRECTORY_NOT_EMPTY -> ERROR_DIR_NOT_EMPTY
        #[ensures(status.0@ == -1073741567 ==> result@ == 145)]
        // STATUS_CANCELLED -> ERROR_OPERATION_ABORTED
        #[ensures(status.0@ == -1073741536 ==> result@ == 995)]
        unsafe fn RtlNtStatusToDosError(status: NTSTATUS) -> u32;
    }
}
