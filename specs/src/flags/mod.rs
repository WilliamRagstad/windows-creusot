//! Exact operations shared by a family of generated, single-word masks.
//! Do not assume that any particular combination of bits is a legal API input.
#[cfg(all(windows, creusot))]
#[allow(unused_imports)]
use creusot_std::prelude::*;

#[allow(unused_macros)]
macro_rules! flag_contracts {
    ($emit:ident $(, $ty:path)?) => {
        $emit! {
            $($ty)?;
            impl {
                #[ensures(result == ((self.0 & other.0) == other.0))]
                fn contains(&self, other: Self) -> bool;
            }
            impl core::ops::BitOr {
                #[ensures(result.0 == (self.0 | other.0))]
                fn bitor(self, other: Self) -> Self;
            }
            impl core::ops::BitAnd {
                #[ensures(result.0 == (self.0 & other.0))]
                fn bitand(self, other: Self) -> Self;
            }
            impl core::ops::Not {
                #[ensures(result.0 == !self.0)]
                fn not(self) -> Self;
            }
            impl core::ops::BitOrAssign {
                #[ensures((^self).0 == (self.0 | other.0))]
                fn bitor_assign(&mut self, other: Self);
            }
            impl core::ops::BitAndAssign {
                #[ensures((^self).0 == (self.0 & other.0))]
                fn bitand_assign(&mut self, other: Self);
            }
        }
    };
}

#[cfg(all(windows, creusot))]
#[allow(unused_macros)]
macro_rules! verify_flags {
    ($ty:path; $(impl $($trait_path:path)? { $($method:tt)* })+) => {
        extern_spec! {
            $(impl $($trait_path for)? $ty { $($method)* })+
        }
    };
}

/// A flag operation paired with the implementing type and optional trait.
#[cfg(feature = "codegen")]
#[derive(Debug, Clone)]
pub struct FlagDeclaration {
    pub ty: syn::Path,
    pub trait_path: Option<syn::Path>,
    pub method: syn::ForeignItemFn,
}

#[cfg(feature = "codegen")]
macro_rules! capture_flags {
    (; $(impl $($trait_path:path)? { $method:item })+) => {
        [$((capture_flags!(@trait $($trait_path)?), syn::parse_quote!($method))),+]
    };
    (@trait) => { None };
    (@trait $trait_path:path) => { Some(syn::parse_quote!($trait_path)) };
}

macro_rules! flag_catalog {
    ($($feature:literal => $($part:ident)::+),* $(,)?) => {
        $(
            #[cfg(all(windows, creusot, feature = $feature))]
            flag_contracts!(verify_flags, $($part)::+);
        )*

        /// Return the enabled method specifications for the CI test generator.
        #[cfg(feature = "codegen")]
        pub fn flag_declarations() -> Vec<FlagDeclaration> {
            // Parse the six declarations once for all projected types.
            let methods: [(Option<syn::Path>, syn::ForeignItemFn); 6] =
                flag_contracts!(capture_flags);
            let mut out = Vec::new();
            #[allow(unused_mut, unused_variables)]
            let mut emit = |ty: syn::Path| {
                for (trait_path, method) in &methods {
                    out.push(FlagDeclaration {
                        ty: ty.clone(),
                        trait_path: trait_path.clone(),
                        method: method.clone(),
                    });
                }
            };
            $(
                #[cfg(feature = $feature)]
                emit(syn::parse_quote!($($part)::+));
            )*
            out
        }
    };
}

include!("catalog.rs");
