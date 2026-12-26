//! Three UTF-16 code units for each named currency identifier.
//! Assumes the Microsoft implementation and conforming factory activation.
//! See docs/winrt-values.md for evidence and Windows conformance checks.
use crate::winrt_error::failed;
use crate::winrt_string::units;
use creusot_std::prelude::*;
use windows::Globalization::CurrencyIdentifiers;
use windows::core::HSTRING;
use windows::core::Result as WinResult;

/// Match all three code units, including the exact length.
#[logic(open)]
pub fn currency_code(value: HSTRING, a: Int, b: Int, c: Int) -> bool {
    pearlite! {
        units(value).len() == 3 && units(value)[0]@ == a &&
        units(value)[1]@ == b && units(value)[2]@ == c
    }
}

extern_spec! {
    impl CurrencyIdentifiers {
        #[ensures(match result { Ok(v) => currency_code(v, 65, 69, 68), Err(e) => failed(e) })]
        fn AED() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 65, 70, 78), Err(e) => failed(e) })]
        fn AFN() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 65, 76, 76), Err(e) => failed(e) })]
        fn ALL() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 65, 77, 68), Err(e) => failed(e) })]
        fn AMD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 65, 78, 71), Err(e) => failed(e) })]
        fn ANG() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 65, 79, 65), Err(e) => failed(e) })]
        fn AOA() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 65, 82, 83), Err(e) => failed(e) })]
        fn ARS() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 65, 85, 68), Err(e) => failed(e) })]
        fn AUD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 65, 87, 71), Err(e) => failed(e) })]
        fn AWG() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 65, 90, 78), Err(e) => failed(e) })]
        fn AZN() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 65, 77), Err(e) => failed(e) })]
        fn BAM() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 66, 68), Err(e) => failed(e) })]
        fn BBD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 68, 84), Err(e) => failed(e) })]
        fn BDT() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 71, 78), Err(e) => failed(e) })]
        fn BGN() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 72, 68), Err(e) => failed(e) })]
        fn BHD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 73, 70), Err(e) => failed(e) })]
        fn BIF() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 77, 68), Err(e) => failed(e) })]
        fn BMD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 78, 68), Err(e) => failed(e) })]
        fn BND() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 79, 66), Err(e) => failed(e) })]
        fn BOB() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 82, 76), Err(e) => failed(e) })]
        fn BRL() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 83, 68), Err(e) => failed(e) })]
        fn BSD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 84, 78), Err(e) => failed(e) })]
        fn BTN() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 87, 80), Err(e) => failed(e) })]
        fn BWP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 89, 82), Err(e) => failed(e) })]
        fn BYR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 90, 68), Err(e) => failed(e) })]
        fn BZD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 67, 65, 68), Err(e) => failed(e) })]
        fn CAD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 67, 68, 70), Err(e) => failed(e) })]
        fn CDF() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 67, 72, 70), Err(e) => failed(e) })]
        fn CHF() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 67, 76, 80), Err(e) => failed(e) })]
        fn CLP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 67, 78, 89), Err(e) => failed(e) })]
        fn CNY() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 67, 79, 80), Err(e) => failed(e) })]
        fn COP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 67, 82, 67), Err(e) => failed(e) })]
        fn CRC() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 67, 85, 80), Err(e) => failed(e) })]
        fn CUP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 67, 86, 69), Err(e) => failed(e) })]
        fn CVE() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 67, 90, 75), Err(e) => failed(e) })]
        fn CZK() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 68, 74, 70), Err(e) => failed(e) })]
        fn DJF() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 68, 75, 75), Err(e) => failed(e) })]
        fn DKK() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 68, 79, 80), Err(e) => failed(e) })]
        fn DOP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 68, 90, 68), Err(e) => failed(e) })]
        fn DZD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 69, 71, 80), Err(e) => failed(e) })]
        fn EGP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 69, 82, 78), Err(e) => failed(e) })]
        fn ERN() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 69, 84, 66), Err(e) => failed(e) })]
        fn ETB() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 69, 85, 82), Err(e) => failed(e) })]
        fn EUR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 70, 74, 68), Err(e) => failed(e) })]
        fn FJD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 70, 75, 80), Err(e) => failed(e) })]
        fn FKP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 71, 66, 80), Err(e) => failed(e) })]
        fn GBP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 71, 69, 76), Err(e) => failed(e) })]
        fn GEL() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 71, 72, 83), Err(e) => failed(e) })]
        fn GHS() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 71, 73, 80), Err(e) => failed(e) })]
        fn GIP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 71, 77, 68), Err(e) => failed(e) })]
        fn GMD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 71, 78, 70), Err(e) => failed(e) })]
        fn GNF() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 71, 84, 81), Err(e) => failed(e) })]
        fn GTQ() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 71, 89, 68), Err(e) => failed(e) })]
        fn GYD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 72, 75, 68), Err(e) => failed(e) })]
        fn HKD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 72, 78, 76), Err(e) => failed(e) })]
        fn HNL() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 72, 82, 75), Err(e) => failed(e) })]
        fn HRK() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 72, 84, 71), Err(e) => failed(e) })]
        fn HTG() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 72, 85, 70), Err(e) => failed(e) })]
        fn HUF() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 73, 68, 82), Err(e) => failed(e) })]
        fn IDR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 73, 76, 83), Err(e) => failed(e) })]
        fn ILS() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 73, 78, 82), Err(e) => failed(e) })]
        fn INR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 73, 81, 68), Err(e) => failed(e) })]
        fn IQD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 73, 82, 82), Err(e) => failed(e) })]
        fn IRR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 73, 83, 75), Err(e) => failed(e) })]
        fn ISK() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 74, 77, 68), Err(e) => failed(e) })]
        fn JMD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 74, 79, 68), Err(e) => failed(e) })]
        fn JOD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 74, 80, 89), Err(e) => failed(e) })]
        fn JPY() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 75, 69, 83), Err(e) => failed(e) })]
        fn KES() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 75, 71, 83), Err(e) => failed(e) })]
        fn KGS() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 75, 72, 82), Err(e) => failed(e) })]
        fn KHR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 75, 77, 70), Err(e) => failed(e) })]
        fn KMF() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 75, 80, 87), Err(e) => failed(e) })]
        fn KPW() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 75, 82, 87), Err(e) => failed(e) })]
        fn KRW() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 75, 87, 68), Err(e) => failed(e) })]
        fn KWD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 75, 89, 68), Err(e) => failed(e) })]
        fn KYD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 75, 90, 84), Err(e) => failed(e) })]
        fn KZT() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 76, 65, 75), Err(e) => failed(e) })]
        fn LAK() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 76, 66, 80), Err(e) => failed(e) })]
        fn LBP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 76, 75, 82), Err(e) => failed(e) })]
        fn LKR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 76, 82, 68), Err(e) => failed(e) })]
        fn LRD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 76, 83, 76), Err(e) => failed(e) })]
        fn LSL() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 76, 84, 76), Err(e) => failed(e) })]
        fn LTL() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 76, 86, 76), Err(e) => failed(e) })]
        fn LVL() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 76, 89, 68), Err(e) => failed(e) })]
        fn LYD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 65, 68), Err(e) => failed(e) })]
        fn MAD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 68, 76), Err(e) => failed(e) })]
        fn MDL() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 71, 65), Err(e) => failed(e) })]
        fn MGA() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 75, 68), Err(e) => failed(e) })]
        fn MKD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 77, 75), Err(e) => failed(e) })]
        fn MMK() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 78, 84), Err(e) => failed(e) })]
        fn MNT() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 79, 80), Err(e) => failed(e) })]
        fn MOP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 82, 79), Err(e) => failed(e) })]
        fn MRO() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 85, 82), Err(e) => failed(e) })]
        fn MUR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 86, 82), Err(e) => failed(e) })]
        fn MVR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 87, 75), Err(e) => failed(e) })]
        fn MWK() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 88, 78), Err(e) => failed(e) })]
        fn MXN() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 89, 82), Err(e) => failed(e) })]
        fn MYR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 90, 78), Err(e) => failed(e) })]
        fn MZN() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 78, 65, 68), Err(e) => failed(e) })]
        fn NAD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 78, 71, 78), Err(e) => failed(e) })]
        fn NGN() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 78, 73, 79), Err(e) => failed(e) })]
        fn NIO() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 78, 79, 75), Err(e) => failed(e) })]
        fn NOK() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 78, 80, 82), Err(e) => failed(e) })]
        fn NPR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 78, 90, 68), Err(e) => failed(e) })]
        fn NZD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 79, 77, 82), Err(e) => failed(e) })]
        fn OMR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 80, 65, 66), Err(e) => failed(e) })]
        fn PAB() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 80, 69, 78), Err(e) => failed(e) })]
        fn PEN() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 80, 71, 75), Err(e) => failed(e) })]
        fn PGK() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 80, 72, 80), Err(e) => failed(e) })]
        fn PHP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 80, 75, 82), Err(e) => failed(e) })]
        fn PKR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 80, 76, 78), Err(e) => failed(e) })]
        fn PLN() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 80, 89, 71), Err(e) => failed(e) })]
        fn PYG() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 81, 65, 82), Err(e) => failed(e) })]
        fn QAR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 82, 79, 78), Err(e) => failed(e) })]
        fn RON() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 82, 83, 68), Err(e) => failed(e) })]
        fn RSD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 82, 85, 66), Err(e) => failed(e) })]
        fn RUB() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 82, 87, 70), Err(e) => failed(e) })]
        fn RWF() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 65, 82), Err(e) => failed(e) })]
        fn SAR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 66, 68), Err(e) => failed(e) })]
        fn SBD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 67, 82), Err(e) => failed(e) })]
        fn SCR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 68, 71), Err(e) => failed(e) })]
        fn SDG() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 69, 75), Err(e) => failed(e) })]
        fn SEK() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 71, 68), Err(e) => failed(e) })]
        fn SGD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 72, 80), Err(e) => failed(e) })]
        fn SHP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 76, 76), Err(e) => failed(e) })]
        fn SLL() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 79, 83), Err(e) => failed(e) })]
        fn SOS() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 82, 68), Err(e) => failed(e) })]
        fn SRD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 84, 68), Err(e) => failed(e) })]
        fn STD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 89, 80), Err(e) => failed(e) })]
        fn SYP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 90, 76), Err(e) => failed(e) })]
        fn SZL() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 84, 72, 66), Err(e) => failed(e) })]
        fn THB() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 84, 74, 83), Err(e) => failed(e) })]
        fn TJS() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 84, 77, 84), Err(e) => failed(e) })]
        fn TMT() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 84, 78, 68), Err(e) => failed(e) })]
        fn TND() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 84, 79, 80), Err(e) => failed(e) })]
        fn TOP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 84, 82, 89), Err(e) => failed(e) })]
        fn TRY() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 84, 84, 68), Err(e) => failed(e) })]
        fn TTD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 84, 87, 68), Err(e) => failed(e) })]
        fn TWD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 84, 90, 83), Err(e) => failed(e) })]
        fn TZS() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 85, 65, 72), Err(e) => failed(e) })]
        fn UAH() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 85, 71, 88), Err(e) => failed(e) })]
        fn UGX() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 85, 83, 68), Err(e) => failed(e) })]
        fn USD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 85, 89, 85), Err(e) => failed(e) })]
        fn UYU() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 85, 90, 83), Err(e) => failed(e) })]
        fn UZS() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 86, 69, 70), Err(e) => failed(e) })]
        fn VEF() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 86, 78, 68), Err(e) => failed(e) })]
        fn VND() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 86, 85, 86), Err(e) => failed(e) })]
        fn VUV() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 87, 83, 84), Err(e) => failed(e) })]
        fn WST() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 88, 65, 70), Err(e) => failed(e) })]
        fn XAF() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 88, 67, 68), Err(e) => failed(e) })]
        fn XCD() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 88, 79, 70), Err(e) => failed(e) })]
        fn XOF() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 88, 80, 70), Err(e) => failed(e) })]
        fn XPF() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 88, 88, 88), Err(e) => failed(e) })]
        fn XXX() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 89, 69, 82), Err(e) => failed(e) })]
        fn YER() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 90, 65, 82), Err(e) => failed(e) })]
        fn ZAR() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 90, 77, 87), Err(e) => failed(e) })]
        fn ZMW() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 90, 87, 76), Err(e) => failed(e) })]
        fn ZWL() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 66, 89, 78), Err(e) => failed(e) })]
        fn BYN() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 77, 82, 85), Err(e) => failed(e) })]
        fn MRU() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 83, 80), Err(e) => failed(e) })]
        fn SSP() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 83, 84, 78), Err(e) => failed(e) })]
        fn STN() -> WinResult<HSTRING>;

        #[ensures(match result { Ok(v) => currency_code(v, 86, 69, 83), Err(e) => failed(e) })]
        fn VES() -> WinResult<HSTRING>;
    }
}
