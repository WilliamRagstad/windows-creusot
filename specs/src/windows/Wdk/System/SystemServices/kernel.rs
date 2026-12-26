win32_spec! {
    mod windows.Wdk.System.SystemServices {
        /// Extract a record's sector-aligned byte offset. The SDK's minimum unit is 512.
        #[requires(!lsn.is_null_logic())]
        #[ensures(result@ % 512 == 0)]
        unsafe fn ClfsLsnBlockOffset(lsn: *const windows::Win32::Storage::FileSystem::CLS_LSN) -> u32;

        #[requires(!lsn.is_null_logic())]
        #[ensures(result@ < 512)]
        unsafe fn ClfsLsnRecordSequence(lsn: *const windows::Win32::Storage::FileSystem::CLS_LSN) -> u32;

        /// Compare stable LSNs from one stream, including its boundary values.
        #[requires(!left.is_null_logic() && !right.is_null_logic())]
        #[ensures(left == right ==> result@ != 0)]
        unsafe fn ClfsLsnEqual(left: *const windows::Win32::Storage::FileSystem::CLS_LSN,
            right: *const windows::Win32::Storage::FileSystem::CLS_LSN) -> u8;

        #[requires(!left.is_null_logic() && !right.is_null_logic())]
        #[ensures(left == right ==> result@ == 0)]
        unsafe fn ClfsLsnLess(left: *const windows::Win32::Storage::FileSystem::CLS_LSN,
            right: *const windows::Win32::Storage::FileSystem::CLS_LSN) -> u8;

        #[requires(!left.is_null_logic() && !right.is_null_logic())]
        #[ensures(left == right ==> result@ == 0)]
        unsafe fn ClfsLsnGreater(left: *const windows::Win32::Storage::FileSystem::CLS_LSN,
            right: *const windows::Win32::Storage::FileSystem::CLS_LSN) -> u8;

        /// Conventional PCI transfers require resident storage for the whole interval.
        #[requires(crate::models::wdk::pci_transfer(kind, slot, buffer.addr_logic(), offset, length))]
        #[ensures(result@ <= length@)]
        unsafe fn HalGetBusDataByOffset(kind: windows::Wdk::System::SystemServices::BUS_DATA_TYPE,
            bus: u32, slot: u32, buffer: *mut core::ffi::c_void, offset: u32, length: u32) -> u32;

        #[requires(crate::models::wdk::pci_transfer(kind, slot, buffer.addr_logic(), offset, length))]
        #[ensures(result@ <= length@)]
        unsafe fn HalSetBusDataByOffset(kind: windows::Wdk::System::SystemServices::BUS_DATA_TYPE,
            bus: u32, slot: u32, buffer: *const core::ffi::c_void, offset: u32, length: u32) -> u32;

        /// A non-alertable kernel delay cannot complete due to an alert or a user APC.
        #[requires((mode@ == 0 || mode@ == 1) && alertable@ <= 1 && !interval.is_null_logic())]
        #[ensures(result.0@ == 0 || result == windows::Win32::Foundation::STATUS_ALERTED
            || result == windows::Win32::Foundation::STATUS_USER_APC)]
        #[ensures(mode@ == 0 && alertable@ == 0 ==> result.0@ == 0)]
        unsafe fn KeDelayExecutionThread(mode: i8, alertable: u8, interval: *const i64)
            -> windows::Win32::Foundation::NTSTATUS;

        /// Resident initialized dispatcher object. A stack object or mutex requires KernelMode.
        #[requires(!object.is_null_logic() && (reason.0@ == 0 || reason.0@ == 6))]
        #[requires((mode@ == 0 || mode@ == 1) && alertable@ <= 1)]
        #[ensures(crate::models::wdk::wait_outcome(1, false, timeout, result))]
        #[ensures(mode@ == 0 && alertable@ == 0 ==> result.0@ != 192 && result.0@ != 257)]
        unsafe fn KeWaitForSingleObject(object: *const core::ffi::c_void,
            reason: windows::Wdk::System::SystemServices::KWAIT_REASON,
            mode: i8, alertable: u8, timeout: Option<*const i64>)
            -> windows::Win32::Foundation::NTSTATUS;

        /// WaitAll requires distinct objects. An external nonpaged block per object
        /// is required once the thread's three built-in wait blocks are exhausted.
        #[requires(0 < objects@.len() && objects@.len() <= 64)]
        #[requires(forall<i: Int> 0 <= i && i < objects@.len() ==> !objects@[i].is_null_logic())]
        #[requires(kind.0@ == 0 ==> forall<i: Int, j: Int>
            0 <= i && i < j && j < objects@.len() ==> objects@[i] != objects@[j])]
        #[requires(kind.0@ == 0 || kind.0@ == 1)]
        #[requires(reason.0@ == 0 || reason.0@ == 6)]
        #[requires((mode@ == 0 || mode@ == 1) && alertable@ <= 1)]
        #[requires(objects@.len() > 3 ==> match blocks { None => false, Some(b) => !b.is_null_logic() })]
        #[ensures(crate::models::wdk::wait_outcome(objects@.len(), kind.0@ == 1, timeout, result))]
        #[ensures(mode@ == 0 && alertable@ == 0 ==> result.0@ != 192 && result.0@ != 257)]
        unsafe fn KeWaitForMultipleObjects(objects: &[*const core::ffi::c_void],
            kind: windows::Win32::System::Kernel::WAIT_TYPE,
            reason: windows::Wdk::System::SystemServices::KWAIT_REASON,
            mode: i8, alertable: u8, timeout: Option<*const i64>,
            blocks: Option<*mut windows::Wdk::Foundation::KWAIT_BLOCK>)
            -> windows::Win32::Foundation::NTSTATUS;

        /// Signaled is one. Recursive acquisitions can drive the state below zero.
        #[requires(!mutex.is_null_logic())]
        #[ensures(result@ <= 1)]
        unsafe fn KeReadStateMutex(mutex: *const windows::Wdk::Foundation::KMUTANT) -> i32;

        /// Only the owning thread may release. The return is the state before release.
        #[requires(!mutex.is_null_logic() && wait@ <= 1)]
        #[ensures(result@ <= 0)]
        unsafe fn KeReleaseMutex(mutex: *mut windows::Wdk::Foundation::KMUTANT, wait: u8) -> i32;

        #[requires(!semaphore.is_null_logic())]
        #[ensures(result@ >= 0)]
        unsafe fn KeReadStateSemaphore(
            semaphore: *const windows::Wdk::System::SystemServices::KSEMAPHORE) -> i32;

        /// A normal return excludes counts above the configured positive LONG limit.
        #[requires(!semaphore.is_null_logic() && adjustment@ > 0 && wait@ <= 1)]
        #[requires(0 <= increment@ && increment@ <= 31)]
        #[ensures(0 <= result@ && result@ + adjustment@ <= i32::MAX@)]
        unsafe fn KeReleaseSemaphore(semaphore: *mut windows::Wdk::System::SystemServices::KSEMAPHORE,
            increment: i32, adjustment: i32, wait: u8) -> i32;

        #[requires(thread.0@ != 0)]
        #[ensures(0 <= result@ && result@ <= 31)]
        unsafe fn KeQueryPriorityThread(thread: windows::Wdk::Foundation::PKTHREAD) -> i32;

        /// Driver-created threads may not be assigned the reserved LOW_PRIORITY.
        #[requires(thread.0@ != 0 && 1 <= priority@ && priority@ <= 31)]
        #[ensures(0 <= result@ && result@ <= 31)]
        unsafe fn KeSetPriorityThread(thread: windows::Wdk::Foundation::PKTHREAD, priority: i32) -> i32;

        #[ensures(result@ <= 31)]
        unsafe fn KeGetCurrentIrql() -> u8;

        /// The returned old level is the one to restore. Raising must never lower IRQL.
        #[requires(level@ <= 31)]
        #[ensures(result@ <= level@)]
        unsafe fn KfRaiseIrql(level: u8) -> u8;

        /// The caller is a threaded DPC running at PASSIVE_LEVEL or DISPATCH_LEVEL.
        #[requires(!lock.is_null_logic() && lock.addr_logic()@ % (usize::BITS@ / 8) == 0)]
        #[ensures(result@ == 0 || result@ == 2)]
        unsafe fn KeAcquireSpinLockForDpc(lock: *mut usize) -> u8;

        #[requires(interrupt.0@ != 0)]
        #[ensures(result@ <= 31)]
        unsafe fn KeAcquireInterruptSpinLock(interrupt: windows::Wdk::Foundation::PKINTERRUPT) -> u8;

        /// Require initialized counted strings with contents stable during comparison.
        #[requires(!first.is_null_logic() && !second.is_null_logic() && fold@ <= 1)]
        #[ensures(first == second ==> result@ == 0)]
        unsafe fn RtlCompareString(first: *const windows::Win32::System::Kernel::STRING,
            second: *const windows::Win32::System::Kernel::STRING, fold: u8) -> i32;

        #[requires(!first.is_null_logic() && !second.is_null_logic() && fold@ <= 1)]
        #[ensures(first == second ==> result@ == 0)]
        unsafe fn RtlCompareUnicodeString(first: *const windows::Win32::Foundation::UNICODE_STRING,
            second: *const windows::Win32::Foundation::UNICODE_STRING, fold: u8) -> i32;

        #[requires(!first.is_null_logic() && !second.is_null_logic() && fold@ <= 1)]
        #[ensures(first == second ==> result@ != 0)]
        unsafe fn RtlEqualString(first: *const windows::Win32::System::Kernel::STRING,
            second: *const windows::Win32::System::Kernel::STRING, fold: u8) -> u8;

        #[requires(!first.is_null_logic() && !second.is_null_logic() && fold@ <= 1)]
        #[ensures(first == second ==> result@ != 0)]
        unsafe fn RtlEqualUnicodeString(first: *const windows::Win32::Foundation::UNICODE_STRING,
            second: *const windows::Win32::Foundation::UNICODE_STRING, fold: u8) -> u8;

        #[requires(!first.is_null_logic() && !second.is_null_logic() && fold@ <= 1)]
        #[ensures(first == second ==> result@ != 0)]
        unsafe fn RtlPrefixUnicodeString(first: *const windows::Win32::Foundation::UNICODE_STRING,
            second: *const windows::Win32::Foundation::UNICODE_STRING, fold: u8) -> u8;

        /// Zero indicates translation failure. Successful sizes include one UTF-16 NUL.
        #[requires(!source.is_null_logic())]
        #[ensures(result@ % 2 == 0)]
        unsafe fn RtlxAnsiStringToUnicodeSize(source: *const windows::Win32::System::Kernel::STRING) -> u32;

        #[requires(!destination.is_null_logic() && !source.is_null_logic())]
        #[ensures(result.0@ == 0 || result == windows::Win32::Foundation::STATUS_BUFFER_TOO_SMALL)]
        unsafe fn RtlAppendUnicodeStringToString(destination: *mut windows::Win32::Foundation::UNICODE_STRING,
            source: *const windows::Win32::Foundation::UNICODE_STRING) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!destination.is_null_logic())]
        #[ensures(result.0@ == 0 || result == windows::Win32::Foundation::STATUS_BUFFER_TOO_SMALL)]
        unsafe fn RtlAppendUnicodeToString<P1: windows::core::Param<windows::core::PCWSTR>>(
            destination: *mut windows::Win32::Foundation::UNICODE_STRING, source: P1)
            -> windows::Win32::Foundation::NTSTATUS;

        /// Both DEFAULT and X65599 are accepted. Null pointers and an unsupported
        /// selector have a documented failure independent of the string contents.
        #[requires(fold@ <= 1)]
        #[ensures(result.0@ <= 0)]
        #[ensures(source.is_null_logic() || value.is_null_logic() || algorithm@ > 1
            ==> result == windows::Win32::Foundation::STATUS_INVALID_PARAMETER)]
        unsafe fn RtlHashUnicodeString(source: *const windows::Win32::Foundation::UNICODE_STRING,
            fold: u8, algorithm: u32, value: *mut u32) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!text.is_null_logic())]
        #[requires(!guid.is_null_logic() && guid.addr_logic()@ % 4 == 0)]
        #[ensures(result.0@ <= 0)]
        unsafe fn RtlGUIDFromString(text: *const windows::Win32::Foundation::UNICODE_STRING,
            guid: *mut windows::core::GUID) -> windows::Win32::Foundation::NTSTATUS;

        /// Successful formatting allocates the buffer. Release it via RtlFreeUnicodeString.
        #[requires(!guid.is_null_logic())]
        #[requires(!text.is_null_logic() && text.addr_logic()@ % (usize::BITS@ / u8::BITS@) == 0)]
        #[ensures(result.0@ <= 0)]
        unsafe fn RtlStringFromGUID(guid: *const windows::core::GUID,
            text: *mut windows::Win32::Foundation::UNICODE_STRING) -> windows::Win32::Foundation::NTSTATUS;

        /// A nonnumeric nonempty string can successfully convert to zero.
        #[requires(!text.is_null_logic())]
        #[requires(match base { None => true, Some(b) => b@ == 0 || b@ == 2 || b@ == 8 || b@ == 10 || b@ == 16 })]
        #[requires(!value.is_null_logic() && value.addr_logic()@ % 4 == 0)]
        #[ensures(result.0@ <= 0)]
        unsafe fn RtlUnicodeStringToInteger(text: *const windows::Win32::Foundation::UNICODE_STRING,
            base: Option<u32>, value: *mut u32) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!descriptor.0.is_null_logic())]
        #[ensures(revision@ == 1 ==> result.0@ == 0)]
        #[ensures(revision@ != 1 ==> result == windows::Win32::Foundation::STATUS_UNKNOWN_REVISION)]
        unsafe fn RtlCreateSecurityDescriptor(descriptor: windows::Win32::Security::PSECURITY_DESCRIPTOR,
            revision: u32) -> windows::Win32::Foundation::NTSTATUS;

        /// The shortest relative descriptor has four 32-bit offsets and a 4-byte header.
        #[requires(!descriptor.0.is_null_logic())]
        #[ensures(result@ >= 20)]
        unsafe fn RtlLengthSecurityDescriptor(descriptor: windows::Win32::Security::PSECURITY_DESCRIPTOR) -> u32;

        #[requires(!descriptor.0.is_null_logic() && present@ <= 1 && defaulted@ <= 1)]
        #[ensures(result.0@ == 0 || result == windows::Win32::Foundation::STATUS_UNKNOWN_REVISION
            || result == windows::Win32::Foundation::STATUS_INVALID_SECURITY_DESCR)]
        unsafe fn RtlSetDaclSecurityDescriptor(descriptor: windows::Win32::Security::PSECURITY_DESCRIPTOR,
            present: u8, dacl: Option<*const windows::Win32::Security::ACL>, defaulted: u8)
            -> windows::Win32::Foundation::NTSTATUS;
    }
}
