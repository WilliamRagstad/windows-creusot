win32_spec! {
    mod windows.Wdk.Storage.FileSystem {
        /// Both ntdll exports exceeded the documented kernel bound in
        /// Windows Server CI. Each seed must be writable and aligned for ULONG.
        #[requires(!seed.is_null_logic() && seed.addr_logic()@ % 4 == 0)]
        unsafe fn RtlRandom(seed: *mut u32) -> u32;

        /// The ntdll export exceeded the WDK kernel documentation's
        /// exclusive MAXLONG bound on Server builds 20348 and 26100.
        /// Callers may rely only on the seed requirements here.
        #[requires(!seed.is_null_logic() && seed.addr_logic()@ % 4 == 0)]
        unsafe fn RtlRandomEx(seed: *mut u32) -> u32;

        #[requires(!source.is_null_logic())]
        #[ensures(result@ % 2 == 0)]
        unsafe fn RtlxOemStringToUnicodeSize(source: *const windows::Win32::System::Kernel::STRING) -> u32;

        #[requires(!first.is_null_logic() && !second.is_null_logic() && fold@ <= 1)]
        #[ensures(first == second ==> result@ != 0)]
        unsafe fn RtlPrefixString(first: *const windows::Win32::System::Kernel::STRING,
            second: *const windows::Win32::System::Kernel::STRING, fold: u8) -> u8;

        #[requires(!first.is_null_logic() && !second.is_null_logic() && fold@ <= 1)]
        #[ensures(first == second ==> result@ != 0)]
        unsafe fn FsRtlAreNamesEqual(first: *const windows::Win32::Foundation::UNICODE_STRING,
            second: *const windows::Win32::Foundation::UNICODE_STRING, fold: u8,
            upcase: Option<*const u16>) -> u8;

        /// Compare valid SIDs. A matching prefix need not imply matching final RIDs.
        #[requires(!first.0.is_null_logic() && !second.0.is_null_logic())]
        #[ensures(first.0 == second.0 ==> result@ != 0)]
        unsafe fn RtlEqualPrefixSid(first: windows::Win32::Security::PSID,
            second: windows::Win32::Security::PSID) -> u8;

        /// Use a complete DWORD-aligned header and a length representable in AclSize.
        #[requires(!acl.is_null_logic() && acl.addr_logic()@ % 4 == 0)]
        #[requires(8 <= length@ && length@ <= u16::MAX@ && length@ % 4 == 0)]
        #[requires(acl.addr_logic()@ + length@ <= usize::MAX@ + 1)]
        #[requires(revision@ == 2 || revision@ == 4)]
        #[ensures(result.0@ == 0)]
        unsafe fn RtlCreateAcl(acl: *mut windows::Win32::Security::ACL,
            length: u32, revision: u32) -> windows::Win32::Foundation::NTSTATUS;

        /// A successful getter may report an absent SID through a non-null output slot.
        #[requires(!descriptor.0.is_null_logic() && !defaulted.is_null_logic())]
        #[requires(!owner.is_null_logic() && owner.addr_logic()@ % (usize::BITS@ / u8::BITS@) == 0)]
        #[ensures(result.0@ <= 0)]
        unsafe fn RtlGetOwnerSecurityDescriptor(descriptor: windows::Win32::Security::PSECURITY_DESCRIPTOR,
            owner: *mut windows::Win32::Security::PSID, defaulted: *mut u8)
            -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!descriptor.0.is_null_logic() && !defaulted.is_null_logic())]
        #[requires(!group.is_null_logic() && group.addr_logic()@ % (usize::BITS@ / u8::BITS@) == 0)]
        #[ensures(result.0@ <= 0)]
        unsafe fn RtlGetGroupSecurityDescriptor(descriptor: windows::Win32::Security::PSECURITY_DESCRIPTOR,
            group: *mut windows::Win32::Security::PSID, defaulted: *mut u8)
            -> windows::Win32::Foundation::NTSTATUS;

        /// Only the presence output is unconditionally meaningful on success.
        #[requires(!descriptor.0.is_null_logic() && !slot.is_null_logic() && !defaulted.is_null_logic())]
        #[requires(!present.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn RtlGetDaclSecurityDescriptor(descriptor: windows::Win32::Security::PSECURITY_DESCRIPTOR,
            present: *mut u8, slot: *mut *mut windows::Win32::Security::ACL, defaulted: *mut u8)
            -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!descriptor.0.is_null_logic() && !slot.is_null_logic() && !defaulted.is_null_logic())]
        #[requires(!present.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn RtlGetSaclSecurityDescriptor(descriptor: windows::Win32::Security::PSECURITY_DESCRIPTOR,
            present: *mut u8, slot: *mut *mut windows::Win32::Security::ACL, defaulted: *mut u8)
            -> windows::Win32::Foundation::NTSTATUS;

        /// A supplied owner SID must outlive the absolute descriptor's use of its pointer.
        #[requires(!descriptor.0.is_null_logic() && defaulted@ <= 1)]
        #[ensures(result.0@ == 0 || result == windows::Win32::Foundation::STATUS_UNKNOWN_REVISION
            || result == windows::Win32::Foundation::STATUS_INVALID_SECURITY_DESCR)]
        unsafe fn RtlSetOwnerSecurityDescriptor(descriptor: windows::Win32::Security::PSECURITY_DESCRIPTOR,
            owner: Option<windows::Win32::Security::PSID>, defaulted: u8)
            -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!descriptor.0.is_null_logic() && defaulted@ <= 1)]
        #[ensures(result.0@ <= 0)]
        unsafe fn RtlSetGroupSecurityDescriptor(descriptor: windows::Win32::Security::PSECURITY_DESCRIPTOR,
            group: Option<windows::Win32::Security::PSID>, defaulted: u8)
            -> windows::Win32::Foundation::NTSTATUS;
    }
}
