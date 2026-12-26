//! GATT assigned numbers, ATT errors and full Bluetooth UUIDs.
//! UnsupportedGroupType returns 15 on Server 2022 and 2025. The assigned
//! ATT value is 16. Do not infer the on-wire value from that getter.
//! Assumes the Microsoft implementation and conforming factory activation.
//! See docs/winrt-values.md for evidence and Windows conformance checks.
use crate::appearance::bluetooth_uuid;
use crate::winrt_error::failed;
use creusot_std::prelude::*;
use windows::Devices::Bluetooth::GenericAttributeProfile::{
    GattCharacteristic, GattCharacteristicUuids, GattDescriptor, GattDescriptorUuids,
    GattDeviceService, GattPresentationFormat, GattPresentationFormatTypes, GattProtocolError,
    GattServiceUuids,
};
use windows::core::GUID;
use windows::core::Result as WinResult;

extern_spec! {
    impl GattProtocolError {
        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn InvalidHandle() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 2, Err(e) => failed(e) })]
        fn ReadNotPermitted() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 3, Err(e) => failed(e) })]
        fn WriteNotPermitted() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 4, Err(e) => failed(e) })]
        fn InvalidPdu() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 5, Err(e) => failed(e) })]
        fn InsufficientAuthentication() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 6, Err(e) => failed(e) })]
        fn RequestNotSupported() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 7, Err(e) => failed(e) })]
        fn InvalidOffset() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 8, Err(e) => failed(e) })]
        fn InsufficientAuthorization() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 9, Err(e) => failed(e) })]
        fn PrepareQueueFull() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 10, Err(e) => failed(e) })]
        fn AttributeNotFound() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 11, Err(e) => failed(e) })]
        fn AttributeNotLong() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 12, Err(e) => failed(e) })]
        fn InsufficientEncryptionKeySize() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 13, Err(e) => failed(e) })]
        fn InvalidAttributeValueLength() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 14, Err(e) => failed(e) })]
        fn UnlikelyError() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 15, Err(e) => failed(e) })]
        fn InsufficientEncryption() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 15 || v@ == 16, Err(e) => failed(e) })]
        fn UnsupportedGroupType() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 17, Err(e) => failed(e) })]
        fn InsufficientResources() -> WinResult<u8>;
    }
    impl GattPresentationFormatTypes {
        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn Boolean() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 2, Err(e) => failed(e) })]
        fn Bit2() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 3, Err(e) => failed(e) })]
        fn Nibble() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 4, Err(e) => failed(e) })]
        fn UInt8() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 5, Err(e) => failed(e) })]
        fn UInt12() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 6, Err(e) => failed(e) })]
        fn UInt16() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 7, Err(e) => failed(e) })]
        fn UInt24() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 8, Err(e) => failed(e) })]
        fn UInt32() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 9, Err(e) => failed(e) })]
        fn UInt48() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 10, Err(e) => failed(e) })]
        fn UInt64() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 11, Err(e) => failed(e) })]
        fn UInt128() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 12, Err(e) => failed(e) })]
        fn SInt8() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 13, Err(e) => failed(e) })]
        fn SInt12() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 14, Err(e) => failed(e) })]
        fn SInt16() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 15, Err(e) => failed(e) })]
        fn SInt24() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 16, Err(e) => failed(e) })]
        fn SInt32() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 17, Err(e) => failed(e) })]
        fn SInt48() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 18, Err(e) => failed(e) })]
        fn SInt64() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 19, Err(e) => failed(e) })]
        fn SInt128() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 20, Err(e) => failed(e) })]
        fn Float32() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 21, Err(e) => failed(e) })]
        fn Float64() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 22, Err(e) => failed(e) })]
        fn SFloat() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 23, Err(e) => failed(e) })]
        fn Float() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 24, Err(e) => failed(e) })]
        fn DUInt16() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 25, Err(e) => failed(e) })]
        fn Utf8() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 26, Err(e) => failed(e) })]
        fn Utf16() -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v@ == 27, Err(e) => failed(e) })]
        fn Struct() -> WinResult<u8>;
    }
    impl GattPresentationFormat {
        #[ensures(match result { Ok(v) => v@ == 1, Err(e) => failed(e) })]
        fn BluetoothSigAssignedNumbers() -> WinResult<u8>;
    }
    impl GattDescriptorUuids {
        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2905), Err(e) => failed(e) })]
        fn CharacteristicAggregateFormat() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2900), Err(e) => failed(e) })]
        fn CharacteristicExtendedProperties() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2904), Err(e) => failed(e) })]
        fn CharacteristicPresentationFormat() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2901), Err(e) => failed(e) })]
        fn CharacteristicUserDescription() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2902), Err(e) => failed(e) })]
        fn ClientCharacteristicConfiguration() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2903), Err(e) => failed(e) })]
        fn ServerCharacteristicConfiguration() -> WinResult<GUID>;
    }
    impl GattCharacteristicUuids {
        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A19), Err(e) => failed(e) })]
        fn BatteryLevel() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A49), Err(e) => failed(e) })]
        fn BloodPressureFeature() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A35), Err(e) => failed(e) })]
        fn BloodPressureMeasurement() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A38), Err(e) => failed(e) })]
        fn BodySensorLocation() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A5C), Err(e) => failed(e) })]
        fn CscFeature() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A5B), Err(e) => failed(e) })]
        fn CscMeasurement() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A51), Err(e) => failed(e) })]
        fn GlucoseFeature() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A18), Err(e) => failed(e) })]
        fn GlucoseMeasurement() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A34), Err(e) => failed(e) })]
        fn GlucoseMeasurementContext() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A39), Err(e) => failed(e) })]
        fn HeartRateControlPoint() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A37), Err(e) => failed(e) })]
        fn HeartRateMeasurement() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A36), Err(e) => failed(e) })]
        fn IntermediateCuffPressure() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A1E), Err(e) => failed(e) })]
        fn IntermediateTemperature() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A21), Err(e) => failed(e) })]
        fn MeasurementInterval() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A52), Err(e) => failed(e) })]
        fn RecordAccessControlPoint() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A54), Err(e) => failed(e) })]
        fn RscFeature() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A53), Err(e) => failed(e) })]
        fn RscMeasurement() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A55), Err(e) => failed(e) })]
        fn SCControlPoint() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A5D), Err(e) => failed(e) })]
        fn SensorLocation() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A1C), Err(e) => failed(e) })]
        fn TemperatureMeasurement() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A1D), Err(e) => failed(e) })]
        fn TemperatureType() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A43), Err(e) => failed(e) })]
        fn AlertCategoryId() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A42), Err(e) => failed(e) })]
        fn AlertCategoryIdBitMask() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A06), Err(e) => failed(e) })]
        fn AlertLevel() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A44), Err(e) => failed(e) })]
        fn AlertNotificationControlPoint() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A3F), Err(e) => failed(e) })]
        fn AlertStatus() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A01), Err(e) => failed(e) })]
        fn GapAppearance() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A22), Err(e) => failed(e) })]
        fn BootKeyboardInputReport() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A32), Err(e) => failed(e) })]
        fn BootKeyboardOutputReport() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A33), Err(e) => failed(e) })]
        fn BootMouseInputReport() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A2B), Err(e) => failed(e) })]
        fn CurrentTime() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A66), Err(e) => failed(e) })]
        fn CyclingPowerControlPoint() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A65), Err(e) => failed(e) })]
        fn CyclingPowerFeature() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A63), Err(e) => failed(e) })]
        fn CyclingPowerMeasurement() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A64), Err(e) => failed(e) })]
        fn CyclingPowerVector() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A08), Err(e) => failed(e) })]
        fn DateTime() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A0A), Err(e) => failed(e) })]
        fn DayDateTime() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A09), Err(e) => failed(e) })]
        fn DayOfWeek() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A00), Err(e) => failed(e) })]
        fn GapDeviceName() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A0D), Err(e) => failed(e) })]
        fn DstOffset() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A0C), Err(e) => failed(e) })]
        fn ExactTime256() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A26), Err(e) => failed(e) })]
        fn FirmwareRevisionString() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A27), Err(e) => failed(e) })]
        fn HardwareRevisionString() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A4C), Err(e) => failed(e) })]
        fn HidControlPoint() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A4A), Err(e) => failed(e) })]
        fn HidInformation() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A2A), Err(e) => failed(e) })]
        fn Ieee1107320601RegulatoryCertificationDataList() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A6B), Err(e) => failed(e) })]
        fn LnControlPoint() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A6A), Err(e) => failed(e) })]
        fn LnFeature() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A0F), Err(e) => failed(e) })]
        fn LocalTimeInformation() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A67), Err(e) => failed(e) })]
        fn LocationAndSpeed() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A29), Err(e) => failed(e) })]
        fn ManufacturerNameString() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A24), Err(e) => failed(e) })]
        fn ModelNumberString() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A68), Err(e) => failed(e) })]
        fn Navigation() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A46), Err(e) => failed(e) })]
        fn NewAlert() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A04), Err(e) => failed(e) })]
        fn GapPeripheralPreferredConnectionParameters() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A02), Err(e) => failed(e) })]
        fn GapPeripheralPrivacyFlag() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A50), Err(e) => failed(e) })]
        fn PnpId() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A69), Err(e) => failed(e) })]
        fn PositionQuality() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A4E), Err(e) => failed(e) })]
        fn ProtocolMode() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A03), Err(e) => failed(e) })]
        fn GapReconnectionAddress() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A14), Err(e) => failed(e) })]
        fn ReferenceTimeInformation() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A4D), Err(e) => failed(e) })]
        fn Report() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A4B), Err(e) => failed(e) })]
        fn ReportMap() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A40), Err(e) => failed(e) })]
        fn RingerControlPoint() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A41), Err(e) => failed(e) })]
        fn RingerSetting() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A4F), Err(e) => failed(e) })]
        fn ScanIntervalWindow() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A31), Err(e) => failed(e) })]
        fn ScanRefresh() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A25), Err(e) => failed(e) })]
        fn SerialNumberString() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A05), Err(e) => failed(e) })]
        fn GattServiceChanged() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A28), Err(e) => failed(e) })]
        fn SoftwareRevisionString() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A47), Err(e) => failed(e) })]
        fn SupportedNewAlertCategory() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A48), Err(e) => failed(e) })]
        fn SupportUnreadAlertCategory() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A23), Err(e) => failed(e) })]
        fn SystemId() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A12), Err(e) => failed(e) })]
        fn TimeAccuracy() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A13), Err(e) => failed(e) })]
        fn TimeSource() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A16), Err(e) => failed(e) })]
        fn TimeUpdateControlPoint() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A17), Err(e) => failed(e) })]
        fn TimeUpdateState() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A11), Err(e) => failed(e) })]
        fn TimeWithDst() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A0E), Err(e) => failed(e) })]
        fn TimeZone() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A07), Err(e) => failed(e) })]
        fn TxPowerLevel() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x2A45), Err(e) => failed(e) })]
        fn UnreadAlertStatus() -> WinResult<GUID>;
    }
    impl GattServiceUuids {
        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x180F), Err(e) => failed(e) })]
        fn Battery() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1810), Err(e) => failed(e) })]
        fn BloodPressure() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1816), Err(e) => failed(e) })]
        fn CyclingSpeedAndCadence() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1800), Err(e) => failed(e) })]
        fn GenericAccess() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1801), Err(e) => failed(e) })]
        fn GenericAttribute() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1808), Err(e) => failed(e) })]
        fn Glucose() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1809), Err(e) => failed(e) })]
        fn HealthThermometer() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x180D), Err(e) => failed(e) })]
        fn HeartRate() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1814), Err(e) => failed(e) })]
        fn RunningSpeedAndCadence() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1811), Err(e) => failed(e) })]
        fn AlertNotification() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1805), Err(e) => failed(e) })]
        fn CurrentTime() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1818), Err(e) => failed(e) })]
        fn CyclingPower() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x180A), Err(e) => failed(e) })]
        fn DeviceInformation() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1812), Err(e) => failed(e) })]
        fn HumanInterfaceDevice() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1802), Err(e) => failed(e) })]
        fn ImmediateAlert() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1803), Err(e) => failed(e) })]
        fn LinkLoss() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1819), Err(e) => failed(e) })]
        fn LocationAndNavigation() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1807), Err(e) => failed(e) })]
        fn NextDstChange() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x180E), Err(e) => failed(e) })]
        fn PhoneAlertStatus() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1806), Err(e) => failed(e) })]
        fn ReferenceTimeUpdate() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1813), Err(e) => failed(e) })]
        fn ScanParameters() -> WinResult<GUID>;

        #[ensures(match result { Ok(v) => bluetooth_uuid(v, 0x1804), Err(e) => failed(e) })]
        fn TxPower() -> WinResult<GUID>;
    }
    impl GattDeviceService {
        #[ensures(match result { Ok(v) => bluetooth_uuid(v, shortid@), Err(e) => failed(e) })]
        fn ConvertShortIdToUuid(shortid: u16) -> WinResult<GUID>;
    }
    impl GattCharacteristic {
        #[ensures(match result { Ok(v) => bluetooth_uuid(v, shortid@), Err(e) => failed(e) })]
        fn ConvertShortIdToUuid(shortid: u16) -> WinResult<GUID>;
    }
    impl GattDescriptor {
        #[ensures(match result { Ok(v) => bluetooth_uuid(v, shortid@), Err(e) => failed(e) })]
        fn ConvertShortIdToUuid(shortid: u16) -> WinResult<GUID>;
    }
}
