//! Bound searches to the initialized storage before decoding either spelling.
pub fn narrow(bytes: &[u8]) -> &str {
    let n = bytes.iter().position(|&b| b == 0).expect("missing NUL");
    assert!(n > 0 && bytes[..n].is_ascii());
    std::str::from_utf8(&bytes[..n]).unwrap()
}

pub fn wide(units: &[u16]) -> String {
    let n = units
        .iter()
        .position(|&u| u == 0)
        .expect("missing wide NUL");
    assert!(n > 0);
    String::from_utf16(&units[..n]).unwrap()
}

pub fn spelling(a: &[u8], w: &[u16]) -> String {
    let decoded = wide(w);
    assert_eq!(narrow(a), decoded);
    decoded
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_spelling() {
        assert_eq!(spelling(b"::1\0?", &[58, 58, 49, 0, 0xffff]), "::1");
        assert_eq!(
            spelling(b"0.0.0.0\0", &[48, 46, 48, 46, 48, 46, 48, 0]),
            "0.0.0.0"
        );
    }

    #[test]
    #[should_panic(expected = "missing NUL")]
    fn reject_unterminated_buffer() {
        narrow(b"1234");
    }

    #[test]
    #[should_panic(expected = "missing wide NUL")]
    fn reject_unterminated_wide_buffer() {
        wide(&[58, 58, 49]);
    }

    #[test]
    #[should_panic]
    fn reject_mismatched_spellings() {
        spelling(b"::1\0", &[58, 58, 50, 0]);
    }
}
