use proptest::prelude::*;
use serde::{Deserialize, Serialize};

const MAX_SCALARS: usize = 256;
const MAX_BYTES: usize = 1024;
const MAX_CAPACITY: usize = 1024;

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub input: String,
    pub capacity: Option<usize>,
}

impl Case {
    pub fn validate(&self) -> Result<(), String> {
        if self.input.is_empty()
            || self.input.len() > MAX_BYTES
            || self.input.chars().count() > MAX_SCALARS
        {
            return Err(
                "expected 1..=256 Unicode scalar values and at most 1024 UTF-8 bytes".into(),
            );
        }
        if self.capacity.is_some_and(|n| n > MAX_CAPACITY) {
            return Err("capacity exceeds 1024 UTF-16 code units".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
enum Mode {
    Query,
    Empty,
    Short,
    Exact,
    Larger,
}

pub fn strategy() -> impl Strategy<Value = Case> {
    let scalar = prop_oneof![
        3 => any::<char>(),
        3 => (0u8..=127).prop_map(char::from),
        2 => Just('\0'),
        2 => (0x300u32..=0x36F).prop_map(|n| char::from_u32(n).unwrap()),
        3 => (0x400u32..=0xD7FF).prop_map(|n| char::from_u32(n).unwrap()),
        3 => (0x10000u32..=0x10FFFF).prop_map(|n| char::from_u32(n).unwrap()),
    ];
    let mode = proptest::sample::select(vec![
        Mode::Query,
        Mode::Empty,
        Mode::Short,
        Mode::Exact,
        Mode::Larger,
    ])
    .no_shrink();
    let chars = proptest::collection::vec(scalar, 1..=MAX_SCALARS);
    // Recompute capacity as the input shrinks so the mode cannot silently change.
    let delta = prop_oneof![2 => Just(1usize), 2 => 1usize..=16, 1 => 1usize..=MAX_CAPACITY];
    (mode, chars, delta).prop_map(|(mode, chars, delta)| {
        let mut input: String = chars.into_iter().collect();
        let mut units = input.encode_utf16().count();
        if matches!(mode, Mode::Short) && units == 1 {
            // A positive undersized capacity requires at least two code units.
            input.push('\0');
            units += 1;
        }
        let capacity = match mode {
            Mode::Query => None,
            Mode::Empty => Some(0),
            Mode::Short => Some(units.saturating_sub(delta).max(1)),
            Mode::Exact => Some(units),
            Mode::Larger => Some((units + delta).min(MAX_CAPACITY)),
        };
        Case { input, capacity }
    })
}

pub fn examples() -> Vec<Case> {
    let mut cases = Vec::new();
    for input in [
        "a".to_owned(),
        "\0".to_owned(),
        "a\0b".to_owned(),
        "é".to_owned(),
        "e\u{301}".to_owned(),
        "\u{D7FF}\u{E000}".to_owned(),
        "\u{10000}".to_owned(),
        "a\0\u{1F600}".to_owned(),
        "\u{10FFFF}".repeat(MAX_SCALARS),
    ] {
        let units = input.encode_utf16().count();
        let mut capacities = vec![None, Some(0)];
        if units > 1 {
            capacities.push(Some(units - 1));
        }
        capacities.extend([Some(units), Some(units + 1), Some(MAX_CAPACITY)]);
        for capacity in capacities {
            cases.push(Case {
                input: input.clone(),
                capacity,
            });
        }
    }
    cases
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_validates_scalar_and_capacity_limits() {
        let mut case = Case {
            input: "\u{1F600}".repeat(256),
            capacity: Some(1024),
        };
        assert!(case.validate().is_ok());
        case.capacity = Some(1025);
        assert!(case.validate().is_err());
        case.capacity = None;
        case.input = "a".repeat(257);
        assert!(case.validate().is_err());
        case.input.clear();
        assert!(case.validate().is_err());
    }

    #[test]
    fn examples_cover_every_mode_for_a_surrogate_pair() {
        let cases = examples();
        assert!(cases.iter().all(|c| c.validate().is_ok()));
        for capacity in [None, Some(0), Some(1), Some(2), Some(3), Some(1024)] {
            assert!(
                cases
                    .iter()
                    .any(|c| c.input == "\u{10000}" && c.capacity == capacity)
            );
        }
    }

    proptest! {
        #[test]
        fn generated_cases_are_in_domain(case in strategy()) {
            prop_assert!(case.validate().is_ok());
        }
    }
}
