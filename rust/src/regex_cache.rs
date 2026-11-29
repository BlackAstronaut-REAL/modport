//! Process-wide regex cache.
//!
//! Many extractors build the same `Regex` on every call (per file, per block,
//! per bytecode instruction). Compiling a regex costs far more than running
//! it, so route those compiles through this cache. `Regex` clones are cheap
//! (it is internally reference-counted).

use regex::Regex;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static CACHE: OnceLock<Mutex<HashMap<String, Result<Regex, regex::Error>>>> = OnceLock::new();

/// Drop-in replacement for `Regex::new` that compiles each distinct pattern once.
pub fn cached_regex(pattern: &str) -> Result<Regex, regex::Error> {
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(found) = guard.get(pattern) {
        return found.clone();
    }
    let compiled = Regex::new(pattern);
    guard.insert(pattern.to_owned(), compiled.clone());
    compiled
}
