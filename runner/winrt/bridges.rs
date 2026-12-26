// Exercise the defining items, including all three distinct From impls.
// Report only calls that actually ran. A later failed assertion invalidates
// the whole report, including traces from earlier calls.
macro_rules! bridge {
    ($owner:ident::$operation:ident, $expression:expr) => {{
        let value = $expression;
        observed(concat!(stringify!($owner), "::", stringify!($operation)));
        value
    }};
}

fn bridges(expected_empty: i32) {
    let empty = bridge!(Error::empty, Error::empty());
    assert_eq!(
        bridge!(Error::code, empty.code()).0,
        expected_empty,
        "empty HRESULT mismatch"
    );
    for hr in [0, 1, -1, i32::MIN, i32::MAX, 0x535f4f4b] {
        let expected = if hr == 0x535f4f4b { 0 } else { hr };
        let error = bridge!(Error::from_hresult, Error::from_hresult(HRESULT(hr)));
        let copy = bridge!(Error::clone, error.clone());
        assert_eq!(bridge!(Error::code, copy.code()).0, expected);
        let converted = bridge!(Error::from, Error::from(HRESULT(hr)));
        let code = bridge!(HRESULT::from_error, HRESULT::from(converted));
        assert_eq!(code.0, expected);
    }
    let empty = bridge!(HSTRING::new, HSTRING::new());
    let default = bridge!(HSTRING::default, HSTRING::default());
    assert!(empty.is_empty());
    assert_eq!(empty, default);
    let samples: &[&[u16]] = &[&[], &[0], &[65, 0, 66], &[0xd800], &[0xd83c, 0xdf26]];
    for x in samples {
        let value = bridge!(HSTRING::from_wide, HSTRING::from_wide(x));
        let copy = bridge!(HSTRING::clone, value.clone());
        drop(value);
        let units: &[u16] = bridge!(HSTRING::deref, core::ops::Deref::deref(&copy));
        assert_eq!(units, *x);
    }
    for input in ["", "A", "A\u{0}B", "Å", "漢字", "\u{1f980}"] {
        let expected = input.encode_utf16().collect::<Vec<_>>();
        let borrowed = bridge!(HSTRING::from_str, HSTRING::from(input));
        let owned = bridge!(HSTRING::from_string, HSTRING::from(input.to_owned()));
        let by_ref = bridge!(HSTRING::from_ref_string, HSTRING::from(&input.to_owned()));
        for value in [borrowed, owned, by_ref] {
            assert_eq!(&*value, &*expected);
        }
    }
}
