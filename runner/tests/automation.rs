//! The native campaign is independent of the standalone wincheck CLI.
#![cfg(all(windows, feature = "automation-tests"))]
use proptest::{
    prelude::*,
    test_runner::{Config, RngSeed, TestCaseResult, TestRunner},
};
use windows::Win32::Foundation::VARIANT_BOOL;

fn conversion_cases(name: &str, check: impl Fn(u64) -> TestCaseResult) {
    // Include successes even for narrow destinations. Keep arbitrary full-width inputs.
    let strategy = prop_oneof![
        any::<u64>(),
        any::<u8>().prop_map(u64::from),
        prop::sample::select(vec![
            0,
            1,
            127,
            128,
            255,
            256,
            32767,
            32768,
            65535,
            65536,
            i32::MAX as u64,
            u32::MAX as u64,
            i64::MAX as u64,
            u64::MAX
        ]),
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
