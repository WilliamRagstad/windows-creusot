win32_spec! {
    mod windows.Win32.Devices.Bluetooth {
        #[requires(!pbtsp.is_null_logic())]
        #[requires(!pbtdi.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn BluetoothFindFirstDevice(
            pbtsp: *const BLUETOOTH_DEVICE_SEARCH_PARAMS,
            pbtdi: *mut BLUETOOTH_DEVICE_INFO,
        ) -> windows::core::Result<HBLUETOOTH_DEVICE_FIND>;

        #[requires(!pbtfrp.is_null_logic())]
        #[requires(!phradio.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn BluetoothFindFirstRadio(
            pbtfrp: *const BLUETOOTH_FIND_RADIO_PARAMS,
            phradio: *mut Foundation::HANDLE,
        ) -> windows::core::Result<HBLUETOOTH_RADIO_FIND>;
    }
}
