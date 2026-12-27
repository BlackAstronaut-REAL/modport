//! Optional stage timing: set `MODPORT_TIMING=1` and each call prints how long the previous stage took.

use std::sync::Mutex;
use std::time::Instant;

static LAST: Mutex<Option<(Instant, String)>> = Mutex::new(None);

pub fn lap(next: &str) {
    if std::env::var_os("MODPORT_TIMING").is_none() {
        return;
    }
    let now = Instant::now();
    let mut last = LAST.lock().unwrap();
    if let Some((started, name)) = last.take() {
        eprintln!("[timing] {name}: {:.2}s", (now - started).as_secs_f64());
    }
    *last = Some((now, next.to_owned()));
}
