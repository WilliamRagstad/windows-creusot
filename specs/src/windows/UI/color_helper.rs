//! Component preservation on successful Windows.UI color construction.
use creusot_std::prelude::*;
use windows::{
    UI::{Color, ColorHelper},
    core::Result as WinResult,
};

extern_spec! {
    impl ColorHelper {
        #[ensures(match result {
            Ok(color) => color.A == a && color.R == r && color.G == g && color.B == b,
            Err(_) => true,
        })]
        fn FromArgb(a: u8, r: u8, g: u8, b: u8) -> WinResult<Color>;
    }
}
