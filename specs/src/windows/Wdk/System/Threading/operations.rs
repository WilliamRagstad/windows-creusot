win32_spec! {
    mod windows.Wdk.System.Threading {
        #[requires(!timerhandle.0.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtCancelTimer(
            timerhandle: windows::Win32::Foundation::HANDLE,
            currentstate: Option<*mut u8>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!timerhandle.is_null_logic())]
        #[requires(timertype.0@ == 0 || timertype.0@ == 1)]
        #[ensures(result.0@ <= 0 || result == windows::Win32::Foundation::STATUS_OBJECT_NAME_EXISTS)]
        unsafe fn NtCreateTimer(
            timerhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: Option<*const windows::Wdk::Foundation::OBJECT_ATTRIBUTES>,
            timertype: windows::Win32::System::Kernel::TIMER_TYPE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!eventhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(eventhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtOpenEvent(
            eventhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!processhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(processhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtOpenProcess(
            processhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
            clientid: Option<*const windows::Win32::System::WindowsProgramming::CLIENT_ID>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!timerhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(timerhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtOpenTimer(
            timerhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!processhandle.0.is_null_logic())]
        #[requires(processinformationlength@ == 0 || (!processinformation.is_null_logic() && processinformation.addr_logic()@ + processinformationlength@ <= usize::MAX@ + 1))]
        #[ensures(processinformationclass.0@ == 0 ==> result.0@ <= 0)]
        #[ensures(processinformationclass.0@ == 0 && processinformationlength@ == 0 ==> result.0@ < 0)]
        unsafe fn NtQueryInformationProcess(
            processhandle: windows::Win32::Foundation::HANDLE,
            processinformationclass: windows::Wdk::System::Threading::PROCESSINFOCLASS,
            processinformation: *mut core::ffi::c_void,
            processinformationlength: u32,
            returnlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!threadhandle.0.is_null_logic())]
        #[requires(threadinformationlength@ == 0 || (!threadinformation.is_null_logic() && threadinformation.addr_logic()@ + threadinformationlength@ <= usize::MAX@ + 1))]
        #[ensures(threadinformationclass.0@ == 0 ==> result.0@ <= 0)]
        #[ensures(threadinformationclass.0@ == 0 && threadinformationlength@ == 0 ==> result.0@ < 0)]
        unsafe fn NtQueryInformationThread(
            threadhandle: windows::Win32::Foundation::HANDLE,
            threadinformationclass: windows::Wdk::System::Threading::THREADINFOCLASS,
            threadinformation: *mut core::ffi::c_void,
            threadinformationlength: u32,
            returnlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!threadhandle.0.is_null_logic())]
        #[requires(threadinformationlength@ == 0 || (!threadinformation.is_null_logic() && threadinformation.addr_logic()@ + threadinformationlength@ <= usize::MAX@ + 1))]
        #[ensures(threadinformationclass.0@ == 2 ==> result.0@ <= 0)]
        unsafe fn NtSetInformationThread(
            threadhandle: windows::Win32::Foundation::HANDLE,
            threadinformationclass: windows::Wdk::System::Threading::THREADINFOCLASS,
            threadinformation: *const core::ffi::c_void,
            threadinformationlength: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!timerhandle.0.is_null_logic())]
        #[requires(!duetime.is_null_logic())]
        #[requires(match period { None => true, Some(t) => t@ >= 0 })]
        #[ensures(result.0@ <= 0 || (resumetimer@ != 0 && result == windows::Win32::Foundation::STATUS_TIMER_RESUME_IGNORED))]
        unsafe fn NtSetTimer(
            timerhandle: windows::Win32::Foundation::HANDLE,
            duetime: *const i64,
            timerapcroutine: windows::Wdk::System::SystemServices::PTIMER_APC_ROUTINE,
            timercontext: Option<*const core::ffi::c_void>,
            resumetimer: u8,
            period: Option<i32>,
            previousstate: Option<*mut u8>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!timerhandle.0.is_null_logic())]
        #[requires(timersetinformationclass.0@ == 0)]
        #[requires(crate::models::wdk::output_extent(timersetinformation, timersetinformationlength))]
        #[ensures(result.0@ <= 0 || result == windows::Win32::Foundation::STATUS_TIMER_RESUME_IGNORED)]
        unsafe fn NtSetTimerEx(
            timerhandle: windows::Win32::Foundation::HANDLE,
            timersetinformationclass: windows::Wdk::System::Threading::TIMER_SET_INFORMATION_CLASS,
            timersetinformation: Option<*mut core::ffi::c_void>,
            timersetinformationlength: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Termination may complete after the call returns. No exit observation is implied.
        #[ensures(result.0@ <= 0)]
        unsafe fn NtTerminateProcess(
            processhandle: Option<windows::Win32::Foundation::HANDLE>,
            exitstatus: windows::Win32::Foundation::NTSTATUS,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// A null timeout permits an indefinite wait. An abandoned mutant can satisfy a wait.
        #[requires(!handle.0.is_null_logic())]
        #[ensures(crate::models::wdk::wait_status(result, !timeout.is_null_logic()))]
        unsafe fn NtWaitForSingleObject(
            handle: windows::Win32::Foundation::HANDLE,
            alertable: u8,
            timeout: *mut i64,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!timerhandle.0.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwCancelTimer(
            timerhandle: windows::Win32::Foundation::HANDLE,
            currentstate: Option<*mut u8>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!timerhandle.is_null_logic())]
        #[requires(timertype.0@ == 0 || timertype.0@ == 1)]
        #[ensures(result.0@ <= 0 || result == windows::Win32::Foundation::STATUS_OBJECT_NAME_EXISTS)]
        unsafe fn ZwCreateTimer(
            timerhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: Option<*const windows::Wdk::Foundation::OBJECT_ATTRIBUTES>,
            timertype: windows::Win32::System::Kernel::TIMER_TYPE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!eventhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(eventhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwOpenEvent(
            eventhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!processhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(processhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwOpenProcess(
            processhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
            clientid: Option<*const windows::Win32::System::WindowsProgramming::CLIENT_ID>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!timerhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(timerhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwOpenTimer(
            timerhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!processhandle.0.is_null_logic())]
        #[requires(processinformationlength@ == 0 || (!processinformation.is_null_logic() && processinformation.addr_logic()@ + processinformationlength@ <= usize::MAX@ + 1))]
        #[ensures(processinformationclass.0@ == 0 ==> result.0@ <= 0)]
        #[ensures(processinformationclass.0@ == 0 && processinformationlength@ == 0 ==> result.0@ < 0)]
        unsafe fn ZwQueryInformationProcess(
            processhandle: windows::Win32::Foundation::HANDLE,
            processinformationclass: windows::Wdk::System::Threading::PROCESSINFOCLASS,
            processinformation: *mut core::ffi::c_void,
            processinformationlength: u32,
            returnlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!threadhandle.0.is_null_logic())]
        #[requires(threadinformationlength@ == 0 || (!threadinformation.is_null_logic() && threadinformation.addr_logic()@ + threadinformationlength@ <= usize::MAX@ + 1))]
        #[ensures(threadinformationclass.0@ == 0 ==> result.0@ <= 0)]
        #[ensures(threadinformationclass.0@ == 0 && threadinformationlength@ == 0 ==> result.0@ < 0)]
        unsafe fn ZwQueryInformationThread(
            threadhandle: windows::Win32::Foundation::HANDLE,
            threadinformationclass: windows::Wdk::System::Threading::THREADINFOCLASS,
            threadinformation: *mut core::ffi::c_void,
            threadinformationlength: u32,
            returnlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!threadhandle.0.is_null_logic())]
        #[requires(threadinformationlength@ == 0 || (!threadinformation.is_null_logic() && threadinformation.addr_logic()@ + threadinformationlength@ <= usize::MAX@ + 1))]
        #[ensures(threadinformationclass.0@ == 2 ==> result.0@ <= 0)]
        unsafe fn ZwSetInformationThread(
            threadhandle: windows::Win32::Foundation::HANDLE,
            threadinformationclass: windows::Wdk::System::Threading::THREADINFOCLASS,
            threadinformation: *const core::ffi::c_void,
            threadinformationlength: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!timerhandle.0.is_null_logic())]
        #[requires(!duetime.is_null_logic())]
        #[requires(match period { None => true, Some(t) => t@ >= 0 })]
        #[ensures(result.0@ <= 0 || (resumetimer@ != 0 && result == windows::Win32::Foundation::STATUS_TIMER_RESUME_IGNORED))]
        unsafe fn ZwSetTimer(
            timerhandle: windows::Win32::Foundation::HANDLE,
            duetime: *const i64,
            timerapcroutine: windows::Wdk::System::SystemServices::PTIMER_APC_ROUTINE,
            timercontext: Option<*const core::ffi::c_void>,
            resumetimer: u8,
            period: Option<i32>,
            previousstate: Option<*mut u8>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!timerhandle.0.is_null_logic())]
        #[requires(timersetinformationclass.0@ == 0)]
        #[requires(crate::models::wdk::output_extent(timersetinformation, timersetinformationlength))]
        #[ensures(result.0@ <= 0 || result == windows::Win32::Foundation::STATUS_TIMER_RESUME_IGNORED)]
        unsafe fn ZwSetTimerEx(
            timerhandle: windows::Win32::Foundation::HANDLE,
            timersetinformationclass: windows::Wdk::System::Threading::TIMER_SET_INFORMATION_CLASS,
            timersetinformation: Option<*mut core::ffi::c_void>,
            timersetinformationlength: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Termination may complete after the call returns. No exit observation is implied.
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwTerminateProcess(
            processhandle: Option<windows::Win32::Foundation::HANDLE>,
            exitstatus: windows::Win32::Foundation::NTSTATUS,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// A null timeout permits an indefinite wait. An abandoned mutant can satisfy a wait.
        #[requires(!handle.0.is_null_logic())]
        #[ensures(crate::models::wdk::wait_status(result, match timeout { Some(t) => !t.is_null_logic(), None => false }))]
        unsafe fn ZwWaitForSingleObject(
            handle: windows::Win32::Foundation::HANDLE,
            alertable: u8,
            timeout: Option<*const i64>,
        ) -> windows::Win32::Foundation::NTSTATUS;
    }
}
