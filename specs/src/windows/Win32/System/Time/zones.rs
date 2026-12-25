win32_spec! {
    mod windows.Win32.System.Time {
        // TIME_ZONE_ID_UNKNOWN, STANDARD, DAYLIGHT or INVALID on failure.
        // The output pointer must designate valid, writable storage.
        #[requires(!zone.is_null_logic())]
        #[ensures(result@ <= TIME_ZONE_ID_DAYLIGHT@ || result == TIME_ZONE_ID_INVALID)]
        unsafe fn GetTimeZoneInformation(zone: *mut TIME_ZONE_INFORMATION) -> u32;

        #[requires(!zone.is_null_logic())]
        #[ensures(result@ <= TIME_ZONE_ID_DAYLIGHT@ || result == TIME_ZONE_ID_INVALID)]
        unsafe fn GetDynamicTimeZoneInformation(zone: *mut DYNAMIC_TIME_ZONE_INFORMATION) -> u32;
    }
}
