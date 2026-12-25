//! Downstream consequences of the static helper contracts. Preserve activation errors.
use creusot_std::prelude::*;
use windows::{
    Foundation::GuidHelper,
    UI::{Color, ColorHelper},
    core::{GUID, Result as WinResult},
};

#[ensures(match result { Ok(equal) => equal, Err(_) => true })]
pub fn guid_reflexive(id: GUID) -> WinResult<bool> {
    GuidHelper::Equals(id, id)
}

#[ensures(match result {
    Ok(id) => id.data1@ + id.data2@ + id.data3@ == 0
        && (forall<i: Int> 0 <= i && i < id.data4@.len() ==> id.data4@[i]@ == 0),
    Err(_) => true,
})]
pub fn empty_guid() -> WinResult<GUID> {
    GuidHelper::Empty()
}

#[ensures(match result {
    Ok(c) => (c.R, c.G, c.B, c.A) == (r, g, b, a),
    Err(_) => true,
})]
pub fn rgba_channels(r: u8, g: u8, b: u8, a: u8) -> WinResult<Color> {
    ColorHelper::FromArgb(a, r, g, b)
}
