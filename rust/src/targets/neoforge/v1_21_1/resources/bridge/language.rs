//! Legacy language key/value migration into NeoForge assets.

use super::*;

pub(super) fn rewrite_legacy_translation_key(key: &str, source_modid: &str, target_modid: &str) -> String {
    let mut parts: Vec<String> = key.split('.').map(str::to_owned).collect();
    if parts.len() < 2 { return key.to_owned(); }

    let kind = match parts[0].to_ascii_lowercase().as_str() {
        "item" => "item",
        "tile" | "block" => "block",
        "entity" => "entity",
        "container" => "container",
        _ => return key.to_owned(),
    };
    // Modern language keys are usually <kind>.<namespace>.<path>[.<suffix>].
    // Do not rewrite vanilla/dependency namespaces while migrating legacy
    // <kind>.<unlocalized-name>.name keys.
    if parts.len() >= 4 {
        let namespace = parts[1].split_once(':').map(|(namespace, _)| namespace).unwrap_or(&parts[1]);
        if !namespace.eq_ignore_ascii_case(source_modid)
            && !namespace.eq_ignore_ascii_case(target_modid) {
            return key.to_owned();
        }
    }
    let last = parts.last().map(|value| value.to_ascii_lowercase()).unwrap_or_default();
    let legacy_suffix = matches!(last.as_str(), "name" | "desc" | "description" | "tooltip" | "info");
    if legacy_suffix { parts.pop(); }

    if parts.len() < 2 { return key.to_owned(); }
    let mut identifiers = parts.into_iter().skip(1).collect::<Vec<_>>();
    if identifiers.is_empty() { return key.to_owned(); }

    if let Some(first) = identifiers.first().cloned() {
        if first.eq_ignore_ascii_case(source_modid) && !source_modid.is_empty() {
            identifiers.remove(0);
        } else if let Some((namespace, path)) = first.split_once(':') {
            if namespace.eq_ignore_ascii_case(source_modid) || source_modid.is_empty()
                || namespace.eq_ignore_ascii_case(target_modid) {
                identifiers[0] = path.to_owned();
            }
        }
    }
    if identifiers.is_empty() { return key.to_owned(); }

    let has_legacy_name_suffix = last == "name";
    let has_legacy_description_suffix = matches!(last.as_str(), "desc" | "description" | "tooltip" | "info");
    let had_source_namespace = key.split('.').nth(1).is_some_and(|part| {
        part.eq_ignore_ascii_case(source_modid) || part.eq_ignore_ascii_case(target_modid)
    }) || key.split('.').nth(1).is_some_and(|part| {
        part.split_once(':').is_some_and(|(namespace, _)| {
            namespace.eq_ignore_ascii_case(source_modid) || namespace.eq_ignore_ascii_case(target_modid)
        })
    });

    if has_legacy_name_suffix || has_legacy_description_suffix || had_source_namespace {
        let mut output = format!("{kind}.{target_modid}.{}", identifiers.join("."));
        if has_legacy_description_suffix {
            output.push('.');
            output.push_str(&last);
        }
        output
    } else {
        key.to_owned()
    }
}

pub(super) fn rewrite_language_payload(value: Value, source_modid: &str, target_modid: &str) -> Value {
    match value {
        Value::Object(values) => {
            let mut output = serde_json::Map::new();
            for (key, value) in values {
                let rewritten = rewrite_legacy_translation_key(&key, source_modid, target_modid);
                output.entry(rewritten).or_insert_with(|| {
                    rewrite_language_payload(value, source_modid, target_modid)
                });
            }
            Value::Object(output)
        }
        Value::Array(values) => Value::Array(values.into_iter()
            .map(|value| rewrite_language_payload(value, source_modid, target_modid)).collect()),
        other => other,
    }
}

pub(super) fn decode_legacy_lang_value(value: &str) -> String {
    let mut output = String::new();
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' { output.push(ch); continue; }
        match chars.next() {
            Some('n') => output.push('\n'),
            Some('r') => output.push('\r'),
            Some('t') => output.push('\t'),
            Some('"') => output.push('"'),
            Some('\\') => output.push('\\'),
            Some('u') => {
                let digits: String = chars.by_ref().take(4).collect();
                if let Ok(code) = u32::from_str_radix(&digits, 16) {
                    if let Some(decoded) = char::from_u32(code) { output.push(decoded); }
                }
            }
            Some(other) => { output.push('\\'); output.push(other); }
            None => output.push('\\'),
        }
    }
    output
}

pub(super) fn merge_legacy_lang_file(
    source: &Path,
    destination: &Path,
    source_modid: &str,
    target_modid: &str,
) -> Result<()> {
    let bytes = fs::read(source).with_context(|| format!("Reading legacy language file {}", source.display()))?;
    let text = String::from_utf8_lossy(&bytes);
    let mut values = if destination.is_file() {
        serde_json::from_slice::<Value>(&fs::read(destination)?)
            .ok().and_then(|value| value.as_object().cloned()).unwrap_or_default()
    } else {
        serde_json::Map::new()
    };
    for line in text.lines() {
        let line = line.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let Some((key, value)) = line.split_once('=') else { continue };
        let key = rewrite_legacy_translation_key(key.trim(), source_modid, target_modid);
        values.entry(key).or_insert_with(|| Value::String(decode_legacy_lang_value(value.trim())));
    }
    write_json(destination, &Value::Object(values))
}

