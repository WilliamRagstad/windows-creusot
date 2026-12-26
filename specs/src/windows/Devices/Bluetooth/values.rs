//! Immutable Bluetooth LE appearance and GAP bit partition.
use crate::winrt_error::failed;
use creusot_std::prelude::*;
use windows::{Devices::Bluetooth::BluetoothLEAppearance, core::Result as WinResult};

#[logic(opaque)]
pub fn raw(_appearance: BluetoothLEAppearance) -> u16 {
    dead
}

extern_spec! {
    impl BluetoothLEAppearance {
        #[ensures(match result { Ok(v) => raw(v) == rawvalue, Err(e) => failed(e) })]
        fn FromRawValue(rawvalue: u16) -> WinResult<Self>;

        #[ensures(match result {
            Ok(v) => category@ < 1024 && subcategory@ < 64 ==>
                raw(v)@ == category@ * 64 + subcategory@,
            Err(e) => failed(e),
        })]
        fn FromParts(category: u16, subcategory: u16) -> WinResult<Self>;

        #[ensures(match result { Ok(v) => v == raw(*self), Err(e) => failed(e) })]
        fn RawValue(&self) -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == raw(*self)@ / 64, Err(e) => failed(e) })]
        fn Category(&self) -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == raw(*self)@ % 64, Err(e) => failed(e) })]
        fn SubCategory(&self) -> WinResult<u16>;
    }
}
