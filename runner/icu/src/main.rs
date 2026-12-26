//! Native conformance for dedicated Windows ICU contracts.
#[cfg(windows)]
use windows::Win32::Globalization as icu;
#[cfg(windows)]
mod native;

#[cfg(any(test, windows))]
struct Contract {
    id: &'static str,
    guards: u64,
    available: bool,
    pre: fn(&[i128], &mut u64) -> Result<(), &'static str>,
    post: fn(&[i128], i128, &mut u64) -> Result<(), &'static str>,
}

#[cfg(windows)]
struct Suite {
    calls: [u64; 93],
    seen: [u64; 93],
}

#[cfg(any(test, windows))]
include!(concat!(env!("OUT_DIR"), "/suite.rs"));

#[cfg(windows)]
fn main() {
    let output = std::env::args_os().nth(1).expect("expected output path");
    let mut suite = Suite {
        calls: [0; 93],
        seen: [0; 93],
    };
    native::exercise(&mut suite);
    let mut rows = vec![];
    for (i, c) in CONTRACTS.iter().enumerate() {
        let n = suite.calls[i];
        if !c.available {
            assert_eq!(n, 0);
            continue;
        }
        assert!(n > 0, "{} not exercised", c.id);
        assert_eq!(
            suite.seen[i], c.guards,
            "{} has unexercised implications",
            c.id
        );
        rows.push(serde_json::json!({"id": c.id,"calls":n,"kind":"contract"}));
    }
    let report = serde_json::json!({"schema":1,"observations":rows});
    std::fs::write(output, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    println!(
        "ICU checked {} calls over {} APIs and reached all {} postcondition implication guards",
        suite.calls.iter().sum::<u64>(),
        rows.len(),
        CONTRACTS
            .iter()
            .filter(|c| c.available)
            .map(|c| c.guards.count_ones())
            .sum::<u32>()
    );
}

#[cfg(not(windows))]
fn main() {
    panic!("Windows required. Portable mutation tests run via cargo test.");
}

#[cfg(test)]
mod tests {
    use super::{CONTRACTS, Contract};
    fn contract(name: &str) -> &'static Contract {
        CONTRACTS
            .iter()
            .find(|c| c.id.rsplit("::").next() == Some(name))
            .unwrap()
    }

    fn accepts(name: &str, args: &[i128], result: i128) -> bool {
        let c = contract(name);
        (c.pre)(args, &mut 0).unwrap();
        (c.post)(args, result, &mut 0).is_ok()
    }

    #[test]
    fn detect_wrong_unicode_values() {
        assert!(accepts("u_charDirection", &[65], 0));
        assert!(!accepts("u_charDirection", &[65], 1));
        assert!(!accepts("u_getIntPropertyValue", &[65, 0], 0));
        assert!(accepts("u_getIntPropertyValue", &[53, 4105], 1));
        assert!(!accepts("u_getIntPropertyValue", &[53, 4105], 0));
        assert!(!accepts("u_getIntPropertyValue", &[0x1ffff, 24], 0));
        assert!(accepts("ucol_primaryOrder", &[-1], 65535));
        assert!(!accepts("ucol_primaryOrder", &[-1], 0));
    }

    #[test]
    fn reject_invalid_inputs_before_ffi() {
        let valid = |name, args: &[i128]| (contract(name).pre)(args, &mut 0).is_ok();
        assert!(!valid("u_countChar32", &[0, 1]));
        assert!(!valid("u_countChar32", &[0x1001, 1]));
        assert!(valid("u_countChar32", &[usize::MAX as i128 - 1, 1]));
        assert!(!valid("u_countChar32", &[usize::MAX as i128 - 1, 2]));
        let overlap = [0x1000, 0x1002, 2];
        assert!(!valid("u_memcpy", &overlap));
        assert!(valid("u_memmove", &overlap));
        assert!(!valid("u_unescapeAt", &[0, 0x1000, 1, 0]));
        assert!(valid("u_unescapeAt", &[1, 0x1000, 1, 0]));
    }

    #[test]
    fn reject_pointer_and_span_mutations() {
        let pair = [0x1000, 0x10411, 2];
        assert!(accepts("u_memchr32", &pair, 0x1000));
        assert!(!accepts("u_memchr32", &pair, 0x1002));
        let empty = [0x1000, 3, 0x2000, 0];
        assert!(accepts("u_strFindFirst", &empty, 0x1000));
        assert!(!accepts("u_strFindFirst", &empty, 0));
        assert!(!accepts("u_memcpy", &[0x1000, 0x2000, 2], 0x2000));
        let convert = [0x1000, 4, 0x2000, 0x3000, 2, 0x4000];
        assert!(accepts("u_strFromUTF8", &convert, 0));
        assert!(accepts("u_strFromUTF8", &convert, 0x1000));
        assert!(!accepts("u_strFromUTF8", &convert, 0x1002));
    }

    #[test]
    fn count_only_active_implications() {
        let c = contract("u_strHasMoreChar32Than");
        let mut seen = 0;
        assert!(c.available);
        assert_eq!(c.guards.count_ones(), 3);
        (c.post)(&[0x1000, 4, 2], 0, &mut seen).unwrap();
        assert_eq!(seen, 0);
        (c.post)(&[0x1000, 4, 0], 1, &mut seen).unwrap();
        assert_eq!(seen.count_ones(), 1);
        assert!(!accepts("u_strHasMoreChar32Than", &[0x1000, 4, 0], 0));
        (c.post)(&[0x1000, 4, -1], 1, &mut seen).unwrap();
        (c.post)(&[0x1000, 4, 4], 0, &mut seen).unwrap();
        assert_eq!(seen, c.guards);
    }
}
