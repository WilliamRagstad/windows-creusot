mod codegen;
#[cfg(feature = "flag-tests")]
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
    #[cfg(feature = "flag-tests")]
    {
        let flags = flags::compile(windows_creusot::flag_declarations())
            .unwrap_or_else(|e| panic!("flag compiler: {e}"));
        fs::write(out.join("flag_tests.rs"), flags.to_string()).unwrap();
    }
}
