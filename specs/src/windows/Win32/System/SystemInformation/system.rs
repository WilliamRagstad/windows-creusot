win32_spec! {
    mod windows.Win32.System.SystemInformation {
        // Admit second 60 for leap-second-aware processes. Calendar fields
        // follow SYSTEMTIME, including Sunday = 0 and Saturday = 6.
        #[ensures(crate::models::value::calendar_date(result))]
        #[ensures(1 <= result.wMonth@ && result.wMonth@ <= 12 && result.wDayOfWeek@ < 7)]
        #[ensures(result.wHour@ < 24 && result.wMinute@ < 60)]
        #[ensures(result.wSecond@ <= 60 && result.wMilliseconds@ < U_MILLIS_PER_SECOND@)]
        unsafe fn GetSystemTime() -> SYSTEMTIME;

        #[ensures(crate::models::value::calendar_date(result))]
        #[ensures(1 <= result.wMonth@ && result.wMonth@ <= 12 && result.wDayOfWeek@ < 7)]
        #[ensures(result.wHour@ < 24 && result.wMinute@ < 60)]
        #[ensures(result.wSecond@ <= 60 && result.wMilliseconds@ < U_MILLIS_PER_SECOND@)]
        unsafe fn GetLocalTime() -> SYSTEMTIME;

        // A system clock sample is in the domain of FileTimeToSystemTime.
        // Do not infer this property for arbitrary file metadata.
        #[ensures(crate::models::value::filetime_ticks(result) <= i64::MAX@)]
        unsafe fn GetSystemTimeAsFileTime() -> FILETIME;

        #[ensures(crate::models::value::filetime_ticks(result) <= i64::MAX@)]
        unsafe fn GetSystemTimePreciseAsFileTime() -> FILETIME;
    }
}
