//! An ordinary build erases extern_spec!, so test every generated expression
//! separately using the Pearlite grammar. This is a syntax check, not a proof.
#[test]
fn generated_contract_parses() {
    let source = include_str!("../src/lib.rs");
    let mut count = 0;
    for line in source.lines().map(str::trim) {
        if let Some(rest) = line
            .strip_prefix("#[requires(")
            .or_else(|| line.strip_prefix("#[ensures("))
        {
            let term = rest.strip_suffix(")]").expect("one clause per line");
            syn::parse_str::<pearlite_syn::Term>(term).unwrap_or_else(|e| panic!("{term}: {e}"));
            count += 1;
        }
    }
    assert_eq!(
        count, 8,
        "update the reviewed clause count when the schema changes"
    );
}

// Also check the target path and type after dependency or feature changes.
#[cfg(windows)]
const _: unsafe fn(
    u32,
    windows::Win32::Globalization::MULTI_BYTE_TO_WIDE_CHAR_FLAGS,
    &[u8],
    Option<&mut [u16]>,
) -> i32 = windows::Win32::Globalization::MultiByteToWideChar;
