mod codegen;
#[cfg(any(
    feature = "flag-tests-base",
    feature = "flag-tests-rendering",
    feature = "flag-tests-services",
    feature = "flag-tests-objects",
    feature = "flag-tests-desktop"
))]
#[path = "codegen/flags.rs"]
mod flags;

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=codegen");
    let contracts = windows_creusot::declarations();
    let suite = codegen::compile(contracts).unwrap_or_else(|e| panic!("contract compiler: {e}"));
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("suite.rs"), suite.to_string()).unwrap();
    #[cfg(feature = "automation-tests")]
    {
        let tests = codegen::automation::compile(windows_creusot::automation_declarations())
            .unwrap_or_else(|e| panic!("Automation compiler: {e}"));
        fs::write(out.join("automation_tests.rs"), tests.to_string()).unwrap();
    }
    #[cfg(any(
        feature = "flag-tests-base",
        feature = "flag-tests-rendering",
        feature = "flag-tests-services",
        feature = "flag-tests-objects",
        feature = "flag-tests-desktop"
    ))]
    {
        let flags = flags::compile(windows_creusot::flag_declarations())
            .unwrap_or_else(|e| panic!("flag compiler: {e}"));
        fs::write(out.join("flag_tests.rs"), flags.to_string()).unwrap();
    }
}
