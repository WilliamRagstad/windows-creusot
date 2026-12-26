//! Exact values of the eleven predefined font weights.
//! Assumes the Microsoft implementation and conforming factory activation.
//! See docs/winrt-values.md for evidence and Windows conformance checks.
use crate::winrt_error::failed;
use creusot_std::prelude::*;
use windows::UI::Text::{FontWeight, FontWeights};
use windows::core::Result as WinResult;

extern_spec! {
    impl FontWeights {
        #[ensures(match result { Ok(v) => v.Weight@ == 900, Err(e) => failed(e) })]
        fn Black() -> WinResult<FontWeight>;

        #[ensures(match result { Ok(v) => v.Weight@ == 700, Err(e) => failed(e) })]
        fn Bold() -> WinResult<FontWeight>;

        #[ensures(match result { Ok(v) => v.Weight@ == 950, Err(e) => failed(e) })]
        fn ExtraBlack() -> WinResult<FontWeight>;

        #[ensures(match result { Ok(v) => v.Weight@ == 800, Err(e) => failed(e) })]
        fn ExtraBold() -> WinResult<FontWeight>;

        #[ensures(match result { Ok(v) => v.Weight@ == 200, Err(e) => failed(e) })]
        fn ExtraLight() -> WinResult<FontWeight>;

        #[ensures(match result { Ok(v) => v.Weight@ == 300, Err(e) => failed(e) })]
        fn Light() -> WinResult<FontWeight>;

        #[ensures(match result { Ok(v) => v.Weight@ == 500, Err(e) => failed(e) })]
        fn Medium() -> WinResult<FontWeight>;

        #[ensures(match result { Ok(v) => v.Weight@ == 400, Err(e) => failed(e) })]
        fn Normal() -> WinResult<FontWeight>;

        #[ensures(match result { Ok(v) => v.Weight@ == 600, Err(e) => failed(e) })]
        fn SemiBold() -> WinResult<FontWeight>;

        #[ensures(match result { Ok(v) => v.Weight@ == 350, Err(e) => failed(e) })]
        fn SemiLight() -> WinResult<FontWeight>;

        #[ensures(match result { Ok(v) => v.Weight@ == 100, Err(e) => failed(e) })]
        fn Thin() -> WinResult<FontWeight>;
    }
}
