//! Error::code observes the projected HRESULT, independent of COM error info.
//! Valid for both slim and full errors in windows-result 0.101.0.
use creusot_std::prelude::*;
use windows::core::{Error, HRESULT};

#[logic(opaque)]
pub fn code(_error: Error) -> HRESULT {
    dead
}

/// Use only on paths that receive a failed HRESULT. Arbitrary errors can
/// represent S_OK, e.g. Error::empty() and successful null interfaces.
#[logic(open)]
pub fn failed(error: Error) -> bool {
    pearlite! { code(error).0@ < 0 }
}

extern_spec! {
    impl Error {
        #[ensures(code(result).0@ == 0)]
        fn empty() -> Self;

        // windows-result stores S_OK using the same NonZeroI32 as the
        // big-endian bytes b"S_OK". Reading either input returns zero.
        #[ensures(code(result).0@ == if hr.0@ == 1398755147 { 0 } else { hr.0@ })]
        fn from_hresult(hr: HRESULT) -> Self;

        #[ensures(result == code(*self))]
        fn code(&self) -> HRESULT;
    }

    impl core::clone::Clone for Error {
        #[ensures(code(result) == code(*self))]
        fn clone(&self) -> Self;
    }

    impl core::convert::From<HRESULT> for Error {
        #[ensures(code(result).0@ == if hr.0@ == 1398755147 { 0 } else { hr.0@ })]
        fn from(hr: HRESULT) -> Self;
    }

    impl core::convert::From<Error> for HRESULT {
        #[ensures(result == code(error))]
        fn from(error: Error) -> Self;
    }
}
