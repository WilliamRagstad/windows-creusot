use windows::{
    Data::Json::{IJsonValue, JsonError, JsonErrorStatus},
    Foundation::GuidHelper,
    UI::ColorHelper,
    core::Interface,
};

// The evidence key is taken from the very invocation we make. A scenario
// also checks independent witnesses below such as the object just created,
// the expected payload and its state as read through another alias.
macro_rules! call {
    // The projected interface binding converts an ABI null on S_OK to
    // Err(Error::empty()). CreateEmpty uses this representation on Windows.
    (PropertyValue::CreateEmpty()) => {{
        let response = PropertyValue::CreateEmpty();
        if let Err(ref error) = response {
            assert_eq!(error.code().0, 0, "PropertyValue::CreateEmpty");
        }
        observed("PropertyValue::CreateEmpty");
        response
    }};
    ($owner:ident::$method:ident($($arg:expr),* $(,)?)) => {{
        let response = $owner::$method($($arg),*);
        if let Err(ref error) = response {
            eprintln!("WinRT {}::{} at generated line {} returned 0x{:08X}",
                      stringify!($owner), stringify!($method), line!(), error.code().0 as u32);
            assert!(error.code().0 < 0, "{}::{} returned a non-failure error: {error:?}",
                    stringify!($owner), stringify!($method));
        }
        observed(concat!(stringify!($owner), "::", stringify!($method)));
        response
    }};
}

fn scalar_scenarios() -> Result<()> {
    let zero = GUID::from_u128(0);
    let bits = GUID::from_u128(0x00010203_0405_0607_0809_0a0b0c0d0e0f);
    assert_eq!(call!(GuidHelper::Empty())?, zero);
    let fresh = call!(GuidHelper::CreateNewGuid())?;
    assert_ne!(fresh, zero);
    assert_ne!(call!(GuidHelper::CreateNewGuid())?, fresh);
    for item in [zero, bits, GUID::from_u128(u128::MAX)] {
        assert!(call!(GuidHelper::Equals(item, item))?);
        for b in 0..128 {
            let other = GUID::from_u128(item.to_u128() ^ (1u128 << b));
            assert!(!call!(GuidHelper::Equals(item, other))?);
        }
    }
    for i in 0..=u8::MAX {
        let argb = (i, !i, i.rotate_left(1), i.wrapping_add(17));
        let c = call!(ColorHelper::FromArgb(argb.0, argb.1, argb.2, argb.3))?;
        assert_eq!((c.A, c.R, c.G, c.B), argb);
    }
    for cap in [1, 257, 4096] {
        let a = call!(Buffer::Create(cap))?;
        let b = a.clone();
        assert_eq!(call!(Buffer::Capacity(&b))?, cap);
        assert_eq!(call!(Buffer::Length(&b))?, 0);
        for length in [cap / 2, cap, 0] {
            call!(Buffer::SetLength(&a, length))?;
            assert_eq!(call!(Buffer::Length(&b))?, length);
            assert!(call!(Buffer::SetLength(&b, cap + 1)).is_err());
            assert_eq!(call!(Buffer::Capacity(&a))?, cap);
        }
    }
    for (cat, sub) in [(0, 0), (3, 1), (15, 2), (81, 4)] {
        let a = call!(BluetoothLEAppearance::FromParts(cat, sub))?;
        let raw = call!(BluetoothLEAppearance::RawValue(&a))?;
        assert_eq!(raw, (cat << 6) | sub);
        let b = call!(BluetoothLEAppearance::FromRawValue(raw))?;
        assert_eq!(call!(BluetoothLEAppearance::Category(&b))?, cat);
        assert_eq!(call!(BluetoothLEAppearance::SubCategory(&b))?, sub);
        assert_eq!(call!(BluetoothLEAppearance::RawValue(&b))?, raw);
    }
    let g = call!(GattPresentationFormat::FromParts(6, -2, 0x2700, 1, 0))?;
    assert_eq!(call!(GattPresentationFormat::FormatType(&g))?, 6);
    assert_eq!(call!(GattPresentationFormat::Exponent(&g))?, -2);
    assert_eq!(call!(GattPresentationFormat::Unit(&g))?, 0x2700);
    assert_eq!(call!(GattPresentationFormat::Namespace(&g))?, 1);
    assert_eq!(call!(GattPresentationFormat::Description(&g))?, 0);
    for host in ["Example.COM", "localhost", "127.0.0.1"] {
        let name = HSTRING::from(host);
        let object = call!(HostName::CreateHostName(&name))?;
        assert_eq!(call!(HostName::RawName(&object))?, name);
        assert_eq!(call!(HostName::Compare(&name, &name))?, 0);
        use windows::Networking::HostNameType;
        let kind = if host == "127.0.0.1" {
            HostNameType::Ipv4
        } else {
            HostNameType::DomainName
        };
        assert_eq!(call!(HostName::Type(&object))?, kind);
        assert!(call!(HostName::IsEqual(&object, &object))?);
        assert!(!call!(HostName::CanonicalName(&object))?.is_empty());
        assert!(!call!(HostName::DisplayName(&object))?.is_empty());
        assert!(!call!(HostName::ToString(&object))?.is_empty());
    }
    for (method, expected) in [
        (call!(HttpMethod::Delete())?, "DELETE"),
        (call!(HttpMethod::Get())?, "GET"),
        (call!(HttpMethod::Head())?, "HEAD"),
        (call!(HttpMethod::Options())?, "OPTIONS"),
        (call!(HttpMethod::Patch())?, "PATCH"),
        (call!(HttpMethod::Post())?, "POST"),
        (call!(HttpMethod::Put())?, "PUT"),
    ] {
        assert_eq!(call!(HttpMethod::Method(&method))?, HSTRING::from(expected));
    }
    let custom = HSTRING::from("PROPFIND");
    let method = call!(HttpMethod::Create(&custom))?;
    assert_eq!(call!(HttpMethod::Method(&method))?, custom);
    assert_eq!(call!(HttpMethod::ToString(&method))?, custom);
    Ok(())
}

fn inspect_literal(v: &JsonValue, literal: &str, tag: JsonValueType) -> Result<()> {
    assert_eq!(call!(JsonValue::ValueType(v))?, tag);
    let encoded = call!(JsonValue::Stringify(v))?;
    assert!(!encoded.is_empty());
    let iface: IJsonValue = v.cast()?;
    assert_eq!(call!(IJsonValue::ValueType(&iface))?, tag);
    assert_eq!(call!(IJsonValue::Stringify(&iface))?, encoded);
    match tag {
        JsonValueType::Boolean => {
            assert_eq!(call!(JsonValue::GetBoolean(v))?, literal == "true");
            assert_eq!(call!(IJsonValue::GetBoolean(&iface))?, literal == "true");
            assert_eq!(encoded, HSTRING::from(literal));
        }
        JsonValueType::Null => assert_eq!(encoded, HSTRING::from("null")),
        JsonValueType::String => {
            assert!(call!(JsonValue::GetString(v))?.is_empty());
            assert!(call!(IJsonValue::GetString(&iface))?.is_empty());
        }
        JsonValueType::Number => {
            assert_eq!(call!(JsonValue::GetNumber(v))?, 0.);
            assert_eq!(call!(IJsonValue::GetNumber(&iface))?, 0.);
        }
        JsonValueType::Array => {
            let a = call!(JsonValue::GetArray(v))?;
            assert_eq!(call!(JsonArray::ValueType(&a))?, tag);
            let via = call!(IJsonValue::GetArray(&iface))?;
            assert_eq!(call!(JsonArray::Size(&via))?, 0);
        }
        JsonValueType::Object => {
            let o = call!(JsonValue::GetObject(v))?;
            assert_eq!(call!(JsonObject::ValueType(&o))?, tag);
            let via = call!(IJsonValue::GetObject(&iface))?;
            assert_eq!(call!(JsonObject::Size(&via))?, 0);
        }
        _ => panic!("unexpected JSON tag {tag:?}"),
    }
    Ok(())
}

fn json_scenarios() -> Result<()> {
    for s in ["", "Å\u{0}X", "line\n\u{1f980}"] {
        let input = HSTRING::from(s);
        let value = call!(JsonValue::CreateStringValue(&input))?;
        assert_eq!(call!(JsonValue::ValueType(&value))?, JsonValueType::String);
        assert_eq!(call!(JsonValue::GetString(&value))?, input);
        assert!(call!(JsonValue::GetBoolean(&value)).is_err());
    }
    for b in [true, false] {
        let value = call!(JsonValue::CreateBooleanValue(b))?;
        inspect_literal(
            &value,
            if b { "true" } else { "false" },
            JsonValueType::Boolean,
        )?;
    }
    let null = call!(JsonValue::CreateNullValue())?;
    inspect_literal(&null, "null", JsonValueType::Null)?;
    let mut out = Some(null);
    for (literal, tag) in [
        ("null", JsonValueType::Null),
        ("false", JsonValueType::Boolean),
        ("true", JsonValueType::Boolean),
        ("[]", JsonValueType::Array),
        ("{}", JsonValueType::Object),
        ("\"\"", JsonValueType::String),
        ("0", JsonValueType::Number),
    ] {
        let input = HSTRING::from(literal);
        assert!(call!(JsonValue::TryParse(&input, &mut out))?);
        inspect_literal(out.as_ref().unwrap(), literal, tag)?;
        let value = call!(JsonValue::Parse(&input))?;
        inspect_literal(&value, literal, tag)?;
        for invalid in ["", "]", "}", "[", "{"] {
            // A failed parse may still write a COM object. Do not inspect it.
            assert!(!call!(JsonValue::TryParse(
                &HSTRING::from(invalid),
                &mut out
            ))?);
        }
    }
    let invalid = call!(JsonValue::Parse(&HSTRING::from("]"))).unwrap_err();
    assert_eq!(
        call!(JsonError::GetJsonStatus(invalid.code().0))?,
        JsonErrorStatus::InvalidJsonString
    );
    let mut array = Some(call!(JsonArray::Parse(&HSTRING::from("[]")))?);
    let mut object = Some(call!(JsonObject::Parse(&HSTRING::from("{}")))?);
    for invalid in ["", "]", "}", "[", "{", "{}"] {
        assert!(!call!(JsonArray::TryParse(
            &HSTRING::from(invalid),
            &mut array
        ))?);
        assert!(call!(JsonArray::TryParse(
            &HSTRING::from("[]"),
            &mut array
        ))?);
        assert_eq!(
            call!(JsonArray::ValueType(array.as_ref().unwrap()))?,
            JsonValueType::Array
        );
    }
    for invalid in ["", "]", "}", "[", "{", "[]"] {
        assert!(!call!(JsonObject::TryParse(
            &HSTRING::from(invalid),
            &mut object
        ))?);
        assert!(call!(JsonObject::TryParse(
            &HSTRING::from("{}"),
            &mut object
        ))?);
        assert_eq!(
            call!(JsonObject::ValueType(object.as_ref().unwrap()))?,
            JsonValueType::Object
        );
    }
    Ok(())
}

// Exercise every additional Windows.Data.Json projection on local objects.
// Accessors for the wrong tag must fail with a failing HRESULT.
fn collection_scenarios() -> Result<()> {
    let n = call!(JsonValue::CreateNumberValue(42.0))?;
    assert_eq!(call!(JsonValue::GetNumber(&n))?, 42.0);
    let as_text = call!(JsonValue::ToString(&n))?;
    assert_eq!(JsonValue::Parse(&as_text)?.GetNumber()?, 42.0);
    let input = HSTRING::from(r#"[{}, [], "x", 42, true]"#);
    let mixed = call!(JsonArray::Parse(&input))?;
    assert_eq!(call!(JsonArray::GetObjectAt(&mixed, 0))?.Size()?, 0);
    assert_eq!(call!(JsonArray::GetArrayAt(&mixed, 1))?.Size()?, 0);
    assert_eq!(
        call!(JsonArray::GetStringAt(&mixed, 2))?,
        HSTRING::from("x")
    );
    assert_eq!(call!(JsonArray::GetNumberAt(&mixed, 3))?, 42.0);
    assert!(call!(JsonArray::GetBooleanAt(&mixed, 4))?);
    assert!(call!(JsonArray::GetAt(&mixed, 5)).is_err());
    assert_eq!(call!(JsonArray::GetArray(&mixed))?.Size()?, 5);
    assert!(call!(JsonArray::GetObject(&mixed)).is_err());
    assert!(call!(JsonArray::GetString(&mixed)).is_err());
    assert!(call!(JsonArray::GetNumber(&mixed)).is_err());
    assert!(call!(JsonArray::GetBoolean(&mixed)).is_err());
    for start in [0, 3, 4] {
        // Keep the entire requested range inside the source array.
        let mut items = vec![None; (5 - start).min(3) as usize];
        let count = call!(JsonArray::GetMany(&mixed, start, &mut items))?;
        assert!(count as usize <= items.len());
        assert_eq!(count, (5 - start).min(3));
        for offset in 0..count {
            let item = items[offset as usize].as_ref().unwrap();
            assert_eq!(item.Stringify()?, mixed.GetAt(start + offset)?.Stringify()?);
        }
    }

    let array = call!(JsonArray::new())?;
    assert_eq!(call!(JsonArray::Stringify(&array))?, HSTRING::from("[]"));
    assert_eq!(call!(JsonArray::ToString(&array))?, HSTRING::from("[]"));
    let number: IJsonValue = n.cast()?;
    call!(JsonArray::Append(&array, &number))?;
    assert!(call!(JsonArray::First(&array))?.HasCurrent()?);
    assert_eq!(call!(JsonArray::GetView(&array))?.Size()?, 1);
    let element = call!(JsonArray::GetAt(&array, 0))?;
    assert_eq!(element.GetNumber()?, 42.0);
    let mut pos = u32::MAX;
    assert!(call!(JsonArray::IndexOf(&array, &element, &mut pos))?);
    assert_eq!(pos, 0);
    let flag = mixed.GetAt(4)?;
    call!(JsonArray::SetAt(&array, 0, &flag))?;
    assert!(array.GetBooleanAt(0)?);
    call!(JsonArray::InsertAt(&array, 0, &number))?;
    assert_eq!(array.GetNumberAt(0)?, 42.0);
    call!(JsonArray::RemoveAt(&array, 0))?;
    assert!(array.GetBooleanAt(0)?);
    call!(JsonArray::RemoveAtEnd(&array))?;
    assert_eq!(array.Size()?, 0);
    call!(JsonArray::ReplaceAll(&array, &[Some(flag), Some(number)]))?;
    assert_eq!(array.Size()?, 2);
    assert!(array.GetBooleanAt(0)?);
    assert_eq!(array.GetNumberAt(1)?, 42.0);
    call!(JsonArray::Clear(&array))?;
    assert_eq!(array.Size()?, 0);

    let input = HSTRING::from(r#"{"s":"x","n":42,"t":true,"a":[],"o":{}}"#);
    let obj = call!(JsonObject::Parse(&input))?;
    assert!(call!(JsonObject::First(&obj))?.HasCurrent()?);
    assert_eq!(call!(JsonObject::GetObject(&obj))?.Size()?, 5);
    assert!(call!(JsonObject::GetArray(&obj)).is_err());
    assert!(call!(JsonObject::GetString(&obj)).is_err());
    assert!(call!(JsonObject::GetNumber(&obj)).is_err());
    assert!(call!(JsonObject::GetBoolean(&obj)).is_err());
    let [s, k, t, a, o, missing] = ["s", "n", "t", "a", "o", "missing"].map(HSTRING::from);
    assert_eq!(
        call!(JsonObject::GetNamedValue(&obj, &k))?.GetNumber()?,
        42.0
    );
    assert_eq!(call!(JsonObject::GetNamedObject(&obj, &o))?.Size()?, 0);
    assert_eq!(call!(JsonObject::GetNamedArray(&obj, &a))?.Size()?, 0);
    assert_eq!(
        call!(JsonObject::GetNamedString(&obj, &s))?,
        HSTRING::from("x")
    );
    assert_eq!(call!(JsonObject::GetNamedNumber(&obj, &k))?, 42.0);
    assert!(call!(JsonObject::GetNamedBoolean(&obj, &t))?);
    assert!(call!(JsonObject::GetNamedValue(&obj, &missing)).is_err());
    assert_eq!(
        call!(JsonObject::GetNamedValueOrDefault(&obj, &missing, &n))?.GetNumber()?,
        42.0
    );
    assert_eq!(
        call!(JsonObject::GetNamedObjectOrDefault(&obj, &missing, &obj))?.Size()?,
        5
    );
    assert_eq!(
        call!(JsonObject::GetNamedArrayOrDefault(&obj, &missing, &mixed))?.Size()?,
        5
    );
    assert_eq!(
        call!(JsonObject::GetNamedStringOrDefault(&obj, &missing, &s))?,
        s
    );
    assert_eq!(
        call!(JsonObject::GetNamedNumberOrDefault(&obj, &missing, -1.0))?,
        -1.0
    );
    assert!(call!(JsonObject::GetNamedBooleanOrDefault(
        &obj, &missing, true
    ))?);

    let edit = call!(JsonObject::new())?;
    assert_eq!(call!(JsonObject::Stringify(&edit))?, HSTRING::from("{}"));
    assert_eq!(call!(JsonObject::ToString(&edit))?, HSTRING::from("{}"));
    call!(JsonObject::SetNamedValue(&edit, &k, &n))?;
    assert!(call!(JsonObject::HasKey(&edit, &k))?);
    assert_eq!(call!(JsonObject::Lookup(&edit, &k))?.GetNumber()?, 42.0);
    assert_eq!(call!(JsonObject::GetView(&edit))?.Size()?, 1);
    assert!(!call!(JsonObject::Insert(&edit, &s, &n))?);
    assert!(call!(JsonObject::Insert(&edit, &s, &n))?);
    call!(JsonObject::Remove(&edit, &s))?;
    assert!(!edit.HasKey(&s)?);
    call!(JsonObject::Clear(&edit))?;
    assert_eq!(edit.Size()?, 0);
    Ok(())
}
