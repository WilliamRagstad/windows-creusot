win32_spec! {
    mod windows.Wdk.Storage.FileSystem {
        /// Convert the entire u32 range, including dates beyond 2038.
        #[ensures(result@ == (seconds@ + 11644473600) * 10000000)]
        unsafe fn RtlSecondsSince1970ToTime(seconds: u32) -> i64;

        #[ensures(result@ == (seconds@ + 11960006400) * 10000000)]
        unsafe fn RtlSecondsSince1980ToTime(seconds: u32) -> i64;

        /// The paired status filter selects the original or the supplied fallback.
        #[ensures(result == exception || result == fallback)]
        unsafe fn FsRtlNormalizeNtstatus(exception: windows::Win32::Foundation::NTSTATUS,
            fallback: windows::Win32::Foundation::NTSTATUS) -> windows::Win32::Foundation::NTSTATUS;

        /// Require the documented ULONG alignment and complete words.
        #[requires(!source.is_null_logic() && source.addr_logic()@ % 4 == 0 && length@ % 4 == 0)]
        #[requires(source.addr_logic()@ + length@ <= usize::MAX@ + 1)]
        #[ensures(result@ <= length@)]
        unsafe fn RtlCompareMemoryUlong(source: *const core::ffi::c_void, length: usize, pattern: u32) -> usize;

        /// Eight header bytes followed by a variable-length array of 32-bit RIDs.
        #[requires(count@ <= 15)]
        #[ensures(result@ == 8 + 4 * count@)]
        unsafe fn RtlLengthRequiredSid(count: u32) -> u32;

        /// Requires a live, well-formed SID. The native routine assumes a valid input.
        #[requires(!sid.0.is_null_logic())]
        #[ensures(8 <= result@ && result@ <= 68 && result@ % 4 == 0)]
        unsafe fn RtlLengthSid(sid: windows::Win32::Security::PSID) -> u32;

        #[requires(!sid.0.is_null_logic() && sid.0.addr_logic()@ + 8 <= usize::MAX@ + 1)]
        #[ensures(result.addr_logic()@ == sid.0.addr_logic()@ + 1)]
        unsafe fn RtlSubAuthorityCountSid(sid: windows::Win32::Security::PSID) -> *mut u8;

        #[requires(!sid.0.is_null_logic() && sid.0.addr_logic()@ + 8 <= usize::MAX@ + 1)]
        #[ensures(result.addr_logic()@ == sid.0.addr_logic()@ + 2)]
        unsafe fn RtlIdentifierAuthoritySid(sid: windows::Win32::Security::PSID)
            -> *mut windows::Win32::Security::SID_IDENTIFIER_AUTHORITY;

        /// Address computation alone. Independently establish index < SubAuthorityCount
        /// and possession of the actual storage before dereferencing the result.
        #[requires(!sid.0.is_null_logic() && index@ < 15)]
        #[requires(sid.0.addr_logic()@ + 8 + 4 * (index@ + 1) <= usize::MAX@ + 1)]
        #[ensures(result.addr_logic()@ == sid.0.addr_logic()@ + 8 + 4 * index@)]
        unsafe fn RtlSubAuthoritySid(sid: windows::Win32::Security::PSID, index: u32) -> *mut u32;

        /// A valid identifier authority and caller-owned destination are required.
        /// The subauthority slots are not initialized by this routine.
        #[requires(!sid.0.is_null_logic() && !authority.is_null_logic())]
        #[ensures(count@ <= 15 ==> result.0@ == 0)]
        #[ensures(count@ > 15 ==> result == windows::Win32::Foundation::STATUS_INVALID_PARAMETER)]
        unsafe fn RtlInitializeSid(sid: windows::Win32::Security::PSID,
            authority: *const windows::Win32::Security::SID_IDENTIFIER_AUTHORITY,
            count: u8) -> windows::Win32::Foundation::NTSTATUS;

        /// With valid, nonoverlapping buffers a complete SID fits in 68 bytes.
        #[requires(!dst.0.is_null_logic() && !src.0.is_null_logic())]
        #[requires(dst.0.addr_logic()@ + capacity@ <= usize::MAX@ + 1)]
        #[ensures(result.0@ == 0 || result == windows::Win32::Foundation::STATUS_BUFFER_TOO_SMALL)]
        #[ensures(capacity@ < 8 ==> result == windows::Win32::Foundation::STATUS_BUFFER_TOO_SMALL)]
        #[ensures(capacity@ >= 68 ==> result.0@ == 0)]
        unsafe fn RtlCopySid(capacity: u32, dst: windows::Win32::Security::PSID,
            src: windows::Win32::Security::PSID) -> windows::Win32::Foundation::NTSTATUS;

        /// Separate validity of both SIDs is needed before comparing their values.
        #[requires(!first.0.is_null_logic() && !second.0.is_null_logic())]
        #[ensures(first.0 == second.0 ==> result@ != 0)]
        unsafe fn RtlEqualSid(first: windows::Win32::Security::PSID,
            second: windows::Win32::Security::PSID) -> u8;

        /// This older entry point accepts exactly eight explicit RID arguments.
        /// ReactOS winetests/ntdll/rtl.c covers the zero and excessive-count cases.
        #[requires(!authority.is_null_logic() && !output.is_null_logic())]
        #[ensures(count@ > 8 ==> result == windows::Win32::Foundation::STATUS_INVALID_SID)]
        #[ensures(count@ <= 8 ==> result.0@ == 0 || result == windows::Win32::Foundation::STATUS_NO_MEMORY
            || result == windows::Win32::Foundation::STATUS_INSUFFICIENT_RESOURCES)]
        unsafe fn RtlAllocateAndInitializeSid(
            authority: *const windows::Win32::Security::SID_IDENTIFIER_AUTHORITY, count: u8,
            a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32,
            output: *mut windows::Win32::Security::PSID) -> windows::Win32::Foundation::NTSTATUS;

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
        unsafe fn RtlNtStatusToDosErrorNoTeb(status: windows::Win32::Foundation::NTSTATUS) -> u32;
    }
}
