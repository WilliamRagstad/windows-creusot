win32_spec! {
    mod windows.Wdk.NetworkManagement.WindowsFilteringPlatform {
        /// Observe the BFE state after registering the change callback. Exclude the MAX sentinel.
        #[ensures(0 <= result.0@ && result.0@ < 4)]
        unsafe fn FwpmBfeStateGet0() -> windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_SERVICE_STATE;

        #[requires(!deviceobject.is_null_logic())]
        #[requires(match callback { Some(_) => true, None => false })]
        #[requires(!changehandle.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn FwpmBfeStateSubscribeChanges0(
            deviceobject: *mut core::ffi::c_void,
            callback: windows::Wdk::NetworkManagement::WindowsFilteringPlatform::FWPM_SERVICE_STATE_CHANGE_CALLBACK0,
            context: Option<*const core::ffi::c_void>,
            changehandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Unregister outside the subscribed callback to avoid deadlock.
        #[requires(crate::models::wdk::session_token(changehandle))]
        #[ensures(result.0@ <= 0)]
        unsafe fn FwpmBfeStateUnsubscribeChanges0(
            changehandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// This and subsequent entries import fwpuclnt.dll. Only zero indicates success.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!callout.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmCalloutAdd0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            callout: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_CALLOUT0,
            sd: Option<windows::Win32::Security::PSECURITY_DESCRIPTOR>,
            id: Option<*mut u32>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmCalloutCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_CALLOUT_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmCalloutDeleteById0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmCalloutDeleteByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmCalloutDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmCalloutEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_CALLOUT0,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!callout.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmCalloutGetById0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u32,
            callout: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_CALLOUT0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[requires(!callout.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmCalloutGetByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
            callout: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_CALLOUT0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmCalloutGetSecurityInfoByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: Option<*const windows::core::GUID>,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmCalloutSetSecurityInfoByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: Option<*const windows::core::GUID>,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmConnectionCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_CONNECTION_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmConnectionDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmConnectionEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_CONNECTION0,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!connection.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmConnectionGetById0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            connection: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_CONNECTION0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmConnectionGetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmConnectionSetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmEngineClose0(
            enginehandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(0 <= option.0@ && option.0@ < 6)]
        #[requires(!value.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmEngineGetOption0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            option: windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_ENGINE_OPTION,
            value: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWP_VALUE0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmEngineGetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Use a NULL server name and WinNT or default authentication.
        #[requires(authnservice@ == 10 || authnservice == u32::MAX)]
        #[requires(!enginehandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmEngineOpen0<P0: windows::core::Param<windows::core::PCWSTR>>(
            servername: P0,
            authnservice: u32,
            authidentity: Option<*const windows::Win32::System::Rpc::SEC_WINNT_AUTH_IDENTITY_W>,
            session: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_SESSION0>,
            enginehandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(0 <= option.0@ && option.0@ < 6)]
        #[requires(!newvalue.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmEngineSetOption0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            option: windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_ENGINE_OPTION,
            newvalue: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWP_VALUE0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmEngineSetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!filter.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmFilterAdd0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            filter: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_FILTER0,
            sd: Option<windows::Win32::Security::PSECURITY_DESCRIPTOR>,
            id: Option<*mut u64>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmFilterCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_FILTER_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmFilterDeleteById0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmFilterDeleteByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmFilterDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmFilterEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_FILTER0,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!filter.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmFilterGetById0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            filter: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_FILTER0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[requires(!filter.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmFilterGetByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
            filter: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_FILTER0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmFilterGetSecurityInfoByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: Option<*const windows::core::GUID>,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmFilterSetSecurityInfoByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: Option<*const windows::core::GUID>,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!tunnelpolicy.is_null_logic())]
        #[requires(filterconditions@.len() <= u32::MAX@)]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmIPsecTunnelAdd0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            flags: u32,
            mainmodepolicy: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT0>,
            tunnelpolicy: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT0,
            filterconditions: &[windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_FILTER_CONDITION0],
            sd: Option<windows::Win32::Security::PSECURITY_DESCRIPTOR>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!tunnelpolicy.is_null_logic())]
        #[requires(filterconditions@.len() <= u32::MAX@)]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmIPsecTunnelAdd1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            flags: u32,
            mainmodepolicy: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT1>,
            tunnelpolicy: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT1,
            filterconditions: &[windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_FILTER_CONDITION0],
            keymodkey: Option<*const windows::core::GUID>,
            sd: Option<windows::Win32::Security::PSECURITY_DESCRIPTOR>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!tunnelpolicy.is_null_logic())]
        #[requires(filterconditions@.len() <= u32::MAX@)]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmIPsecTunnelAdd2(
            enginehandle: windows::Win32::Foundation::HANDLE,
            flags: u32,
            mainmodepolicy: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT2>,
            tunnelpolicy: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT2,
            filterconditions: &[windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_FILTER_CONDITION0],
            keymodkey: Option<*const windows::core::GUID>,
            sd: Option<windows::Win32::Security::PSECURITY_DESCRIPTOR>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!tunnelpolicy.is_null_logic())]
        #[requires(filterconditions@.len() <= u32::MAX@)]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmIPsecTunnelAdd3(
            enginehandle: windows::Win32::Foundation::HANDLE,
            flags: u32,
            mainmodepolicy: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT3>,
            tunnelpolicy: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT3,
            filterconditions: &[windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_FILTER_CONDITION0],
            keymodkey: Option<*const windows::core::GUID>,
            sd: Option<windows::Win32::Security::PSECURITY_DESCRIPTOR>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmIPsecTunnelDeleteByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmLayerCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_LAYER_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmLayerDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmLayerEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_LAYER0,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!layer.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmLayerGetById0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u16,
            layer: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_LAYER0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[requires(!layer.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmLayerGetByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
            layer: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_LAYER0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmLayerGetSecurityInfoByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: Option<*const windows::core::GUID>,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmLayerSetSecurityInfoByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: Option<*const windows::core::GUID>,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmNetEventCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_NET_EVENT_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmNetEventDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmNetEventEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_NET_EVENT0,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmNetEventEnum1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_NET_EVENT1,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmNetEventEnum2(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_NET_EVENT2,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmNetEventEnum3(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_NET_EVENT3,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmNetEventEnum4(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_NET_EVENT4,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmNetEventEnum5(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_NET_EVENT5,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmNetEventsGetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmNetEventsSetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!provider.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderAdd0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            provider: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER0,
            sd: Option<windows::Win32::Security::PSECURITY_DESCRIPTOR>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!providercontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextAdd0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            providercontext: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT0,
            sd: Option<windows::Win32::Security::PSECURITY_DESCRIPTOR>,
            id: Option<*mut u64>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!providercontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextAdd1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            providercontext: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT1,
            sd: Option<windows::Win32::Security::PSECURITY_DESCRIPTOR>,
            id: Option<*mut u64>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!providercontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextAdd2(
            enginehandle: windows::Win32::Foundation::HANDLE,
            providercontext: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT2,
            sd: Option<windows::Win32::Security::PSECURITY_DESCRIPTOR>,
            id: Option<*mut u64>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!providercontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextAdd3(
            enginehandle: windows::Win32::Foundation::HANDLE,
            providercontext: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT3,
            sd: Option<windows::Win32::Security::PSECURITY_DESCRIPTOR>,
            id: Option<*mut u64>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextDeleteById0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextDeleteByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT0,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextEnum1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT1,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextEnum2(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT2,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextEnum3(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT3,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!providercontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextGetById0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            providercontext: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!providercontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextGetById1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            providercontext: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT1,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!providercontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextGetById2(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            providercontext: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT2,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!providercontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextGetById3(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            providercontext: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT3,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[requires(!providercontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextGetByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
            providercontext: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[requires(!providercontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextGetByKey1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
            providercontext: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT1,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[requires(!providercontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextGetByKey2(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
            providercontext: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT2,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[requires(!providercontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextGetByKey3(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
            providercontext: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_CONTEXT3,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextGetSecurityInfoByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: Option<*const windows::core::GUID>,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderContextSetSecurityInfoByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: Option<*const windows::core::GUID>,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderDeleteByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER0,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[requires(!provider.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderGetByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
            provider: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_PROVIDER0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderGetSecurityInfoByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: Option<*const windows::core::GUID>,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmProviderSetSecurityInfoByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: Option<*const windows::core::GUID>,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmSessionCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_SESSION_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmSessionDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmSessionEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_SESSION0,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!sublayer.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmSubLayerAdd0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            sublayer: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_SUBLAYER0,
            sd: Option<windows::Win32::Security::PSECURITY_DESCRIPTOR>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmSubLayerCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_SUBLAYER_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmSubLayerDeleteByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmSubLayerDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmSubLayerEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_SUBLAYER0,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!key.is_null_logic())]
        #[requires(!sublayer.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmSubLayerGetByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: *const windows::core::GUID,
            sublayer: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::FWPM_SUBLAYER0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmSubLayerGetSecurityInfoByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: Option<*const windows::core::GUID>,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmSubLayerSetSecurityInfoByKey0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            key: Option<*const windows::core::GUID>,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmTransactionAbort0(
            enginehandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Select a writable transaction or FWPM_TXN_READ_ONLY.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(flags@ == 0 || flags@ == 1)]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmTransactionBegin0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            flags: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmTransactionCommit0(
            enginehandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmvSwitchEventsGetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn FwpmvSwitchEventsSetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecDospGetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!idpstatistics.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecDospGetStatistics0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            idpstatistics: *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_DOSP_STATISTICS0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecDospSetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecDospStateCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_DOSP_STATE_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecDospStateDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentries.is_null_logic())]
        #[requires(entries.addr_logic() != numentries.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecDospStateEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_DOSP_STATE0,
            numentries: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!ipsecstatistics.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecGetStatistics0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            ipsecstatistics: *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_STATISTICS0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!ipsecstatistics.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecGetStatistics1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            ipsecstatistics: *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_STATISTICS1,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!inboundbundle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextAddInbound0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            inboundbundle: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_BUNDLE0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!inboundbundle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextAddInbound1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            inboundbundle: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_BUNDLE1,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!outboundbundle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextAddOutbound0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            outboundbundle: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_BUNDLE0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!outboundbundle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextAddOutbound1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            outboundbundle: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_BUNDLE1,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!outboundtraffic.is_null_logic())]
        #[requires(!id.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextCreate0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            outboundtraffic: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_TRAFFIC0,
            inboundfilterid: Option<*mut u64>,
            id: *mut u64,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!outboundtraffic.is_null_logic())]
        #[requires(!id.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextCreate1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            outboundtraffic: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_TRAFFIC1,
            virtualiftunnelinfo: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_VIRTUAL_IF_TUNNEL_INFO0>,
            inboundfilterid: Option<*mut u64>,
            id: *mut u64,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_CONTEXT_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextDeleteById0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_CONTEXT0,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextEnum1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_CONTEXT1,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextExpire0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!sacontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextGetById0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            sacontext: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_CONTEXT0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!sacontext.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextGetById1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            sacontext: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_CONTEXT1,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!getspi.is_null_logic())]
        #[requires(!inboundspi.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextGetSpi0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            getspi: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_GETSPI0,
            inboundspi: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!getspi.is_null_logic())]
        #[requires(!inboundspi.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextGetSpi1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            getspi: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_GETSPI1,
            inboundspi: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!getspi.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextSetSpi0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            getspi: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_GETSPI1,
            inboundspi: u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!newvalues.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaContextUpdate0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            flags: u64,
            newvalues: *const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_CONTEXT1,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaDbGetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaDbSetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_DETAILS0,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IPsecSaEnum1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IPSEC_SA_DETAILS1,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!ikeextstatistics.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextGetStatistics0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            ikeextstatistics: *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IKEEXT_STATISTICS0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!ikeextstatistics.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextGetStatistics1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            ikeextstatistics: *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IKEEXT_STATISTICS1,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!enumhandle.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextSaCreateEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumtemplate: Option<*const windows::Win32::NetworkManagement::WindowsFilteringPlatform::IKEEXT_SA_ENUM_TEMPLATE0>,
            enumhandle: *mut windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Owner, group and ACL projections can be omitted. Free only the enclosing descriptor.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!securitydescriptor.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextSaDbGetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: *mut windows::Win32::Security::PSID,
            sidgroup: *mut windows::Win32::Security::PSID,
            dacl: *mut *mut windows::Win32::Security::ACL,
            sacl: *mut *mut windows::Win32::Security::ACL,
            securitydescriptor: *mut windows::Win32::Security::PSECURITY_DESCRIPTOR,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextSaDbSetSecurityInfo0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            securityinfo: u32,
            sidowner: Option<*const windows::Win32::Security::SID>,
            sidgroup: Option<*const windows::Win32::Security::SID>,
            dacl: Option<*const windows::Win32::Security::ACL>,
            sacl: Option<*const windows::Win32::Security::ACL>,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextSaDeleteById0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextSaDestroyEnumHandle0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextSaEnum0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IKEEXT_SA_DETAILS0,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextSaEnum1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IKEEXT_SA_DETAILS1,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Two disjoint output slots. See models::wdk::page for the observed snapshot transition.
        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(crate::models::wdk::session_token(enumhandle))]
        #[requires(!entries.is_null_logic())]
        #[requires(!numentriesreturned.is_null_logic())]
        #[requires(entries.addr_logic() != numentriesreturned.addr_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextSaEnum2(
            enginehandle: windows::Win32::Foundation::HANDLE,
            enumhandle: windows::Win32::Foundation::HANDLE,
            numentriesrequested: u32,
            entries: *mut *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IKEEXT_SA_DETAILS2,
            numentriesreturned: *mut u32,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!sa.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextSaGetById0(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            sa: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IKEEXT_SA_DETAILS0,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!sa.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextSaGetById1(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            salookupcontext: Option<*const windows::core::GUID>,
            sa: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IKEEXT_SA_DETAILS1,
        ) -> windows::Win32::Foundation::NTSTATUS;

        #[requires(crate::models::wdk::session_token(enginehandle))]
        #[requires(!sa.is_null_logic())]
        #[ensures(crate::models::wdk::management_result(result))]
        unsafe fn IkeextSaGetById2(
            enginehandle: windows::Win32::Foundation::HANDLE,
            id: u64,
            salookupcontext: Option<*const windows::core::GUID>,
            sa: *mut *mut windows::Win32::NetworkManagement::WindowsFilteringPlatform::IKEEXT_SA_DETAILS2,
        ) -> windows::Win32::Foundation::NTSTATUS;
    }
}
