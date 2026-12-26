//! Linked to the actual windows crate. The driver adds the selected type list.
//! No addresses are followed, released, or passed to the OS.
#![allow(unused_macros, unused_imports, deprecated, clippy::clone_on_copy)]
#![deny(unsafe_code)]
use std::io::{self, Write};

const WORDS: &[u64] = &[
    0,
    1,
    2,
    0x7f,
    0x80,
    0xff,
    0x7fff,
    0x8000,
    0xffff,
    0x7fff_ffff,
    0x8000_0000,
    0xffff_ffff,
    0x5555_5555_5555_5555,
    0xaaaa_aaaa_aaaa_aaaa,
    i64::MAX as u64,
    1 << 63,
    u64::MAX - 1,
    u64::MAX,
];

#[inline(never)]
fn completed(id: &str, method: &str, calls: usize) {
    writeln!(io::stdout().lock(), "{id}::{method} {calls}").unwrap();
}

#[inline(never)]
fn check_clone<T: Clone + PartialEq>(v: &T, id: &str) {
    let cloned = std::hint::black_box(v).clone();
    assert!(cloned == *v, "{id}::clone changed its value");
}

macro_rules! word {
    ($id:literal, $t:path, $zero:expr, $new:expr $(, $sentinel:expr)?) => {{
        use $t as T;
        let zero = <T as Default>::default();
        assert!(zero.0 == $zero, "{}::default", $id);
        completed($id, "default", 1);
        for &bits in WORDS {
            let item = T(($new)(bits));
            check_clone(&item, $id);
            $(
                let actual = item.is_invalid();
                assert_eq!(actual, ($sentinel)(item), "{}::is_invalid({bits:#x})", $id);
            )?
        }
        completed($id, "clone", WORDS.len());
        $(
            let _ = stringify!($sentinel);
            completed($id, "is_invalid", WORDS.len());
        )?
    }};
}

macro_rules! record {
    ($id:literal, $t:path $(, $field:ident)?) => {{
        let mut v = <$t as Default>::default();
        check_clone(&v, $id);
        let mut n = 1;
        $(
            v.$field = 1;
            check_clone(&v, $id);
            n += 1;
        )?
        completed($id, "clone", n);
    }};
}

// The standalone manifest only fixes dependency versions. The driver replaces
// this entry point in a temporary crate, keeping target code out of the library.
fn main() {
    panic!("use runner/values/run.py");
}
