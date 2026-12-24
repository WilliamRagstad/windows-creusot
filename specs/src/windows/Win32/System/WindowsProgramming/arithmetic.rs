win32_spec! {
    mod windows.Win32.System.WindowsProgramming {
        /// A zero divisor and exact scaling cases. Other ratios remain unconstrained.
        #[ensures(denominator@ == 0 ==> result@ == -1)]
        #[ensures(numerator@ == 0 && denominator@ > 0 ==> result@ == 0)]
        #[ensures(number@ >= -1000000 && number@ <= 1000000
            && numerator@ >= 1 && numerator@ <= 65535
            && denominator@ == numerator@ ==> result@ == number@)]
        unsafe fn MulDiv(number: i32, numerator: i32, denominator: i32) -> i32;
    }
}
