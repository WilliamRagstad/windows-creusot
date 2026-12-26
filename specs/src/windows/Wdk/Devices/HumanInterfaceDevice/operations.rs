win32_spec! {
    mod windows.Wdk.Devices.HumanInterfaceDevice {
        /// The returned status describes submission of completion, independently of completionstatus.
        #[requires(!vhfoperationhandle.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn VhfAsyncOperationComplete(
            vhfoperationhandle: *const core::ffi::c_void,
            completionstatus: windows::Win32::Foundation::NTSTATUS,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// A successful creation does not guarantee that the virtual device has started.
        #[requires(!vhfconfig.is_null_logic())]
        #[requires(!vhfhandle.is_null_logic())]
        #[requires(vhfconfig.addr_logic() != vhfhandle.addr_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn VhfCreate(
            vhfconfig: *const windows::Wdk::Devices::HumanInterfaceDevice::VHF_CONFIG,
            vhfhandle: *mut *mut core::ffi::c_void,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// With source-managed buffering a ready callback must precede each submission.
        #[requires(!vhfhandle.is_null_logic())]
        #[requires(!hidtransferpacket.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn VhfReadReportSubmit(
            vhfhandle: *const core::ffi::c_void,
            hidtransferpacket: *const windows::Wdk::Devices::HumanInterfaceDevice::HID_XFER_PACKET,
        ) -> windows::Win32::Foundation::NTSTATUS;

        /// Callbacks can start before this routine returns.
        #[requires(!vhfhandle.is_null_logic())]
        #[ensures(result.0@ <= 0)]
        unsafe fn VhfStart(
            vhfhandle: *const core::ffi::c_void,
        ) -> windows::Win32::Foundation::NTSTATUS;
    }
}
