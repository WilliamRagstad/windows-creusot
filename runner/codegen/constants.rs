//! The host compiler cannot import Windows-only bindings. Use only audited,
//! fully qualified views from the locked projection. No suffix or alias lookup.
use super::expr::peel;
use pearlite_syn::Term;
use quote::ToTokens;

macro_rules! sdk_values {
    ($($root:ident $(:: $part:ident)+ $(. $field:tt)? => $value:expr,)+) => {
        fn resolve(key: &str) -> Option<i128> {
            match key {
                $(concat!(stringify!($root), $("::", stringify!($part),)+
                    $(".", stringify!($field),)?) => Some($value),)+
                _ => None,
            }
        }

        // Defend against parser drift using the actual typed Rust projections.
        #[cfg(all(windows, test))]
        #[test]
        fn projections_match_the_linked_windows_crate() {
            $(assert_eq!(i128::from($root $(:: $part)+ $(. $field)?), $value);)+
        }
    };
}

include!("sdk_values.rs");

pub(super) fn sdk_integer(term: &Term) -> Option<i128> {
    let Term::View(view) = peel(term) else {
        return None;
    };
    let inner = peel(&view.term);
    if !matches!(inner, Term::Path(_) | Term::Field(_)) {
        return None;
    }
    resolve(&inner.to_token_stream().to_string().replace(' ', ""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;

    #[test]
    fn exact_views_only() {
        let term = |tokens| sdk_integer(&syn::parse2(tokens).unwrap());
        assert_eq!(
            term(quote!(windows::Win32::Globalization::CP_UTF8@)),
            Some(65001)
        );
        assert!(term(quote!(windows::Win32::Foundation::STATUS_ACCESS_DENIED.0@)).unwrap() < 0);
        for tokens in [
            quote!(CP_UTF8@),
            quote!(windows::Win32::Globalization::CP_UTF8.0@),
            quote!(windows::Win32::Foundation::STATUS_ACCESS_DENIED@),
            quote!(windows::Win32::Foundation::STATUS_ACCESS_DENIED.1@),
            quote!(windows::Win32::Foundation::CP_UTF8@),
            quote!(windows::Win32::Globalization::CP_UTF8),
            quote!(spoof::windows::Win32::Globalization::CP_UTF8@),
        ] {
            assert_eq!(term(tokens), None);
        }
    }
}
