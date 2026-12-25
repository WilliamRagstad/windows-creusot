//! Export the build script's decisions without linking or invoking any Win32 API.
fn main() {
    println!(
        "{}",
        include_str!(concat!(env!("OUT_DIR"), "/testability.json"))
    );
}
