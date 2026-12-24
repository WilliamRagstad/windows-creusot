win32_spec! { mod windows.Win32.System.WindowsProgramming {
    /// Scaling by an exact positive ratio of one preserves the value.
    #[requires(number@ >= -1000000 && number@ <= 1000000)]
    #[requires(numerator@ >= 1 && numerator@ <= 65535)]
    #[requires(denominator@ == numerator@)]
    #[ensures(result@ == number@)]
    unsafe fn MulDiv(
        number: i32,
        numerator: i32,
        denominator: i32,
    ) -> i32;
}}
