//! Exact operations shared by a family of generated, single-word masks.
//! Do not assume that any particular combination of bits is a legal API input.
#[cfg(all(windows, creusot))]
#[allow(unused_imports)]
use creusot_std::prelude::*;

#[allow(unused_macros)]
macro_rules! flag_contracts {
    ($($flag:tt)+) => {
        extern_spec! {
            impl $($flag)+ {
                #[ensures(result == ((self.0 & other.0) == other.0))]
                fn contains(&self, other: Self) -> bool;
            }
            impl core::ops::BitOr for $($flag)+ {
                #[ensures(result.0 == (self.0 | other.0))]
                fn bitor(self, other: Self) -> Self;
            }
            impl core::ops::BitAnd for $($flag)+ {
                #[ensures(result.0 == (self.0 & other.0))]
                fn bitand(self, other: Self) -> Self;
            }
            impl core::ops::Not for $($flag)+ {
                #[ensures(result.0 == !self.0)]
                fn not(self) -> Self;
            }
            impl core::ops::BitOrAssign for $($flag)+ {
                #[ensures((^self).0 == (self.0 | other.0))]
                fn bitor_assign(&mut self, other: Self);
            }
            impl core::ops::BitAndAssign for $($flag)+ {
                #[ensures((^self).0 == (self.0 & other.0))]
                fn bitand_assign(&mut self, other: Self);
            }
        }
    };
}

macro_rules! flag_catalog {
    ($($feature:literal => $path:path),* $(,)?) => {
        $(
            #[cfg(all(windows, creusot, feature = $feature))]
            flag_contracts!($path);
        )*

        /// Return the enabled method specifications for the CI test generator.
        #[cfg(feature = "codegen")]
        pub fn flag_declarations() -> proc_macro2::TokenStream {
            #[allow(unused_imports)]
            use crate::capture::tokens as extern_spec;
            // Compile one quote template regardless of the number of types.
            #[allow(unused_variables)]
            let emit = |ty: proc_macro2::TokenStream| flag_contracts!(#ty);
            #[allow(unused_mut)]
            let mut out = proc_macro2::TokenStream::new();
            $(
                #[cfg(feature = $feature)]
                out.extend(emit(quote::quote!($path)));
            )*
            out
        }
    };
}

include!("catalog.rs");
