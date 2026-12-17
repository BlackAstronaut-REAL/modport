//! Shared NeoForge Java literal formatting helpers used by target runtime emitters.

pub(crate) fn java_float_literal(value: f32) -> String {
    let mut rendered = format!("{value:.6}");
    while rendered.contains('.') && rendered.ends_with('0') { rendered.pop(); }
    if rendered.ends_with('.') { rendered.push('0'); }
    format!("{rendered}F")
}

pub(crate) fn java_string_literal(value: &str) -> String {
    format!("\\\"{}\\\"", value.replace('\\\\', "\\\\\\\\").replace('"', "\\\\\"").replace('\\n', "\\\\n"))
}
