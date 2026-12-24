use serde_json::{Value, json};
use std::collections::HashSet;
use std::env::consts::{ARCH, OS};

pub const HELP: &str = "\
wincheck [--api NAME | --shard N/M] [--seed N] [--cases N] [OPTIONS]
wincheck --replay FILE [OPTIONS]
wincheck --list [--shard N/M]

By default, run 10000 cases per contract on Windows with seed 42.
Use --list to print qualified API paths. Short names must be unique.
Use --shard N/M to run or list one of M path partitions, numbered from 1.

Options for generated and replayed inputs
  --dry-run          Check inputs and requires only. Skip native calls and ensures.
  --expect-build N   Require this Windows build number, ignoring the revision.
  --out FILE         Write the JSON report to a new file.";

#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct Shard {
    index: u32,
    total: u32,
}

impl Shard {
    fn parse(value: &str) -> Result<Self, String> {
        let invalid = "expected --shard N/M with 1 <= N <= M";
        let part = |s: &str| {
            if !s.bytes().all(|b| b.is_ascii_digit()) {
                return Err(invalid);
            }
            s.parse::<u32>().map_err(|_| invalid)
        };
        let (index, total) = value.split_once('/').ok_or(invalid)?;
        let (index, total) = (part(index)?, part(total)?);
        if index == 0 || index > total {
            return Err(invalid.into());
        }
        Ok(Self { index, total })
    }

    pub fn contains(self, path: &str) -> bool {
        // FNV-1a 64 over UTF-8 keeps partitions stable across hosts,
        // Rust toolchains and changes to registration order.
        let hash = path.bytes().fold(0xcbf29ce484222325_u64, |h, byte| {
            (h ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        });
        1 + hash % u64::from(self.total) == u64::from(self.index)
    }
}

#[derive(Debug)]
pub struct Options {
    pub seed: u64,
    pub cases: u32,
    pub out: Option<String>,
    pub replay: Option<String>,
    pub api: Option<String>,
    pub shard: Option<Shard>,
    pub expect_build: Option<u32>,
    pub dry_run: bool,
    pub list: bool,
}

impl Options {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut options = Self {
            seed: 42,
            cases: 10_000,
            out: None,
            replay: None,
            api: None,
            shard: None,
            expect_build: None,
            dry_run: false,
            list: false,
        };
        let mut seen = HashSet::new();
        while let Some(flag) = args.next() {
            if seen.contains(&flag) {
                return Err(format!("duplicate option {flag}"));
            }
            let mut value = || {
                args.next()
                    .filter(|s| !s.is_empty() && !s.starts_with("--"))
                    .ok_or_else(|| format!("{flag} requires a value"))
            };
            match flag.as_str() {
                "--seed" => options.seed = value()?.parse().map_err(|_| "invalid --seed")?,
                "--cases" => {
                    options.cases = value()?.parse().map_err(|_| "invalid --cases")?;
                    if options.cases == 0 {
                        return Err("--cases must be positive".into());
                    }
                }
                "--out" => options.out = Some(value()?),
                "--replay" => options.replay = Some(value()?),
                "--api" => options.api = Some(value()?),
                "--shard" => options.shard = Some(Shard::parse(&value()?)?),
                "--expect-build" => {
                    options.expect_build =
                        Some(value()?.parse().map_err(|_| "invalid --expect-build")?);
                }
                "--dry-run" => options.dry_run = true,
                "--list" => options.list = true,
                _ => return Err(format!("unknown option {flag}\n{HELP}")),
            }
            seen.insert(flag);
        }
        if options.list && seen.len() != 1 + usize::from(options.shard.is_some()) {
            return Err("only --shard can be combined with --list".into());
        }
        if options.shard.is_some() && (options.api.is_some() || options.replay.is_some()) {
            return Err("--shard cannot be combined with --api or --replay".into());
        }
        if options.replay.is_some()
            && (seen.contains("--seed") || seen.contains("--cases") || options.api.is_some())
        {
            return Err("--replay cannot be combined with --seed, --cases or --api".into());
        }
        Ok(options)
    }
}

pub fn platform(expect_build: Option<u32>, need_windows: bool) -> Result<Value, String> {
    if !cfg!(windows) && (need_windows || expect_build.is_some()) {
        return Err(
            "native checks and --expect-build require Windows. Use --dry-run to check inputs only"
                .into(),
        );
    }
    #[cfg(windows)]
    {
        let version = windows_version::OsVersion::current();
        if let Some(expected) = expect_build
            && version.build != expected
        {
            return Err(format!(
                "expected Windows build {expected}, found {}",
                version.build
            ));
        }
        Ok(json!({
            "os": OS,
            "arch": ARCH,
            "major": version.major,
            "minor": version.minor,
            "build": version.build,
            "revision": windows_version::revision(),
            "server": windows_version::is_server(),
        }))
    }
    #[cfg(not(windows))]
    Ok(json!({ "os": OS, "arch": ARCH }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Options, String> {
        Options::parse(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn defaults_and_generation_options() {
        let defaults = parse(&[]).unwrap();
        assert_eq!((defaults.seed, defaults.cases), (42, 10_000));
        assert!(!defaults.dry_run && !defaults.list);
        assert!(parse(&["--list"]).unwrap().list);
        let options = parse(&["--api", "Example", "--seed", "0", "--cases", "1"]).unwrap();
        assert_eq!(options.api.as_deref(), Some("Example"));
        assert_eq!((options.seed, options.cases), (0, 1));
    }

    #[test]
    fn replay_accepts_shared_options_and_rejects_explicit_generation_defaults() {
        let options = parse(&[
            "--dry-run",
            "--replay",
            "case.json",
            "--expect-build",
            "20348",
            "--out",
            "my report.json",
        ])
        .unwrap();
        assert!(options.dry_run);
        assert_eq!(options.replay.as_deref(), Some("case.json"));
        assert_eq!(options.expect_build, Some(20348));
        assert_eq!(options.out.as_deref(), Some("my report.json"));
        for args in [
            &["--seed", "42", "--replay", "case.json"][..],
            &["--replay", "case.json", "--cases", "10000"],
            &["--replay", "case.json", "--api", "Example"],
            &["--list", "--replay", "case.json"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn malformed_arguments_are_errors() {
        for args in [
            &["--cases", "0"][..],
            &["--cases", "4294967296"],
            &["--seed", "-1"],
            &["--expect-build", "20348.1"],
            &["--api", ""],
            &["--out", "--dry-run"],
            &["--replay"],
            &["--unknown"],
            &["--out", "a", "--out", "b"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn shard_syntax_and_conflicts() {
        for value in [
            "",
            "/",
            "1",
            "1/",
            "/1",
            "+1/2",
            "0/1",
            "2/1",
            "1/0",
            "1/2/3",
            "1/4294967296",
            "1/-1",
            " 1/2",
        ] {
            assert!(parse(&["--shard", value]).is_err(), "{value}");
        }
        for args in [
            ["--shard", "1/2", "--api", "A"],
            ["--replay", "a.json", "--shard", "1/2"],
            ["--shard", "1/2", "--shard", "2/2"],
        ] {
            assert!(parse(&args).is_err());
        }
        let options = parse(&["--list", "--shard", "2/3"]).unwrap();
        assert_eq!(json!(options.shard), json!({"index":2,"total":3}));
    }

    #[test]
    fn partition_is_total_disjoint_and_reproducible() {
        let shards = (1..=13)
            .map(|index| Shard { index, total: 13 })
            .collect::<Vec<_>>();
        let mut counts = [0; 13];
        for i in 0..1000 {
            let path = format!("windows::Win32::Group{}::Api{}", i / 100, i % 100);
            let owners = shards
                .iter()
                .filter(|s| s.contains(&path))
                .collect::<Vec<_>>();
            assert_eq!(owners.len(), 1);
            counts[owners[0].index as usize - 1] += 1;
        }
        assert!(counts.into_iter().all(|n| n > 0));
        // FNV-1a 64 test vector for 'a' = af63dc4c8601ec8c.
        assert!(Shard::parse("13/16").unwrap().contains("a"));
    }

    #[cfg(not(windows))]
    #[test]
    fn portable_checks_cannot_claim_windows_coverage() {
        assert_eq!(
            platform(None, false).unwrap(),
            json!({"os": OS, "arch": ARCH})
        );
        assert!(platform(None, true).is_err());
        assert!(platform(Some(20348), false).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn expected_build_must_match_even_for_dry_runs() {
        let build = windows_version::OsVersion::current().build;
        let host = platform(Some(build), true).unwrap();
        assert_eq!(host["build"], build);
        assert!(host["server"].is_boolean());
        assert!(host["revision"].is_u64());
        assert!(platform(Some(build.wrapping_add(1)), false).is_err());
    }
}
