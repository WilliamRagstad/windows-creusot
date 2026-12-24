//! Shared execution and reporting for the generated tests. No API semantics live here.
use crate::cli::Options;
use proptest::strategy::BoxedStrategy;
use proptest::test_runner::{Config, RngSeed, TestCaseError, TestError, TestRunner};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::fmt::Debug;

pub trait Contract: Serialize + DeserializeOwned + Debug + Clone + 'static {
    const SIGNATURE: &'static str;
    const NAME: &'static str;
    const REQUIRES: &'static [&'static str];
    const ENSURES: &'static [&'static str];
    fn strategy() -> BoxedStrategy<Self>;
    fn in_budget(&self) -> bool;
    fn requires(&self) -> Vec<bool>;
    // None means a top-level implication's guard was false.
    fn ensures(&self, result: i64) -> Vec<Option<bool>>;
    #[cfg(windows)]
    fn invoke(&self) -> i64;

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
        observe: Option<fn(&C) -> i64>,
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
        let result = observe(case);
        if replay {
            self.replay_result = Some(result);
        }
        if shrinking {
            self.shrink_calls += 1;
        } else {
            self.calls += 1;
        }
        let mut failed = Vec::new();
        for (i, outcome) in case.ensures(result).into_iter().enumerate() {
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
    let backend: Option<fn(&C) -> i64> = if options.dry_run {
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
    backend: Option<fn(&C) -> i64>,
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

    fn options() -> Options {
        Options::parse(["--cases".to_owned(), "100".to_owned()].into_iter()).unwrap()
    }

    #[test]
    fn injected_violation_shrinks_and_replays_the_same_clause() {
        // Test the monitor using an impossible count, with no Windows call.
        fn faulty(input: &MultiByteToWideChar) -> i64 {
            assert!(input.accepts());
            input.src.len() as i64 + 1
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
        fn unreachable_backend(_: &MultiByteToWideChar) -> i64 {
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
            let predicates = input.ensures(0);
            let report =
                exercise::<MultiByteToWideChar>(&options(), Some(raw), Some(|_| 0)).unwrap();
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
            let effects = input.ensures(0);
            general += usize::from(effects[..3].iter().all(Option::is_none));
            for (counter, outcome) in activation.iter_mut().zip(effects) {
                *counter += usize::from(outcome.is_some());
            }
        }
        assert!(general > 0 && activation.iter().all(|n| *n > 0));
    }

    #[test]
    fn unsigned_results_use_the_full_domain_and_do_not_truncate() {
        use crate::generated::{htonl, ntohs};
        let hi = htonl { n: 255 };
        assert_eq!(hi.ensures(0xff00_0000), [Some(true)]);
        assert_eq!(hi.ensures(-16777216), [Some(false)]);
        for n in 0..=u16::MAX {
            let observed = i64::from(n.swap_bytes());
            assert_eq!(ntohs { n }.ensures(observed), [Some(true)]);
            assert_eq!(ntohs { n }.ensures(observed ^ 1), [Some(false)]);
        }
    }
}
