win32_spec! {
    mod windows.Wdk.System.SystemServices {
        /// For a nonzero word, the residue modulo twice the low bit is the low bit itself.
        #[ensures(set@ == 0 ==> result@ == -1)]
        #[ensures(set@ != 0 ==> 0 <= result@ && result@ < u64::BITS@)]
        #[ensures(set@ != 0 ==> set@ % (result@ + 1).pow2() == result@.pow2())]
        unsafe fn RtlFindLeastSignificantBit(set: u64) -> i8;

        /// The highest set bit brackets the word between consecutive powers of two.
        #[ensures(set@ == 0 ==> result@ == -1)]
        #[ensures(set@ != 0 ==> 0 <= result@ && result@ < u64::BITS@)]
        #[ensures(set@ != 0 ==> result@.pow2() <= set@ && set@ < (result@ + 1).pow2())]
        unsafe fn RtlFindMostSignificantBit(set: u64) -> i8;
    }
}
