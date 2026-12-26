win32_spec! {
    mod windows.Win32.Devices.HumanInterfaceDevice {
        // HIDClass interface GUID. The projection allocates the native output.
        #[ensures(result == windows::Win32::Devices::HumanInterfaceDevice::GUID_DEVINTERFACE_HID)]
        unsafe fn HidD_GetHidGuid() -> windows::core::GUID;
    }
}
