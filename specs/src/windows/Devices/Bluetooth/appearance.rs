//! GAP appearance categories, subcategories and Bluetooth base UUID expansion.
//! Assumes the Microsoft implementation and conforming factory activation.
//! See docs/winrt-values.md for evidence and Windows conformance checks.
use crate::winrt_error::failed;
use creusot_std::prelude::*;
use windows::Devices::Bluetooth::{
    BluetoothLEAppearanceCategories, BluetoothLEAppearanceSubcategories, BluetoothUuidHelper,
};
use windows::core::GUID;
use windows::core::Result as WinResult;

/// The first word is the assigned number. The other 96 bits are fixed.
#[logic(open)]
pub fn bluetooth_uuid(value: GUID, short: Int) -> bool {
    pearlite! {
        value.data1@ == short && value.data2@ == 0 && value.data3@ == 0x1000 &&
        value.data4@[0]@ == 0x80 && value.data4@[1]@ == 0 &&
        value.data4@[2]@ == 0 && value.data4@[3]@ == 0x80 &&
        value.data4@[4]@ == 0x5f && value.data4@[5]@ == 0x9b &&
        value.data4@[6]@ == 0x34 && value.data4@[7]@ == 0xfb
    }
}

extern_spec! {
    impl BluetoothLEAppearanceCategories {
        #[ensures(match result { Ok(v) => v@ == 0, Err(e) => failed(e) })]
        fn Uncategorized() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn Phone() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 2, Err(e) => failed(e) })]
        fn Computer() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 3, Err(e) => failed(e) })]
        fn Watch() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 4, Err(e) => failed(e) })]
        fn Clock() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 5, Err(e) => failed(e) })]
        fn Display() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 6, Err(e) => failed(e) })]
        fn RemoteControl() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 7, Err(e) => failed(e) })]
        fn EyeGlasses() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 8, Err(e) => failed(e) })]
        fn Tag() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 9, Err(e) => failed(e) })]
        fn Keyring() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 10, Err(e) => failed(e) })]
        fn MediaPlayer() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 11, Err(e) => failed(e) })]
        fn BarcodeScanner() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 12, Err(e) => failed(e) })]
        fn Thermometer() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 13, Err(e) => failed(e) })]
        fn HeartRate() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 14, Err(e) => failed(e) })]
        fn BloodPressure() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 15, Err(e) => failed(e) })]
        fn HumanInterfaceDevice() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 16, Err(e) => failed(e) })]
        fn GlucoseMeter() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 17, Err(e) => failed(e) })]
        fn RunningWalking() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 18, Err(e) => failed(e) })]
        fn Cycling() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 49, Err(e) => failed(e) })]
        fn PulseOximeter() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 50, Err(e) => failed(e) })]
        fn WeightScale() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 81, Err(e) => failed(e) })]
        fn OutdoorSportActivity() -> WinResult<u16>;
    }
    impl BluetoothLEAppearanceSubcategories {
        #[ensures(match result { Ok(v) => v@ == 0, Err(e) => failed(e) })]
        fn Generic() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn SportsWatch() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn ThermometerEar() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn HeartRateBelt() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn BloodPressureArm() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 2, Err(e) => failed(e) })]
        fn BloodPressureWrist() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn Keyboard() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 2, Err(e) => failed(e) })]
        fn Mouse() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 3, Err(e) => failed(e) })]
        fn Joystick() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 4, Err(e) => failed(e) })]
        fn Gamepad() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 5, Err(e) => failed(e) })]
        fn DigitizerTablet() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 6, Err(e) => failed(e) })]
        fn CardReader() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 7, Err(e) => failed(e) })]
        fn DigitalPen() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 8, Err(e) => failed(e) })]
        fn BarcodeScanner() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn RunningWalkingInShoe() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 2, Err(e) => failed(e) })]
        fn RunningWalkingOnShoe() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 3, Err(e) => failed(e) })]
        fn RunningWalkingOnHip() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn CyclingComputer() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 2, Err(e) => failed(e) })]
        fn CyclingSpeedSensor() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 3, Err(e) => failed(e) })]
        fn CyclingCadenceSensor() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 4, Err(e) => failed(e) })]
        fn CyclingPowerSensor() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 5, Err(e) => failed(e) })]
        fn CyclingSpeedCadenceSensor() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn OximeterFingertip() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 2, Err(e) => failed(e) })]
        fn OximeterWristWorn() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn LocationDisplay() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 2, Err(e) => failed(e) })]
        fn LocationNavigationDisplay() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 3, Err(e) => failed(e) })]
        fn LocationPod() -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v@ == 4, Err(e) => failed(e) })]
        fn LocationNavigationPod() -> WinResult<u16>;
    }
    impl BluetoothUuidHelper {
        #[ensures(match result { Ok(v) => bluetooth_uuid(v, shortid@), Err(e) => failed(e) })]
        fn FromShortId(shortid: u32) -> WinResult<GUID>;
    }
}
