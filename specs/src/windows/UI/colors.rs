//! Named Windows.UI colors, including transparent white.
//! Assumes the Microsoft implementation and conforming factory activation.
//! See docs/winrt-values.md for evidence and Windows conformance checks.
use crate::winrt_error::failed;
use creusot_std::prelude::*;
use windows::UI::{Color, Colors};
use windows::core::Result as WinResult;

extern_spec! {
    impl Colors {
        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 240 && v.G@ == 248 && v.B@ == 255, Err(e) => failed(e) })]
        fn AliceBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 250 && v.G@ == 235 && v.B@ == 215, Err(e) => failed(e) })]
        fn AntiqueWhite() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 255 && v.B@ == 255, Err(e) => failed(e) })]
        fn Aqua() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 127 && v.G@ == 255 && v.B@ == 212, Err(e) => failed(e) })]
        fn Aquamarine() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 240 && v.G@ == 255 && v.B@ == 255, Err(e) => failed(e) })]
        fn Azure() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 245 && v.G@ == 245 && v.B@ == 220, Err(e) => failed(e) })]
        fn Beige() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 228 && v.B@ == 196, Err(e) => failed(e) })]
        fn Bisque() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 0 && v.B@ == 0, Err(e) => failed(e) })]
        fn Black() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 235 && v.B@ == 205, Err(e) => failed(e) })]
        fn BlanchedAlmond() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 0 && v.B@ == 255, Err(e) => failed(e) })]
        fn Blue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 138 && v.G@ == 43 && v.B@ == 226, Err(e) => failed(e) })]
        fn BlueViolet() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 165 && v.G@ == 42 && v.B@ == 42, Err(e) => failed(e) })]
        fn Brown() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 222 && v.G@ == 184 && v.B@ == 135, Err(e) => failed(e) })]
        fn BurlyWood() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 95 && v.G@ == 158 && v.B@ == 160, Err(e) => failed(e) })]
        fn CadetBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 127 && v.G@ == 255 && v.B@ == 0, Err(e) => failed(e) })]
        fn Chartreuse() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 210 && v.G@ == 105 && v.B@ == 30, Err(e) => failed(e) })]
        fn Chocolate() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 127 && v.B@ == 80, Err(e) => failed(e) })]
        fn Coral() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 100 && v.G@ == 149 && v.B@ == 237, Err(e) => failed(e) })]
        fn CornflowerBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 248 && v.B@ == 220, Err(e) => failed(e) })]
        fn Cornsilk() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 220 && v.G@ == 20 && v.B@ == 60, Err(e) => failed(e) })]
        fn Crimson() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 255 && v.B@ == 255, Err(e) => failed(e) })]
        fn Cyan() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 0 && v.B@ == 139, Err(e) => failed(e) })]
        fn DarkBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 139 && v.B@ == 139, Err(e) => failed(e) })]
        fn DarkCyan() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 184 && v.G@ == 134 && v.B@ == 11, Err(e) => failed(e) })]
        fn DarkGoldenrod() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 169 && v.G@ == 169 && v.B@ == 169, Err(e) => failed(e) })]
        fn DarkGray() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 100 && v.B@ == 0, Err(e) => failed(e) })]
        fn DarkGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 189 && v.G@ == 183 && v.B@ == 107, Err(e) => failed(e) })]
        fn DarkKhaki() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 139 && v.G@ == 0 && v.B@ == 139, Err(e) => failed(e) })]
        fn DarkMagenta() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 85 && v.G@ == 107 && v.B@ == 47, Err(e) => failed(e) })]
        fn DarkOliveGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 140 && v.B@ == 0, Err(e) => failed(e) })]
        fn DarkOrange() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 153 && v.G@ == 50 && v.B@ == 204, Err(e) => failed(e) })]
        fn DarkOrchid() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 139 && v.G@ == 0 && v.B@ == 0, Err(e) => failed(e) })]
        fn DarkRed() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 233 && v.G@ == 150 && v.B@ == 122, Err(e) => failed(e) })]
        fn DarkSalmon() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 143 && v.G@ == 188 && v.B@ == 143, Err(e) => failed(e) })]
        fn DarkSeaGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 72 && v.G@ == 61 && v.B@ == 139, Err(e) => failed(e) })]
        fn DarkSlateBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 47 && v.G@ == 79 && v.B@ == 79, Err(e) => failed(e) })]
        fn DarkSlateGray() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 206 && v.B@ == 209, Err(e) => failed(e) })]
        fn DarkTurquoise() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 148 && v.G@ == 0 && v.B@ == 211, Err(e) => failed(e) })]
        fn DarkViolet() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 20 && v.B@ == 147, Err(e) => failed(e) })]
        fn DeepPink() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 191 && v.B@ == 255, Err(e) => failed(e) })]
        fn DeepSkyBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 105 && v.G@ == 105 && v.B@ == 105, Err(e) => failed(e) })]
        fn DimGray() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 30 && v.G@ == 144 && v.B@ == 255, Err(e) => failed(e) })]
        fn DodgerBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 178 && v.G@ == 34 && v.B@ == 34, Err(e) => failed(e) })]
        fn Firebrick() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 250 && v.B@ == 240, Err(e) => failed(e) })]
        fn FloralWhite() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 34 && v.G@ == 139 && v.B@ == 34, Err(e) => failed(e) })]
        fn ForestGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 0 && v.B@ == 255, Err(e) => failed(e) })]
        fn Fuchsia() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 220 && v.G@ == 220 && v.B@ == 220, Err(e) => failed(e) })]
        fn Gainsboro() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 248 && v.G@ == 248 && v.B@ == 255, Err(e) => failed(e) })]
        fn GhostWhite() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 215 && v.B@ == 0, Err(e) => failed(e) })]
        fn Gold() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 218 && v.G@ == 165 && v.B@ == 32, Err(e) => failed(e) })]
        fn Goldenrod() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 128 && v.G@ == 128 && v.B@ == 128, Err(e) => failed(e) })]
        fn Gray() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 128 && v.B@ == 0, Err(e) => failed(e) })]
        fn Green() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 173 && v.G@ == 255 && v.B@ == 47, Err(e) => failed(e) })]
        fn GreenYellow() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 240 && v.G@ == 255 && v.B@ == 240, Err(e) => failed(e) })]
        fn Honeydew() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 105 && v.B@ == 180, Err(e) => failed(e) })]
        fn HotPink() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 205 && v.G@ == 92 && v.B@ == 92, Err(e) => failed(e) })]
        fn IndianRed() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 75 && v.G@ == 0 && v.B@ == 130, Err(e) => failed(e) })]
        fn Indigo() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 255 && v.B@ == 240, Err(e) => failed(e) })]
        fn Ivory() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 240 && v.G@ == 230 && v.B@ == 140, Err(e) => failed(e) })]
        fn Khaki() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 230 && v.G@ == 230 && v.B@ == 250, Err(e) => failed(e) })]
        fn Lavender() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 240 && v.B@ == 245, Err(e) => failed(e) })]
        fn LavenderBlush() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 124 && v.G@ == 252 && v.B@ == 0, Err(e) => failed(e) })]
        fn LawnGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 250 && v.B@ == 205, Err(e) => failed(e) })]
        fn LemonChiffon() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 173 && v.G@ == 216 && v.B@ == 230, Err(e) => failed(e) })]
        fn LightBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 240 && v.G@ == 128 && v.B@ == 128, Err(e) => failed(e) })]
        fn LightCoral() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 224 && v.G@ == 255 && v.B@ == 255, Err(e) => failed(e) })]
        fn LightCyan() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 250 && v.G@ == 250 && v.B@ == 210, Err(e) => failed(e) })]
        fn LightGoldenrodYellow() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 144 && v.G@ == 238 && v.B@ == 144, Err(e) => failed(e) })]
        fn LightGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 211 && v.G@ == 211 && v.B@ == 211, Err(e) => failed(e) })]
        fn LightGray() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 182 && v.B@ == 193, Err(e) => failed(e) })]
        fn LightPink() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 160 && v.B@ == 122, Err(e) => failed(e) })]
        fn LightSalmon() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 32 && v.G@ == 178 && v.B@ == 170, Err(e) => failed(e) })]
        fn LightSeaGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 135 && v.G@ == 206 && v.B@ == 250, Err(e) => failed(e) })]
        fn LightSkyBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 119 && v.G@ == 136 && v.B@ == 153, Err(e) => failed(e) })]
        fn LightSlateGray() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 176 && v.G@ == 196 && v.B@ == 222, Err(e) => failed(e) })]
        fn LightSteelBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 255 && v.B@ == 224, Err(e) => failed(e) })]
        fn LightYellow() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 255 && v.B@ == 0, Err(e) => failed(e) })]
        fn Lime() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 50 && v.G@ == 205 && v.B@ == 50, Err(e) => failed(e) })]
        fn LimeGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 250 && v.G@ == 240 && v.B@ == 230, Err(e) => failed(e) })]
        fn Linen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 0 && v.B@ == 255, Err(e) => failed(e) })]
        fn Magenta() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 128 && v.G@ == 0 && v.B@ == 0, Err(e) => failed(e) })]
        fn Maroon() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 102 && v.G@ == 205 && v.B@ == 170, Err(e) => failed(e) })]
        fn MediumAquamarine() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 0 && v.B@ == 205, Err(e) => failed(e) })]
        fn MediumBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 186 && v.G@ == 85 && v.B@ == 211, Err(e) => failed(e) })]
        fn MediumOrchid() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 147 && v.G@ == 112 && v.B@ == 219, Err(e) => failed(e) })]
        fn MediumPurple() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 60 && v.G@ == 179 && v.B@ == 113, Err(e) => failed(e) })]
        fn MediumSeaGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 123 && v.G@ == 104 && v.B@ == 238, Err(e) => failed(e) })]
        fn MediumSlateBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 250 && v.B@ == 154, Err(e) => failed(e) })]
        fn MediumSpringGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 72 && v.G@ == 209 && v.B@ == 204, Err(e) => failed(e) })]
        fn MediumTurquoise() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 199 && v.G@ == 21 && v.B@ == 133, Err(e) => failed(e) })]
        fn MediumVioletRed() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 25 && v.G@ == 25 && v.B@ == 112, Err(e) => failed(e) })]
        fn MidnightBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 245 && v.G@ == 255 && v.B@ == 250, Err(e) => failed(e) })]
        fn MintCream() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 228 && v.B@ == 225, Err(e) => failed(e) })]
        fn MistyRose() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 228 && v.B@ == 181, Err(e) => failed(e) })]
        fn Moccasin() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 222 && v.B@ == 173, Err(e) => failed(e) })]
        fn NavajoWhite() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 0 && v.B@ == 128, Err(e) => failed(e) })]
        fn Navy() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 253 && v.G@ == 245 && v.B@ == 230, Err(e) => failed(e) })]
        fn OldLace() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 128 && v.G@ == 128 && v.B@ == 0, Err(e) => failed(e) })]
        fn Olive() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 107 && v.G@ == 142 && v.B@ == 35, Err(e) => failed(e) })]
        fn OliveDrab() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 165 && v.B@ == 0, Err(e) => failed(e) })]
        fn Orange() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 69 && v.B@ == 0, Err(e) => failed(e) })]
        fn OrangeRed() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 218 && v.G@ == 112 && v.B@ == 214, Err(e) => failed(e) })]
        fn Orchid() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 238 && v.G@ == 232 && v.B@ == 170, Err(e) => failed(e) })]
        fn PaleGoldenrod() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 152 && v.G@ == 251 && v.B@ == 152, Err(e) => failed(e) })]
        fn PaleGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 175 && v.G@ == 238 && v.B@ == 238, Err(e) => failed(e) })]
        fn PaleTurquoise() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 219 && v.G@ == 112 && v.B@ == 147, Err(e) => failed(e) })]
        fn PaleVioletRed() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 239 && v.B@ == 213, Err(e) => failed(e) })]
        fn PapayaWhip() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 218 && v.B@ == 185, Err(e) => failed(e) })]
        fn PeachPuff() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 205 && v.G@ == 133 && v.B@ == 63, Err(e) => failed(e) })]
        fn Peru() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 192 && v.B@ == 203, Err(e) => failed(e) })]
        fn Pink() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 221 && v.G@ == 160 && v.B@ == 221, Err(e) => failed(e) })]
        fn Plum() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 176 && v.G@ == 224 && v.B@ == 230, Err(e) => failed(e) })]
        fn PowderBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 128 && v.G@ == 0 && v.B@ == 128, Err(e) => failed(e) })]
        fn Purple() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 0 && v.B@ == 0, Err(e) => failed(e) })]
        fn Red() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 188 && v.G@ == 143 && v.B@ == 143, Err(e) => failed(e) })]
        fn RosyBrown() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 65 && v.G@ == 105 && v.B@ == 225, Err(e) => failed(e) })]
        fn RoyalBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 139 && v.G@ == 69 && v.B@ == 19, Err(e) => failed(e) })]
        fn SaddleBrown() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 250 && v.G@ == 128 && v.B@ == 114, Err(e) => failed(e) })]
        fn Salmon() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 244 && v.G@ == 164 && v.B@ == 96, Err(e) => failed(e) })]
        fn SandyBrown() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 46 && v.G@ == 139 && v.B@ == 87, Err(e) => failed(e) })]
        fn SeaGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 245 && v.B@ == 238, Err(e) => failed(e) })]
        fn SeaShell() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 160 && v.G@ == 82 && v.B@ == 45, Err(e) => failed(e) })]
        fn Sienna() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 192 && v.G@ == 192 && v.B@ == 192, Err(e) => failed(e) })]
        fn Silver() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 135 && v.G@ == 206 && v.B@ == 235, Err(e) => failed(e) })]
        fn SkyBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 106 && v.G@ == 90 && v.B@ == 205, Err(e) => failed(e) })]
        fn SlateBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 112 && v.G@ == 128 && v.B@ == 144, Err(e) => failed(e) })]
        fn SlateGray() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 250 && v.B@ == 250, Err(e) => failed(e) })]
        fn Snow() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 255 && v.B@ == 127, Err(e) => failed(e) })]
        fn SpringGreen() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 70 && v.G@ == 130 && v.B@ == 180, Err(e) => failed(e) })]
        fn SteelBlue() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 210 && v.G@ == 180 && v.B@ == 140, Err(e) => failed(e) })]
        fn Tan() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 0 && v.G@ == 128 && v.B@ == 128, Err(e) => failed(e) })]
        fn Teal() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 216 && v.G@ == 191 && v.B@ == 216, Err(e) => failed(e) })]
        fn Thistle() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 99 && v.B@ == 71, Err(e) => failed(e) })]
        fn Tomato() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 0 && v.R@ == 255 && v.G@ == 255 && v.B@ == 255, Err(e) => failed(e) })]
        fn Transparent() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 64 && v.G@ == 224 && v.B@ == 208, Err(e) => failed(e) })]
        fn Turquoise() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 238 && v.G@ == 130 && v.B@ == 238, Err(e) => failed(e) })]
        fn Violet() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 245 && v.G@ == 222 && v.B@ == 179, Err(e) => failed(e) })]
        fn Wheat() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 255 && v.B@ == 255, Err(e) => failed(e) })]
        fn White() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 245 && v.G@ == 245 && v.B@ == 245, Err(e) => failed(e) })]
        fn WhiteSmoke() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 255 && v.G@ == 255 && v.B@ == 0, Err(e) => failed(e) })]
        fn Yellow() -> WinResult<Color>;

        #[ensures(match result { Ok(v) => v.A@ == 255 && v.R@ == 154 && v.G@ == 205 && v.B@ == 50, Err(e) => failed(e) })]
        fn YellowGreen() -> WinResult<Color>;
    }
}
