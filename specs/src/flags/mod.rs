//! Exact operations shared by a family of generated, single-word masks.
//! Do not assume that any particular combination of bits is a legal API input.
#[allow(unused_imports)]
use creusot_std::prelude::*;

#[allow(unused_macros)]
macro_rules! flag_contracts {
    ($flag:ty) => {
        extern_spec! {
            impl $flag {
                #[ensures(result == ((self.0 & other.0) == other.0))]
                fn contains(&self, other: Self) -> bool;
            }
            impl core::ops::BitOr for $flag {
                #[ensures(result.0 == (self.0 | other.0))]
                fn bitor(self, other: Self) -> Self;
            }
            impl core::ops::BitAnd for $flag {
                #[ensures(result.0 == (self.0 & other.0))]
                fn bitand(self, other: Self) -> Self;
            }
            impl core::ops::Not for $flag {
                #[ensures(result.0 == !self.0)]
                fn not(self) -> Self;
            }
            impl core::ops::BitOrAssign for $flag {
                #[ensures((^self).0 == (self.0 | other.0))]
                fn bitor_assign(&mut self, other: Self);
            }
            impl core::ops::BitAndAssign for $flag {
                #[ensures((^self).0 == (self.0 & other.0))]
                fn bitand_assign(&mut self, other: Self);
            }
        }
    };
}

include!("catalog.rs");
