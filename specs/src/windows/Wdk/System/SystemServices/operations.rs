win32_spec! {
    mod windows.Wdk.System.SystemServices {
        #[ensures(crate::models::wdk::population(target, result))]
        #[ensures(result@ <= usize::BITS@)]
        #[ensures((result@ == 0) == (target@ == 0))]
        #[ensures((result@ == usize::BITS@) == (target == usize::MAX))]
        unsafe fn RtlNumberOfSetBitsUlongPtr(target: usize) -> u32;

        #[ensures((result & featuremask) == result)]
        #[ensures(featuremask@ == 0 ==> result@ == 0)]
        unsafe fn RtlGetEnabledExtendedFeatures(featuremask: u64) -> u64;

        /// Counted slices are bounded so their length difference fits LONG.
        /// Outside ASCII, case-insensitive comparison uses host NLS tables.
        #[requires(a@.len() <= i32::MAX@ && b@.len() <= i32::MAX@)]
        #[ensures(a@ == b@ ==> result@ == 0)]
        #[ensures(ignore_case@ == 0
            || ((forall<i: Int> 0 <= i && i < a@.len() ==> a@[i]@ < 128)
                && (forall<i: Int> 0 <= i && i < b@.len() ==> b@[i]@ < 128))
            ==> (result@ < 0) == crate::models::wdk::precedes(a@, b@, ignore_case@ != 0)
                && (result@ > 0) == crate::models::wdk::precedes(b@, a@, ignore_case@ != 0))]
        unsafe fn RtlCompareUnicodeStrings(a: &[u16], b: &[u16], ignore_case: u8) -> i32;

        #[ensures(c@ < 128 ==> result@ == crate::models::wdk::ascii_key(c, true))]
        unsafe fn RtlUpcaseUnicodeChar(c: u16) -> u16;

        #[ensures(c@ < 128 ==> result@ == (if 65 <= c@ && c@ <= 90 { c@ + 32 } else { c@ }))]
        unsafe fn RtlDowncaseUnicodeChar(c: u16) -> u16;

        #[ensures(0 <= c@ ==> result@ == (if 97 <= c@ && c@ <= 122 { c@ - 32 } else { c@ }))]
        unsafe fn RtlUpperChar(c: i8) -> i8;

        #[requires(!string.is_null_logic())]
        #[ensures(crate::models::wdk::formatted_integer(base, result))]
        unsafe fn RtlIntegerToUnicodeString(value: u32, base: Option<u32>,
            string: *mut windows::Win32::Foundation::UNICODE_STRING) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!string.is_null_logic())]
        #[ensures(crate::models::wdk::formatted_integer(base, result))]
        unsafe fn RtlInt64ToUnicodeString(value: u64, base: Option<u32>,
            string: *mut windows::Win32::Foundation::UNICODE_STRING) -> windows::Win32::Foundation::NTSTATUS;

        /// Initialized, synchronized RTL_BITMAP and valid subrange are required.
        #[requires(!bitmap.is_null_logic() && start@ + length@ <= u32::MAX@)]
        #[ensures(result@ <= length@)]
        unsafe fn RtlNumberOfSetBitsInRange(bitmap: *const windows::Wdk::System::SystemServices::RTL_BITMAP,
            start: u32, length: u32) -> u32;

        #[requires(!bitmap.is_null_logic() && start@ + length@ <= u32::MAX@)]
        #[ensures(result@ <= length@)]
        unsafe fn RtlNumberOfClearBitsInRange(bitmap: *const windows::Wdk::System::SystemServices::RTL_BITMAP,
            start: u32, length: u32) -> u32;

        /// A positive run cannot include the reserved failure index.
        #[requires(!bitmap.is_null_logic() && n@ > 0)]
        #[ensures(result == u32::MAX || result@ + n@ <= u32::MAX@)]
        unsafe fn RtlFindClearBits(bitmap: *const windows::Wdk::System::SystemServices::RTL_BITMAP,
            n: u32, hint: u32) -> u32;

        #[requires(!bitmap.is_null_logic() && n@ > 0)]
        #[ensures(result == u32::MAX || result@ + n@ <= u32::MAX@)]
        unsafe fn RtlFindSetBits(bitmap: *const windows::Wdk::System::SystemServices::RTL_BITMAP,
            n: u32, hint: u32) -> u32;

        #[requires(!bitmap.is_null_logic() && n@ > 0)]
        #[ensures(result == u32::MAX || result@ + n@ <= u32::MAX@)]
        unsafe fn RtlFindClearBitsAndSet(bitmap: *const windows::Wdk::System::SystemServices::RTL_BITMAP,
            n: u32, hint: u32) -> u32;

        #[requires(!bitmap.is_null_logic() && n@ > 0)]
        #[ensures(result == u32::MAX || result@ + n@ <= u32::MAX@)]
        unsafe fn RtlFindSetBitsAndClear(bitmap: *const windows::Wdk::System::SystemServices::RTL_BITMAP,
            n: u32, hint: u32) -> u32;

        /// Only the populated prefix is observable. No assumption about ordering
        /// in longest-run mode or contents of the remaining slots.
        #[requires(!bitmap.is_null_logic() && 0 < (*runs)@.len() && (*runs)@.len() <= u32::MAX@)]
        #[ensures(result@ <= (*runs)@.len() && (^runs)@.len() == (*runs)@.len())]
        #[ensures(forall<i: Int> 0 <= i && i < result@ ==>
            0 < (^runs)@[i].NumberOfBits@
            && (^runs)@[i].StartingIndex@ + (^runs)@[i].NumberOfBits@ <= u32::MAX@)]
        #[ensures(forall<i: Int, j: Int> 0 <= i && i < j && j < result@ ==>
            (^runs)@[i].StartingIndex@ + (^runs)@[i].NumberOfBits@ <= (^runs)@[j].StartingIndex@
            || (^runs)@[j].StartingIndex@ + (^runs)@[j].NumberOfBits@ <= (^runs)@[i].StartingIndex@)]
        unsafe fn RtlFindClearRuns(bitmap: *const windows::Wdk::System::SystemServices::RTL_BITMAP,
            runs: &mut [windows::Wdk::System::SystemServices::RTL_BITMAP_RUN], longest: u8) -> u32;

        /// Legacy queries operate on group zero. A KAFFINITY has pointer width.
        #[ensures(0 < result@ && result@ <= usize::BITS@)]
        unsafe fn KeQueryActiveProcessorCount(mask: Option<*mut usize>) -> u32;

        #[ensures(0 < result@ && result@ <= usize::BITS@)]
        unsafe fn KeQueryMaximumProcessorCount() -> u32;

        #[ensures(result@ != 0)]
        unsafe fn KeQueryActiveProcessors() -> usize;

        #[ensures(group@ == 0 ==> result@ != 0)]
        unsafe fn KeQueryGroupAffinity(group: u16) -> usize;

        #[ensures(result@ > 0)]
        unsafe fn KeQueryActiveGroupCount() -> u16;

        #[ensures(result@ > 0)]
        unsafe fn KeQueryMaximumGroupCount() -> u16;

        /// Nonexistent groups can report zero, but group zero always exists.
        #[ensures(group != u16::MAX ==> result@ <= usize::BITS@)]
        #[ensures(group == u16::MAX || group@ == 0 ==> result@ > 0)]
        #[ensures(result@ <= usize::BITS@ * u16::MAX@)]
        unsafe fn KeQueryActiveProcessorCountEx(group: u16) -> u32;

        #[ensures(group != u16::MAX ==> result@ <= usize::BITS@)]
        #[ensures(group == u16::MAX || group@ == 0 ==> result@ > 0)]
        #[ensures(result@ <= usize::BITS@ * u16::MAX@)]
        unsafe fn KeQueryMaximumProcessorCountEx(group: u16) -> u32;

        /// A NUMA node can span several groups.
        #[ensures(result@ <= usize::BITS@ * u16::MAX@)]
        unsafe fn KeQueryNodeActiveProcessorCount(node: u16) -> u32;

        /// KernelMode or UserMode, excluding MaximumMode.
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn ExGetPreviousMode() -> i8;

        /// FirmwareTypeUnknown, FirmwareTypeBios or FirmwareTypeUefi.
        #[ensures(0 <= result.0@ && result.0@ < 3)]
        unsafe fn ExGetFirmwareType() -> windows::Win32::System::SystemInformation::FIRMWARE_TYPE;

        /// MmSmallSystem, MmMediumSystem or MmLargeSystem.
        #[ensures(0 <= result.0@ && result.0@ <= 2)]
        unsafe fn MmQuerySystemSize() -> windows::Wdk::System::SystemServices::MM_SYSTEMSIZE;

        #[ensures(result@ > 0)]
        unsafe fn KeQueryTimeIncrement() -> u32;

        #[ensures(result@ > 0)]
        unsafe fn ExSetTimerResolution(desired: u32, enable: u8) -> u32;

        #[ensures(result@ > 0)]
        unsafe fn IoSizeofWorkItem() -> u32;

        #[ensures(result@ > 0)]
        unsafe fn ExSizeOfRundownProtectionCacheAware() -> usize;

        /// Close a real object handle. Kernel-mode access depends on previous mode.
        #[requires(!handle.0.is_null_logic() && handle.0.addr_logic() != usize::MAX)]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwClose(handle: windows::Win32::Foundation::HANDLE) -> windows::Win32::Foundation::NTSTATUS;

        /// Success terminates the current system thread and cannot return.
        #[ensures(result.0@ < 0)]
        unsafe fn PsTerminateSystemThread(exitstatus: windows::Win32::Foundation::NTSTATUS)
            -> windows::Win32::Foundation::NTSTATUS;
    }
}
