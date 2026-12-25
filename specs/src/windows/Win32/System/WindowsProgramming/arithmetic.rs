win32_spec! {
    mod windows.Win32.System.WindowsProgramming {
        /// Round the mathematical product divided by the divisor, ties away from zero.
        /// Do not negate INT_MIN in the portable branch (platform-specific behavior).
        #[ensures(denominator@ == 0 ==> result@ == -1)]
        #[ensures(numerator@ == 0 && denominator@ > 0 ==> result@ == 0)]
        #[ensures(number@ > i32::MIN@ && numerator@ > 0 && denominator@ == numerator@
            ==> result@ == number@)]
        // For a nonnegative quotient the lower midpoint belongs to the result.
        // For a negative quotient the upper midpoint belongs to it instead.
        // Strict guards keep the asymmetric INT_MIN result out of the portable range.
        #[ensures(number@ > i32::MIN@ && numerator@ > i32::MIN@ && denominator@ > 0
            && 2 * number@ * numerator@ < (2 * i32::MAX@ + 1) * denominator@
            && 2 * number@ * numerator@ > (2 * i32::MIN@ + 1) * denominator@ ==>
            2 * (result@ * denominator@ - number@ * numerator@) <= denominator@
            && 2 * (number@ * numerator@ - result@ * denominator@) <= denominator@
            && (number@ * numerator@ >= 0
                || 2 * (result@ * denominator@ - number@ * numerator@) < denominator@)
            && (number@ * numerator@ <= 0
                || 2 * (number@ * numerator@ - result@ * denominator@) < denominator@))]
        #[ensures(number@ > i32::MIN@ && numerator@ > i32::MIN@
            && denominator@ > i32::MIN@ && denominator@ < 0
            && 2 * number@ * numerator@ > (2 * i32::MAX@ + 1) * denominator@
            && 2 * number@ * numerator@ < (2 * i32::MIN@ + 1) * denominator@ ==>
            2 * (result@ * denominator@ - number@ * numerator@) <= 0 - denominator@
            && 2 * (number@ * numerator@ - result@ * denominator@) <= 0 - denominator@
            && (number@ * numerator@ >= 0
                || 2 * (result@ * denominator@ - number@ * numerator@) < 0 - denominator@)
            && (number@ * numerator@ <= 0
                || 2 * (number@ * numerator@ - result@ * denominator@) < 0 - denominator@))]
        // A rounded result beyond even the asymmetric signed limits overflows.
        #[ensures(number@ > i32::MIN@ && numerator@ > i32::MIN@ && denominator@ > 0
            && (2 * number@ * numerator@ >= (2 * i32::MAX@ + 1) * denominator@
                || 2 * number@ * numerator@ <= (2 * i32::MIN@ - 1) * denominator@)
            ==> result@ == -1)]
        #[ensures(number@ > i32::MIN@ && numerator@ > i32::MIN@
            && denominator@ > i32::MIN@ && denominator@ < 0
            && (2 * number@ * numerator@ <= (2 * i32::MAX@ + 1) * denominator@
                || 2 * number@ * numerator@ >= (2 * i32::MIN@ - 1) * denominator@)
            ==> result@ == -1)]
        unsafe fn MulDiv(number: i32, numerator: i32, denominator: i32) -> i32;
    }
}
