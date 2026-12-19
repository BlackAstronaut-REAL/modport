//! Generic Java source method-body extraction shared by combat recognizers.

use regex::Regex;

/// Extract method bodies by their declaration rather than relying on source-specific method names.
pub(crate) fn source_method_bodies(source: &str) -> Vec<(String, String)> {
    let stripped = crate::source::java::strip_java_comments(source);
    let signature = Regex::new(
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
