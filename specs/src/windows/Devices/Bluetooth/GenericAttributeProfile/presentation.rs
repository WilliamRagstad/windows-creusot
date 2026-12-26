//! Immutable GATT presentation fields. The wire exponent is a signed byte.
use crate::winrt_error::failed;
use creusot_std::prelude::*;
use windows::{
    Devices::Bluetooth::GenericAttributeProfile::GattPresentationFormat, core::Result as WinResult,
};

#[logic(opaque)]
pub fn fields(_format: GattPresentationFormat) -> (u8, i32, u16, u8, u16) {
    dead
}

extern_spec! {
    impl GattPresentationFormat {
        #[ensures(match result {
            Ok(v) => fields(v).0 == formattype && fields(v).2 == unit &&
                fields(v).3 == namespaceid && fields(v).4 == description &&
                (-128 <= exponent@ && exponent@ <= 127 ==> fields(v).1 == exponent),
            Err(e) => failed(e),
        })]
        fn FromParts(formattype: u8, exponent: i32, unit: u16, namespaceid: u8, description: u16) -> WinResult<Self>;

        #[ensures(match result { Ok(v) => v == fields(*self).0, Err(e) => failed(e) })]
        fn FormatType(&self) -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v == fields(*self).1, Err(e) => failed(e) })]
        fn Exponent(&self) -> WinResult<i32>;

        #[ensures(match result { Ok(v) => v == fields(*self).2, Err(e) => failed(e) })]
        fn Unit(&self) -> WinResult<u16>;

        #[ensures(match result { Ok(v) => v == fields(*self).3, Err(e) => failed(e) })]
        fn Namespace(&self) -> WinResult<u8>;

        #[ensures(match result { Ok(v) => v == fields(*self).4, Err(e) => failed(e) })]
        fn Description(&self) -> WinResult<u16>;
    }
}
