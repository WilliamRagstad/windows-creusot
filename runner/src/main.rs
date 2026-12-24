mod cli;
mod runtime;
mod strategies;
mod generated {
    include!(concat!(env!("OUT_DIR"), "/suite.rs"));
}

use cli::{HELP, Options, Shard};
use runtime::{Descriptor, Report, SCHEMA, parse_replay};
use serde_json::json;
use std::{fs, io::Write, process::ExitCode};

// Resolve against the full catalog before any native calls. This also handles
// replay files created before API names were fully qualified.
fn select(
    suite: &mut Vec<Descriptor>,
    name: Option<&str>,
    shard: Option<Shard>,
) -> Result<(), String> {
    if let Some(name) = name {
        suite.retain(|d| d.name == name || d.name.rsplit("::").next() == Some(name));
        match suite.len() {
            0 => return Err(format!("unknown contract {name:?}, try --list")),
            1 => {}
            _ => {
                return Err(format!(
                    "ambiguous contract {name:?}, specify a qualified path from --list"
                ));
            }
        }
    }
    if let Some(shard) = shard {
        suite.retain(|d| shard.contains(d.name));
        if suite.is_empty() {
            return Err("empty shard, reduce the shard count or use --list".into());
        }
    }
    Ok(())
}

fn execute() -> Result<bool, String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if matches!(args.as_slice(), [flag] if flag == "-h" || flag == "--help") {
        println!("{HELP}");
        return Ok(true);
    }
    let options = Options::parse(args.into_iter())?;
    let mut suite = generated::suite();
    if options.list {
        select(&mut suite, None, options.shard)?;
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
    select(&mut suite, selected, options.shard)?;
    let mut reports = Vec::new();
    for entry in suite {
        let report = (entry.run)(&options, replay.as_ref().map(|r| r.input.clone()))?;
        reports.push(report);
        if !reports.last().unwrap().passed() {
            break;
        }
    }
    if reports.is_empty() {
        return Err("no contracts enabled".into());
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
        "binding":"windows@0.101.0",
        "runner":env!("CARGO_PKG_VERSION"), "outcome":outcome,
        "seed":replay.is_none().then_some(options.seed),
        "replay":replay.is_some(),
        "shard":options.shard,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Vec<Descriptor> {
        [
            "windows::One::Api",
            "windows::Two::Api",
            "windows::Two::Unique",
        ]
        .map(|name| Descriptor {
            name,
            run: |_, _| unreachable!(),
        })
        .into()
    }

    #[test]
    fn api_and_replay_selection_reject_ambiguity() {
        for name in ["Api", "Unknown", "One::Api"] {
            assert!(select(&mut catalog(), Some(name), None).is_err());
        }
        for (name, expected) in [
            ("windows::One::Api", "windows::One::Api"),
            ("Unique", "windows::Two::Unique"),
        ] {
            let mut entries = catalog();
            select(&mut entries, Some(name), None).unwrap();
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].name, expected);
        }
    }

    #[test]
    fn no_success_for_empty_shards() {
        let shard = Options::parse(["--shard".to_string(), "1/1".to_string()].into_iter())
            .unwrap()
            .shard;
        assert!(select(&mut vec![], None, shard).is_err());
        let mut entries = catalog();
        select(&mut entries, None, shard).unwrap();
        assert_eq!(entries.len(), 3);
    }
}
