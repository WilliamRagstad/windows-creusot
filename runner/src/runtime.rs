//! Shared execution and reporting for the generated tests. No API semantics live here.
use crate::cli::Options;
use proptest::strategy::BoxedStrategy;
use proptest::test_runner::{Config, RngSeed, TestCaseError, TestError, TestRunner};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::fmt::Debug;

/// Scalar result and the exact post-call wide slice. Reviewed calls have at most
/// one output buffer. Query and scalar calls return an empty vector.
pub type Sample = (i64, Vec<u16>);
type Backend<C> = fn(&C) -> Sample;

pub trait Contract: Serialize + DeserializeOwned + Debug + Clone + 'static {
    const SIGNATURE: &'static str;
    const NAME: &'static str;
    const REQUIRES: &'static [&'static str];
    const ENSURES: &'static [&'static str];
    fn strategy() -> BoxedStrategy<Self>;
    fn in_budget(&self) -> bool;
    fn requires(&self) -> Vec<bool>;
    // None means a top-level implication's guard was false.
    fn ensures(&self, result: i64, units: &[u16]) -> Vec<Option<bool>>;
    #[cfg(windows)]
    fn invoke(&self) -> Sample;

    fn accepts(&self) -> bool {
        self.in_budget() && self.requires().into_iter().all(|v| v)
    }
}

pub struct Descriptor {
    pub name: &'static str,
    pub run: fn(&Options, Option<Value>) -> Result<Report, String>,
}

pub fn descriptor<C: Contract>() -> Descriptor {
    Descriptor {
        name: C::NAME,
        run: run::<C>,
    }
}

#[derive(Serialize, Default)]
struct Coverage {
    active: u64,
    inactive: u64,
    failed: u64,
}

#[derive(Serialize)]
struct Observation {
    input: Value,
    result: i64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    units: Vec<u16>,
    failed: Vec<&'static str>,
}

#[derive(Serialize)]
pub struct Report {
    api: &'static str,
    signature: &'static str,
    requires: &'static [&'static str],
    ensures: &'static [&'static str],
    accepted: u64,
    calls: u64,
    coverage: Vec<Coverage>,
    shrink_calls: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    original: Option<Observation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reduced: Option<Observation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    replay_result: Option<i64>,
}

impl Report {
    pub fn passed(&self) -> bool {
        self.original.is_none()
    }

    fn evaluate<C: Contract>(
        &mut self,
        case: &C,
        observe: Option<Backend<C>>,
        replay: bool,
    ) -> Result<(), TestCaseError> {
        if !case.accepts() {
            return Err(TestCaseError::reject(
                "rejected by input budget or requires",
            ));
        }
        let shrinking = !self.passed();
        if !shrinking {
            self.accepted += 1;
        }
        let Some(observe) = observe else {
            return Ok(());
        };
        let (result, units) = observe(case);
        if replay {
            self.replay_result = Some(result);
        }
        if shrinking {
            self.shrink_calls += 1;
        } else {
            self.calls += 1;
        }
        let mut failed = Vec::new();
        for (i, outcome) in case.ensures(result, &units).into_iter().enumerate() {
            if !shrinking {
                let coverage = &mut self.coverage[i];
                if outcome.is_some() {
                    coverage.active += 1;
                } else {
                    coverage.inactive += 1;
                }
                coverage.failed += u64::from(outcome == Some(false));
            }
            if outcome == Some(false) {
                failed.push(C::ENSURES[i]);
            }
        }
        // A smaller witness must still violate the first failing clause.
        let target = self
            .original
            .as_ref()
            .map_or_else(|| failed.first(), |x| x.failed.first())
            .copied();
        if let Some(target) = target
            && failed.contains(&target)
        {
            let obs = Observation {
                input: json!(case),
                result,
                units,
                failed,
            };
            if shrinking {
                self.reduced = Some(obs);
            } else {
                self.original = Some(obs);
            }
            return Err(TestCaseError::fail(target));
        }
        Ok(())
    }
}

fn run<C: Contract>(options: &Options, replay: Option<Value>) -> Result<Report, String> {
    let backend: Option<Backend<C>> = if options.dry_run {
        None
    } else {
        #[cfg(windows)]
        {
            Some(C::invoke)
        }
        #[cfg(not(windows))]
        {
            return Err("native checks require Windows".into());
        }
    };
    exercise(options, replay, backend)
}

fn exercise<C: Contract>(
    options: &Options,
    replay: Option<Value>,
    backend: Option<Backend<C>>,
) -> Result<Report, String> {
    let mut report = Report {
        api: C::NAME,
        signature: C::SIGNATURE,
        requires: C::REQUIRES,
        ensures: C::ENSURES,
        accepted: 0,
        calls: 0,
        shrink_calls: 0,
        coverage: C::ENSURES.iter().map(|_| Coverage::default()).collect(),
        original: None,
        reduced: None,
        replay_result: None,
    };
    if let Some(value) = replay {
        let input: C = serde_json::from_value(value.clone()).map_err(|e| format!("replay: {e}"))?;
        if json!(input) != value || !input.in_budget() {
            return Err("incomplete replay input or input exceeds test budget".into());
        }
        for (clause, valid) in C::REQUIRES.iter().zip(input.requires()) {
            if !valid {
                return Err(format!("replay violates requires({clause})"));
            }
        }
        if let Err(TestCaseError::Reject(reason)) = report.evaluate(&input, backend, true) {
            return Err(reason.to_string());
        }
        return Ok(report);
    }

    let mut runner = TestRunner::new(Config {
        cases: options.cases,
        rng_seed: RngSeed::Fixed(options.seed),
        failure_persistence: None,
        ..Config::default()
    });
    let state = RefCell::new(report);
    let status = runner.run(&C::strategy(), |input| {
        state.borrow_mut().evaluate(&input, backend, false)
    });
    let report = state.into_inner();
    match status {
        Ok(()) if report.passed() && report.accepted == u64::from(options.cases) => Ok(report),
        Err(TestError::Fail(..)) if !report.passed() => Ok(report),
        Err(e) => Err(format!("{}: {e}", C::NAME)),
        _ => Err("inconsistent property-runner statistics".into()),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Replay {
    pub api: String,
    pub input: Value,
}

pub const SCHEMA: &str = "windows-creusot/run/2";

pub fn parse_replay(bytes: &[u8]) -> Result<Replay, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if let Some(schema) = value.get("schema") {
        if schema != SCHEMA {
            return Err("unknown report schema".into());
        }
        let failed = value["contracts"]
            .as_array()
            .and_then(|runs| runs.iter().find(|r| r.get("original").is_some()))
            .ok_or("report has no counterexample")?;
        let witness = failed.get("reduced").unwrap_or(&failed["original"]);
        return Ok(Replay {
            api: failed["api"].as_str().ok_or("missing API")?.to_owned(),
            input: witness["input"].clone(),
        });
    }
    serde_json::from_value(value).map_err(|e| e.to_string())
}

#[cfg(test)]
pub fn smoke<C: Contract>() {
    let options = Options::parse(
        ["--cases".to_string(), "128".to_string()]
            .into_iter()
            .chain((!cfg!(windows)).then_some("--dry-run".to_string())),
    )
    .unwrap();
    let report = run::<C>(&options, None).unwrap();
    assert!(report.passed(), "{}", json!(report));
    assert_eq!(report.calls, if cfg!(windows) { 128 } else { 0 });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generated::{LCIDToLocaleName, MultiByteToWideChar};
    use proptest::{
        collection::vec,
        prelude::{Just, any, prop_assert_eq, prop_oneof, proptest},
    };

    fn options() -> Options {
        Options::parse(["--cases".to_owned(), "100".to_owned()].into_iter()).unwrap()
    }

    #[test]
    fn injected_violation_shrinks_and_replays_the_same_clause() {
        // Test the monitor using an impossible count, with no Windows call.
        fn faulty(input: &MultiByteToWideChar) -> Sample {
            assert!(input.accepts());
            (input.src.len() as i64 + 1, vec![])
        }
        let report = exercise(&options(), None, Some(faulty)).unwrap();
        assert_eq!(report.calls, 1);
        assert!(report.shrink_calls > 0);
        let target = report.original.as_ref().unwrap().failed[0];
        let reduced = report.reduced.as_ref().unwrap();
        assert!(reduced.failed.contains(&target));
        let input = reduced.input.clone();
        let data = json!({"schema":SCHEMA,"contracts":[report]}).to_string();
        let replay = parse_replay(data.as_bytes()).unwrap();
        assert_eq!(replay.input, input);
        let rerun = exercise(&options(), Some(replay.input), Some(faulty)).unwrap();
        assert_eq!(rerun.calls, 1);
        assert_eq!(rerun.shrink_calls, 0);
        assert!(rerun.original.unwrap().failed.contains(&target));
    }

    #[test]
    fn replay_cannot_bypass_requires_or_allocation_bounds() {
        fn unreachable_backend(_: &MultiByteToWideChar) -> Sample {
            panic!("must never observe out-of-domain input")
        }
        let valid = parse_replay(include_bytes!("../../examples/query.json")).unwrap();
        for (field, invalid) in [
            ("src", json!([])),
            ("src", json!(vec![65; 257])),
            ("dst", json!(257)),
            ("flags", json!(0)),
            ("page", json!(0)),
            ("unknown", json!(1)),
        ] {
            let mut input = valid.input.clone();
            input[field] = invalid;
            assert!(exercise(&options(), Some(input), Some(unreachable_backend)).is_err());
        }
        assert!(parse_replay(br#"{"schema":"other"}"#).is_err());
        assert!(
            parse_replay(
                json!({"schema":SCHEMA, "contracts":[]})
                    .to_string()
                    .as_bytes()
            )
            .is_err()
        );
    }

    #[test]
    fn coverage_tracks_the_declared_guards_and_failures() {
        for bytes in [
            include_bytes!("../../examples/query.json").as_slice(),
            include_bytes!("../../examples/short.json").as_slice(),
        ] {
            let raw = parse_replay(bytes).unwrap().input;
            let input: MultiByteToWideChar = serde_json::from_value(raw.clone()).unwrap();
            let predicates = input.ensures(0, &[]);
            let report =
                exercise::<MultiByteToWideChar>(&options(), Some(raw), Some(|_| (0, vec![])))
                    .unwrap();
            assert_eq!(report.calls, 1);
            assert_eq!(report.coverage.len(), predicates.len());
            for (record, outcome) in report.coverage.iter().zip(predicates) {
                assert_eq!(record.active, u64::from(outcome.is_some()));
                assert_eq!(record.inactive, u64::from(outcome.is_none()));
                assert_eq!(record.failed, u64::from(outcome == Some(false)));
            }
        }
    }

    #[test]
    fn dry_runs_never_count_ensures() {
        let report = exercise::<LCIDToLocaleName>(&options(), None, None).unwrap();
        assert_eq!(report.accepted, 100);
        assert_eq!(report.calls, 0);
        assert!(
            report
                .coverage
                .iter()
                .all(|c| c.active == 0 && c.inactive == 0)
        );
    }

    #[test]
    fn guarded_sampling_preserves_general_cases_and_targets_rare_guards() {
        use crate::generated::MulDiv;
        use proptest::strategy::{Strategy, ValueTree};
        let mut runner = TestRunner::deterministic();
        let strategy = MulDiv::strategy();
        let mut activation = vec![0; MulDiv::ENSURES.len()];
        let mut general = 0;
        for _ in 0..512 {
            let input = strategy.new_tree(&mut runner).unwrap().current();
            assert!(input.accepts());
            let effects = input.ensures(0, &[]);
            general += usize::from(effects[..3].iter().all(Option::is_none));
            for (counter, outcome) in activation.iter_mut().zip(effects) {
                *counter += usize::from(outcome.is_some());
            }
        }
        assert!(general > 0 && activation.iter().all(|n| *n > 0));
    }

    #[test]
    fn scaling_is_unique_at_ties_and_rejects_spurious_failure() {
        use crate::generated::MulDiv;
        for number in -16_i32..=16 {
            for numerator in -12_i32..=12 {
                for denominator in -8_i32..=8 {
                    let input = MulDiv {
                        number,
                        numerator,
                        denominator,
                    };
                    let p = i64::from(number * numerator);
                    let d = i64::from(denominator);
                    let rounded = if d == 0 {
                        -1
                    } else {
                        p.signum() * d.signum() * ((2 * p.abs() + d.abs()) / (2 * d.abs()))
                    };
                    assert!(accepts(&input, rounded, &[]));
                    for wrong in [rounded - 1, rounded + 1, -1, 0] {
                        if wrong != rounded {
                            assert!(!accepts(&input, wrong, &[]), "{input:?} accepted {wrong}");
                        }
                    }
                }
            }
        }
        // Exactly half a unit above the maximum representable result.
        let overflow = MulDiv {
            number: 3,
            numerator: (u32::MAX / 3) as i32,
            denominator: 2,
        };
        assert!(accepts(&overflow, -1, &[]));
        assert!(!accepts(&overflow, i64::from(i32::MAX), &[]));
    }

    #[test]
    fn path_length_excludes_the_first_nul_and_queries_do_not_write() {
        use crate::generated::GetCurrentDirectoryW;
        let temp = crate::generated::GetTempPathW { dst: Some(4) };
        assert!(accepts(&temp, 2, &[65, 92, 0, 0]));
        assert!(!accepts(&temp, 2, &[65, 66, 0, 0]));
        let request = GetCurrentDirectoryW { dst: Some(4) };
        assert!(accepts(&request, 2, &[65, 66, 0, 0]));
        assert!(!accepts(&request, 2, &[65, 0, 0, 0]));
        assert!(!accepts(&request, 2, &[65, 66, 67, 0]));
        assert!(accepts(&GetCurrentDirectoryW { dst: None }, 3, &[]));
    }

    fn conversion(src: &[u8], dst: Option<usize>) -> MultiByteToWideChar {
        let template = parse_replay(include_bytes!("../../examples/query.json")).unwrap();
        let mut input: MultiByteToWideChar = serde_json::from_value(template.input).unwrap();
        input.src = src.to_vec();
        input.dst = dst;
        assert!(input.accepts());
        input
    }

    fn accepts<C: Contract>(input: &C, result: i64, units: &[u16]) -> bool {
        !input.ensures(result, units).contains(&Some(false))
    }

    // Exercise the generated checks directly, including observations a native
    // backend could never return. No Windows calls or host locale are involved.
    proptest! {
        #![proptest_config(Config {
            cases: 256,
            rng_seed: RngSeed::Fixed(0x5EED),
            failure_persistence: None,
            ..Config::default()
        })]

        #[test]
        fn wide_checks_follow_the_first_nul(
            units in vec(prop_oneof![Just(0u16), Just(92), any::<u16>()], 0..17),
            sample in -2i64..20,
        ) {
            use crate::generated::{GetCurrentDirectoryW, GetTempPathW};
            let first = units.iter().position(|&u| u == 0);
            let prefix = &units[..first.unwrap_or(units.len())];
            let n = prefix.len() as i64;
            for dst in [None, Some(0), Some(units.len()), Some(units.len() + 1)] {
                let cap = dst.unwrap_or(0);
                let locale = LCIDToLocaleName { locale: 1024, name: dst, options: 0 };
                let complete = cap == units.len() && first.is_some();
                for r in [i64::MIN, -1, 0, n, n + 1, sample, i64::MAX] {
                    let terminated = (cap > 0 && r > 0).then_some(complete && r == n + 1);
                    prop_assert_eq!(locale.ensures(r, &units)[4], terminated);
                    let path = (0 < r && r < cap as i64).then_some(complete && r == n);
                    prop_assert_eq!((GetCurrentDirectoryW { dst }).ensures(r, &units)[1], path);
                    let temp = path.map(|ok| ok && prefix.last() == Some(&92));
                    prop_assert_eq!((GetTempPathW { dst }).ensures(r, &units)[1], temp);
                }
            }
        }

        #[test]
        fn strict_checks_follow_scalar_counts_and_exact_prefixes(
            scalars in vec(prop_oneof![Just('\0'), any::<char>()], 1..10),
            malformed in any::<bool>(),
            noise in vec(any::<u16>(), 0..20),
            sample in -2i64..22,
        ) {
            // Start with known scalars so the oracle never decodes the input.
            let mut src = scalars.iter().collect::<String>().into_bytes();
            if malformed {
                src.push(0xff);
            }
            let mut expected = Vec::new();
            for ch in scalars {
                expected.extend_from_slice(ch.encode_utf16(&mut [0; 2]));
            }
            let n = expected.len();
            for dst in [None, Some(0), Some(n - 1), Some(n), Some(n + 1)] {
                let input = conversion(&src, dst);
                let cap = dst.unwrap_or(0);
                let count = if malformed || (cap > 0 && cap < n) { 0 } else { n as i64 };
                let mut padded = expected.clone();
                padded.resize(cap, u16::MAX);
                for r in [i64::MIN, 0, count, count + 1, sample, i64::MAX] {
                    let count_ok = r == count || (dst == Some(0) && r == 0);
                    for units in [padded.as_slice(), noise.as_slice(), expected.as_slice(), &[]] {
                        let write_ok = r <= 0 || cap == 0
                            || (units.len() == cap && units.starts_with(&expected));
                        prop_assert_eq!(accepts(&input, r, units), count_ok && write_ok);
                    }
                }
            }
        }
    }

    #[test]
    fn indexed_strict_cases_agree_with_generated_checks() {
        // Source observations supply test cases only. The runner and the
        // specifications are built without reading the ReactOS index.
        let index: Value =
            serde_json::from_str(include_str!("../../metadata/reactos.json")).unwrap();
        let mut seen = 0;
        for row in index["records"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["api"] == "MultiByteToWideChar" && row["role"] == "direct-case")
        {
            let hex = row["input_hex"].as_str().unwrap();
            let bytes = (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect::<Vec<_>>();
            let cap = row["capacity_u16"].as_u64().unwrap() as usize;
            let input = conversion(&bytes, (cap > 0).then_some(cap));
            assert_eq!(row["code_page"], input.page);
            assert_eq!(row["flags"], input.flags);
            let result = row["expected_return"].as_i64().unwrap();
            let mut units = vec![u16::MAX; cap];
            if result > 0 && cap > 0 {
                // The indexed successful write is a counted 'a' and NUL.
                units[..2].copy_from_slice(&[u16::from(b'a'), 0]);
            }
            assert!(accepts(&input, result, &units));
            assert!(!accepts(&input, result ^ 1, &units));
            #[cfg(windows)]
            {
                let (actual, buffer) = input.invoke();
                assert_eq!(actual, result);
                assert!(accepts(&input, actual, &buffer));
            }
            seen += 1;
        }
        assert_eq!(seen, 4);
    }

    #[test]
    fn conversion_kills_zero_truncation_count_and_prefix_mutations() {
        // Explicit counts preserve embedded NUL, decomposed text and supplementary scalars.
        let bytes = "a\0é日🦀e\u{301}".as_bytes();
        let expected = [0x61, 0, 0xe9, 0x65e5, 0xd83e, 0xdd80, 0x65, 0x301];
        let count = expected.len() as i64;
        for cap in [None, Some(0)] {
            let input = conversion(bytes, cap);
            assert!(accepts(&input, count, &[]));
            assert_eq!(accepts(&input, 0, &[]), cap == Some(0));
            assert!(!accepts(&input, bytes.len() as i64, &[]));
        }
        let input = conversion(bytes, Some(expected.len()));
        assert!(accepts(&input, count, &expected));
        assert!(!accepts(&input, 0, &expected));
        assert!(!accepts(&input, count - 1, &expected));
        assert!(!accepts(&input, i64::MAX, &expected));
        for i in 0..expected.len() {
            let mut corrupt = expected;
            corrupt[i] ^= 1;
            assert!(!accepts(&input, count, &corrupt));
        }
        let short = conversion(bytes, Some(expected.len() - 1));
        assert!(accepts(&short, 0, &expected[1..]));
        assert!(!accepts(&short, count - 1, &expected[1..]));
        let mut longer = expected.to_vec();
        longer.push(u16::MAX);
        assert!(accepts(
            &conversion(bytes, Some(longer.len())),
            count,
            &longer
        ));
        #[cfg(windows)]
        {
            let (n, units) = input.invoke();
            assert_eq!(n, count);
            assert_eq!(units, expected);
        }
    }

    #[test]
    fn strict_mode_rejects_replacement_for_malformed_input() {
        for bytes in [
            &b"\x80"[..],
            b"\xc0\x80",
            b"\xe2\x82",
            b"\xed\xa0\x80",
            b"\xf4\x90\x80\x80",
            b"\xf0\x80\x80\x80",
            b"a\0\xff",
        ] {
            let input = conversion(bytes, Some(1));
            assert!(accepts(&input, 0, &[0]));
            assert!(!accepts(&input, 1, &[0xfffd]));
            #[cfg(windows)]
            assert_eq!(input.invoke().0, 0);
        }
    }

    #[test]
    fn locale_query_and_written_name_cannot_be_vacuous() {
        use proptest::{
            strategy::{Strategy, ValueTree},
            test_runner::TestRunner,
        };
        let mut input = LCIDToLocaleName::strategy()
            .new_tree(&mut TestRunner::deterministic())
            .unwrap()
            .current();
        input.name = None;
        assert!(input.accepts());
        assert!(!accepts(&input, 0, &[]));
        assert!(accepts(&input, 3, &[]));
        input.name = Some(256);
        assert!(input.accepts());
        let mut units = vec![u16::MAX; 256];
        units[..3].copy_from_slice(&[u16::from(b'e'), u16::from(b'n'), 0]);
        assert!(!accepts(&input, 0, &units));
        assert!(accepts(&input, 3, &units));
        assert!(!accepts(&input, 2, &units));
        units[1] = 0;
        assert!(!accepts(&input, 3, &units));
        units[1] = u16::from(b'n');
        units[2] = u16::MAX;
        assert!(!accepts(&input, 3, &units));
    }

    #[test]
    fn digit_and_bracket_monitors_distinguish_edge_cases() {
        use crate::generated::{u_charMirror, u_digit, u_getBidiPairedBracket};
        for radix in 2i8..=36 {
            for ascii in 0u8..=127 {
                let value = char::from(ascii)
                    .to_digit(radix as u32)
                    .map_or(-1, i64::from);
                let mut input = u_digit {
                    c: i32::from(ascii),
                    radix,
                };
                assert!(accepts(&input, value, &[]));
                assert!(!accepts(&input, value ^ 1, &[]));
                if ascii.is_ascii_alphanumeric() {
                    // U+FF10 is the fullwidth digit zero.
                    input.c += i32::from('０' as u16) - i32::from(b'0');
                    assert!(accepts(&input, value, &[]));
                    assert!(!accepts(&input, value ^ 1, &[]));
                }
            }
        }
        let c = i32::from(b'<');
        assert!(accepts(&u_charMirror { c }, i64::from(b'>'), &[]));
        assert!(!accepts(&u_charMirror { c }, i64::from(c), &[]));
        assert!(accepts(&u_getBidiPairedBracket { c }, i64::from(c), &[]));
        assert!(!accepts(
            &u_getBidiPairedBracket { c },
            i64::from(b'>'),
            &[]
        ));
    }

    #[test]
    fn unsigned_results_use_the_full_domain_and_do_not_truncate() {
        use crate::generated::{htonl, ntohs};
        let hi = htonl { n: 255 };
        assert_eq!(hi.ensures(0xff00_0000, &[]), [Some(true)]);
        assert_eq!(hi.ensures(-16777216, &[]), [Some(false)]);
        for n in 0..=u16::MAX {
            let observed = i64::from(n.swap_bytes());
            assert_eq!(ntohs { n }.ensures(observed, &[]), [Some(true)]);
            assert_eq!(ntohs { n }.ensures(observed ^ 1, &[]), [Some(false)]);
        }
    }
}
