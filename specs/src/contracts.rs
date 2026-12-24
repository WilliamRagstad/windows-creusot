/// Pass the same declarations to Creusot and to the property-test compiler.
/// A consumer receives the body of a single Creusot extern_spec! invocation.
#[macro_export]
macro_rules! windows_contracts {
    ($emit:ident) => {
        $emit! {
            mod windows {
                mod Win32 {
                    mod Globalization {
                        /// Strict UTF-8 conversion with an explicit input length.
                        /// A zero-length destination requests a count.
                        #[requires(page@ == 65001)]
                        #[requires(flags.0@ == 8)]
                        #[requires(src@.len() > 0)]
                        #[requires(src@.len() <= 2147483647)]
                        #[requires((match dst { None => 0, Some(b) => (*b)@.len() }) <= 2147483647)]
                        #[ensures(result@ >= 0)]
                        #[ensures(
                            (match dst { None => 0, Some(b) => (*b)@.len() }) > 0
                            ==> result@ <= (match dst { None => 0, Some(b) => (*b)@.len() })
                        )]
                        #[ensures(result@ > 0 ==> result@ <= src@.len())]
                        unsafe fn MultiByteToWideChar(
                            page: u32,
                            flags: MULTI_BYTE_TO_WIDE_CHAR_FLAGS,
                            src: &[u8],
                            dst: Option<&mut [u16]>,
                        ) -> i32;

                        /// Query or write the current user's default locale name.
                        /// A successful count includes the terminating NUL.
                        #[requires(locale@ == 1024)]
                        #[requires(options@ == 0)]
                        #[requires((match name { None => 0, Some(b) => (*b)@.len() }) <= 2147483647)]
                        #[ensures(result@ >= 0)]
                        #[ensures(result@ <= 85)]
                        #[ensures(
                            (match name { None => 0, Some(b) => (*b)@.len() }) > 0
                            ==> result@ <= (match name { None => 0, Some(b) => (*b)@.len() })
                        )]
                        unsafe fn LCIDToLocaleName(
                            locale: u32,
                            name: Option<&mut [u16]>,
                            options: u32,
                        ) -> i32;
                    }
                    mod System {
                        mod WindowsProgramming {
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
                        }
                    }
                }
            }
        }
    };
}
