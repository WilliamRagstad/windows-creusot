mod codegen;
#[cfg(any(
    feature = "flag-tests-base",
    feature = "flag-tests-rendering",
    feature = "flag-tests-services",
    feature = "flag-tests-objects",
    feature = "flag-tests-desktop",
    feature = "flag-tests-runtime"
))]
#[path = "codegen/flags.rs"]
mod flags;

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=codegen");
    let contracts = windows_creusot::sources()
        .into_iter()
        .flat_map(|s| s.contracts)
        .collect();
    let generated = codegen::compile(contracts, &windows_creusot::logic_definitions())
        .unwrap_or_else(|e| panic!("contract compiler: {e}"));
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("suite.rs"), generated.suite.to_string()).unwrap();
    fs::write(
        out.join("automation_tests.rs"),
        generated.automation.to_string(),
    )
    .unwrap();
    let ledger = serde_json::json!({"schema": 1, "contracts": generated.contracts});
    fs::write(
        out.join("testability.json"),
        serde_json::to_string_pretty(&ledger).unwrap(),
    )
    .unwrap();
    #[cfg(any(
        feature = "flag-tests-base",
        feature = "flag-tests-rendering",
        feature = "flag-tests-services",
        feature = "flag-tests-objects",
        feature = "flag-tests-desktop",
        feature = "flag-tests-runtime"
    ))]
    {
        let flags = flags::compile(windows_creusot::flag_declarations())
            .unwrap_or_else(|e| panic!("flag compiler: {e}"));
        fs::write(out.join("flag_tests.rs"), flags.to_string()).unwrap();
    }
}
