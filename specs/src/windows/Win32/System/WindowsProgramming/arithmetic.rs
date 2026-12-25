win32_spec! {
    mod windows.Win32.System.WindowsProgramming {
        /// Signed scaling with nearest-integer rounding. A return of -1 is ambiguous.
        #[ensures(denominator@ == 0 ==> result@ == -1)]
        #[ensures(numerator@ == 0 && denominator@ > 0 ==> result@ == 0)]
        #[ensures(number@ >= -1000000 && number@ <= 1000000
            && numerator@ >= 1 && numerator@ <= u16::MAX@
            && denominator@ == numerator@ ==> result@ == number@)]
        // Bound the residual by half a unit without signed integer division.
        #[ensures(denominator@ > 0 && result@ != -1 ==>
            2 * (number@ * numerator@ - result@ * denominator@) <= denominator@
            && 2 * (result@ * denominator@ - number@ * numerator@) <= denominator@)]
        #[ensures(denominator@ < 0 && result@ != -1 ==>
            2 * (number@ * numerator@ - result@ * denominator@) <= 0 - denominator@
            && 2 * (result@ * denominator@ - number@ * numerator@) <= 0 - denominator@)]
        // Whole-unit overflow on either side. Leave the half-unit boundaries open.
        #[ensures(denominator@ > 0 && (number@ * numerator@ >= (i32::MAX@ + 1) * denominator@
            || number@ * numerator@ <= (i32::MIN@ - 1) * denominator@) ==> result@ == -1)]
        #[ensures(denominator@ < 0 && (number@ * numerator@ <= (i32::MAX@ + 1) * denominator@
            || number@ * numerator@ >= (i32::MIN@ - 1) * denominator@) ==> result@ == -1)]
        unsafe fn MulDiv(number: i32, numerator: i32, denominator: i32) -> i32;
    }
}
