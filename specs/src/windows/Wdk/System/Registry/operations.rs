win32_spec! {
    mod windows.Wdk.System.Registry {
        #[requires(!transactionhandle.0.is_null_logic())]
        #[requires(flags@ == 0)]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtCommitRegistryTransaction(
            transactionhandle: windows::Win32::Foundation::HANDLE,
            flags: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(match titleindex { None => true, Some(t) => t@ == 0 })]
        #[ensures(result.0@ <= 0 || result == windows::Win32::Foundation::STATUS_OBJECT_NAME_EXISTS)]
        unsafe fn NtCreateKey(
            keyhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
            titleindex: Option<u32>,
            class: Option<*const windows::Win32::Foundation::UNICODE_STRING>,
            createoptions: u32,
            disposition: Option<*mut u32>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(!transactionhandle.0.is_null_logic())]
        #[requires(match titleindex { None => true, Some(t) => t@ == 0 })]
        #[ensures(result.0@ <= 0 || result == windows::Win32::Foundation::STATUS_OBJECT_NAME_EXISTS)]
        unsafe fn NtCreateKeyTransacted(
            keyhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
            titleindex: Option<u32>,
            class: Option<*const windows::Win32::Foundation::UNICODE_STRING>,
            createoptions: u32,
            transactionhandle: windows::Win32::Foundation::HANDLE,
            disposition: Option<*mut u32>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!transactionhandle.is_null_logic())]
        #[requires(match createoptions { None => true, Some(options) => options@ == 0 })]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtCreateRegistryTransaction(
            transactionhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: Option<*const windows::Wdk::Foundation::OBJECT_ATTRIBUTES>,
            createoptions: Option<u32>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtDeleteKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!valuename.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtDeleteValueKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            valuename: *const windows::Win32::Foundation::UNICODE_STRING,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// A size probe for a structured information class cannot return a complete record.
        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!resultlength.is_null_logic())]
        #[requires(crate::models::wdk::output_extent(keyinformation, length))]
        #[requires(0 <= keyinformationclass.0@ && keyinformationclass.0@ < 10)]
        #[ensures(result.0@ <= 0)]
        #[ensures(length@ == 0 ==> result.0@ < 0)]
        unsafe fn NtEnumerateKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            index: u32,
            keyinformationclass: windows::Wdk::System::Registry::KEY_INFORMATION_CLASS,
            keyinformation: Option<*mut core::ffi::c_void>,
            length: u32,
            resultlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// A size probe for a structured information class cannot return a complete record.
        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!resultlength.is_null_logic())]
        #[requires(crate::models::wdk::output_extent(keyvalueinformation, length))]
        #[requires(0 <= keyvalueinformationclass.0@ && keyvalueinformationclass.0@ < 6)]
        #[requires(keyvalueinformationclass.0@ == 3 || keyvalueinformationclass.0@ == 4 ==>
            match keyvalueinformation { None => true, Some(p) => p.addr_logic()@ % 8 == 0 })]
        #[ensures(result.0@ <= 0)]
        #[ensures(length@ == 0 ==> result.0@ < 0)]
        unsafe fn NtEnumerateValueKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            index: u32,
            keyvalueinformationclass: windows::Wdk::System::Registry::KEY_VALUE_INFORMATION_CLASS,
            keyvalueinformation: Option<*mut core::ffi::c_void>,
            length: u32,
            resultlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtFlushKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// The subordinate count is zero or one. STATUS_PENDING is an asynchronous request, not completion.
        #[requires(!masterkeyhandle.0.is_null_logic())]
        #[requires(!iostatusblock.is_null_logic())]
        #[requires(match subordinateobjects { None => true, Some(s) => s@.len() <= 1 })]
        #[requires(crate::models::wdk::output_extent(buffer, buffersize))]
        #[ensures(result == windows::Win32::Foundation::STATUS_PENDING ==> asynchronous@ != 0)]
        unsafe fn NtNotifyChangeMultipleKeys(
            masterkeyhandle: windows::Win32::Foundation::HANDLE,
            subordinateobjects: Option<&[windows::Wdk::Foundation::OBJECT_ATTRIBUTES]>,
            event: Option<windows::Win32::Foundation::HANDLE>,
            apcroutine: windows::Win32::System::IO::PIO_APC_ROUTINE,
            apccontext: Option<*const core::ffi::c_void>,
            iostatusblock: *mut windows::Win32::System::IO::IO_STATUS_BLOCK,
            completionfilter: u32,
            watchtree: u8,
            buffer: Option<*mut core::ffi::c_void>,
            buffersize: u32,
            asynchronous: u8,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(keyhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtOpenKey(
            keyhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(openoptions@ == 0 || openoptions@ == 4 || openoptions@ == 8 || openoptions@ == 12)]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtOpenKeyEx(
            keyhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
            openoptions: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(!transactionhandle.0.is_null_logic())]
        #[requires(keyhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtOpenKeyTransacted(
            keyhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
            transactionhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(!transactionhandle.0.is_null_logic())]
        #[requires(openoptions@ == 0 || openoptions@ == 4 || openoptions@ == 8 || openoptions@ == 12)]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtOpenKeyTransactedEx(
            keyhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
            openoptions: u32,
            transactionhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!transactionhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(transactionhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtOpenRegistryTransaction(
            transactionhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// A size probe for a structured information class cannot return a complete record.
        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!resultlength.is_null_logic())]
        #[requires(crate::models::wdk::output_extent(keyinformation, length))]
        #[requires(0 <= keyinformationclass.0@ && keyinformationclass.0@ < 10)]
        #[ensures(result.0@ <= 0)]
        #[ensures(length@ == 0 ==> result.0@ < 0)]
        unsafe fn NtQueryKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            keyinformationclass: windows::Wdk::System::Registry::KEY_INFORMATION_CLASS,
            keyinformation: Option<*mut core::ffi::c_void>,
            length: u32,
            resultlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!bufferlength.is_null_logic())]
        #[requires((*valueentries)@.len() <= u32::MAX@)]
        #[requires(forall<i: Int> 0 <= i && i < (*valueentries)@.len() ==> !(*valueentries)@[i].ValueName.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        #[ensures((^valueentries)@.len() == (*valueentries)@.len())]
        #[ensures(forall<i: Int> result.0@ == 0 && 0 <= i && i < (*valueentries)@.len() ==>
            (^valueentries)@[i].ValueName == (*valueentries)@[i].ValueName
            && (^valueentries)@[i].DataOffset@ + (^valueentries)@[i].DataLength@ <= u32::MAX@)]
        unsafe fn NtQueryMultipleValueKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            valueentries: &mut [windows::Wdk::System::Registry::KEY_VALUE_ENTRY],
            valuebuffer: *mut core::ffi::c_void,
            bufferlength: *mut u32,
            requiredbufferlength: Option<*mut u32>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// A size probe for a structured information class cannot return a complete record.
        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!valuename.is_null_logic())]
        #[requires(!resultlength.is_null_logic())]
        #[requires(crate::models::wdk::output_extent(keyvalueinformation, length))]
        #[requires(0 <= keyvalueinformationclass.0@ && keyvalueinformationclass.0@ < 6)]
        #[requires(keyvalueinformationclass.0@ == 3 || keyvalueinformationclass.0@ == 4 ==>
            match keyvalueinformation { None => true, Some(p) => p.addr_logic()@ % 8 == 0 })]
        #[ensures(result.0@ <= 0)]
        #[ensures(length@ == 0 ==> result.0@ < 0)]
        unsafe fn NtQueryValueKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            valuename: *const windows::Win32::Foundation::UNICODE_STRING,
            keyvalueinformationclass: windows::Wdk::System::Registry::KEY_VALUE_INFORMATION_CLASS,
            keyvalueinformation: Option<*mut core::ffi::c_void>,
            length: u32,
            resultlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!newname.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtRenameKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            newname: *const windows::Win32::Foundation::UNICODE_STRING,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[ensures(result.0@ <= 0 || result == windows::Win32::Foundation::STATUS_REGISTRY_RECOVERED)]
        unsafe fn NtRestoreKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            filehandle: Option<windows::Win32::Foundation::HANDLE>,
            flags: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!transactionhandle.0.is_null_logic())]
        #[requires(flags@ == 0)]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtRollbackRegistryTransaction(
            transactionhandle: windows::Win32::Foundation::HANDLE,
            flags: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!filehandle.0.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtSaveKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            filehandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!filehandle.0.is_null_logic())]
        #[requires(format@ == 1 || format@ == 2 || format@ == 4)]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtSaveKeyEx(
            keyhandle: windows::Win32::Foundation::HANDLE,
            filehandle: windows::Win32::Foundation::HANDLE,
            format: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!keysetinformation.is_null_logic())]
        #[requires(0 <= keysetinformationclass.0@ && keysetinformationclass.0@ < 7)]
        #[requires(keysetinformationlength@ == 0 || (!keysetinformation.is_null_logic() && keysetinformation.addr_logic()@ + keysetinformationlength@ <= usize::MAX@ + 1))]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtSetInformationKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            keysetinformationclass: windows::Wdk::System::Registry::KEY_SET_INFORMATION_CLASS,
            keysetinformation: *const core::ffi::c_void,
            keysetinformationlength: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!valuename.is_null_logic())]
        #[requires(match titleindex { None => true, Some(t) => t@ == 0 })]
        #[requires(datasize@ == 0 || match data { None => false, Some(p) => !p.is_null_logic() && p.addr_logic()@ + datasize@ <= usize::MAX@ + 1 })]
        #[ensures(result.0@ <= 0)]
        unsafe fn NtSetValueKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            valuename: *const windows::Win32::Foundation::UNICODE_STRING,
            titleindex: Option<u32>,
            r#type: u32,
            data: Option<*const core::ffi::c_void>,
            datasize: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!transactionhandle.0.is_null_logic())]
        #[requires(flags@ == 0)]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwCommitRegistryTransaction(
            transactionhandle: windows::Win32::Foundation::HANDLE,
            flags: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(match titleindex { None => true, Some(t) => t@ == 0 })]
        #[ensures(result.0@ <= 0 || result == windows::Win32::Foundation::STATUS_OBJECT_NAME_EXISTS)]
        unsafe fn ZwCreateKey(
            keyhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
            titleindex: Option<u32>,
            class: Option<*const windows::Win32::Foundation::UNICODE_STRING>,
            createoptions: u32,
            disposition: Option<*mut u32>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(!transactionhandle.0.is_null_logic())]
        #[requires(match titleindex { None => true, Some(t) => t@ == 0 })]
        #[ensures(result.0@ <= 0 || result == windows::Win32::Foundation::STATUS_OBJECT_NAME_EXISTS)]
        unsafe fn ZwCreateKeyTransacted(
            keyhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
            titleindex: Option<u32>,
            class: Option<*const windows::Win32::Foundation::UNICODE_STRING>,
            createoptions: u32,
            transactionhandle: windows::Win32::Foundation::HANDLE,
            disposition: Option<*mut u32>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!transactionhandle.is_null_logic())]
        #[requires(match createoptions { None => true, Some(options) => options@ == 0 })]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwCreateRegistryTransaction(
            transactionhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: Option<*const windows::Wdk::Foundation::OBJECT_ATTRIBUTES>,
            createoptions: Option<u32>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwDeleteKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!valuename.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwDeleteValueKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            valuename: *const windows::Win32::Foundation::UNICODE_STRING,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// A size probe for a structured information class cannot return a complete record.
        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!resultlength.is_null_logic())]
        #[requires(crate::models::wdk::output_extent(keyinformation, length))]
        #[requires(0 <= keyinformationclass.0@ && keyinformationclass.0@ < 10)]
        #[ensures(result.0@ <= 0)]
        #[ensures(length@ == 0 ==> result.0@ < 0)]
        unsafe fn ZwEnumerateKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            index: u32,
            keyinformationclass: windows::Wdk::System::Registry::KEY_INFORMATION_CLASS,
            keyinformation: Option<*mut core::ffi::c_void>,
            length: u32,
            resultlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// A size probe for a structured information class cannot return a complete record.
        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!resultlength.is_null_logic())]
        #[requires(crate::models::wdk::output_extent(keyvalueinformation, length))]
        #[requires(0 <= keyvalueinformationclass.0@ && keyvalueinformationclass.0@ < 6)]
        #[requires(keyvalueinformationclass.0@ == 3 || keyvalueinformationclass.0@ == 4 ==>
            match keyvalueinformation { None => true, Some(p) => p.addr_logic()@ % 8 == 0 })]
        #[ensures(result.0@ <= 0)]
        #[ensures(length@ == 0 ==> result.0@ < 0)]
        unsafe fn ZwEnumerateValueKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            index: u32,
            keyvalueinformationclass: windows::Wdk::System::Registry::KEY_VALUE_INFORMATION_CLASS,
            keyvalueinformation: Option<*mut core::ffi::c_void>,
            length: u32,
            resultlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwFlushKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// The subordinate count is zero or one. STATUS_PENDING is an asynchronous request, not completion.
        #[requires(!masterkeyhandle.0.is_null_logic())]
        #[requires(!iostatusblock.is_null_logic())]
        #[requires(match subordinateobjects { None => true, Some(s) => s@.len() <= 1 })]
        #[requires(crate::models::wdk::output_extent(buffer, buffersize))]
        #[ensures(result == windows::Win32::Foundation::STATUS_PENDING ==> asynchronous@ != 0)]
        unsafe fn ZwNotifyChangeMultipleKeys(
            masterkeyhandle: windows::Win32::Foundation::HANDLE,
            subordinateobjects: Option<&[windows::Wdk::Foundation::OBJECT_ATTRIBUTES]>,
            event: Option<windows::Win32::Foundation::HANDLE>,
            apcroutine: windows::Win32::System::IO::PIO_APC_ROUTINE,
            apccontext: Option<*const core::ffi::c_void>,
            iostatusblock: *mut windows::Win32::System::IO::IO_STATUS_BLOCK,
            completionfilter: u32,
            watchtree: u8,
            buffer: Option<*mut core::ffi::c_void>,
            buffersize: u32,
            asynchronous: u8,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(keyhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwOpenKey(
            keyhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(openoptions@ == 0 || openoptions@ == 4 || openoptions@ == 8 || openoptions@ == 12)]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwOpenKeyEx(
            keyhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
            openoptions: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(!transactionhandle.0.is_null_logic())]
        #[requires(keyhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwOpenKeyTransacted(
            keyhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
            transactionhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(!transactionhandle.0.is_null_logic())]
        #[requires(openoptions@ == 0 || openoptions@ == 4 || openoptions@ == 8 || openoptions@ == 12)]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwOpenKeyTransactedEx(
            keyhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
            openoptions: u32,
            transactionhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!transactionhandle.is_null_logic())]
        #[requires(!objectattributes.is_null_logic())]
        #[requires(transactionhandle.addr_logic() != objectattributes.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwOpenRegistryTransaction(
            transactionhandle: *mut windows::Win32::Foundation::HANDLE,
            desiredaccess: u32,
            objectattributes: *const windows::Wdk::Foundation::OBJECT_ATTRIBUTES,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// A size probe for a structured information class cannot return a complete record.
        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!resultlength.is_null_logic())]
        #[requires(crate::models::wdk::output_extent(keyinformation, length))]
        #[requires(0 <= keyinformationclass.0@ && keyinformationclass.0@ < 10)]
        #[ensures(result.0@ <= 0)]
        #[ensures(length@ == 0 ==> result.0@ < 0)]
        unsafe fn ZwQueryKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            keyinformationclass: windows::Wdk::System::Registry::KEY_INFORMATION_CLASS,
            keyinformation: Option<*mut core::ffi::c_void>,
            length: u32,
            resultlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!bufferlength.is_null_logic())]
        #[requires((*valueentries)@.len() <= u32::MAX@)]
        #[requires(forall<i: Int> 0 <= i && i < (*valueentries)@.len() ==> !(*valueentries)@[i].ValueName.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        #[ensures((^valueentries)@.len() == (*valueentries)@.len())]
        #[ensures(forall<i: Int> result.0@ == 0 && 0 <= i && i < (*valueentries)@.len() ==>
            (^valueentries)@[i].ValueName == (*valueentries)@[i].ValueName
            && (^valueentries)@[i].DataOffset@ + (^valueentries)@[i].DataLength@ <= u32::MAX@)]
        unsafe fn ZwQueryMultipleValueKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            valueentries: &mut [windows::Wdk::System::Registry::KEY_VALUE_ENTRY],
            valuebuffer: *mut core::ffi::c_void,
            bufferlength: *mut u32,
            requiredbufferlength: Option<*mut u32>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// A size probe for a structured information class cannot return a complete record.
        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!valuename.is_null_logic())]
        #[requires(!resultlength.is_null_logic())]
        #[requires(crate::models::wdk::output_extent(keyvalueinformation, length))]
        #[requires(0 <= keyvalueinformationclass.0@ && keyvalueinformationclass.0@ < 6)]
        #[requires(keyvalueinformationclass.0@ == 3 || keyvalueinformationclass.0@ == 4 ==>
            match keyvalueinformation { None => true, Some(p) => p.addr_logic()@ % 8 == 0 })]
        #[ensures(result.0@ <= 0)]
        #[ensures(length@ == 0 ==> result.0@ < 0)]
        unsafe fn ZwQueryValueKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            valuename: *const windows::Win32::Foundation::UNICODE_STRING,
            keyvalueinformationclass: windows::Wdk::System::Registry::KEY_VALUE_INFORMATION_CLASS,
            keyvalueinformation: Option<*mut core::ffi::c_void>,
            length: u32,
            resultlength: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!newname.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwRenameKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            newname: *const windows::Win32::Foundation::UNICODE_STRING,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[ensures(result.0@ <= 0 || result == windows::Win32::Foundation::STATUS_REGISTRY_RECOVERED)]
        unsafe fn ZwRestoreKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            filehandle: Option<windows::Win32::Foundation::HANDLE>,
            flags: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!transactionhandle.0.is_null_logic())]
        #[requires(flags@ == 0)]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwRollbackRegistryTransaction(
            transactionhandle: windows::Win32::Foundation::HANDLE,
            flags: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!filehandle.0.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwSaveKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            filehandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!filehandle.0.is_null_logic())]
        #[requires(format@ == 1 || format@ == 2 || format@ == 4)]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwSaveKeyEx(
            keyhandle: windows::Win32::Foundation::HANDLE,
            filehandle: windows::Win32::Foundation::HANDLE,
            format: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!keysetinformation.is_null_logic())]
        #[requires(0 <= keysetinformationclass.0@ && keysetinformationclass.0@ < 7)]
        #[requires(keysetinformationlength@ == 0 || (!keysetinformation.is_null_logic() && keysetinformation.addr_logic()@ + keysetinformationlength@ <= usize::MAX@ + 1))]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwSetInformationKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            keysetinformationclass: windows::Wdk::System::Registry::KEY_SET_INFORMATION_CLASS,
            keysetinformation: *const core::ffi::c_void,
            keysetinformationlength: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(!keyhandle.0.is_null_logic())]
        #[requires(!valuename.is_null_logic())]
        #[requires(match titleindex { None => true, Some(t) => t@ == 0 })]
        #[requires(datasize@ == 0 || match data { None => false, Some(p) => !p.is_null_logic() && p.addr_logic()@ + datasize@ <= usize::MAX@ + 1 })]
        #[ensures(result.0@ <= 0)]
        unsafe fn ZwSetValueKey(
            keyhandle: windows::Win32::Foundation::HANDLE,
            valuename: *const windows::Win32::Foundation::UNICODE_STRING,
            titleindex: Option<u32>,
            r#type: u32,
            data: Option<*const core::ffi::c_void>,
            datasize: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;
    }
}
