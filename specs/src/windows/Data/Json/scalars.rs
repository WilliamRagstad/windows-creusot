//! Stable JSON tags and scalar values on concrete Windows.Data.Json classes.
//! Mutable array and object contents are deliberately excluded.
use crate::{winrt_error::failed, winrt_string::units};
use creusot_std::prelude::*;
use windows::{
    Data::Json::{JsonArray, JsonObject, JsonValue, JsonValueType},
    core::{HSTRING, Result as WinResult},
};

#[logic(opaque)]
pub fn kind(_v: JsonValue) -> JsonValueType {
    dead
}

#[logic(opaque)]
pub fn boolean(_v: JsonValue) -> bool {
    dead
}

#[logic(opaque)]
pub fn text(_v: JsonValue) -> Seq<u16> {
    dead
}

#[logic(open)]
pub fn valid_tag(tag: JsonValueType) -> bool {
    pearlite! { 0 <= tag.0@ && tag.0@ <= 5 }
}

/// Small positive and negative witnesses for the Boolean returned by TryParse.
/// No output slot is readable as a parsed value solely because it contains Some.
#[logic(open)]
pub fn simple_literal(s: Seq<u16>) -> bool {
    pearlite! {
        s == seq![110u16, 117u16, 108u16, 108u16] ||
        s == seq![116u16, 114u16, 117u16, 101u16] ||
        s == seq![102u16, 97u16, 108u16, 115u16, 101u16] ||
        s == seq![34u16, 34u16] || s == seq![91u16, 93u16] ||
        s == seq![123u16, 125u16] || s == seq![48u16]
    }
}

#[logic(open)]
pub fn malformed(s: Seq<u16>) -> bool {
    pearlite! {
        s.len() == 0 || s == seq![93u16] || s == seq![125u16]
        || s == seq![91u16] || s == seq![123u16]
    }
}

/// Selected complete JSON literals. Other inputs have only a tag bound.
#[logic(open)]
pub fn parsed(s: Seq<u16>, value: JsonValue) -> bool {
    pearlite! {
        valid_tag(kind(value)) && s.len() > 0 &&
        (s == seq![110u16, 117u16, 108u16, 108u16] ==> kind(value) == JsonValueType::Null) &&
        (s == seq![116u16, 114u16, 117u16, 101u16] ==> kind(value) == JsonValueType::Boolean && boolean(value)) &&
        (s == seq![102u16, 97u16, 108u16, 115u16, 101u16] ==> kind(value) == JsonValueType::Boolean && !boolean(value)) &&
        (s == seq![34u16, 34u16] ==> kind(value) == JsonValueType::String && text(value).len() == 0) &&
        (s == seq![91u16, 93u16] ==> kind(value) == JsonValueType::Array) &&
        (s == seq![123u16, 125u16] ==> kind(value) == JsonValueType::Object) &&
        (s == seq![48u16] ==> kind(value) == JsonValueType::Number)
    }
}

#[logic(open)]
pub fn serialized(v: JsonValue, s: Seq<u16>) -> bool {
    pearlite! {
        s.len() > 0 &&
        (kind(v) == JsonValueType::Null ==> s == seq![110u16, 117u16, 108u16, 108u16]) &&
        (kind(v) == JsonValueType::Boolean ==>
            s == if boolean(v) { seq![116u16, 114u16, 117u16, 101u16] } else { seq![102u16, 97u16, 108u16, 115u16, 101u16] })
    }
}

extern_spec! {
    impl JsonValue {
        #[ensures(match result { Ok(t) => valid_tag(t) && t == kind(*self), Err(e) => failed(e) })]
        fn ValueType(&self) -> WinResult<JsonValueType>;

        #[ensures(match result { Ok(v) => kind(v) == JsonValueType::Null, Err(e) => failed(e) })]
        fn CreateNullValue() -> WinResult<Self>;

        #[ensures(match result {
            Ok(v) => kind(v) == JsonValueType::Boolean && boolean(v) == input,
            Err(e) => failed(e),
        })]
        fn CreateBooleanValue(input: bool) -> WinResult<Self>;

        #[ensures(match result {
            Ok(v) => kind(v) == JsonValueType::String && text(v) == units(*input),
            Err(e) => failed(e),
        })]
        fn CreateStringValue(input: &HSTRING) -> WinResult<Self>;

        #[ensures(match result {
            Ok(value) => kind(*self) == JsonValueType::Boolean && value == boolean(*self),
            Err(e) => failed(e),
        })]
        fn GetBoolean(&self) -> WinResult<bool>;

        #[ensures(match result {
            Ok(s) => kind(*self) == JsonValueType::String && units(s) == text(*self),
            Err(e) => failed(e),
        })]
        fn GetString(&self) -> WinResult<HSTRING>;

        #[ensures(match result { Ok(_) => kind(*self) == JsonValueType::Array, Err(e) => failed(e) })]
        fn GetArray(&self) -> WinResult<JsonArray>;

        #[ensures(match result { Ok(_) => kind(*self) == JsonValueType::Object, Err(e) => failed(e) })]
        fn GetObject(&self) -> WinResult<JsonObject>;

        #[ensures(match result { Ok(v) => parsed(units(*input), v), Err(e) => failed(e) })]
        fn Parse(input: &HSTRING) -> WinResult<Self>;

        #[ensures(match result {
            Ok(true) => !malformed(units(*input)) && match ^out {
                Some(v) => parsed(units(*input), v),
                None => false,
            },
            Ok(false) => !simple_literal(units(*input)),
            Err(e) => failed(e),
        })]
        fn TryParse(input: &HSTRING, out: &mut Option<Self>) -> WinResult<bool>;

        #[ensures(match result { Ok(s) => serialized(*self, units(s)), Err(e) => failed(e) })]
        fn Stringify(&self) -> WinResult<HSTRING>;
    }
    impl JsonArray {
        #[ensures(match result { Ok(t) => t == JsonValueType::Array, Err(e) => failed(e) })]
        fn ValueType(&self) -> WinResult<JsonValueType>;

        #[ensures(match result {
            Ok(true) => units(*input).len() >= 2 && units(*input) != seq![123u16, 125u16]
                && match ^out { Some(_) => true, None => false },
            Ok(false) => units(*input) != seq![91u16, 93u16],
            Err(e) => failed(e),
        })]
        fn TryParse(input: &HSTRING, out: &mut Option<Self>) -> WinResult<bool>;

        #[ensures(match result { Ok(_) => units(*input).len() >= 2, Err(e) => failed(e) })]
        fn Parse(input: &HSTRING) -> WinResult<Self>;
    }
    impl JsonObject {
        #[ensures(match result { Ok(t) => t == JsonValueType::Object, Err(e) => failed(e) })]
        fn ValueType(&self) -> WinResult<JsonValueType>;

        #[ensures(match result {
            Ok(true) => units(*input).len() >= 2 && units(*input) != seq![91u16, 93u16]
                && match ^out { Some(_) => true, None => false },
            Ok(false) => units(*input) != seq![123u16, 125u16],
            Err(e) => failed(e),
        })]
        fn TryParse(input: &HSTRING, out: &mut Option<Self>) -> WinResult<bool>;

        #[ensures(match result { Ok(_) => units(*input).len() >= 2, Err(e) => failed(e) })]
        fn Parse(input: &HSTRING) -> WinResult<Self>;
    }
}
