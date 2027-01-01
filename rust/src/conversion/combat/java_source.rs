//! Generic Java source method-body extraction shared by combat recognizers.

use regex::Regex;

/// Extract method bodies by their declaration rather than relying on source-specific method names.
pub(crate) fn source_method_bodies(source: &str) -> Vec<(String, String)> {
    use std::hash::{Hash, Hasher};
    use std::sync::{Arc, Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<std::collections::HashMap<u64, Arc<Vec<(String, String)>>>>> = OnceLock::new();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    source.hash(&mut hasher);
    let key = hasher.finish() ^ (source.len() as u64).rotate_left(32);
    let cache = CACHE.get_or_init(Default::default);
    if let Some(found) = cache.lock().unwrap().get(&key) { return (**found).clone(); }
    let bodies = source_method_bodies_uncached(source);
    cache.lock().unwrap().insert(key, Arc::new(bodies.clone()));
    bodies
}

fn source_method_bodies_uncached(source: &str) -> Vec<(String, String)> {
    let stripped = crate::source::java::strip_java_comments(source);
    let signature = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:(?:public|protected|private)\s+)?(?:(?:static|final|synchronized|default)\s+)*[\w.$<>\[\],?]+\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\([^{};]*\)\s*\{"
    ).unwrap();
    let mut bodies = Vec::new();
    for capture in signature.captures_iter(&stripped) {
        let Some(full) = capture.get(0) else { continue; };
        let Some(name) = capture.get(1).map(|value| value.as_str().to_owned()) else { continue; };
        let open = full.end().saturating_sub(1);
        if let Ok((body, _)) = crate::source::java::extract_balanced(&stripped, open, '{', '}') {
            bodies.push((name, body));
        }
    }
    bodies
}
