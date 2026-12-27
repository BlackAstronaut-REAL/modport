//! Shared Java identifier/literal and model-part naming helpers.
//!
//! These helpers are independent of MCreator workspace output and are used
//! by model emitters across target namespaces.

use anyhow::{bail, Result};
use serde::Serialize;
use std::collections::HashSet;

use crate::model::Part;

#[derive(Debug, Clone, Serialize)]
pub struct McreatorAnimationRecord {
    pub field: String,
    pub source_name: String,
    pub length: f64,
    pub channel_count: usize,
    pub helper_count: usize,
    pub walking: bool,
    pub looping: bool,
}

pub(crate) fn java_identifier(value: &str, fallback: &str) -> String {
    const KEYWORDS: &[&str] = &[
        "abstract", "assert", "boolean", "break", "byte", "case", "catch", "char", "class",
        "const", "continue", "default", "do", "double", "else", "enum", "extends", "final",
        "finally", "float", "for", "goto", "if", "implements", "import", "instanceof", "int",
        "interface", "long", "native", "new", "package", "private", "protected", "public",
        "return", "short", "static", "strictfp", "super", "switch", "synchronized", "this",
        "throw", "throws", "transient", "try", "void", "volatile", "while", "record", "sealed",
    ];
    let mut result: String = value.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() || ch == '_' || ch == '$' { ch } else { '_' })
        .collect();
    if result.is_empty() { result = fallback.to_owned(); }
    if result.chars().next().map(|ch| ch.is_ascii_digit()).unwrap_or(false) {
        result.insert(0, '_');
    }
    if KEYWORDS.contains(&result.as_str()) { result.push('_'); }
    result
}

pub(crate) fn java_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

pub(crate) fn java_float(value: f64) -> Result<String> {
    if !value.is_finite() { bail!("Cannot emit a non-finite Java float literal."); }
    let value = if value.abs() < 5e-8 { 0.0 } else { value };
    let mut text = format!("{value:.7}");
    while text.contains('.') && text.ends_with('0') { text.pop(); }
    if text.ends_with('.') { text.push('0'); }
    if !text.contains('.') { text.push_str(".0"); }
    Ok(format!("{text}F"))
}


pub(crate) fn part_identifiers(parts: &[Part]) -> Vec<String> {
    let mut used = HashSet::<String>::new();
    parts.iter().enumerate().map(|(index, part)| {
        let base = java_identifier(
            if part.variable.is_empty() { &part.name } else { &part.variable },
            &format!("part{index}"),
        );
        let mut candidate = base.clone();
        let mut suffix = 2usize;
        while candidate.eq_ignore_ascii_case("root") || !used.insert(candidate.to_ascii_lowercase()) {
            candidate = format!("{base}_{suffix}");
            suffix += 1;
        }
        candidate
    }).collect()
}
