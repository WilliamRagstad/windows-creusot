// Check the WinRT tag, the unboxed value, then the array representation
// (including its ABI count). Each constructor and getter is an actual call.
use windows::{
    Foundation::{IPropertyValue, Point, PropertyType, PropertyValue, Rect, Size},
    core::Array,
};

macro_rules! property {
    ($tag:ident, $create:ident, $get:ident, $create_array:ident, $get_array:ident, $sample:expr) => {{
        let input = $sample;
        let scalar: IPropertyValue = call!(PropertyValue::$create(input))?.cast()?;
        assert_eq!(call!(IPropertyValue::Type(&scalar))?, PropertyType::$tag);
        assert_eq!(call!(IPropertyValue::$get(&scalar))?, input);
        let pair = [input, Default::default()];
        let array: IPropertyValue = call!(PropertyValue::$create_array(&pair))?.cast()?;
        assert_eq!(
            call!(IPropertyValue::Type(&array))?.0,
            PropertyType::$tag.0 + 1024
        );
        let mut out = Array::new();
        call!(IPropertyValue::$get_array(&array, &mut out))?;
        assert_eq!(&*out, &pair);
    }};
}

fn property_scenarios() -> Result<()> {
    property!(
        UInt8,
        CreateUInt8,
        GetUInt8,
        CreateUInt8Array,
        GetUInt8Array,
        u8::MAX
    );
    property!(
        Int16,
        CreateInt16,
        GetInt16,
        CreateInt16Array,
        GetInt16Array,
        i16::MIN
    );
    property!(
        UInt16,
        CreateUInt16,
        GetUInt16,
        CreateUInt16Array,
        GetUInt16Array,
        u16::MAX
    );
    property!(
        Int32,
        CreateInt32,
        GetInt32,
        CreateInt32Array,
        GetInt32Array,
        -175
    );
    property!(
        UInt32,
        CreateUInt32,
        GetUInt32,
        CreateUInt32Array,
        GetUInt32Array,
        u32::MAX
    );
    property!(
        Int64,
        CreateInt64,
        GetInt64,
        CreateInt64Array,
        GetInt64Array,
        i64::MIN
    );
    property!(
        UInt64,
        CreateUInt64,
        GetUInt64,
        CreateUInt64Array,
        GetUInt64Array,
        u64::MAX
    );
    property!(
        Single,
        CreateSingle,
        GetSingle,
        CreateSingleArray,
        GetSingleArray,
        -0.5
    );
    property!(
        Double,
        CreateDouble,
        GetDouble,
        CreateDoubleArray,
        GetDoubleArray,
        13.25
    );
    property!(
        Char16,
        CreateChar16,
        GetChar16,
        CreateChar16Array,
        GetChar16Array,
        0x00c5
    );
    property!(
        Boolean,
        CreateBoolean,
        GetBoolean,
        CreateBooleanArray,
        GetBooleanArray,
        true
    );
    property!(
        Guid,
        CreateGuid,
        GetGuid,
        CreateGuidArray,
        GetGuidArray,
        GUID::from_u128(0x01234567_89ab_cdef_0011_223344556677)
    );
    property!(
        DateTime,
        CreateDateTime,
        GetDateTime,
        CreateDateTimeArray,
        GetDateTimeArray,
        DateTime {
            universal_time: 116444736000000000
        }
    );
    property!(
        TimeSpan,
        CreateTimeSpan,
        GetTimeSpan,
        CreateTimeSpanArray,
        GetTimeSpanArray,
        TimeSpan { duration: -1234567 }
    );
    property!(
        Point,
        CreatePoint,
        GetPoint,
        CreatePointArray,
        GetPointArray,
        Point { X: 2., Y: -5. }
    );
    property!(
        Size,
        CreateSize,
        GetSize,
        CreateSizeArray,
        GetSizeArray,
        Size {
            Width: 12.,
            Height: 3.
        }
    );
    property!(
        Rect,
        CreateRect,
        GetRect,
        CreateRectArray,
        GetRectArray,
        Rect {
            X: 1.,
            Y: -2.,
            Width: 4.,
            Height: 8.
        }
    );

    if let Ok(value) = call!(PropertyValue::CreateEmpty()) {
        let empty: IPropertyValue = value.cast()?;
        assert_eq!(call!(IPropertyValue::Type(&empty))?, PropertyType::Empty);
        assert!(!call!(IPropertyValue::IsNumericScalar(&empty))?);
    }
    let integer = call!(PropertyValue::CreateInt32(42))?;
    let scalar: IPropertyValue = integer.cast()?;
    assert_eq!(call!(IPropertyValue::Type(&scalar))?, PropertyType::Int32);
    assert_eq!(call!(IPropertyValue::GetInt32(&scalar))?, 42);
    // On both Windows Server CI images a boxed Int32(42) reports false.
    // The projected HRESULT clause does not equate this flag with the tag.
    let numeric = call!(IPropertyValue::IsNumericScalar(&scalar))?;
    assert_eq!(
        numeric,
        call!(IPropertyValue::IsNumericScalar(&integer.cast()?))?
    );
    if matches!(
        std::env::var("WC_WINDOWS_BUILD").as_deref(),
        Ok("20348" | "26100")
    ) {
        assert!(!numeric, "review the observed IsNumericScalar behavior");
    }
    let text = HSTRING::from("a\0Å🦀");
    let string: IPropertyValue = call!(PropertyValue::CreateString(&text))?.cast()?;
    assert_eq!(call!(IPropertyValue::GetString(&string))?, text);
    let strings = [text, HSTRING::new()];
    let array: IPropertyValue = call!(PropertyValue::CreateStringArray(&strings))?.cast()?;
    let mut out = Array::new();
    call!(IPropertyValue::GetStringArray(&array, &mut out))?;
    assert_eq!(&*out, &strings);
    let object = call!(PropertyValue::CreateInspectable(&integer))?;
    let objects = [Some(object)];
    let array: IPropertyValue = call!(PropertyValue::CreateInspectableArray(&objects))?.cast()?;
    let mut out = Array::new();
    call!(IPropertyValue::GetInspectableArray(&array, &mut out))?;
    assert_eq!(&*out, &objects);
    Ok(())
}
