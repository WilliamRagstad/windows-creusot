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
        #[requires(UDAT_ERA_FIELD.0@ <= field.0@ && field.0@ <= UDAT_HOUR0_FIELD.0@)]
        #[ensures(field.0@ <= UDAT_MONTH_FIELD.0@ ==> result.0@ == field.0@)]
        #[ensures(field.0 == UDAT_DATE_FIELD.0 ==> result.0 == UCAL_DATE.0)]
        #[ensures(field.0 == UDAT_HOUR_OF_DAY1_FIELD.0 || field.0 == UDAT_HOUR_OF_DAY0_FIELD.0
            ==> result.0 == UCAL_HOUR_OF_DAY.0)]
        #[ensures(UDAT_MINUTE_FIELD.0@ <= field.0@ && field.0@ <= UDAT_FRACTIONAL_SECOND_FIELD.0@
            ==> result.0@ == UCAL_MINUTE.0@ + (field.0@ - UDAT_MINUTE_FIELD.0@))]
        #[ensures(field.0 == UDAT_DAY_OF_WEEK_FIELD.0 ==> result.0 == UCAL_DAY_OF_WEEK.0)]
        #[ensures(field.0 == UDAT_DAY_OF_YEAR_FIELD.0 ==> result.0 == UCAL_DAY_OF_YEAR.0)]
        #[ensures(field.0 == UDAT_DAY_OF_WEEK_IN_MONTH_FIELD.0 ==> result.0 == UCAL_DAY_OF_WEEK_IN_MONTH.0)]
        #[ensures(field.0 == UDAT_WEEK_OF_YEAR_FIELD.0 || field.0 == UDAT_WEEK_OF_MONTH_FIELD.0
            ==> result.0@ == UCAL_WEEK_OF_YEAR.0@ + (field.0@ - UDAT_WEEK_OF_YEAR_FIELD.0@))]
        #[ensures(field.0 == UDAT_AM_PM_FIELD.0 ==> result.0 == UCAL_AM_PM.0)]
        #[ensures(field.0@ >= UDAT_HOUR1_FIELD.0@ ==> result.0 == UCAL_HOUR.0)]
        unsafe fn udat_toCalendarDateField(field: UDateFormatField) -> UCalendarDateFields;
    }
}
