//! Raw spelling is immutable. No assumption on DNS, canonicalization or IP availability.
use crate::{winrt_error::failed, winrt_string::units};
use creusot_std::prelude::*;
use windows::{
    Networking::HostName,
    core::{HSTRING, Result as WinResult},
};

#[logic(opaque)]
pub fn raw_name(_name: HostName) -> Seq<u16> {
    dead
}

extern_spec! {
    impl HostName {
        #[ensures(match result { Ok(name) => raw_name(name) == units(*hostname), Err(e) => failed(e) })]
        fn CreateHostName(hostname: &HSTRING) -> WinResult<Self>;

        #[ensures(match result { Ok(name) => units(name) == raw_name(*self), Err(e) => failed(e) })]
        fn RawName(&self) -> WinResult<HSTRING>;

        #[ensures(match result {
            Ok(order) => units(*value1) == units(*value2) ==> order@ == 0,
            Err(e) => failed(e),
        })]
        fn Compare(value1: &HSTRING, value2: &HSTRING) -> WinResult<i32>;
    }
}
