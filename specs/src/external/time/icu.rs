win32_spec! {
    mod windows.Win32.Globalization {
        // The two calendars must be live ICU objects, stable for the call.
        #[requires(!left.is_null_logic() && !right.is_null_logic())]
        #[ensures(left == right ==> result@ != 0)]
        unsafe fn ucal_equivalentTo(
            left: *const *const core::ffi::c_void, right: *const *const core::ffi::c_void
        ) -> i8;

        // UDAT_ERA_FIELD through UDAT_HOUR0_FIELD. Both zero-based and
        // one-based hour formatting fields point to the same calendar field.
        #[requires(0 <= field.0@ && field.0@ <= 16)]
        #[ensures(field.0@ <= 2 ==> result.0@ == field.0@)]
        #[ensures(field.0@ == 3 ==> result.0@ == 5)]
        #[ensures(field.0@ == 4 || field.0@ == 5 ==> result.0@ == 11)]
        #[ensures(6 <= field.0@ && field.0@ <= 8 ==> result.0@ == field.0@ + 6)]
        #[ensures(field.0@ == 9 ==> result.0@ == 7)]
        #[ensures(field.0@ == 10 ==> result.0@ == 6)]
        #[ensures(field.0@ == 11 ==> result.0@ == 8)]
        #[ensures(field.0@ == 12 || field.0@ == 13 ==> result.0@ == field.0@ - 9)]
        #[ensures(field.0@ == 14 ==> result.0@ == 9)]
        #[ensures(field.0@ >= 15 ==> result.0@ == 10)]
        unsafe fn udat_toCalendarDateField(field: UDateFormatField) -> UCalendarDateFields;
    }
}
