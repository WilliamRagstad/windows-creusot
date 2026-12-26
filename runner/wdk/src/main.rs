//! Exercise user-mode ntdll exports from the dedicated WDK contracts.
#[cfg(any(windows, test))]
mod model;
#[cfg(windows)]
mod native;

#[cfg(windows)]
fn main() {
    let output = std::env::args_os().nth(1).expect("expected output path");
    let calls = native::exercise();
    let mut rows = vec![];
    for (id, count) in &calls {
        let kind = if id.ends_with("::RtlRandomEx") || id.ends_with("::RtlRandom") {
            "domain"
        } else {
            "scenario"
        };
        rows.push(serde_json::json!({"id":id, "kind":kind, "calls":count}));
    }
    let report = serde_json::json!({"schema":1,"observations":rows});
    std::fs::write(output, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    println!(
        "WDK checked {} user-mode calls over {} Rtl functions",
        calls.values().sum::<u64>(),
        calls.len()
    );
}

#[cfg(not(windows))]
fn main() {
    panic!("Windows required for user-mode WDK scenarios");
}
