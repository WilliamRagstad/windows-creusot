//! Exact uppercase tokens on the built-in HTTP methods. Custom requests
//! preserve an uppercase ASCII token. No claim about request delivery.
use crate::{winrt_error::failed, winrt_string::units};
use creusot_std::prelude::*;
use windows::{
    Web::Http::HttpMethod,
    core::{HSTRING, Result as WinResult},
};

#[logic(opaque)]
pub fn token(_method: HttpMethod) -> Seq<u16> {
    dead
}

#[logic(open)]
pub fn uppercase_word(s: Seq<u16>) -> bool {
    pearlite! {
        s.len() > 0 && (forall<i: Int> 0 <= i && i < s.len() ==>
            65 <= s[i]@ && s[i]@ <= 90)
    }
}

extern_spec! {
    impl HttpMethod {
        #[ensures(match result { Ok(value) => units(value) == token(*self), Err(e) => failed(e) })]
        fn Method(&self) -> WinResult<HSTRING>;

        #[ensures(match result {
            Ok(v) => uppercase_word(units(*method)) ==> token(v) == units(*method),
            Err(e) => failed(e),
        })]
        fn Create(method: &HSTRING) -> WinResult<Self>;

        #[ensures(match result {
            Ok(v) => token(v) == seq![68u16, 69u16, 76u16, 69u16, 84u16, 69u16],
            Err(e) => failed(e),
        })]
        fn Delete() -> WinResult<Self>;

        #[ensures(match result {
            Ok(v) => token(v) == seq![71u16, 69u16, 84u16],
            Err(e) => failed(e),
        })]
        fn Get() -> WinResult<Self>;

        #[ensures(match result {
            Ok(v) => token(v) == seq![72u16, 69u16, 65u16, 68u16],
            Err(e) => failed(e),
        })]
        fn Head() -> WinResult<Self>;

        #[ensures(match result {
            Ok(v) => token(v) == seq![79u16, 80u16, 84u16, 73u16, 79u16, 78u16, 83u16],
            Err(e) => failed(e),
        })]
        fn Options() -> WinResult<Self>;

        #[ensures(match result {
            Ok(v) => token(v) == seq![80u16, 65u16, 84u16, 67u16, 72u16],
            Err(e) => failed(e),
        })]
        fn Patch() -> WinResult<Self>;

        #[ensures(match result {
            Ok(v) => token(v) == seq![80u16, 79u16, 83u16, 84u16],
            Err(e) => failed(e),
        })]
        fn Post() -> WinResult<Self>;

        #[ensures(match result {
            Ok(v) => token(v) == seq![80u16, 85u16, 84u16],
            Err(e) => failed(e),
        })]
        fn Put() -> WinResult<Self>;
    }
}
