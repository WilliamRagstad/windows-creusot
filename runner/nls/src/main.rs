//! Guarded output checks shared by actual Windows calls and portable mutations.

#[cfg(windows)]
mod native;

#[cfg(windows)]
fn main() {
    native::exercise();
}

#[cfg(not(windows))]
fn main() {
    panic!("native NLS execution requires Windows")
}

#[cfg(any(test, windows))]
fn checked<T: Copy + Eq + std::fmt::Debug + From<u8>>(
    label: &str,
    capacity: usize,
    terminated: bool,
    invoke: impl FnOnce(&mut [T]) -> i32,
) -> Vec<T> {
    assert!((1..=i32::MAX as usize).contains(&capacity));
    let sentinel = T::from(0xcc);
    let mut buffer = vec![sentinel; capacity + 2];
    let count = invoke(&mut buffer[1..=capacity]);
    assert_eq!(buffer[0], sentinel, "{label}: prefix");
    assert_eq!(buffer[capacity + 1], sentinel, "{label}: suffix");
    assert!(
        (1..=capacity as i32).contains(&count),
        "{label}: count {count}, capacity {capacity}"
    );
    let mut out = buffer[1..=count as usize].to_vec();
    if terminated {
        assert_eq!(out.pop(), Some(T::from(0)), "{label}: missing NUL");
    }
    out
}

#[cfg(any(test, windows))]
fn search_index(haystack: &[u16], needle: &[u16], reverse: bool) -> i32 {
    assert!(!haystack.is_empty() && !needle.is_empty());
    let mut ranges = haystack.windows(needle.len());
    let found = if reverse {
        ranges.rposition(|s| s == needle)
    } else {
        ranges.position(|s| s == needle)
    };
    found.map_or(-1, |i| i.try_into().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_wrong_size_or_missing_terminator() {
        for (size, last) in [(-1, 0), (0, 0), (3, 0), (2, 1)] {
            let mutant = std::panic::catch_unwind(|| {
                checked("control", 2, true, |b: &mut [u16]| {
                    b.copy_from_slice(&[42, last]);
                    size
                })
            });
            assert!(mutant.is_err());
        }
        let bytes = checked("positive", 2, true, |b: &mut [u8]| {
            b.copy_from_slice(&[42, 0]);
            2
        });
        assert_eq!(bytes, [42]);
    }

    #[test]
    fn overlapping_matches_missing_and_non_ascii() {
        assert_eq!(search_index(&[9, 9, 9], &[9, 9], false), 0);
        assert_eq!(search_index(&[9, 9, 9], &[9, 9], true), 1);
        assert_eq!(search_index(&[1], &[1, 2], false), -1);
        assert_eq!(search_index(&[1, 0x1234], &[0x1234], false), 1);
    }
}
