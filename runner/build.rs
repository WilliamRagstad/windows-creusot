mod codegen;

use std::{env, fs, path::PathBuf};

// Cargo tracks the specs crate as a build dependency. No paths into its
// source tree are needed, and no host Win32 functions are called here.
macro_rules! capture {
    ($($tokens:tt)*) => { quote::quote! { $($tokens)* } };
}

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=codegen");
    let contracts = windows_creusot::windows_contracts!(capture);
    let suite = codegen::compile(contracts).unwrap_or_else(|e| panic!("contract compiler: {e}"));
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("suite.rs"), suite.to_string()).unwrap();
}
