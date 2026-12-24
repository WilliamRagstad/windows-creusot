use crate::{Observation, cases::Case, generated};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Default, Debug, Serialize)]
pub struct Counters {
    pub active: u64,
    pub inactive: u64,
    pub failed: u64,
}
#[derive(Default, Debug, Serialize)]
pub struct Coverage {
    pub calls: u64,
    pub modes: BTreeMap<&'static str, u64>,
    pub clauses: BTreeMap<&'static str, Counters>,
}

pub fn validate(case: &Case) -> Result<(), String> {
    case.validate()?;
    if generated::admissible(
        65001,
        8,
        case.input.len() as i64,
        case.capacity.unwrap_or(0) as i64,
    ) {
        Ok(())
    } else {
        Err("input violates generated domain".into())
    }
}

/// Check the generated clauses and independently compare against Rust UTF-16.
/// Treat an inactive implication separately from a successful observation.
pub fn check(case: &Case, observed: &Observation, coverage: &mut Coverage) -> Vec<&'static str> {
    let capacity = case.capacity.unwrap_or(0);
    let expected: Vec<u16> = case.input.encode_utf16().collect();
    let mode = match case.capacity {
        None => "query.null",
        Some(0) => "query.empty",
        Some(n) if n < expected.len() => "write.short",
        Some(n) if n == expected.len() => "write.exact",
        Some(_) => "write.spare",
    };
    *coverage.modes.entry(mode).or_default() += 1;
    coverage.calls += 1;
    let mut failures = vec![];
    let mut record = |id: &'static str, active: bool, value: bool| {
        let c = coverage.clauses.entry(id).or_default();
        if active {
            c.active += 1;
            if !value {
                failures.push(id);
                c.failed += 1;
            }
        } else {
            c.inactive += 1;
        }
    };
    generated::evaluate(
        case.input.len() as i64,
        capacity as i64,
        i64::from(observed.result),
        &mut record,
    );

    // Independent checks, scoped to valid nonempty UTF-8. These do not become
    // external proof assumptions. Never use an unchecked result as a length.
    let short = capacity > 0 && capacity < expected.len();
    let written = capacity >= expected.len();
    record(
        "oracle.query",
        capacity == 0,
        observed.result == expected.len() as i32,
    );
    record(
        "oracle.short",
        short,
        observed.result == 0 && observed.last_error == Some(122),
    );
    record(
        "oracle.written",
        written,
        observed.result == expected.len() as i32,
    );
    record(
        "oracle.contents",
        written && observed.result > 0,
        observed.buffer.get(..expected.len()) == Some(expected.as_slice()),
    );
    failures
}

/// Portable test double for the runner. No Windows calls. Generate UTF-16
/// through scalar arithmetic, independently of the monitor's encode_utf16().
pub fn simulate(input: &str, capacity: Option<usize>) -> Observation {
    let mut encoded = Vec::new();
    for ch in input.chars() {
        let n = ch as u32;
        if n < 0x10000 {
            encoded.push(n as u16);
        } else {
            let pair = n - 0x10000;
            encoded.push(0xd800 | ((pair >> 10) as u16));
            encoded.push(0xdc00 | ((pair & 1023) as u16));
        }
    }
    let mut buffer = vec![0xa5a5; capacity.unwrap_or(0)];
    let short = !buffer.is_empty() && buffer.len() < encoded.len();
    if buffer.len() >= encoded.len() {
        buffer[..encoded.len()].copy_from_slice(&encoded);
    }
    Observation {
        result: if short { 0 } else { encoded.len() as i32 },
        last_error: short.then_some(122),
        buffer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cases::examples;

    #[test]
    fn domain_rejects_bad_sizes_and_unmodeled_flags() {
        assert!(generated::admissible(65001, 8, 1, 0));
        assert!(!generated::admissible(65001, 8, 0, 1));
        assert!(!generated::admissible(65001, 0, 1, 1));
        assert!(!generated::admissible(65001, 8, i32::MAX as i64 + 1, 1));
        assert!(!generated::admissible(65001, 8, 1, i32::MAX as i64 + 1));
    }
    #[test]
    fn each_guard_activated_and_each_mode_sampled() {
        let mut coverage = Coverage::default();
        for c in examples() {
            validate(&c).unwrap();
            assert!(check(&c, &simulate(&c.input, c.capacity), &mut coverage).is_empty());
        }
        assert_eq!(coverage.modes.len(), 5);
        assert!(
            coverage
                .clauses
                .values()
                .all(|n| n.active > 0 && n.active + n.inactive == coverage.calls)
        );
        assert!(coverage.clauses["write.capacity"].inactive > 0);
    }
    #[test]
    fn removing_guard_would_fail_realistic_query() {
        let c = Case {
            input: "a".into(),
            capacity: None,
        };
        let obs = simulate(&c.input, c.capacity);
        assert!(obs.result > 0);
        let mut coverage = Coverage::default();
        assert!(check(&c, &obs, &mut coverage).is_empty());
        assert_eq!(coverage.clauses["write.capacity"].active, 0);
    }
    #[test]
    fn every_checker_rejects_a_mutated_observation() {
        for (capacity, result, id) in [
            (None, -1, "count.nonnegative"),
            (Some(2), 3, "write.capacity"),
            (None, 5, "utf8.units"),
            (None, 0, "oracle.query"),
            (Some(1), 0, "oracle.short"),
            (Some(2), 1, "oracle.written"),
            (Some(2), 2, "oracle.contents"),
        ] {
            let c = Case {
                input: "😀".into(),
                capacity,
            };
            let obs = Observation {
                result,
                last_error: None,
                buffer: vec![0; capacity.unwrap_or(0)],
            };
            assert!(
                check(&c, &obs, &mut Coverage::default()).contains(&id),
                "{id}"
            );
        }
    }
}
