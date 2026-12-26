//! GAP advertising data types, including 16/32/128-bit UUID families.
//! Assumes the Microsoft implementation and conforming factory activation.
//! See docs/winrt-values.md for evidence and Windows conformance checks.
use crate::winrt_error::failed;
use creusot_std::prelude::*;
use windows::Devices::Bluetooth::Advertisement::BluetoothLEAdvertisementDataTypes;
use windows::core::Result as WinResult;

extern_spec! {
    impl BluetoothLEAdvertisementDataTypes {
        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn Flags() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 2, Err(e) => failed(e) })]
        fn IncompleteService16BitUuids() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 3, Err(e) => failed(e) })]
        fn CompleteService16BitUuids() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 4, Err(e) => failed(e) })]
        fn IncompleteService32BitUuids() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 5, Err(e) => failed(e) })]
        fn CompleteService32BitUuids() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 6, Err(e) => failed(e) })]
        fn IncompleteService128BitUuids() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 7, Err(e) => failed(e) })]
        fn CompleteService128BitUuids() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 8, Err(e) => failed(e) })]
        fn ShortenedLocalName() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 9, Err(e) => failed(e) })]
        fn CompleteLocalName() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 10, Err(e) => failed(e) })]
        fn TxPowerLevel() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 18, Err(e) => failed(e) })]
        fn PeripheralConnectionIntervalRange() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 20, Err(e) => failed(e) })]
        fn ServiceSolicitation16BitUuids() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 31, Err(e) => failed(e) })]
        fn ServiceSolicitation32BitUuids() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 21, Err(e) => failed(e) })]
        fn ServiceSolicitation128BitUuids() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 22, Err(e) => failed(e) })]
        fn ServiceData16BitUuids() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 32, Err(e) => failed(e) })]
        fn ServiceData32BitUuids() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 33, Err(e) => failed(e) })]
        fn ServiceData128BitUuids() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 23, Err(e) => failed(e) })]
        fn PublicTargetAddress() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 24, Err(e) => failed(e) })]
        fn RandomTargetAddress() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 25, Err(e) => failed(e) })]
        fn Appearance() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 26, Err(e) => failed(e) })]
        fn AdvertisingInterval() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 255, Err(e) => failed(e) })]
        fn ManufacturerSpecificData() -> WinResult<u8>;
    }
}
