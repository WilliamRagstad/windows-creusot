//! The native campaign is independent of the standalone wincheck CLI.
#![cfg(all(windows, feature = "automation-tests"))]
mod support;

use proptest::{
    prelude::*,
    test_runner::{Config, RngSeed, TestCaseResult, TestRunner},
};
use windows::Win32::Foundation::VARIANT_BOOL;

fn conversion_cases(name: &str, check: impl Fn(u64) -> TestCaseResult) {
    // Exercise every representability boundary deterministically before fuzzing.
    // Negative words become signed inputs by the same narrowing cast as random words.
    let mut edges = vec![0, 1, u64::MAX];
    for maximum in [
        i8::MAX as u64,
        u8::MAX as u64,
        i16::MAX as u64,
        u16::MAX as u64,
        i32::MAX as u64,
        u32::MAX as u64,
        i64::MAX as u64,
    ] {
        edges.extend([maximum, maximum + 1, !maximum, (!maximum) - 1]);
    }
    for &word in &edges {
        check(word).unwrap_or_else(|err| panic!("{name} (word {word:#x}): {err}"));
    }
    let strategy = prop_oneof![
        any::<u64>(),
        any::<u8>().prop_map(u64::from),
        prop::sample::select(edges),
    ];
    TestRunner::new(Config {
        cases: 512,
        rng_seed: RngSeed::Fixed(42),
        failure_persistence: None,
        ..Config::default()
    })
    .run(&strategy, check)
    .unwrap_or_else(|err| panic!("{name} (seed 42): {err}"));
}

include!(concat!(env!("OUT_DIR"), "/automation_tests.rs"));
