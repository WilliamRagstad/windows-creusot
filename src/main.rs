mod cases;
mod generated;
mod monitor;
#[cfg(windows)]
mod native;

use cases::Case;
use monitor::{Coverage, check, validate};
use proptest::test_runner::{Config, RngSeed, TestCaseError, TestError, TestRunner};
use serde::Serialize;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::process::ExitCode;

const HELP: &str = "wincheck [--seed N] [--cases N] [--out FILE] [--self-test]
wincheck --replay FILE [--out FILE] [--self-test]
On Windows the default backend calls MultiByteToWideChar. --self-test uses
a portable model only. Default 10,000 random trials plus fixed examples.
Replay accepts a failure report or a single case. --out requires a new file.
Exit code 0 = no disagreement, 1 = disagreement, 2 = runner error.";

#[derive(Debug, Serialize)]
struct Observation {
    result: i32,
    last_error: Option<u32>,
    buffer: Vec<u16>,
}
type Backend = fn(&str, Option<usize>) -> Observation;

#[derive(Debug, Serialize)]
struct Witness {
    case: Case,
    expected_utf16: Vec<u16>,
    observed: Observation,
    failures: Vec<&'static str>,
}

fn evaluate(
    case: Case,
    backend: Backend,
    coverage: &mut Coverage,
) -> Result<Option<Witness>, String> {
    validate(&case)?;
    let observed = backend(&case.input, case.capacity);
    let failures = check(&case, &observed, coverage);
    Ok((!failures.is_empty()).then(|| Witness {
        expected_utf16: case.input.encode_utf16().collect(),
        case,
        observed,
        failures,
    }))
}

#[derive(Default, Debug, Serialize)]
struct Run {
    coverage: Coverage,
    reduction: Coverage,
    original: Option<Witness>,
    reduced: Option<Witness>,
    replay: Option<Case>,
    replay_observation: Option<Observation>,
}
impl Run {
    fn fixed(&mut self, case: Case, backend: Backend) -> Result<bool, String> {
        self.original = evaluate(case, backend, &mut self.coverage)?;
        Ok(self.original.is_none())
    }
    fn random(&mut self, backend: Backend, count: u32, seed: u64) -> Result<(), String> {
        let config = Config {
            cases: count,
            rng_seed: RngSeed::Fixed(seed),
            failure_persistence: None,
            max_shrink_iters: 4096,
            max_shrink_time: 0,
            ..Config::default()
        };
        let mut runner = TestRunner::new(config);
        let state = RefCell::new(self);
        let result = runner.run(&cases::strategy(), |case| {
            let mut s = state.borrow_mut();
            let reducing = s.original.is_some();
            let coverage = if reducing {
                &mut s.reduction
            } else {
                &mut s.coverage
            };
            let Some(w) = evaluate(case, backend, coverage).map_err(TestCaseError::fail)? else {
                return Ok(());
            };
            let id = w.failures[0];
            if let Some(first) = &s.original {
                let target = first.failures[0];
                if !w.failures.contains(&target) {
                    return Ok(());
                }
                s.reduced = Some(w);
                return Err(TestCaseError::fail(target));
            }
            s.original = Some(w);
            Err(TestCaseError::fail(id))
        });
        match result {
            Ok(()) => Ok(()),
            Err(TestError::Fail(reason, case)) => {
                let s = state.into_inner();
                let Some(first) = &s.original else {
                    return Err(format!("invalid input or runner panic: {reason}"));
                };
                if reason.to_string() != first.failures[0] {
                    return Err(format!("reduction failed: {reason}"));
                }
                if let Some(w) = evaluate(case, backend, &mut s.reduction)?
                    && w.failures.contains(&first.failures[0])
                {
                    s.reduced = Some(w);
                }
                Ok(())
            }
            Err(TestError::Abort(reason)) => Err(reason.to_string()),
        }
    }
}

fn read_case(data: &[u8]) -> Result<Case, String> {
    let value: Value = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    if let Some(hash) = value.get("ruleset")
        && hash != generated::RULESET
    {
        return Err("report uses different rules, replay the standalone case explicitly".into());
    }
    let raw = value
        .pointer("/run/reduced/case")
        .or_else(|| value.pointer("/run/original/case"))
        .or_else(|| value.pointer("/run/replay").filter(|c| !c.is_null()))
        .unwrap_or(&value);
    let case: Case =
        serde_json::from_value(raw.clone()).map_err(|e| format!("no replayable case: {e}"))?;
    validate(&case)?;
    Ok(case)
}

fn execute() -> Result<bool, String> {
    let mut args = std::env::args().skip(1);
    let mut count = 10_000u32;
    let mut seed = 42u64;
    let mut out = None;
    let mut replay = None;
    let mut model = false;
    let mut explicit_generation = false;
    while let Some(arg) = args.next() {
        let mut next = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--seed" => {
                seed = next()?.parse().map_err(|_| "invalid seed")?;
                explicit_generation = true;
            }
            "--cases" => {
                count = next()?.parse().map_err(|_| "invalid number of cases")?;
                explicit_generation = true;
            }
            "--out" => out = Some(next()?),
            "--replay" => replay = Some(next()?),
            "--self-test" => model = true,
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(true);
            }
            _ => return Err(format!("unknown option {arg}\n{HELP}")),
        }
    }
    if replay.is_some() && explicit_generation {
        return Err("replay takes no seed or case count".into());
    }
    if !(1..=1_000_000).contains(&count) {
        return Err("use 1..=1000000 cases".into());
    }
    #[cfg(windows)]
    let platform = {
        let v = windows_version::OsVersion::current();
        format!("Windows {}.{}.{}", v.major, v.minor, v.build)
    };
    #[cfg(not(windows))]
    let platform = std::env::consts::OS;
    let backend: Backend = if model {
        monitor::simulate
    } else {
        #[cfg(windows)]
        {
            native::observe
        }
        #[cfg(not(windows))]
        {
            return Err("native checks need Windows. Use --self-test for a model-only run".into());
        }
    };
    let mut run = Run::default();
    let mut generation = Value::Null;
    if let Some(path) = replay {
        let data = fs::read(path).map_err(|e| e.to_string())?;
        let case = read_case(&data)?;
        let observed = backend(&case.input, case.capacity);
        let failures = check(&case, &observed, &mut run.coverage);
        if failures.is_empty() {
            run.replay = Some(case);
            run.replay_observation = Some(observed);
        } else {
            run.original = Some(Witness {
                expected_utf16: case.input.encode_utf16().collect(),
                case,
                observed,
                failures,
            });
        }
    } else {
        let examples = cases::examples();
        generation = json!({"seed":seed,"fixed_planned":examples.len(),"random_planned":count});
        for case in examples {
            if !run.fixed(case, backend)? {
                break;
            }
        }
        if run.original.is_none() {
            run.random(backend, count, seed)?;
        }
    }
    let passed = run.original.is_none();
    let report = json!({
        "schema":"creusot-windows/run/1",
        "api":"MultiByteToWideChar",
        "binding":"windows 0.101.0",
        "runner":env!("CARGO_PKG_VERSION"),
        "ruleset":generated::RULESET,
        "backend": if model {"portable-model"} else {"windows-api"},
        "platform":platform,
        "arch":std::env::consts::ARCH,
        "generation":generation,
        "outcome": if passed {"no-disagreement-observed"} else {"disagreement"},
        "run":run,
    });
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    if let Some(path) = out {
        let mut file = fs::File::create_new(&path).map_err(|e| format!("{path}: {e}"))?;
        writeln!(file, "{text}").map_err(|e| e.to_string())?;
        println!(
            "{} | {} trials | {} | {path}",
            report["backend"], run.coverage.calls, report["outcome"]
        );
    } else {
        println!("{text}");
    }
    Ok(passed)
}

fn main() -> ExitCode {
    match execute() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("wincheck: {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn incorrect(s: &str, capacity: Option<usize>) -> Observation {
        let mut o = monitor::simulate(s, capacity);
        if capacity.unwrap_or(0) == 0 {
            o.result = 0;
        }
        o
    }

    #[test]
    fn replay_retains_the_failing_property() {
        let mut run = Run::default();
        run.random(incorrect, 100, 42).unwrap();
        let original = run.original.as_ref().unwrap();
        assert_eq!(original.failures, vec!["oracle.query"]);
        let reduced = run.reduced.as_ref().unwrap();
        assert!(reduced.failures.contains(&original.failures[0]));
        assert!(reduced.case.input.chars().count() <= original.case.input.chars().count());
        let serialized =
            serde_json::to_vec(&json!({"run":run,"ruleset":generated::RULESET})).unwrap();
        let replay = read_case(&serialized).unwrap();
        assert_eq!(replay, reduced.case);
        assert!(
            evaluate(replay, incorrect, &mut Coverage::default())
                .unwrap()
                .is_some()
        );
    }
    #[test]
    fn reject_invalid_replay() {
        assert!(read_case(br#"{"input":"a","capacity":65535}"#).is_err());
        assert!(read_case(br#"{"input":"a","capacity":1,"ruleset":"other"}"#).is_err());
        assert!(read_case(br#"{"input":"","capacity":0}"#).is_err());
    }
}
