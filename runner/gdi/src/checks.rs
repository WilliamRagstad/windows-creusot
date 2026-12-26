//! Independent oracles, also exercised without linking to Windows.
use std::ops::RangeInclusive;

/// For all valid choices, verify the previous value, read back the current
/// value, and restore the original mode. Successful fixtures exclude zero.
pub fn cycle(domain: RangeInclusive<i32>, get: impl Fn() -> i32, set: impl Fn(i32) -> i32) {
    let saved = get();
    assert!(domain.contains(&saved), "invalid initial mode {saved}");
    let mut previous = saved;
    for next in domain.clone().chain([saved]) {
        assert!(domain.contains(&next));
        assert_eq!(set(next), previous, "wrong previous mode setting {next}");
        assert_eq!(get(), next, "wrong current mode after setting {next}");
        previous = next;
    }
}

pub fn transfer(start: u32, length: usize) {
    assert!(length > 0);
    assert!(start.checked_add(length.try_into().unwrap()).is_some());
}

pub fn count(actual: u32, requested: usize, available: usize) {
    assert!((actual as usize) <= requested, "oversized GDI transfer");
    assert_eq!(actual as usize, requested.min(available));
}

pub fn member(op: i32, a: bool, b: bool) -> bool {
    match op {
        1 => a && b,
        2 => a || b,
        3 => a != b,
        4 => a && !b,
        5 => a,
        _ => panic!("unrecognized RGN_COMBINE_MODE"),
    }
}

pub fn complexity(result: i32) -> i32 {
    assert!((0..=3).contains(&result), "region complexity {result}");
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn restores_original_value() {
        let state = Cell::new(4);
        cycle(1..=16, || state.get(), |v| state.replace(v));
        assert_eq!(state.get(), 4);
    }

    #[test]
    #[should_panic(expected = "wrong previous mode")]
    fn rejects_setter_returning_new_mode() {
        let state = Cell::new(1);
        cycle(
            1..=2,
            || state.get(),
            |v| {
                state.set(v);
                v
            },
        );
    }

    #[test]
    #[should_panic(expected = "wrong current mode")]
    fn rejects_missing_update() {
        cycle(1..=2, || 1, |_| 1);
    }

    #[test]
    fn boundaries() {
        transfer(u32::MAX - 1, 1);
        count(1, 2, 1);
        for code in 0..=3 {
            assert_eq!(complexity(code), code);
        }
        for code in [4, -1] {
            assert!(std::panic::catch_unwind(|| complexity(code)).is_err());
        }
        for (start, length) in [(0, 0), (u32::MAX, 1)] {
            assert!(std::panic::catch_unwind(|| transfer(start, length)).is_err());
        }
        assert!(std::panic::catch_unwind(|| count(3, 2, 3)).is_err());
    }

    #[test]
    fn geometry_truth_tables() {
        let inputs = [(false, false), (false, true), (true, false), (true, true)];
        for (op, expected) in [(1, 8), (2, 14), (3, 6), (4, 4), (5, 12)] {
            let actual: i32 = inputs
                .iter()
                .enumerate()
                .map(|(i, &(a, b))| i32::from(member(op, a, b)) << i)
                .sum();
            assert_eq!(actual, expected);
        }
    }
}
