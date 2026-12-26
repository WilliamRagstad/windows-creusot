//! Developer-only native tests, compiled separately from wincheck.
#![cfg(all(
    windows,
    any(
        feature = "flag-tests-base",
        feature = "flag-tests-rendering",
        feature = "flag-tests-services",
        feature = "flag-tests-objects",
        feature = "flag-tests-desktop",
        feature = "flag-tests-runtime"
    )
))]

mod support;

use proptest::{
    prelude::*,
    test_runner::{Config, RngSeed, TestCaseResult, TestRunner},
};

// One shared driver avoids duplicating the Proptest engine per projected type.
// Casting a uniform 64-bit draw to each representation covers its entire domain.
// Include zero, all bits set, common sign boundaries and correlated masks.
fn flag_cases(name: &str, methods: &[&str], check: fn(u64, u64) -> TestCaseResult) {
    let boundaries = prop::sample::select(vec![
        0,
        1,
        0x80,
        0xff,
        0x8000,
        0xffff,
        0x8000_0000,
        0xffff_ffff,
        u64::MAX,
    ]);
    let strategy = prop_oneof![
        5 => any::<(u64, u64)>(),
        2 => (boundaries.clone(), boundaries),
        2 => any::<u64>().prop_map(|a| (a, a)),
        1 => any::<u64>().prop_map(|a| (a, !a)),
    ];
    let mut runner = TestRunner::new(Config {
        cases: 512,
        rng_seed: RngSeed::Fixed(42),
        failure_persistence: None,
        ..Config::default()
    });
    let calls = std::cell::Cell::new(0);
    runner
        .run(&strategy, |(a, b)| {
            check(a, b)?;
            calls.set(calls.get() + 1);
            Ok(())
        })
        .unwrap_or_else(|err| panic!("{name} (seed 42): {err}"));
    for method in methods {
        support::observed(&format!("{name}::{method}"), calls.get());
    }
}

include!(concat!(env!("OUT_DIR"), "/flag_tests.rs"));
