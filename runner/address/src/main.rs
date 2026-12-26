//! Exercise only local WinSock conversions and owned manual-reset events.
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
        rows.push(serde_json::json!({"id":id, "kind":"scenario", "calls":count}));
    }
    let report = serde_json::json!({"schema":1,"observations":rows});
    std::fs::write(output, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    println!(
        "WinSock checked {} calls over {} local functions",
        calls.values().sum::<u64>(),
        calls.len()
    );
}

#[cfg(not(windows))]
fn main() {
    panic!("Windows required for local WinSock scenarios");
}
