mod cli;
mod runtime;
mod strategies;
mod generated {
    include!(concat!(env!("OUT_DIR"), "/suite.rs"));
}

use cli::{HELP, Options};
use runtime::{Report, SCHEMA, parse_replay};
use serde_json::json;
use std::{fs, io::Write, process::ExitCode};

fn execute() -> Result<bool, String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if matches!(args.as_slice(), [flag] if flag == "-h" || flag == "--help") {
        println!("{HELP}");
        return Ok(true);
    }
    let options = Options::parse(args.into_iter())?;
    let suite = generated::suite();
    if options.list {
        for entry in suite {
            println!("{}", entry.name);
        }
        return Ok(true);
    }
    let platform = cli::platform(options.expect_build, !options.dry_run)?;
    let replay = options
        .replay
        .as_ref()
        .map(|path| {
            let bytes = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            parse_replay(&bytes)
        })
        .transpose()?;
    let selected = replay
        .as_ref()
        .map(|r| r.api.as_str())
        .or(options.api.as_deref());
    let mut reports = Vec::new();
    for entry in suite {
        if selected.is_some_and(|s| s != entry.name) {
            continue;
        }
        let report = (entry.run)(&options, replay.as_ref().map(|r| r.input.clone()))?;
        reports.push(report);
        if !reports.last().unwrap().passed() {
            break;
        }
    }
    if reports.is_empty() {
        return Err(format!("unknown contract {selected:?}, try --list"));
    }
    let passed = reports.iter().all(Report::passed);
    let outcome = if options.dry_run {
        "inputs-only"
    } else if passed {
        "no-disagreement-observed"
    } else {
        "disagreement"
    };
    let report = json!({
        "schema": SCHEMA, "platform":platform,
        "runner":env!("CARGO_PKG_VERSION"), "outcome":outcome,
        "seed":replay.is_none().then_some(options.seed),
        "replay":replay.is_some(),
        "contracts":reports,
    });
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    if let Some(path) = options.out {
        let mut file = fs::File::create_new(&path).map_err(|e| format!("{path}: {e}"))?;
        writeln!(file, "{text}").map_err(|e| e.to_string())?;
        println!("{outcome} | {path}");
        for entry in report["contracts"].as_array().unwrap() {
            println!(
                "{} | {} accepted | {} calls | {} shrink calls",
                entry["api"], entry["accepted"], entry["calls"], entry["shrink_calls"]
            );
        }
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
