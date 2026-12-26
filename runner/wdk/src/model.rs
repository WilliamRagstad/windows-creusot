//! Independent fixtures for a 64-bit bitmap and counted ASCII strings.

pub fn mask(start: u32, length: u32) -> u64 {
    assert!((1..=64).contains(&length) && start <= 64 - length);
    (u64::MAX >> (64 - length)) << start
}

pub fn runs(bits: u64) -> Vec<(u32, u32)> {
    let mut result = Vec::new();
    let mut pos = 0;
    while pos < 64 {
        if bits & (1 << pos) == 0 {
            pos += 1;
            continue;
        }
        let start = pos;
        while pos < 64 && bits & (1 << pos) != 0 {
            pos += 1;
        }
        result.push((start, pos - start));
    }
    result
}

/// A successful search may choose any qualifying run. Reject both a wrong
/// claimed location and a reported failure when a matching interval exists.
pub fn valid_find(bits: u64, length: u32, found: u32) -> bool {
    if found == u32::MAX {
        return !runs(bits).into_iter().any(|(_, size)| size >= length);
    }
    found <= 64 - length && bits & mask(found, length) == mask(found, length)
}

pub fn digits(value: u64, base: Option<u32>) -> String {
    match base {
        None | Some(0 | 10) => value.to_string(),
        Some(2) => format!("{value:b}"),
        Some(8) => format!("{value:o}"),
        Some(16) => format!("{value:X}"),
        _ => panic!("unsupported test base"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitmap_run_boundaries() {
        assert_eq!(runs(0), []);
        assert_eq!(runs(u64::MAX), [(0, 64)]);
        assert_eq!(runs(0x8000000180000001), [(0, 1), (31, 2), (63, 1)]);
        assert_eq!(mask(0, 64), u64::MAX);
        assert!(valid_find(0x180000000, 2, 31));
        assert!(!valid_find(0x180000000, 2, 32));
        assert!(!valid_find(0x180000000, 2, u32::MAX));
        assert!(valid_find(0x180000000, 3, u32::MAX));
        assert!(!valid_find(u64::MAX, 2, 63));
    }

    #[test]
    fn exhaustive_short_runs() {
        for word in 0..=u16::MAX {
            let bits = u64::from(word) << 24;
            let mut covered = 0;
            for (start, n) in runs(bits) {
                let found = mask(start, n);
                assert_eq!(covered & found, 0);
                assert!(valid_find(bits, n, start));
                covered |= found;
            }
            assert_eq!(covered, bits);
        }
    }

    #[test]
    fn integer_base_boundaries() {
        assert_eq!(digits(0, None), "0");
        assert_eq!(digits(65, Some(0)), "65");
        assert_eq!(digits(15, Some(8)), "17");
        assert_eq!(digits(u64::MAX, Some(2)).len(), 64);
        assert_eq!(digits(u32::MAX.into(), Some(16)), "FFFFFFFF");
    }
}
