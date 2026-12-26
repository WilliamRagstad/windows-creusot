//! Emit one row only after a generated native test has passed all its assertions.
use std::{fs::OpenOptions, io::Write, sync::Mutex};

pub fn observed(id: &str, calls: usize) {
    let Some(path) = std::env::var_os("WC_OBSERVATIONS") else {
        return;
    };
    static LOCK: Mutex<()> = Mutex::new(());
    let _guard = LOCK.lock().unwrap();
    let mut log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    let row = serde_json::json!({"id": id, "calls": calls, "kind": "contract"});
    writeln!(log, "{row}").unwrap();
}
