win32_spec! {
    mod windows.Win32.System.Power {
        #[requires(!context.is_null_logic())]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn PowerCreateRequest(
            context: *const Threading::REASON_CONTEXT,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[requires(!powersettingguid.is_null_logic())]
        #[requires(flags.0@ == 0 || flags.0@ == 1)]
        #[requires(!hrecipient.0.is_null_logic())]
        #[ensures(match result { Ok(h) => !(h.0@ == 0 || h.0@ == -1), Err(_) => true })]
        unsafe fn RegisterPowerSettingNotification(
            hrecipient: Foundation::HANDLE,
            powersettingguid: *const windows::core::GUID,
            flags: UI::WindowsAndMessaging::REGISTER_NOTIFICATION_FLAGS,
        ) -> windows::core::Result<HPOWERNOTIFY>;

        #[requires(flags.0@ == 0 || flags.0@ == 1)]
        #[requires(!hrecipient.0.is_null_logic())]
        #[ensures(match result { Ok(h) => !(h.0@ == 0 || h.0@ == -1), Err(_) => true })]
        unsafe fn RegisterSuspendResumeNotification(
            hrecipient: Foundation::HANDLE,
            flags: UI::WindowsAndMessaging::REGISTER_NOTIFICATION_FLAGS,
        ) -> windows::core::Result<HPOWERNOTIFY>;
    }
}
