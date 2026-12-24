win32_spec! {
    mod windows.Win32.Security {
        /// Requires a live, well-formed SID. A non-null pointer alone is insufficient.
        #[requires(!sid.0.is_null_logic())]
        #[ensures(8 <= result@ && result@ <= 68)]
        #[ensures(result@ % 4 == 0)]
        unsafe fn GetLengthSid(sid: PSID) -> u32;
    }
}
