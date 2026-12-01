use anyhow::{bail, Context, Result};
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use crate::bytecode::{
    decode_instructions, parse_method_descriptor, ClassFile, ConstantPoolEntry, ConstantValue,
    Instruction, JvmType, MemberInfo,
};
use crate::compiled_registry::CompiledRegistryIndex;

#[derive(Debug, Clone, Serialize)]
pub struct BlockSource {
    pub class_name: String,
    pub superclass: String,
    pub registry_name: String,
    pub source_path: String,
    #[serde(skip)]
    pub source_text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BlockExportRecord {
    pub class_name: String,
    pub element_name: String,
    pub registry_name: String,
    pub render_type: i64,
    pub textures: BTreeMap<String, String>,
    pub source_resources: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BlockWorkspaceExportReport {
    pub workspace_file: PathBuf,
    pub discovered: usize,
    pub exported: usize,
    pub skipped: usize,
    pub records: Vec<BlockExportRecord>,
    pub warnings: Vec<String>,
}

fn simple_name(value: &str) -> String {
    value.rsplit('.').next().unwrap_or(value).rsplit('$').next().unwrap_or(value).to_owned()
}

fn snake(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut out = String::new();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            let next_lower = chars.get(index + 1).is_some_and(|next| next.is_ascii_lowercase());
            if previous.is_ascii_lowercase() || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase() && next_lower) {
                out.push('_');
            }
        }
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
    }
    let out = out.trim_matches('_').to_owned();
    if out.is_empty() { "converted_block".to_owned() } else { out }
}

fn pascal(value: &str) -> String {
    let mut out = String::new();
    let mut upper = true;
    for ch in value.chars() {
        if !ch.is_ascii_alphanumeric() {
            upper = true;
        } else if upper {
            out.push(ch.to_ascii_uppercase());
            upper = false;
        } else {
            out.push(ch);
        }
    }
    if out.is_empty() { out = "ConvertedBlock".to_owned(); }
    if out.chars().next().is_some_and(|ch| ch.is_ascii_digit()) {
        out.insert_str(0, "Block");
    }
    out
}

fn normalize_registry(value: &str) -> String {
    let mut value = value.trim().trim_matches('"').trim_matches('\'').to_owned();
    if let Some((_, path)) = value.split_once(':') {
        value = path.to_owned();
    }
    value.trim_matches('/').replace('/', "_").replace('-', "_").to_ascii_lowercase()
}

fn compact(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn files_java(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for root in roots {
        if !root.is_dir() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|value| value.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("java")) {
                files.push(entry.into_path());
            }
        }
    }
    files.sort();
    files.dedup();
    files
}

fn strip_comments(source: &str) -> String {
    crate::source::java::strip_java_comments(source)
}

fn class_headers(source: &str) -> Vec<(String, String, String)> {
    let regex = crate::regex_cache::cached_regex(
        r"\b(?:(?:public|protected|private|abstract|final|static)\s+)*class\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*(?:<[^>{}]*>)?\s+extends\s+([A-Za-z_$][A-Za-z0-9_$.]*)"
    ).unwrap();
    regex.captures_iter(source).filter_map(|capture| {
        let declaration = capture.get(0)?;
        let open = declaration.end() + source[declaration.end()..].find('{')?;
        let (_, end) = crate::source::java::extract_balanced(source, open, '{', '}').ok()?;
        Some((
            capture.get(1)?.as_str().to_owned(),
            simple_name(capture.get(2)?.as_str()),
            source[declaration.start()..end].to_owned(),
        ))
    }).collect()
}

fn constructor_assignments(source: &str) -> Vec<(String, String)> {
    let regex = crate::regex_cache::cached_regex(
        r"\b([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:(?:\([A-Za-z_$][\w.$<>?, \[\]]*\)\s*)|\(*\s*)new\s+([A-Za-z_$][A-Za-z0-9_$.]*)\s*\("
    ).unwrap();
    regex.captures_iter(source).filter_map(|capture| {
        Some((capture.get(1)?.as_str().to_owned(), simple_name(capture.get(2)?.as_str())))
    }).collect()
}

fn java_registration_calls(source: &str, wanted: &[&str]) -> Vec<(String, String)> {
    use crate::source::java::extract_balanced;
    let source = strip_comments(source);
    let bytes = source.as_bytes();
    let mut found = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'"' || bytes[index] == b'\'' {
            let quote = bytes[index];
            index += 1;
            while index < bytes.len() {
                if bytes[index] == b'\\' {
                    index = (index + 2).min(bytes.len());
                } else if bytes[index] == quote {
                    index += 1;
                    break;
                } else {
                    index += 1;
                }
            }
            continue;
        }
        if bytes[index].is_ascii_alphabetic() || bytes[index] == b'_' || bytes[index] == 36 {
            let start = index;
            index += 1;
            while index < bytes.len()
                && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_' || bytes[index] == 36) {
                index += 1;
            }
            let name = &source[start..index];
            if !wanted.contains(&name) { continue; }
            let mut open = index;
            while open < bytes.len() && bytes[open].is_ascii_whitespace() { open += 1; }
            if open >= bytes.len() || bytes[open] != b'(' { continue; }
            if let Ok((arguments, end)) = extract_balanced(&source, open, '(', ')') {
                found.push((name.to_owned(), arguments));
                index = end;
            }
            continue;
        }
        index += 1;
    }
    found
}

fn quoted_values(source: &str) -> Vec<String> {
    let regex = crate::regex_cache::cached_regex(r#"\"([^\"\\]*(?:\\.[^\"\\]*)*)\""#).unwrap();
    regex.captures_iter(source)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect()
}

fn field_registry_map(source: &str) -> BTreeMap<String, String> {
    use crate::source::java::split_top_level;
    let mut result = BTreeMap::new();
    for (_call, raw_args) in java_registration_calls(source, &["registerBlock", "registerItem"]) {
        let args = split_top_level(&raw_args, ',');
        if args.len() < 2 { continue; }
        let field = args[0].trim().rsplit('.').next().unwrap_or("").trim();
        let values = quoted_values(&args[1]);
        let Some(raw_registry) = values.last() else { continue };
        let registry = normalize_registry(raw_registry);
        if !field.is_empty() && !registry.is_empty() {
            result.insert(field.to_owned(), registry);
        }
    }
    result
}

fn modern_block_registrations(source: &str) -> Vec<(String, String)> {
    let regex = crate::regex_cache::cached_regex(
        r#"(?s)\b(?:BLOCKS|BLOCK_REGISTRY)\s*\.\s*register\s*\(\s*"([^"]+)"\s*,\s*([^;]{0,1600})"#
    ).unwrap();
    let constructor = crate::regex_cache::cached_regex(r"\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*)\s*\(").unwrap();
    let factory = crate::regex_cache::cached_regex(r"\b([A-Za-z_$][A-Za-z0-9_$.]*)\s*::\s*new\b").unwrap();
    let mut result = Vec::new();
    for capture in regex.captures_iter(source) {
        let registry = normalize_registry(capture.get(1).unwrap().as_str());
        let body = capture.get(2).map(|value| value.as_str()).unwrap_or("");
        if registry.is_empty() { continue; }
        let mut classes = BTreeSet::new();
        classes.extend(constructor.captures_iter(body).filter_map(|c| c.get(1).map(|v| simple_name(v.as_str()))));
        classes.extend(factory.captures_iter(body).filter_map(|c| c.get(1).map(|v| simple_name(v.as_str()))));
        for class in classes {
            result.push((class, registry.clone()));
        }
    }
    result
}

pub fn is_plant_source(source: &BlockSource) -> bool {
    let superclass = source.superclass.to_ascii_lowercase();
    let class = source.class_name.to_ascii_lowercase();
    [
        "blockflower", "blockbush", "blockcrops", "blocksapling",
        "blocktallgrass", "blockplant", "blockreed", "flowerblock",
        "saplingblock", "cropblock", "bushblock", "tallgrassblock",
    ].iter().any(|token| superclass.contains(token))
        || ["plant", "sapling", "flower", "bush", "crop", "reed", "tallgrass"]
            .iter().any(|token| class.contains(token))
}

fn is_block_class(superclass: &str, parents: &BTreeMap<String, String>, depth: usize) -> bool {
    if depth > 12 { return false; }
    let parent = simple_name(superclass);
    let lower = parent.to_ascii_lowercase();

    // Legacy Forge mods frequently introduce intermediate bases named
    // BlockBase, BlockOre, BlockFluid, BlockContainer, etc. They do not end
    // with "Block", so the former suffix-only check silently discarded every
    // registered subclass that extended one of these bases.
    if lower.starts_with("itemblock")
        || lower.contains("blockitem")
        || lower.contains("blockentity")
        || lower.contains("blockstate")
        || lower.contains("blockpos")
        || lower.contains("blockbehaviour")
        || lower.contains("blockbehavior")
    {
        return false;
    }
    if lower == "block"
        || lower.starts_with("block")
        || lower.ends_with("block")
        || ["blockflower","blockbush","blockcrops","blocksapling","blocktallgrass","blockplant","blockreed","flowerblock","saplingblock","cropblock","bushblock","tallgrassblock"].iter().any(|token| lower.contains(token))
    {
        return true;
    }
    parents.get(&parent).is_some_and(|next| is_block_class(next, parents, depth + 1))
}

/// Resolve a Block constructor or registered static field from one argument
/// of a legacy registerBlock call. Some mods register inline instances, while
/// others wrap them in helper expressions or pass name/instance in reverse order.
fn registered_block_class(expression: &str, field_classes: &BTreeMap<String, String>) -> Option<String> {
    let constructor = crate::regex_cache::cached_regex(r"\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*)\s*\(").ok()?;
    if let Some(class) = constructor.captures(expression)
        .and_then(|capture| capture.get(1))
        .map(|value| simple_name(value.as_str()))
    {
        return Some(class);
    }

    let class_literal = crate::regex_cache::cached_regex(r"\b([A-Za-z_$][A-Za-z0-9_$.]*)\s*\.\s*class\b").ok()?;
    if let Some(class) = class_literal.captures(expression)
        .and_then(|capture| capture.get(1))
        .map(|value| simple_name(value.as_str()))
    {
        return Some(class);
    }

    let field = expression.trim().trim_end_matches(';').rsplit('.').next()?.trim();
    field_classes.get(field).cloned()
}

/// Recover registrations whose block instance is passed directly rather than
/// first being assigned to a static field. The normal field map remains useful
/// for legacy drop recovery, so this augments rather than replaces it.
fn legacy_block_registrations(
    source: &str,
    field_classes: &BTreeMap<String, String>,
) -> Vec<(String, String)> {
    use crate::source::java::split_top_level;
    let mut output = Vec::new();
    for (_, raw_arguments) in java_registration_calls(source, &["registerBlock"]) {
        let arguments = split_top_level(&raw_arguments, ',');
        let registry = arguments.iter()
            .flat_map(|argument| quoted_values(argument))
            .find_map(|value| {
                let normalized = normalize_registry(&value);
                (!normalized.is_empty()).then_some(normalized)
            });
        let Some(registry) = registry else { continue };
        let class_name = arguments.iter()
            .find_map(|argument| registered_block_class(argument, field_classes));
        if let Some(class_name) = class_name {
            output.push((class_name, registry));
        }
    }
    output
}


#[derive(Debug, Clone, PartialEq)]
enum CompiledBlockValue {
    Number(f64),
    Text(String),
    Enum(String),
    Lambda { owner: String, method: String },
    This,
    Unknown,
}

fn compiled_block_literal(class: &ClassFile, instruction: &Instruction) -> Option<CompiledBlockValue> {
    let op = instruction.opcode;
    let number = match op {
        0x02..=0x08 => Some((op as i32 - 0x03) as f64),
        0x09..=0x0a => Some((op as i32 - 0x09) as f64),
        0x0b..=0x0d => Some((op as i32 - 0x0b) as f64),
        0x0e..=0x0f => Some((op as i32 - 0x0e) as f64),
        0x10 => instruction.operands.first().map(|value| *value as i8 as f64),
        0x11 => instruction.operands.get(..2)
            .map(|bytes| i16::from_be_bytes([bytes[0], bytes[1]]) as f64),
        _ => None,
    };
    if let Some(value) = number {
        return Some(CompiledBlockValue::Number(value));
    }
    if !matches!(op, 0x12 | 0x13 | 0x14) {
        return None;
    }
    let index = if op == 0x12 {
        *instruction.operands.first()? as u16
    } else {
        u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
    };
    match class.constant(index)? {
        ConstantValue::Integer(value) => Some(CompiledBlockValue::Number(value as f64)),
        ConstantValue::Float(value) => Some(CompiledBlockValue::Number(value as f64)),
        ConstantValue::Long(value) => Some(CompiledBlockValue::Number(value as f64)),
        ConstantValue::Double(value) => Some(CompiledBlockValue::Number(value)),
        ConstantValue::String(value) => Some(CompiledBlockValue::Text(value)),
        ConstantValue::Class(value) => Some(CompiledBlockValue::Enum(value)),
    }
}

fn compiled_block_local_load(instruction: &Instruction) -> Option<usize> {
    let op = instruction.opcode;
    if (0x15..=0x19).contains(&op) {
        return instruction.operands.first().map(|value| *value as usize);
    }
    match op {
        0x1a..=0x1d => Some((op - 0x1a) as usize),
        0x1e..=0x21 => Some((op - 0x1e) as usize),
        0x22..=0x25 => Some((op - 0x22) as usize),
        0x26..=0x29 => Some((op - 0x26) as usize),
        0x2a..=0x2d => Some((op - 0x2a) as usize),
        _ => None,
    }
}

fn compiled_block_local_store(instruction: &Instruction) -> Option<usize> {
    let op = instruction.opcode;
    if (0x36..=0x3a).contains(&op) {
        return instruction.operands.first().map(|value| *value as usize);
    }
    match op {
        0x3b..=0x3e => Some((op - 0x3b) as usize),
        0x3f..=0x42 => Some((op - 0x3f) as usize),
        0x43..=0x46 => Some((op - 0x43) as usize),
        0x47..=0x4a => Some((op - 0x47) as usize),
        0x4b..=0x4e => Some((op - 0x4b) as usize),
        _ => None,
    }
}

fn compiled_block_pop(stack: &mut Vec<CompiledBlockValue>) -> CompiledBlockValue {
    stack.pop().unwrap_or(CompiledBlockValue::Unknown)
}

fn compiled_block_pop_args(
    stack: &mut Vec<CompiledBlockValue>,
    count: usize,
) -> Vec<CompiledBlockValue> {
    let split = stack.len().saturating_sub(count);
    let mut values = stack.split_off(split);
    if values.len() < count {
        let mut prefix = vec![CompiledBlockValue::Unknown; count - values.len()];
        prefix.append(&mut values);
        values = prefix;
    }
    values
}

fn compiled_block_number(value: Option<&CompiledBlockValue>) -> Option<f64> {
    match value? {
        CompiledBlockValue::Number(number) if number.is_finite() => Some(*number),
        _ => None,
    }
}

fn compiled_block_bool(value: Option<&CompiledBlockValue>) -> Option<bool> {
    match value? {
        CompiledBlockValue::Number(number) if *number == 0.0 => Some(false),
        CompiledBlockValue::Number(number) if *number == 1.0 => Some(true),
        CompiledBlockValue::Number(_) => None,
        _ => None,
    }
}

fn compiled_block_enum(value: Option<&CompiledBlockValue>) -> Option<String> {
    match value? {
        CompiledBlockValue::Enum(value) => Some(value.rsplit('/').next().unwrap_or(value).replace('
    let files = files_java(source_roots);
    let mut texts = Vec::<String>::new();
    let mut class_texts = BTreeMap::<String, String>::new();
    let mut class_paths = BTreeMap::<String, PathBuf>::new();
    let mut parents = BTreeMap::<String, String>::new();
    let mut field_classes = BTreeMap::<String, String>::new();

    for path in &files {
        let Ok(bytes) = fs::read(path) else { continue };
        let text = strip_comments(&String::from_utf8_lossy(&bytes));
        for (class, parent, class_source) in class_headers(&text) {
            class_texts.entry(class.clone()).or_insert(class_source);
            class_paths.entry(class.clone()).or_insert_with(|| path.clone());
            parents.insert(class, parent);
        }
        for (field, class) in constructor_assignments(&text) {
            field_classes.insert(field, class);
        }
        texts.push(text);
    }

    let combined = texts.join("\n");
    let compiled = crate::compiled_registry::scan_compiled_registrations(source_roots)?;
    for (class, info) in &compiled.classes {
        class_paths.entry(class.clone()).or_insert_with(|| info.path.clone());
        parents.entry(class.clone()).or_insert_with(|| info.superclass.clone());
    }
    let field_ids = field_registry_map(&combined);
    let mut class_ids = BTreeMap::<String, BTreeSet<String>>::new();

    for (field, class) in &field_classes {
        if let Some(registry) = field_ids.get(field) {
            class_ids.entry(class.clone()).or_default().insert(registry.clone());
        }
    }
    for (class, registry) in legacy_block_registrations(&combined, &field_classes) {
        class_ids.entry(class).or_default().insert(registry);
    }
    for (class, registry) in modern_block_registrations(&combined) {
        class_ids.entry(class).or_default().insert(registry);
    }
    for (class, registries) in &compiled.registries {
        class_ids.entry(class.clone()).or_default().extend(registries.iter().cloned());
    }

    let mut output = Vec::new();
    for (class, registries) in class_ids {
        let Some(superclass) = parents.get(&class) else { continue };
        if !is_block_class(superclass, &parents, 0) { continue; }
        let mut source_text = class_texts.get(&class).cloned().unwrap_or_default();
        // Include only this block's source and its custom ancestor chain. This
        // preserves inherited constructor settings without leaking sibling blocks.
        let mut parent_name = simple_name(superclass);
        let mut visited_parents = HashSet::<String>::new();
        for _ in 0..12 {
            if parent_name.is_empty() || !visited_parents.insert(parent_name.clone()) {
                break;
            }
            if let Some(parent_source) = class_texts.get(&parent_name)
                .filter(|text| !text.trim().is_empty())
            {
                source_text.push('\n');
                source_text.push_str(parent_source);
            }
            let Some(next) = parents.get(&parent_name) else { break };
            parent_name = simple_name(next);
        }
        source_text.push_str(&compiled_block_property_source(&compiled, &class));
        let Some(source_path) = class_paths.get(&class) else { continue };
        for registry in registries {
            let source = BlockSource {
                class_name:class.clone(),
                superclass:superclass.clone(),
                registry_name:registry,
                source_path:source_path.to_string_lossy().replace('\\', "/"),
                source_text:source_text.clone(),
            };
            output.push(source);
        }
    }
    output.sort_by(|a,b| a.registry_name.cmp(&b.registry_name).then(a.class_name.cmp(&b.class_name)));
    Ok(output)
}

fn definition_template(root: &Path) -> Result<Value> {
    let elements = root.join("elements");
    if elements.is_dir() {
        let mut candidates: Vec<PathBuf> = fs::read_dir(elements)?.filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("json"))
            .collect();
        candidates.sort();
        for path in candidates {
            let Ok(bytes) = fs::read(&path) else { continue };
            let Ok(value) = serde_json::from_slice::<Value>(&bytes) else { continue };
            if value.get("_type").and_then(Value::as_str) == Some("block")
                && value.get("definition").is_some_and(Value::is_object) {
                return Ok(value);
            }
        }
    }
    serde_json::from_str(include_str!("../assets/mcreator_templates/BlockSchema.mod.json"))
        .context("Parsing embedded MCreator block schema")
}

fn workspace_file(root: &Path) -> Result<PathBuf> {
    let mut candidates = Vec::<(i64,usize,PathBuf)>::new();
    for entry in fs::read_dir(root)? {
        let path=entry?.path();
        if path.extension().and_then(|value|value.to_str()) != Some("mcreator") { continue; }
        let Ok(bytes)=fs::read(&path) else {continue};
        let Ok(value)=serde_json::from_slice::<Value>(&bytes) else {continue};
        if !value.get("workspaceSettings").is_some_and(Value::is_object)
            || !value.get("mod_elements").is_some_and(Value::is_array) { continue; }
        candidates.push((
            value.get("mcreatorVersion").and_then(Value::as_i64).unwrap_or(0),
            value.get("mod_elements").and_then(Value::as_array).map(Vec::len).unwrap_or(0),
            path
        ));
    }
    candidates.sort_by_key(|(version,count,path)|(*version,*count,path.to_string_lossy().to_ascii_lowercase()));
    candidates.pop().map(|(_,_,path)|path)
        .ok_or_else(||anyhow::anyhow!("No valid .mcreator workspace file in {}",root.display()))
}

fn number_after(source: &str, patterns: &[&str]) -> Option<f64> {
    for pattern in patterns {
        let regex=crate::regex_cache::cached_regex(pattern).ok()?;
        if let Some(capture)=regex.captures(source) {
            if let Some(value)=capture.get(1).and_then(|m|m.as_str().parse::<f64>().ok()) {
                if value.is_finite() {return Some(value);}
            }
        }
    }
    None
}


fn builder_method_present(source: &str, method: &str) -> bool {
    let pattern = format!(r"(?i)\.\s*{}\s*\(\s*\)", regex::escape(method));
    crate::regex_cache::cached_regex(&pattern)
        .is_ok_and(|expression| expression.is_match(source))
}

fn builder_enum_argument(source: &str, method: &str) -> Option<String> {
    let pattern = format!(
        r"(?i)\.\s*{}\s*\(\s*((?:[A-Za-z_$][\w$]*\s*\.\s*)*[A-Za-z_$][\w$]*)\s*\)",
        regex::escape(method),
    );
    crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().split_whitespace().collect::<String>())
}

fn builder_enum_value(source: &str, method: &str) -> Option<String> {
    let pattern = format!(
        r"(?i)\.\s*{}\s*\(\s*(?:[A-Za-z_$][\w$]*\s*\.\s*)*([A-Za-z_$][\w$]*)\s*\)",
        regex::escape(method),
    );
    crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_uppercase())
}

fn builder_boolean_predicate(source: &str, method: &str) -> Option<bool> {
    let pattern = format!(
        r"(?is)\.\s*{}\s*\(\s*(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*->\s*(true|false)",
        regex::escape(method),
    );
    let raw = crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)?
        .get(1)?
        .as_str();
    Some(raw.eq_ignore_ascii_case("true"))
}

fn block_sound_type(source_text: &str) -> Option<&'static str> {
    if source_text.contains("woodSoundType") {
        return Some("WOOD");
    }

    // 1.7.10 and 1.8.9 use Block.soundTypeStone / soundTypeWood / etc.
    // 1.12.2 uses setSoundType(SoundType.*), which is matched below.
    let legacy_pattern = crate::regex_cache::cached_regex(
        r"(?i)(?:\bBlock\s*\.\s*)?soundType([A-Za-z0-9_]+)\b",
    ).ok()?;
    if let Some(raw) = legacy_pattern.captures(source_text).and_then(|capture| capture.get(1)) {
        return Some(match raw.as_str().to_ascii_uppercase().as_str() {
            "STONE" => "STONE",
            "WOOD" => "WOOD",
            "GRAVEL" => "GRAVEL",
            "GRASS" => "GRASS",
            "PISTON" => "PISTON",
            "METAL" => "METAL",
            "GLASS" => "GLASS",
            "CLOTH" => "WOOL",
            "SAND" => "SAND",
            "SNOW" => "SNOW",
            "LADDER" => "LADDER",
            "ANVIL" => "ANVIL",
            _ => "STONE",
        });
    }
    if crate::regex_cache::cached_regex(r"(?i)\b(?:Block\s*\.\s*)?SLIME_SOUND\b")
        .ok()?.is_match(source_text)
    {
        return Some("SLIME");
    }

    let pattern = crate::regex_cache::cached_regex(
        r"(?:net\.minecraft\.world\.level\.block\.)?SoundType\.([A-Za-z0-9_]+)",
    ).ok()?;
    let raw = pattern.captures(source_text)?.get(1)?.as_str().to_ascii_uppercase();
    Some(match raw.as_str() {
        "STONE" => "STONE",
        "GRASS" | "WET_GRASS" => "GRASS",
        "WOOD" => "WOOD",
        "LEAVES" => "LEAVES",
        "GRAVEL" => "GRAVEL",
        "GLASS" => "GLASS",
        "METAL" => "METAL",
        "PISTON" => "PISTON",
        "CLOTH" => "WOOL",
        "SAND" => "SAND",
        "SNOW" => "SNOW",
        "LADDER" => "LADDER",
        "ANVIL" => "ANVIL",
        "SLIME_BLOCK" => "SLIME",
        "HONEY_BLOCK" => "HONEY",
        "NETHERRACK" => "NETHERRACK",
        "NETHER_BRICKS" => "NETHER_BRICKS",
        "BONE_BLOCK" => "BONE",
        "NETHERITE_BLOCK" => "NETHERITE",
        "BAMBOO" | "BAMBOO_SAPLING" => "BAMBOO",
        "CROP" | "FLOWERING_AZALEA" | "FUNGUS" => "PLANT",
        "ROOTED_DIRT" => "GROUND",
        "SCULK" => "SCULK",
        "CANDLE" => "CANDLE",
        "AMETHYST" => "AMETHYST",
        "COPPER" => "COPPER",
        "POWDER_SNOW" => "POWDER_SNOW",
        _ => "STONE",
    })
}



fn compact_sound_token(value: &str) -> String {
    value.chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase())
        .collect()
}

/// Port of the old exporter sound inventory scoring. MCreator workspaces
/// store imported sound events as sound_elements; retain each exact element
/// name so the target schema can bind it without inventing a resource ID.
fn infer_block_sound_event(source_text: &str, registry: &str, workspace: &Value) -> Option<String> {
    let inventory = workspace.get("sound_elements").and_then(Value::as_array)?;
    let source_compact = compact_sound_token(source_text);
    let registry_compact = compact_sound_token(registry);
    let role_terms = ["step", "walk", "foot", "stone", "grass", "wood", "metal", "block"];
    let mut best: Option<(i32, String)> = None;

    for item in inventory {
        let Some(name) = item.get("name").and_then(Value::as_str)
            .map(str::trim).filter(|name| !name.is_empty()) else { continue };
        let candidate_compact = compact_sound_token(name);
        let candidate_lower = name.to_ascii_lowercase();
        let mut score = 0;

        if !registry_compact.is_empty()
            && (candidate_compact.contains(&registry_compact)
                || registry_compact.contains(&candidate_compact))
        {
            score += 8;
        }
        if role_terms.iter().any(|term| source_compact.contains(term)) {
            score += 5;
        }
        if role_terms.iter().any(|term| candidate_lower.contains(term)) {
            score += 4;
        }
        let shared_characters = candidate_compact.chars().collect::<BTreeSet<_>>()
            .into_iter().filter(|ch| source_compact.contains(*ch)).count();
        score += shared_characters.min(5) as i32;

        if best.as_ref().is_none_or(|(best_score, _)| score > *best_score) {
            best = Some((score, name.to_owned()));
        }
    }
    best.map(|(_, name)| name)
}

fn apply_block_sound_bindings(
    definition: &mut Map<String, Value>,
    source_text: &str,
    registry: &str,
    workspace: &Value,
) {
    let has_inventory = workspace.get("sound_elements").and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty());
    if !has_inventory {
        return;
    }

    let sound = block_sound_type(source_text)
        .map(str::to_owned)
        .or_else(|| infer_block_sound_event(source_text, registry, workspace))
        .unwrap_or_else(|| "STONE".to_owned());
    definition.insert("soundOnStep".to_owned(), json!(sound));
    definition.insert("isCustomSoundType".to_owned(), json!(false));
    for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
        definition.insert(key.to_owned(), json!(""));
    }
}


/// Recover the statically identifiable ItemStack emitted by a block's drop
/// routine. Dynamic loot tables remain untouched instead of guessing an item.
fn resolve_block_drop_reference(
    raw_reference: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Option<String> {
    let mut reference = raw_reference.trim().trim_end_matches(';').trim().to_owned();
    if reference.is_empty() {
        return None;
    }

    // Item.getItemFromBlock(Blocks.X) is common in legacy getItemDropped overrides.
    if let Some(position) = reference.find("getItemFromBlock") {
        let open = reference[position..].find('(').map(|offset| position + offset)?;
        let (arguments, _) =
            crate::source::java::extract_balanced(&reference, open, '(', ')').ok()?;
        reference = crate::source::java::split_top_level(&arguments, ',')
            .first()?.trim().to_owned();
    }

    if reference.eq_ignore_ascii_case("null")
        || reference.eq_ignore_ascii_case("Items.AIR")
        || reference.eq_ignore_ascii_case("Blocks.AIR")
    {
        return Some(String::new());
    }

    let field = reference.rsplit('.').next().unwrap_or(reference.as_str()).trim();
    if field.eq_ignore_ascii_case("this") || field.eq_ignore_ascii_case("self") {
        return Some(String::new());
    }

    // Explicit vanilla registry owners stay canonical.
    if let Some((owner, name)) = reference.split_once('.') {
        if owner.eq_ignore_ascii_case("Items") || owner.eq_ignore_ascii_case("Blocks") {
            return Some(format!("Items.{name}"));
        }
    }

    let registries = field_registry_map.iter()
        .find(|(registered_field, _)| registered_field.eq_ignore_ascii_case(field))
        .map(|(_, registries)| registries)?;
    let registry = registries.iter().next()?;
    let token = registry.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch.to_ascii_uppercase() } else { '_' })
        .collect::<String>();
    Some(format!("Items.{token}"))
}

fn extract_block_drop(
    source_text: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Option<(String, i64)> {
    if source_text.contains("Collections.emptyList") {
        return Some((String::new(), 0));
    }

    // Newer legacy sources often construct ItemStacks directly in getDrops().
    let constructor = crate::regex_cache::cached_regex(r"\bnew\s+ItemStack\s*\(").ok()?;
    if let Some(found) = constructor.find(source_text) {
        let open = source_text[found.start()..found.end()].rfind('(')? + found.start();
        let (raw_arguments, _) =
            crate::source::java::extract_balanced(source_text, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&raw_arguments, ',');
        let raw_reference = arguments.first()?.trim();
        let count = match arguments.get(1) {
            Some(value) => value.trim().parse::<i64>().ok()?.max(0),
            None => 1,
        };
        let reference = resolve_block_drop_reference(raw_reference, field_registry_map)?;
        return Some((reference, count));
    }

    // 1.7.10–1.12.2 commonly override getItemDropped() and quantityDropped()
    // independently. Only static return references/counts are safely portable.
    let item_method = crate::regex_cache::cached_regex(
        r"(?s)\bgetItemDropped\s*\([^)]*\)\s*\{(?P<body>[^{}]*)\}",
    ).ok()?;
    let body = item_method.captures(source_text)
        .and_then(|capture| capture.name("body"))
        .map(|capture| capture.as_str())?;
    let return_statement = crate::regex_cache::cached_regex(r"(?s)\breturn\s+([^;]+);").ok()?;
    let raw_reference = return_statement.captures(body)
        .and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str().trim())?;
    let reference = resolve_block_drop_reference(raw_reference, field_registry_map)?;

    let count = if reference.is_empty() {
        0
    } else {
        let quantity_method = crate::regex_cache::cached_regex(
            r"(?s)\bquantityDropped\s*\([^)]*\)\s*\{\s*return\s+(\d+)\s*;",
        ).ok()?;
        quantity_method.captures(source_text)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<i64>().ok())
            .unwrap_or(1)
            .max(0)
    };
    Some((reference, count))
}


fn apply_block_drop_updates(
    definition: &mut Map<String, Value>,
    source_text: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> bool {
    let Some((drop, amount)) = extract_block_drop(source_text, field_registry_map) else {
        return false;
    };
    definition.insert("customDrop".to_owned(), json!(drop));
    definition.insert("dropAmount".to_owned(), json!(amount));
    definition.insert("useLootTableForDrops".to_owned(), json!(false));
    true
}

/// Extract source-authored block settings for the desktop content editor.
/// These values mirror the fields used by the native MCreator block builder,
/// but remain separate metadata so the browser does not present them as lore.
pub fn source_block_properties(source: &BlockSource) -> Map<String, Value> {
    source_block_properties_with_registry_map(source, &BTreeMap::new())
}

pub fn source_block_properties_with_registry_map(
    source: &BlockSource,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Map<String, Value> {
    let text = &source.source_text;
    let mut properties = Map::new();

    let source_hardness = number_after(text, &[
        r"(?i)\.strength\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.destroyTime\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.hardness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"\bsetHardness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let unbreakable = crate::regex_cache::cached_regex(r"(?i)\bsetBlockUnbreakable\s*\(\s*\)")
        .expect("static legacy unbreakable block regex")
        .is_match(text)
        || source_hardness.is_some_and(|value| value < 0.0);
    let hardness = if unbreakable {
        -1.0
    } else {
        source_hardness.unwrap_or(1.0).max(0.0)
    };
    let modern_resistance = number_after(text, &[
        r"(?i)\.strength\s*\(\s*-?\d+(?:\.\d+)?[fFdD]?\s*,\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.explosionResistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.resistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let legacy_resistance = number_after(text, &[
        r"\bsetResistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    // Forge multiplies the legacy setter argument by three internally.
    let resistance = modern_resistance
        .or_else(|| legacy_resistance.map(|value| value * 3.0))
        .unwrap_or(1.0)
        .max(0.0);
    let friction = number_after(text, &[
        r"(?i)\.friction\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.slipperiness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\b(?:this\s*\.\s*)?slipperiness\s*=\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?s)\bgetSlipperiness\s*\([^)]*\)\s*\{[^{}]*\breturn\s+(-?\d+(?:\.\d+)?)[fFdD]?\s*;",
    ]).map(|value| value.clamp(0.0, 1.0));
    let speed_factor = number_after(text, &[
        r"(?i)\.speedFactor\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.velocityMultiplier\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]).map(|value| value.clamp(0.0, 100.0));
    let jump_factor = number_after(text, &[
        r"(?i)\.jumpFactor\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.jumpVelocityMultiplier\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]).map(|value| value.clamp(0.0, 100.0));
    let modern_light = number_after(text, &[
        r"(?i)\.lightLevel\s*\(\s*\(\s*\)\s*->\s*(?:\(\s*)?(-?\d+)",
        r"(?i)\.lightLevel\s*\(\s*(?:\(\s*[A-Za-z_$][\w$]*\s*\)|[A-Za-z_$][\w$]*)\s*->\s*(?:\(\s*)?(-?\d+)",
    ]);
    let legacy_light = number_after(text, &[
        r"\bsetLightLevel\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let light = if let Some(value) = modern_light {
        value.clamp(0.0, 15.0)
    } else {
        (legacy_light.unwrap_or(0.0).clamp(0.0, 1.0) * 15.0).floor()
    };

    properties.insert("hardness".to_owned(), json!(hardness));
    properties.insert("unbreakable".to_owned(), json!(unbreakable));
    properties.insert("resistance".to_owned(), json!(resistance));
    if let Some(friction) = friction {
        properties.insert("friction".to_owned(), json!(friction));
    }
    if let Some(speed_factor) = speed_factor {
        properties.insert("speed_factor".to_owned(), json!(speed_factor));
    }
    if let Some(jump_factor) = jump_factor {
        properties.insert("jump_factor".to_owned(), json!(jump_factor));
    }
    properties.insert("light_level".to_owned(), json!(light));

    for (property, methods) in [
        ("no_collision", &["noCollission", "noCollision"][..]),
        ("no_occlusion", &["noOcclusion"][..]),
        ("ignited_by_lava", &["ignitedByLava"][..]),
        ("is_air", &["air"][..]),
        ("replaceable", &["replaceable"][..]),
        ("force_solid_on", &["forceSolidOn"][..]),
        ("force_solid_off", &["forceSolidOff"][..]),
        ("no_terrain_particles", &["noTerrainParticles"][..]),
        ("dynamic_shape", &["dynamicShape"][..]),
        ("no_loot_table", &["noLootTable"][..]),
        ("liquid", &["liquid"][..]),
    ] {
        if methods.iter().any(|method| builder_method_present(text, method)) {
            properties.insert(property.to_owned(), json!(true));
        }
    }

    for (property, method) in [
        ("emissive_rendering", "emissiveRendering"),
        ("is_suffocating", "isSuffocating"),
        ("is_view_blocking", "isViewBlocking"),
        ("is_redstone_conductor", "isRedstoneConductor"),
        ("has_post_process", "hasPostProcess"),
        ("is_valid_spawn", "isValidSpawn"),
    ] {
        if let Some(value) = builder_boolean_predicate(text, method) {
            properties.insert(property.to_owned(), json!(value));
        }
    }

    if let Some(value) = builder_enum_argument(text, "mapColor") {
        properties.insert("map_color".to_owned(), json!(value));
    }
    for (property, method) in [
        ("push_reaction", "pushReaction"),
        ("instrument", "instrument"),
        ("offset_type", "offsetType"),
    ] {
        if let Some(value) = builder_enum_value(text, method) {
            properties.insert(property.to_owned(), json!(value));
        }
    }
    let harvest_level = number_after(text, &[
        r#"(?i)\bsetHarvestLevel\s*\(\s*["'][^"']+["']\s*,\s*(\d+)"#,
        r#"(?i)\bharvestLevel\s*\(\s*(\d+)"#,
    ]).unwrap_or(0.0).clamp(0.0, 10.0) as u32;
    properties.insert("harvest_level".to_owned(), json!(harvest_level));
    properties.insert(
        "has_gravity".to_owned(),
        json!(
            text.contains("SandBlock")
                || text.contains("FallingBlock")
                || text.contains("BlockFalling")
                || source.superclass.contains("FallingBlock")
                || source.superclass.contains("BlockFalling")
                || source.class_name.contains("Sand")
        ),
    );
    properties.insert(
        "waterloggable".to_owned(),
        json!(text.contains("waterlogged") || text.contains("WATERLOGGED")),
    );
    properties.insert("has_block_item".to_owned(), json!(true));
    properties.insert("max_stack_size".to_owned(), json!(64));
    properties.insert(
        "requires_correct_tool".to_owned(),
        json!(text.contains("setHarvestLevel") || text.contains("requiresCorrectToolForDrops")),
    );
    let legacy_random_ticks = crate::regex_cache::cached_regex(r"(?i)\bsetTickRandomly\s*\(\s*(true|false)\s*\)")
        .expect("static legacy random tick flag regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().eq_ignore_ascii_case("true"));
    let legacy_random_tick_call = crate::regex_cache::cached_regex(r"(?i)\bsetTickRandomly\s*\(")
        .expect("static legacy random tick setter regex")
        .is_match(text);
    let random_ticks = legacy_random_ticks.unwrap_or_else(|| {
        legacy_random_tick_call || text.contains("randomTicks") || text.contains("tickRandomly")
    });
    properties.insert("random_ticks".to_owned(), json!(random_ticks));
    if !properties.contains_key("replaceable") {
        properties.insert(
            "replaceable".to_owned(),
            json!(text.contains("replaceable") || text.contains("REPLACEABLE")),
        );
    }
    if let Some(value) = number_after(text, &[r"\bsetLightOpacity\s*\(\s*(\d+)\s*\)"]) {
        properties.insert("light_opacity".to_owned(), json!(value as i64));
    }

    if let Some(sound) = block_sound_type(text) {
        properties.insert("step_sound".to_owned(), json!(sound));
    }

    let destroy_tool = if text.contains("BlockTags.MINEABLE_WITH_PICKAXE") || text.contains("pickaxe") {
        Some("Pickaxe")
    } else if text.contains("BlockTags.MINEABLE_WITH_AXE") || text.contains("axe") {
        Some("Axe")
    } else if text.contains("BlockTags.MINEABLE_WITH_SHOVEL") || text.contains("shovel") {
        Some("Shovel")
    } else {
        None
    };
    if let Some(tool) = destroy_tool {
        properties.insert("destroy_tool".to_owned(), json!(tool));
    }
    if let Some((drop, amount)) = extract_block_drop(text, field_registry_map) {
        properties.insert("custom_drop".to_owned(), json!(drop));
        properties.insert("drop_amount".to_owned(), json!(amount));
        properties.insert("use_loot_table_for_drops".to_owned(), json!(false));
    }
    properties
}

fn block_display(registry: &str) -> String {
    registry.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars=word.chars();
            match chars.next() {
                Some(first) => {
                    let mut out=first.to_ascii_uppercase().to_string();
                    out.extend(chars.map(|ch|ch.to_ascii_lowercase()));
                    out
                },
                None => String::new()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn placeholder_png() -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+iZ1sAAAAASUVORK5CYII="
    ).expect("embedded PNG is valid")
}

/// Build a native MCreator block element from recovered source properties and model-derived fields.
pub fn build_block_element(
    template: &Value,
    source: &BlockSource,
    model_info: &Value,
    texture_fields: &BTreeMap<String,String>,
    imported_fv: i64,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> (Value, Vec<String>) {
    let mut definition=template.get("definition").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut warnings=Vec::new();
    let registry=&source.registry_name;

    definition.insert("name".to_owned(),json!(block_display(registry)));
    definition.insert("creativeTabs".to_owned(),json!(["BUILDING_BLOCKS"]));
    let recovered = source_block_properties_with_registry_map(source, field_registry_map);
    let mcreator_hardness = recovered.get("hardness").and_then(Value::as_f64).unwrap_or(1.0).max(0.0);
    definition.insert("hardness".to_owned(), json!(mcreator_hardness));
    definition.insert("resistance".to_owned(), recovered.get("resistance").cloned().unwrap_or(json!(1.0)));
    let light = recovered.get("light_level").and_then(Value::as_f64).unwrap_or(0.0);
    definition.insert("luminance".to_owned(),json!({"fixedValue":light}));
    definition.insert("hasGravity".to_owned(),recovered.get("has_gravity").cloned().unwrap_or(json!(false)));
    definition.insert("isWaterloggable".to_owned(),recovered.get("waterloggable").cloned().unwrap_or(json!(false)));
    definition.insert("hasBlockItem".to_owned(),json!(true));
    definition.insert("maxStackSize".to_owned(),json!(64));
    definition.insert("rarity".to_owned(),json!("COMMON"));

    for key in ["renderType","customModelName","texture","textureTop","textureBottom","textureLeft","textureFront","textureRight","textureBack"] {
        if let Some(value)=model_info.get(key) {
            definition.insert(key.to_owned(),value.clone());
        }
    }
    // Cross/crop geometry is a pair of alpha-cutout planes, not an opaque
    // cube. Without these fields MCreator renders the texture background and
    // marks the block as an occluding full cube, hiding the block below it.
    let is_cross_model = model_info.get("renderType").and_then(Value::as_i64) == Some(12)
        || model_info.get("customModelName").and_then(Value::as_str) == Some("Cross model");
    if is_cross_model {
        definition.insert("hasTransparency".to_owned(), json!(true));
        definition.insert("transparencyType".to_owned(), json!("CUTOUT"));
        definition.insert("hasCustomOpacity".to_owned(), json!(true));
        definition.insert("lightOpacity".to_owned(), json!(0));
    }
    for (key,value) in texture_fields {
        definition.insert(key.clone(),json!(value));
    }
    if let Some(texture)=texture_fields.get("texture") {
        definition.insert("itemTexture".to_owned(),json!(texture));
        definition.insert("particleTexture".to_owned(),json!(texture));
    }

    if let Some(value) = recovered.get("light_opacity") {
        definition.insert("lightOpacity".to_owned(), value.clone());
    }
    if recovered.get("requires_correct_tool").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("requiresCorrectTool".to_owned(),json!(true));
    }
    if let Some(value) = recovered.get("destroy_tool") {
        definition.insert("destroyTool".to_owned(), value.clone());
    }
    if recovered.get("random_ticks").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("tickRandomly".to_owned(), json!(true));
    }
    if recovered.get("replaceable").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("isReplaceable".to_owned(), json!(true));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_PICKAXE") || source.source_text.contains("pickaxe") {
        definition.insert("destroyTool".to_owned(),json!("Pickaxe"));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_AXE") || source.source_text.contains("axe") {
        definition.insert("destroyTool".to_owned(),json!("Axe"));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_SHOVEL") || source.source_text.contains("shovel") {
        definition.insert("destroyTool".to_owned(),json!("Shovel"));
    }
    if source.source_text.contains("randomTicks") || source.source_text.contains("tickRandomly") {
        definition.insert("tickRandomly".to_owned(),json!(true));
    }
    if source.source_text.contains("replaceable") || source.source_text.contains("REPLACEABLE") {
        definition.insert("isReplaceable".to_owned(),json!(true));
    }
    if model_info.as_object().is_none_or(Map::is_empty) {
        warnings.push("No block model/blockstate JSON could be resolved; template render defaults were retained.".to_owned());
    }
    let has_static_drop = apply_block_drop_updates(&mut definition, &source.source_text, field_registry_map);
    if !has_static_drop && (source.source_text.contains("getDrops") || source.source_text.contains("getDrop")) {
        warnings.push("Custom block drop behavior was detected but could not be reduced to a static ItemStack; its loot behavior needs manual reconstruction.".to_owned());
    }

    let fv=template.get("_fv").and_then(Value::as_i64).unwrap_or(imported_fv).clamp(0,89);
    (json!({"_fv":fv,"_type":"block","definition":definition}),warnings)
}

/// Export registered Java block classes with blockstate/model JSON and texture resources.
pub fn export_blocks_to_workspace(
    source_roots:&[PathBuf],
    workspace_root:&Path,
    source_modid:&str,
    imported_fv:i64
)->Result<BlockWorkspaceExportReport>{
    let workspace_root=fs::canonicalize(workspace_root).unwrap_or_else(|_|workspace_root.to_path_buf());
    let workspace_file=workspace_file(&workspace_root)?;
    let bytes=fs::read(&workspace_file)?;
    let mut workspace:Value=serde_json::from_slice(&bytes)?;
    let target_modid=workspace.get("workspaceSettings").and_then(|v|v.get("modid")).and_then(Value::as_str)
        .filter(|s|!s.trim().is_empty()).unwrap_or("converted_mod").to_owned();
    let discovered: Vec<BlockSource> = discover_block_sources(source_roots)?
        .into_iter()
        .filter(|source| !is_plant_source(source))
        .collect();
    let template=definition_template(&workspace_root)?;
    let field_registry_map = crate::recipe_bridge::source_field_registered_names(source_roots, source_modid);
    let localization = crate::localization::LocalizationCatalog::load(source_roots, &field_registry_map);
    let creative_tabs = crate::localization::CreativeTabCatalog::load(source_roots);

    let mut report=BlockWorkspaceExportReport{
        workspace_file:workspace_file.clone(),discovered:discovered.len(),exported:0,skipped:0,records:Vec::new(),warnings:Vec::new()
    };
    let mut existing=HashSet::<String>::new();
    let mut used=HashSet::<String>::new();
    for item in workspace.get("mod_elements").and_then(Value::as_array).into_iter().flatten(){
        if item.get("type").and_then(Value::as_str)==Some("block"){
            existing.insert(item.get("registry_name").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase());
        }
        if let Some(name)=item.get("name").and_then(Value::as_str){used.insert(name.to_ascii_lowercase());}
    }

    let texture_root=workspace_root.join("src/main/resources/assets").join(&target_modid).join("textures");
    let output_elements=workspace_root.join("elements");
    fs::create_dir_all(&texture_root)?;
    fs::create_dir_all(&output_elements)?;

    for source in discovered{
        let registry=source.registry_name.to_ascii_lowercase();
        if existing.contains(&registry){report.skipped+=1;continue;}
        let copied=crate::block_model_bridge::copy_source_block_model_resources(source_roots,source_modid,&target_modid,&registry,&workspace_root)?;
        let info=crate::block_model_bridge::mcreator_block_model_info(source_roots,source_modid,&registry);
        let model_path=info.get("modelPath").and_then(Value::as_str).map(Path::new);
        let mut textures=BTreeMap::<String,String>::new();
        for key in ["texture","textureTop","textureBottom","textureLeft","textureFront","textureRight","textureBack"]{
            let raw=info.get(key).and_then(Value::as_str).unwrap_or("");
            if raw.is_empty(){continue;}
            let resolved=crate::block_model_bridge::copy_model_ref_texture_to_workspace(
                model_path,raw,&texture_root,"block",&registry
            )?;
            if !resolved.starts_with("minecraft:") {
                let target=texture_root.join("block").join(format!("{resolved}.png"));
                if !target.is_file() {
                    fs::create_dir_all(target.parent().unwrap())?;
                    fs::write(&target,placeholder_png())?;
                    report.warnings.push(format!("Model texture '{}' for {} could not be copied; generated placeholder '{}'.",raw,registry,target.file_name().unwrap_or_default().to_string_lossy()));
                }
            }
            textures.insert(key.to_owned(),resolved);
        }

        if !textures.contains_key("texture") {
            let raw_stem=registry.clone();
            let target=texture_root.join("block").join(format!("{raw_stem}.png"));
            if !target.exists(){fs::write(&target,placeholder_png())?;}
            textures.insert("texture".to_owned(),raw_stem.clone());
            report.warnings.push(format!("No usable block texture resolved for {}; generated placeholder icon.",registry));
        }

        let name_base=source.class_name.strip_prefix("Block").unwrap_or(&source.class_name);
        let mut element_name=pascal(name_base);
        if element_name.is_empty(){element_name=pascal(&registry);}
        let base=element_name.clone();
        let mut suffix=2;
        while !used.insert(element_name.to_ascii_lowercase()){
            element_name=format!("{base}{suffix}");
            suffix+=1;
        }

        let (mut element,mut warnings)=build_block_element(&template,&source,&info,&textures,imported_fv,&field_registry_map);
        let display = localization.translated_name(&registry, &block_display(&registry));
        if let Some(definition) = element.get_mut("definition").and_then(Value::as_object_mut) {
            apply_block_sound_bindings(definition, &source.source_text, &source.registry_name, &workspace);
            if definition.contains_key("name") {
                definition.insert("name".to_owned(), json!(display));
            }
            if let Some(tab) = creative_tabs.resolve(&source.class_name, &source.source_text) {
                definition.insert("creativeTabs".to_owned(), json!([tab]));
            }
            let information = localization.item_information(&source.source_text, &registry);
            if !information.is_empty() && definition.contains_key("specialInformation") {
                definition.insert("specialInformation".to_owned(), json!({"fixedValue": information}));
            }
        }
        if source.source_text.trim().is_empty() {
            warnings.push("Block class and registry ID were recovered from compiled bytecode only; source-defined state properties, hardness, drops, and special behavior may need manual reconstruction.".to_owned());
        }
        let element_path=output_elements.join(format!("{element_name}.mod.json"));
        fs::write(&element_path,format!("{}\n",serde_json::to_string_pretty(&element)?))
            .with_context(||format!("Writing block element {}",element_path.display()))?;
        let mut metadata=BTreeSet::<String>::new();
        for path in &copied{
            metadata.insert(path.strip_prefix(&workspace_root).unwrap_or(path).to_string_lossy().replace('\\',"/"));
        }
        for value in textures.values(){
            if value.starts_with("minecraft:"){continue;}
            let path=texture_root.join("block").join(format!("{value}.png"));
            if path.is_file(){
                metadata.insert(path.strip_prefix(&workspace_root).unwrap_or(&path).to_string_lossy().replace('\\',"/"));
                let sidecar=PathBuf::from(format!("{}.mcmeta",path.display()));
                if sidecar.is_file(){
                    metadata.insert(sidecar.strip_prefix(&workspace_root).unwrap_or(&sidecar).to_string_lossy().replace('\\',"/"));
                }
            }
        }
        let descriptor=json!({
            "name":element_name,"type":"block","compiles":true,"locked_code":false,
            "registry_name":registry,
            "metadata":{"files":metadata.iter().cloned().collect::<Vec<_>>()},
            "path":format!("~/{}/Blocks",source_modid.replace('-',"_")),
            "mojmodelbridge_generated":true,
            "mojmodelbridge_source_modid":source_modid,
            "mojmodelbridge_source_class":source.class_name,
            "mojmodelbridge_source_path":source.source_path
        });
        workspace["mod_elements"].as_array_mut().expect("workspace mod_elements array").push(descriptor);
        if !workspace.get("language_map").is_some_and(Value::is_object){workspace["language_map"]=json!({});}
        if !workspace["language_map"].get("en_us").is_some_and(Value::is_object){workspace["language_map"]["en_us"]=json!({});}
        let language=workspace["language_map"]["en_us"].as_object_mut().unwrap();
        language.insert(format!("block.{target_modid}.{registry}"),json!(display));
        language.insert(format!("block.{target_modid}.{registry}.name"),json!(display));
        language.insert(format!("block.{target_modid}.{element_name}"),json!(display));
        language.insert(format!("block.{target_modid}.{element_name}.name"),json!(display));

        report.exported+=1;
        report.warnings.extend(warnings.clone());
        report.records.push(BlockExportRecord{
            class_name:source.class_name,element_name,registry_name:registry,
            render_type:info.get("renderType").and_then(Value::as_i64).unwrap_or(0),
            textures,source_resources:metadata.into_iter().collect(),warnings
        });
        existing.insert(source.registry_name.to_ascii_lowercase());
    }

    fs::write(&workspace_file,format!("{}\n",serde_json::to_string_pretty(&workspace)?))
        .with_context(||format!("Writing workspace descriptor {}",workspace_file.display()))?;
    Ok(report)
}

#[cfg(test)]
mod tests{
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn discovers_legacy_and_modern_registered_block_classes(){
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("Registry.java"),r#"
            public class Registry {
                public static Block DEMO = new DemoBlock();
                public static void register(){ GameRegistry.registerBlock(DEMO,"demo_block"); }
            }
            class DemoBlock extends Block { }
            class ModernBlock extends Block { }
            class ModernRegistry {
                static final RegistryObject<Block> MODERN = BLOCKS.register("modern",()->new ModernBlock());
            }
        "#).unwrap();
        let found=discover_block_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),2);
        assert!(found.iter().any(|b|b.class_name=="DemoBlock"&&b.registry_name=="demo_block"));
        assert!(found.iter().any(|b|b.class_name=="ModernBlock"&&b.registry_name=="modern"));
    }

    #[test]
    fn isolates_properties_for_multiple_block_classes_in_one_source_file() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Registry.java"), r#"
            class Registry {
                static Block STONE = new StoneBlock();
                static Block RUBY = new RubyBlock();
                static void register() {
                    GameRegistry.registerBlock(STONE, "stone");
                    GameRegistry.registerBlock(RUBY, "ruby");
                }
            }
            class StoneBlock extends Block {
                StoneBlock() { setHarvestLevel("pickaxe", 1); }
            }
            class RubyBaseBlock extends Block {
                RubyBaseBlock() { setHardness(4.0F); }
            }
            class RubyBlock extends RubyBaseBlock {
                RubyBlock() { setHarvestLevel("pickaxe", 2); }
            }
        "#).unwrap();

        let found = discover_block_sources(&[temp.path().to_path_buf()]).unwrap();
        let stone = found.iter().find(|block| block.registry_name == "stone").unwrap();
        let ruby = found.iter().find(|block| block.registry_name == "ruby").unwrap();

        assert!(!stone.source_text.contains("class RubyBlock"));
        assert!(!ruby.source_text.contains("class StoneBlock"));
        let stone_properties = source_block_properties(stone);
        let ruby_properties = source_block_properties(ruby);
        assert_eq!(stone_properties["harvest_level"], 1);
        assert_eq!(ruby_properties["harvest_level"], 2);
        assert_eq!(ruby_properties["hardness"], 4.0);
    }

    #[test]
    fn extracts_compiled_legacy_block_constructor_properties() {
        use crate::bytecode::classfile::{AttributeInfo, CodeAttribute};

        let mut cp = vec![None; 36];
        cp[1] = Some(ConstantPoolEntry::Utf8("demo/GlowBlock".to_owned()));
        cp[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        cp[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/block/Block".to_owned()));
        cp[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        cp[5] = Some(ConstantPoolEntry::Utf8("<init>".to_owned()));
        cp[6] = Some(ConstantPoolEntry::Utf8("()V".to_owned()));
        cp[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        cp[8] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 7 });

        cp[9] = Some(ConstantPoolEntry::Utf8("setHardness".to_owned()));
        cp[10] = Some(ConstantPoolEntry::Utf8("(F)Lnet/minecraft/block/Block;".to_owned()));
        cp[11] = Some(ConstantPoolEntry::NameAndType { name_index: 9, descriptor_index: 10 });
        cp[12] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 11 });
        cp[13] = Some(ConstantPoolEntry::Utf8("setResistance".to_owned()));
        cp[14] = Some(ConstantPoolEntry::Utf8("(F)Lnet/minecraft/block/Block;".to_owned()));
        cp[15] = Some(ConstantPoolEntry::NameAndType { name_index: 13, descriptor_index: 14 });
        cp[16] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 15 });
        cp[17] = Some(ConstantPoolEntry::Utf8("setLightLevel".to_owned()));
        cp[18] = Some(ConstantPoolEntry::Utf8("(F)Lnet/minecraft/block/Block;".to_owned()));
        cp[19] = Some(ConstantPoolEntry::NameAndType { name_index: 17, descriptor_index: 18 });
        cp[20] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 19 });
        cp[21] = Some(ConstantPoolEntry::Utf8("setLightOpacity".to_owned()));
        cp[22] = Some(ConstantPoolEntry::Utf8("(I)V".to_owned()));
        cp[23] = Some(ConstantPoolEntry::NameAndType { name_index: 21, descriptor_index: 22 });
        cp[24] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 23 });
        cp[25] = Some(ConstantPoolEntry::Utf8("setTickRandomly".to_owned()));
        cp[26] = Some(ConstantPoolEntry::Utf8("(Z)V".to_owned()));
        cp[27] = Some(ConstantPoolEntry::NameAndType { name_index: 25, descriptor_index: 26 });
        cp[28] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 27 });
        cp[29] = Some(ConstantPoolEntry::Utf8("setHarvestLevel".to_owned()));
        cp[30] = Some(ConstantPoolEntry::Utf8("(Ljava/lang/String;I)V".to_owned()));
        cp[31] = Some(ConstantPoolEntry::NameAndType { name_index: 29, descriptor_index: 30 });
        cp[32] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 31 });
        cp[33] = Some(ConstantPoolEntry::Utf8("pickaxe".to_owned()));
        cp[34] = Some(ConstantPoolEntry::String { string_index: 33 });
        cp[35] = Some(ConstantPoolEntry::Float(0.8));

        let mut code = vec![
            0x2a, 0xb7, 0x00, 0x08,             // super()
            0x2a, 0x0d, 0xb6, 0x00, 0x0c, 0x57, // setHardness(2.0F)
            0x2a, 0x0d, 0xb6, 0x00, 0x10, 0x57, // setResistance(2.0F)
            0x2a, 0x12, 0x23, 0xb6, 0x00, 0x14, 0x57, // setLightLevel(0.8F)
            0x2a, 0x10, 0x04, 0xb6, 0x00, 0x18, // setLightOpacity(4)
            0x2a, 0x04, 0xb6, 0x00, 0x1c,       // setTickRandomly(true)
            0x2a, 0x12, 0x22, 0x05, 0xb6, 0x00, 0x20, // setHarvestLevel("pickaxe", 2)
            0xb1,
        ];
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0x0021,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: cp,
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "<init>".to_owned(),
                descriptor: "()V".to_owned(),
                attributes: vec![AttributeInfo { name: "Code".to_owned(), info: Vec::new() }],
                code: Some(CodeAttribute {
                    max_stack: 3,
                    max_locals: 1,
                    code: std::mem::take(&mut code),
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let mut index = CompiledRegistryIndex::default();
        let class = std::sync::Arc::new(class);
        index.classes.insert("GlowBlock".to_owned(), crate::compiled_registry::CompiledClassInfo {
            class_name: "GlowBlock".to_owned(),
            superclass: "Block".to_owned(),
            access_flags: 0x0021,
            path: PathBuf::from("GlowBlock.class"),
        });
        index.parsed_class_paths.insert(PathBuf::from("GlowBlock.class"), class);
        let properties = compiled_block_property_values(&index, "GlowBlock");

        assert_eq!(properties["hardness"], 2.0);
        assert_eq!(properties["resistance"], 6.0);
        assert_eq!(properties["light_level"], 12.0);
        assert_eq!(properties["light_opacity"], 4);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["harvest_level"], 2);
        assert_eq!(properties["destroy_tool"], "Pickaxe");

        let source = compiled_block_property_source(&index, "GlowBlock");
        assert!(source.contains(".lightLevel(() -> 12)"));
        assert!(source.contains(".strength(2F, 6F)"));
    }

    #[test]
    fn recognizes_intermediate_block_bases_and_inline_legacy_registrations() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Registry.java"), r#"
            class Registry {
                static void register() {
                    GameRegistry.registerBlock(new RubyOre(), "ruby_ore");
                    GameRegistry.registerBlock(BlockGem.class, "block_gem");
                }
            }
            class BlockOre extends Block { }
            class RubyOre extends BlockOre { }
            class BlockGem extends Block { }
        "#).unwrap();

        let found = discover_block_sources(&[temp.path().to_path_buf()]).unwrap();
        assert_eq!(found.len(), 2);
        assert!(found.iter().any(|block| block.class_name == "RubyOre" && block.registry_name == "ruby_ore"));
        assert!(found.iter().any(|block| block.class_name == "BlockGem" && block.registry_name == "block_gem"));
    }

    #[test]
    fn plant_like_subclasses_are_not_emitted_as_regular_blocks() {
        let plant = BlockSource {
            class_name: "RubyFlower".to_owned(),
            superclass: "BlockFlower".to_owned(),
            registry_name: "ruby_flower".to_owned(),
            source_path: "RubyFlower.java".to_owned(),
            source_text: String::new(),
        };
        let ordinary = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: String::new(),
        };
        assert!(is_plant_source(&plant));
        assert!(!is_plant_source(&ordinary));
    }

    #[test]
    fn excludes_plant_subclasses_from_block_elements() {
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("Registry.java"),r#"
            public class Registry {
                public static Block FLOWER = new RubyFlower();
                public static void register() {
                    GameRegistry.registerBlock(FLOWER, "ruby_flower");
                }
            }
            class RubyFlower extends BlockFlower { }
        "#).unwrap();
        let found=discover_block_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),1);
        assert!(is_plant_source(&found[0]));
    }

    #[test]
    fn exposes_source_block_properties_as_editable_metadata() {
        let source = BlockSource {
            class_name: "GlowStoneBlock".to_owned(),
            superclass: "FallingBlock".to_owned(),
            registry_name: "glow_stone".to_owned(),
            source_path: "GlowStoneBlock.java".to_owned(),
            source_text: r#"
                new BlockBehaviour.Properties()
                    .strength(3.5F, 12.0F)
                    .lightLevel(() -> 11)
                    .requiresCorrectToolForDrops()
                    .randomTicks()
                    .sound(SoundType.METAL);
                setLightOpacity(4);
                BlockTags.MINEABLE_WITH_PICKAXE;
                waterlogged = true;
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["hardness"], 3.5);
        assert_eq!(properties["resistance"], 12.0);
        assert_eq!(properties["light_level"], 11.0);
        assert_eq!(properties["has_gravity"], true);
        assert_eq!(properties["requires_correct_tool"], true);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["step_sound"], "METAL");
        assert_eq!(properties["light_opacity"], 4);
        assert_eq!(properties["destroy_tool"], "Pickaxe");
    }


    #[test]
    fn mcreator_block_export_uses_normalized_legacy_light_emission() {
        let source = BlockSource {
            class_name: "LegacyGlowBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_glow".to_owned(),
            source_path: "LegacyGlowBlock.java".to_owned(),
            source_text: "setLightLevel(0.8F); setBlockUnbreakable();".to_owned(),
        };
        let template: Value = serde_json::from_str(
            include_str!("../assets/mcreator_templates/BlockSchema.mod.json")
        ).unwrap();
        let (element, _) = build_block_element(
            &template,
            &source,
            &json!({}),
            &BTreeMap::new(),
            89,
            &BTreeMap::new(),
        );
        assert_eq!(element["definition"]["luminance"]["fixedValue"], 12.0);
        assert_eq!(element["definition"]["hardness"], 0.0);
    }

    #[test]
    fn recovers_extended_neoforge_block_behaviour_properties() {
        let source = BlockSource {
            class_name: "SpecialBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "special_block".to_owned(),
            source_path: "SpecialBlock.java".to_owned(),
            source_text: r#"
                BlockBehaviour.Properties.of()
                    .destroyTime(4.0F)
                    .explosionResistance(18.0F)
                    .friction(0.91F)
                    .speedFactor(0.7F)
                    .jumpFactor(1.2F)
                    .lightLevel(state -> 13)
                    .noCollission()
                    .noOcclusion()
                    .ignitedByLava()
                    .replaceable()
                    .forceSolidOff()
                    .noTerrainParticles()
                    .mapColor(DyeColor.ORANGE)
                    .pushReaction(PushReaction.DESTROY)
                    .instrument(NoteBlockInstrument.BELL)
                    .offsetType(BlockBehaviour.OffsetType.XYZ)
                    .emissiveRendering((state, level, pos) -> true)
                    .isSuffocating((state, level, pos) -> false)
                    .isViewBlocking((state, level, pos) -> false)
                    .isRedstoneConductor((state, level, pos) -> true)
                    .hasPostProcess((state, level, pos) -> true);
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["hardness"], 4.0);
        assert_eq!(properties["resistance"], 18.0);
        assert_eq!(properties["friction"], 0.91);
        assert_eq!(properties["speed_factor"], 0.7);
        assert_eq!(properties["jump_factor"], 1.2);
        assert_eq!(properties["light_level"], 13.0);
        assert_eq!(properties["no_collision"], true);
        assert_eq!(properties["no_occlusion"], true);
        assert_eq!(properties["ignited_by_lava"], true);
        assert_eq!(properties["replaceable"], true);
        assert_eq!(properties["force_solid_off"], true);
        assert_eq!(properties["no_terrain_particles"], true);
        assert_eq!(properties["map_color"], "DyeColor.ORANGE");
        assert_eq!(properties["push_reaction"], "DESTROY");
        assert_eq!(properties["instrument"], "BELL");
        assert_eq!(properties["offset_type"], "XYZ");
        assert_eq!(properties["emissive_rendering"], true);
        assert_eq!(properties["is_suffocating"], false);
        assert_eq!(properties["is_view_blocking"], false);
        assert_eq!(properties["is_redstone_conductor"], true);
        assert_eq!(properties["has_post_process"], true);
    }

    #[test]
    fn recovers_dynamic_shape_liquid_and_loot_table_flags() {
        let source = BlockSource {
            class_name: "SpecialShapeBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "special_shape".to_owned(),
            source_path: "SpecialShapeBlock.java".to_owned(),
            source_text: r#"
                BlockBehaviour.Properties.of()
                    .dynamicShape()
                    .liquid()
                    .noLootTable()
                    .isValidSpawn((state, level, pos, entityType) -> false);
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["dynamic_shape"], true);
        assert_eq!(properties["liquid"], true);
        assert_eq!(properties["no_loot_table"], true);
        assert_eq!(properties["is_valid_spawn"], false);
    }

    #[test]
    fn converts_common_legacy_block_constructor_properties() {
        let source = BlockSource {
            class_name: "LegacyBedrock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_bedrock".to_owned(),
            source_path: "LegacyBedrock.java".to_owned(),
            source_text: "setBlockUnbreakable(); setTickRandomly(true); setLightLevel(0.8F);".to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["unbreakable"], true);
        assert_eq!(properties["hardness"], -1.0);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["light_level"], 12.0);

        let disabled = BlockSource {
            class_name: "NoRandomTicks".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "no_random_ticks".to_owned(),
            source_path: "NoRandomTicks.java".to_owned(),
            source_text: "setTickRandomly(false);".to_owned(),
        };
        assert_eq!(source_block_properties(&disabled)["random_ticks"], false);

        let half_light = BlockSource {
            class_name: "HalfLightBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "half_light".to_owned(),
            source_path: "HalfLightBlock.java".to_owned(),
            source_text: "setLightLevel(0.5F);".to_owned(),
        };
        assert_eq!(source_block_properties(&half_light)["light_level"], 7.0);

        let legacy_wood_sound = BlockSource {
            class_name: "WoodSoundBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "wood_sound".to_owned(),
            source_path: "WoodSoundBlock.java".to_owned(),
            source_text: "setStepSound(Block.soundTypeWood);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_wood_sound)["step_sound"], "WOOD");

        let legacy_gravel_sound = BlockSource {
            class_name: "GravelSoundBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "gravel_sound".to_owned(),
            source_path: "GravelSoundBlock.java".to_owned(),
            source_text: "setStepSound(Block.soundTypeGravel);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_gravel_sound)["step_sound"], "GRAVEL");

        let slippery_ice = BlockSource {
            class_name: "SlipperyIce".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "slippery_ice".to_owned(),
            source_path: "SlipperyIce.java".to_owned(),
            source_text: "this.slipperiness = 0.98F;".to_owned(),
        };
        assert_eq!(source_block_properties(&slippery_ice)["friction"], 0.98);

        let legacy_resistance = BlockSource {
            class_name: "BlastResistantBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "blast_resistant".to_owned(),
            source_path: "BlastResistantBlock.java".to_owned(),
            source_text: "setResistance(5.0F);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_resistance)["resistance"], 15.0);

        let constant_method_ice = BlockSource {
            class_name: "ConstantMethodIce".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "constant_method_ice".to_owned(),
            source_path: "ConstantMethodIce.java".to_owned(),
            source_text: "public float getSlipperiness(IBlockState state, IBlockAccess world, BlockPos pos) { return 0.98F; }".to_owned(),
        };
        assert_eq!(source_block_properties(&constant_method_ice)["friction"], 0.98);
    }

    #[test]
    fn recovers_legacy_get_item_dropped_and_quantity_dropped_overrides() {
        let vanilla = BlockSource {
            class_name: "LegacyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_ore".to_owned(),
            source_path: "LegacyOre.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return Item.getItemFromBlock(Blocks.DIAMOND_BLOCK); } public int quantityDropped(Random random) { return 3; }".to_owned(),
        };
        let properties = source_block_properties_with_registry_map(&vanilla, &BTreeMap::new());
        assert_eq!(properties["custom_drop"], "Items.DIAMOND_BLOCK");
        assert_eq!(properties["drop_amount"], 3);

        let custom = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return ModItems.RUBY; }".to_owned(),
        };
        let fields = BTreeMap::from([(
            "RUBY".to_owned(),
            BTreeSet::from(["ruby".to_owned()]),
        )]);
        let properties = source_block_properties_with_registry_map(&custom, &fields);
        assert_eq!(properties["custom_drop"], "Items.RUBY");
        assert_eq!(properties["drop_amount"], 1);

        let none = BlockSource {
            class_name: "NoDrop".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "no_drop".to_owned(),
            source_path: "NoDrop.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return Items.AIR; }".to_owned(),
        };
        let properties = source_block_properties_with_registry_map(&none, &BTreeMap::new());
        assert_eq!(properties["custom_drop"], "");
        assert_eq!(properties["drop_amount"], 0);
    }

    #[test]
    fn infers_block_properties_and_model_textures_into_template(){
        let source=BlockSource{
            class_name:"DemoBlock".to_owned(),superclass:"Block".to_owned(),registry_name:"demo_block".to_owned(),
            source_path:"DemoBlock.java".to_owned(),
            source_text:"new BlockBehaviour.Properties().strength(2.5F, 6.0F).lightLevel(() -> 12).requiresCorrectToolForDrops();".to_owned()
        };
        let template:Value=serde_json::from_str(include_str!("../assets/mcreator_templates/BlockSchema.mod.json")).unwrap();
        let info=json!({"renderType":11,"customModelName":"Single texture","texture":"demo_block","modelPath":"block.json"});
        let textures=BTreeMap::from([("texture".to_owned(),"demo_block".to_owned())]);
        let (element,warnings)=build_block_element(&template,&source,&info,&textures,89,&BTreeMap::new());
        assert!(warnings.is_empty());
        assert_eq!(element["_type"],"block");
        assert_eq!(element["definition"]["hardness"],2.5);
        assert_eq!(element["definition"]["resistance"],6.0);
        assert_eq!(element["definition"]["luminance"]["fixedValue"],12.0);
        assert_eq!(element["definition"]["renderType"],11);
        assert_eq!(element["definition"]["texture"],"demo_block");
        assert_eq!(element["definition"]["requiresCorrectTool"],true);

        let cross_info=json!({
            "renderType":12,
            "customModelName":"Cross model",
            "texture":"demo_cross_plant"
        });
        let (cross_element,cross_warnings)=build_block_element(
            &template,&source,&cross_info,&textures,89,&BTreeMap::new()
        );
        assert!(cross_warnings.is_empty());
        assert_eq!(cross_element["definition"]["hasTransparency"],true);
        assert_eq!(cross_element["definition"]["transparencyType"],"CUTOUT");
        assert_eq!(cross_element["definition"]["hasCustomOpacity"],true);
        assert_eq!(cross_element["definition"]["lightOpacity"],0);

        let normal_info=json!({
            "renderType":11,
            "customModelName":"Single texture",
            "texture":"demo_block"
        });
        let (normal_element,_) = build_block_element(
            &template,&source,&normal_info,&textures,89,&BTreeMap::new()
        );
        assert_eq!(normal_element["definition"]["hasTransparency"],false);
        assert_eq!(normal_element["definition"]["transparencyType"],"SOLID");
    }

    #[test]
    fn infers_block_sound_event_and_normalizes_explicit_sound_types() {
        let workspace = json!({
            "sound_elements": [
                {"name": "ambient_wind"},
                {"name": "ruby_ore_step"},
                {"name": "stone_break"}
            ]
        });
        let mut definition = Map::new();
        for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
            definition.insert(key.to_owned(), json!("CUSTOM:old"));
        }
        apply_block_sound_bindings(
            &mut definition,
            "Ruby ore block walking",
            "ruby_ore",
            &workspace,
        );
        assert_eq!(definition["soundOnStep"], "ruby_ore_step");
        assert_eq!(definition["isCustomSoundType"], false);
        for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
            assert_eq!(definition[key], "");
        }

        apply_block_sound_bindings(
            &mut definition,
            ".sound(SoundType.CLOTH)",
            "ruby_ore",
            &workspace,
        );
        assert_eq!(definition["soundOnStep"], "WOOL");
    }

    #[test]
    fn maps_legacy_and_modern_block_sound_types_to_mcreator_values() {
        for (source, expected) in [
            ("SoundType.CLOTH", "WOOL"),
            ("SoundType.SLIME_BLOCK", "SLIME"),
            ("SoundType.BAMBOO_SAPLING", "BAMBOO"),
            ("SoundType.FLOWERING_AZALEA", "PLANT"),
            ("SoundType.ROOTED_DIRT", "GROUND"),
            ("SoundType.WET_GRASS", "GRASS"),
            ("SoundType.POWDER_SNOW", "POWDER_SNOW"),
        ] {
            assert_eq!(block_sound_type(source), Some(expected), "{source}");
        }
        assert_eq!(block_sound_type("woodSoundType"), Some("WOOD"));
        assert_eq!(block_sound_type("SoundType.UNKNOWN"), Some("STONE"));
        assert_eq!(block_sound_type("no sound configured"), None);
    }

    #[test]
    fn recovers_static_custom_block_drops_and_explicit_empty_drops() {
        let item_source = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "return new ItemStack(RUBY, 3);".to_owned(),
        };
        let registry = BTreeMap::from([(
            "RUBY".to_owned(),
            BTreeSet::from(["ruby_gem".to_owned()]),
        )]);
        let template: Value = serde_json::from_str(include_str!(
            "../assets/mcreator_templates/BlockSchema.mod.json"
        )).unwrap();
        let (element, warnings) = build_block_element(
            &template,
            &item_source,
            &json!({"renderType": 11, "customModelName": "Single texture", "texture": "ruby_ore"}),
            &BTreeMap::new(),
            89,
            &registry,
        );
        assert!(warnings.is_empty());
        assert_eq!(element["definition"]["customDrop"], "Items.RUBY_GEM");
        assert_eq!(element["definition"]["dropAmount"], 3);
        assert_eq!(element["definition"]["useLootTableForDrops"], false);

        let empty_source = BlockSource {
            source_text: "return Collections.emptyList();".to_owned(),
            ..item_source
        };
        let (empty, warnings) = build_block_element(
            &template,
            &empty_source,
            &json!({"renderType": 11, "customModelName": "Single texture", "texture": "ruby_ore"}),
            &BTreeMap::new(),
            89,
            &BTreeMap::new(),
        );
        assert!(warnings.is_empty());
        assert_eq!(empty["definition"]["customDrop"], "");
        assert_eq!(empty["definition"]["dropAmount"], 0);
        assert_eq!(empty["definition"]["useLootTableForDrops"], false);
    }

    #[test]
    fn exports_registered_block_with_blockstate_model_texture_and_manifest(){
        let temp=tempdir().unwrap();
        let source=temp.path().join("source");
        let workspace=temp.path().join("workspace");
        let assets=source.join("assets/demo");
        for directory in [
            assets.join("blockstates"),assets.join("models/block"),assets.join("textures/block")
        ]{fs::create_dir_all(&directory).unwrap();}
        fs::write(source.join("Registry.java"),r#"
            public class Registry {
                public static Block DEMO = new DemoBlock();
                public static void register(){ GameRegistry.registerBlock(DEMO,"demo_block"); }
            }
            class DemoBlock extends Block { }
        "#).unwrap();
        fs::write(assets.join("blockstates/demo_block.json"),br#"{"variants":{"":{"model":"demo:block/demo_block"}}}"#).unwrap();
        fs::write(assets.join("models/block/demo_block.json"),br#"{"parent":"minecraft:block/cube_all","textures":{"all":"demo:block/demo_block"}}"#).unwrap();
        fs::write(assets.join("textures/block/demo_block.png"),b"png").unwrap();
        fs::create_dir_all(&workspace).unwrap();
        fs::write(workspace.join("test.mcreator"),serde_json::to_vec(&json!({
            "mcreatorVersion":202600,"workspaceSettings":{"modid":"converted"},"mod_elements":[]
        })).unwrap()).unwrap();

        let report=export_blocks_to_workspace(&[source],&workspace,"demo",89).unwrap();
        assert_eq!(report.discovered,1);
        assert_eq!(report.exported,1);
        let element:Value=serde_json::from_slice(&fs::read(workspace.join("elements/DemoBlock.mod.json")).unwrap()).unwrap();
        assert_eq!(element["_type"],"block");
        assert_eq!(element["definition"]["renderType"],11);
        assert_eq!(element["definition"]["texture"],"demo_block");
        assert!(workspace.join("src/main/resources/assets/converted/blockstates/demo_block.json").is_file());
        assert!(workspace.join("src/main/resources/assets/converted/models/block/demo_block.json").is_file());
        assert!(workspace.join("src/main/resources/assets/converted/textures/block/demo_block.png").is_file());
    }
}
, ".")),
        CompiledBlockValue::Text(value) => Some(value.clone()),
        _ => None,
    }
}

fn compiled_block_class_for_name<'a>(
    index: &'a CompiledRegistryIndex,
    internal_name: &str,
) -> Option<&'a ClassFile> {
    let simple = internal_name.rsplit('/').next().unwrap_or(internal_name).rsplit('
    let files = files_java(source_roots);
    let mut texts = Vec::<String>::new();
    let mut class_texts = BTreeMap::<String, String>::new();
    let mut class_paths = BTreeMap::<String, PathBuf>::new();
    let mut parents = BTreeMap::<String, String>::new();
    let mut field_classes = BTreeMap::<String, String>::new();

    for path in &files {
        let Ok(bytes) = fs::read(path) else { continue };
        let text = strip_comments(&String::from_utf8_lossy(&bytes));
        for (class, parent, class_source) in class_headers(&text) {
            class_texts.entry(class.clone()).or_insert(class_source);
            class_paths.entry(class.clone()).or_insert_with(|| path.clone());
            parents.insert(class, parent);
        }
        for (field, class) in constructor_assignments(&text) {
            field_classes.insert(field, class);
        }
        texts.push(text);
    }

    let combined = texts.join("\n");
    let compiled = crate::compiled_registry::scan_compiled_registrations(source_roots)?;
    for (class, info) in &compiled.classes {
        class_paths.entry(class.clone()).or_insert_with(|| info.path.clone());
        parents.entry(class.clone()).or_insert_with(|| info.superclass.clone());
    }
    let field_ids = field_registry_map(&combined);
    let mut class_ids = BTreeMap::<String, BTreeSet<String>>::new();

    for (field, class) in &field_classes {
        if let Some(registry) = field_ids.get(field) {
            class_ids.entry(class.clone()).or_default().insert(registry.clone());
        }
    }
    for (class, registry) in legacy_block_registrations(&combined, &field_classes) {
        class_ids.entry(class).or_default().insert(registry);
    }
    for (class, registry) in modern_block_registrations(&combined) {
        class_ids.entry(class).or_default().insert(registry);
    }
    for (class, registries) in &compiled.registries {
        class_ids.entry(class.clone()).or_default().extend(registries.iter().cloned());
    }

    let mut output = Vec::new();
    for (class, registries) in class_ids {
        let Some(superclass) = parents.get(&class) else { continue };
        if !is_block_class(superclass, &parents, 0) { continue; }
        let mut source_text = class_texts.get(&class).cloned().unwrap_or_default();
        // Include only this block's source and its custom ancestor chain. This
        // preserves inherited constructor settings without leaking sibling blocks.
        let mut parent_name = simple_name(superclass);
        let mut visited_parents = HashSet::<String>::new();
        for _ in 0..12 {
            if parent_name.is_empty() || !visited_parents.insert(parent_name.clone()) {
                break;
            }
            if let Some(parent_source) = class_texts.get(&parent_name)
                .filter(|text| !text.trim().is_empty())
            {
                source_text.push('\n');
                source_text.push_str(parent_source);
            }
            let Some(next) = parents.get(&parent_name) else { break };
            parent_name = simple_name(next);
        }
        let Some(source_path) = class_paths.get(&class) else { continue };
        for registry in registries {
            let source = BlockSource {
                class_name:class.clone(),
                superclass:superclass.clone(),
                registry_name:registry,
                source_path:source_path.to_string_lossy().replace('\\', "/"),
                source_text:source_text.clone(),
            };
            output.push(source);
        }
    }
    output.sort_by(|a,b| a.registry_name.cmp(&b.registry_name).then(a.class_name.cmp(&b.class_name)));
    Ok(output)
}

fn definition_template(root: &Path) -> Result<Value> {
    let elements = root.join("elements");
    if elements.is_dir() {
        let mut candidates: Vec<PathBuf> = fs::read_dir(elements)?.filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("json"))
            .collect();
        candidates.sort();
        for path in candidates {
            let Ok(bytes) = fs::read(&path) else { continue };
            let Ok(value) = serde_json::from_slice::<Value>(&bytes) else { continue };
            if value.get("_type").and_then(Value::as_str) == Some("block")
                && value.get("definition").is_some_and(Value::is_object) {
                return Ok(value);
            }
        }
    }
    serde_json::from_str(include_str!("../assets/mcreator_templates/BlockSchema.mod.json"))
        .context("Parsing embedded MCreator block schema")
}

fn workspace_file(root: &Path) -> Result<PathBuf> {
    let mut candidates = Vec::<(i64,usize,PathBuf)>::new();
    for entry in fs::read_dir(root)? {
        let path=entry?.path();
        if path.extension().and_then(|value|value.to_str()) != Some("mcreator") { continue; }
        let Ok(bytes)=fs::read(&path) else {continue};
        let Ok(value)=serde_json::from_slice::<Value>(&bytes) else {continue};
        if !value.get("workspaceSettings").is_some_and(Value::is_object)
            || !value.get("mod_elements").is_some_and(Value::is_array) { continue; }
        candidates.push((
            value.get("mcreatorVersion").and_then(Value::as_i64).unwrap_or(0),
            value.get("mod_elements").and_then(Value::as_array).map(Vec::len).unwrap_or(0),
            path
        ));
    }
    candidates.sort_by_key(|(version,count,path)|(*version,*count,path.to_string_lossy().to_ascii_lowercase()));
    candidates.pop().map(|(_,_,path)|path)
        .ok_or_else(||anyhow::anyhow!("No valid .mcreator workspace file in {}",root.display()))
}

fn number_after(source: &str, patterns: &[&str]) -> Option<f64> {
    for pattern in patterns {
        let regex=crate::regex_cache::cached_regex(pattern).ok()?;
        if let Some(capture)=regex.captures(source) {
            if let Some(value)=capture.get(1).and_then(|m|m.as_str().parse::<f64>().ok()) {
                if value.is_finite() {return Some(value);}
            }
        }
    }
    None
}


fn builder_method_present(source: &str, method: &str) -> bool {
    let pattern = format!(r"(?i)\.\s*{}\s*\(\s*\)", regex::escape(method));
    crate::regex_cache::cached_regex(&pattern)
        .is_ok_and(|expression| expression.is_match(source))
}

fn builder_enum_argument(source: &str, method: &str) -> Option<String> {
    let pattern = format!(
        r"(?i)\.\s*{}\s*\(\s*((?:[A-Za-z_$][\w$]*\s*\.\s*)*[A-Za-z_$][\w$]*)\s*\)",
        regex::escape(method),
    );
    crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().split_whitespace().collect::<String>())
}

fn builder_enum_value(source: &str, method: &str) -> Option<String> {
    let pattern = format!(
        r"(?i)\.\s*{}\s*\(\s*(?:[A-Za-z_$][\w$]*\s*\.\s*)*([A-Za-z_$][\w$]*)\s*\)",
        regex::escape(method),
    );
    crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_uppercase())
}

fn builder_boolean_predicate(source: &str, method: &str) -> Option<bool> {
    let pattern = format!(
        r"(?is)\.\s*{}\s*\(\s*(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*->\s*(true|false)",
        regex::escape(method),
    );
    let raw = crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)?
        .get(1)?
        .as_str();
    Some(raw.eq_ignore_ascii_case("true"))
}

fn block_sound_type(source_text: &str) -> Option<&'static str> {
    if source_text.contains("woodSoundType") {
        return Some("WOOD");
    }

    // 1.7.10 and 1.8.9 use Block.soundTypeStone / soundTypeWood / etc.
    // 1.12.2 uses setSoundType(SoundType.*), which is matched below.
    let legacy_pattern = crate::regex_cache::cached_regex(
        r"(?i)(?:\bBlock\s*\.\s*)?soundType([A-Za-z0-9_]+)\b",
    ).ok()?;
    if let Some(raw) = legacy_pattern.captures(source_text).and_then(|capture| capture.get(1)) {
        return Some(match raw.as_str().to_ascii_uppercase().as_str() {
            "STONE" => "STONE",
            "WOOD" => "WOOD",
            "GRAVEL" => "GRAVEL",
            "GRASS" => "GRASS",
            "PISTON" => "PISTON",
            "METAL" => "METAL",
            "GLASS" => "GLASS",
            "CLOTH" => "WOOL",
            "SAND" => "SAND",
            "SNOW" => "SNOW",
            "LADDER" => "LADDER",
            "ANVIL" => "ANVIL",
            _ => "STONE",
        });
    }
    if crate::regex_cache::cached_regex(r"(?i)\b(?:Block\s*\.\s*)?SLIME_SOUND\b")
        .ok()?.is_match(source_text)
    {
        return Some("SLIME");
    }

    let pattern = crate::regex_cache::cached_regex(
        r"(?:net\.minecraft\.world\.level\.block\.)?SoundType\.([A-Za-z0-9_]+)",
    ).ok()?;
    let raw = pattern.captures(source_text)?.get(1)?.as_str().to_ascii_uppercase();
    Some(match raw.as_str() {
        "STONE" => "STONE",
        "GRASS" | "WET_GRASS" => "GRASS",
        "WOOD" => "WOOD",
        "LEAVES" => "LEAVES",
        "GRAVEL" => "GRAVEL",
        "GLASS" => "GLASS",
        "METAL" => "METAL",
        "PISTON" => "PISTON",
        "CLOTH" => "WOOL",
        "SAND" => "SAND",
        "SNOW" => "SNOW",
        "LADDER" => "LADDER",
        "ANVIL" => "ANVIL",
        "SLIME_BLOCK" => "SLIME",
        "HONEY_BLOCK" => "HONEY",
        "NETHERRACK" => "NETHERRACK",
        "NETHER_BRICKS" => "NETHER_BRICKS",
        "BONE_BLOCK" => "BONE",
        "NETHERITE_BLOCK" => "NETHERITE",
        "BAMBOO" | "BAMBOO_SAPLING" => "BAMBOO",
        "CROP" | "FLOWERING_AZALEA" | "FUNGUS" => "PLANT",
        "ROOTED_DIRT" => "GROUND",
        "SCULK" => "SCULK",
        "CANDLE" => "CANDLE",
        "AMETHYST" => "AMETHYST",
        "COPPER" => "COPPER",
        "POWDER_SNOW" => "POWDER_SNOW",
        _ => "STONE",
    })
}



fn compact_sound_token(value: &str) -> String {
    value.chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase())
        .collect()
}

/// Port of the old exporter sound inventory scoring. MCreator workspaces
/// store imported sound events as sound_elements; retain each exact element
/// name so the target schema can bind it without inventing a resource ID.
fn infer_block_sound_event(source_text: &str, registry: &str, workspace: &Value) -> Option<String> {
    let inventory = workspace.get("sound_elements").and_then(Value::as_array)?;
    let source_compact = compact_sound_token(source_text);
    let registry_compact = compact_sound_token(registry);
    let role_terms = ["step", "walk", "foot", "stone", "grass", "wood", "metal", "block"];
    let mut best: Option<(i32, String)> = None;

    for item in inventory {
        let Some(name) = item.get("name").and_then(Value::as_str)
            .map(str::trim).filter(|name| !name.is_empty()) else { continue };
        let candidate_compact = compact_sound_token(name);
        let candidate_lower = name.to_ascii_lowercase();
        let mut score = 0;

        if !registry_compact.is_empty()
            && (candidate_compact.contains(&registry_compact)
                || registry_compact.contains(&candidate_compact))
        {
            score += 8;
        }
        if role_terms.iter().any(|term| source_compact.contains(term)) {
            score += 5;
        }
        if role_terms.iter().any(|term| candidate_lower.contains(term)) {
            score += 4;
        }
        let shared_characters = candidate_compact.chars().collect::<BTreeSet<_>>()
            .into_iter().filter(|ch| source_compact.contains(*ch)).count();
        score += shared_characters.min(5) as i32;

        if best.as_ref().is_none_or(|(best_score, _)| score > *best_score) {
            best = Some((score, name.to_owned()));
        }
    }
    best.map(|(_, name)| name)
}

fn apply_block_sound_bindings(
    definition: &mut Map<String, Value>,
    source_text: &str,
    registry: &str,
    workspace: &Value,
) {
    let has_inventory = workspace.get("sound_elements").and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty());
    if !has_inventory {
        return;
    }

    let sound = block_sound_type(source_text)
        .map(str::to_owned)
        .or_else(|| infer_block_sound_event(source_text, registry, workspace))
        .unwrap_or_else(|| "STONE".to_owned());
    definition.insert("soundOnStep".to_owned(), json!(sound));
    definition.insert("isCustomSoundType".to_owned(), json!(false));
    for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
        definition.insert(key.to_owned(), json!(""));
    }
}


/// Recover the statically identifiable ItemStack emitted by a block's drop
/// routine. Dynamic loot tables remain untouched instead of guessing an item.
fn resolve_block_drop_reference(
    raw_reference: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Option<String> {
    let mut reference = raw_reference.trim().trim_end_matches(';').trim().to_owned();
    if reference.is_empty() {
        return None;
    }

    // Item.getItemFromBlock(Blocks.X) is common in legacy getItemDropped overrides.
    if let Some(position) = reference.find("getItemFromBlock") {
        let open = reference[position..].find('(').map(|offset| position + offset)?;
        let (arguments, _) =
            crate::source::java::extract_balanced(&reference, open, '(', ')').ok()?;
        reference = crate::source::java::split_top_level(&arguments, ',')
            .first()?.trim().to_owned();
    }

    if reference.eq_ignore_ascii_case("null")
        || reference.eq_ignore_ascii_case("Items.AIR")
        || reference.eq_ignore_ascii_case("Blocks.AIR")
    {
        return Some(String::new());
    }

    let field = reference.rsplit('.').next().unwrap_or(reference.as_str()).trim();
    if field.eq_ignore_ascii_case("this") || field.eq_ignore_ascii_case("self") {
        return Some(String::new());
    }

    // Explicit vanilla registry owners stay canonical.
    if let Some((owner, name)) = reference.split_once('.') {
        if owner.eq_ignore_ascii_case("Items") || owner.eq_ignore_ascii_case("Blocks") {
            return Some(format!("Items.{name}"));
        }
    }

    let registries = field_registry_map.iter()
        .find(|(registered_field, _)| registered_field.eq_ignore_ascii_case(field))
        .map(|(_, registries)| registries)?;
    let registry = registries.iter().next()?;
    let token = registry.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch.to_ascii_uppercase() } else { '_' })
        .collect::<String>();
    Some(format!("Items.{token}"))
}

fn extract_block_drop(
    source_text: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Option<(String, i64)> {
    if source_text.contains("Collections.emptyList") {
        return Some((String::new(), 0));
    }

    // Newer legacy sources often construct ItemStacks directly in getDrops().
    let constructor = crate::regex_cache::cached_regex(r"\bnew\s+ItemStack\s*\(").ok()?;
    if let Some(found) = constructor.find(source_text) {
        let open = source_text[found.start()..found.end()].rfind('(')? + found.start();
        let (raw_arguments, _) =
            crate::source::java::extract_balanced(source_text, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&raw_arguments, ',');
        let raw_reference = arguments.first()?.trim();
        let count = match arguments.get(1) {
            Some(value) => value.trim().parse::<i64>().ok()?.max(0),
            None => 1,
        };
        let reference = resolve_block_drop_reference(raw_reference, field_registry_map)?;
        return Some((reference, count));
    }

    // 1.7.10–1.12.2 commonly override getItemDropped() and quantityDropped()
    // independently. Only static return references/counts are safely portable.
    let item_method = crate::regex_cache::cached_regex(
        r"(?s)\bgetItemDropped\s*\([^)]*\)\s*\{(?P<body>[^{}]*)\}",
    ).ok()?;
    let body = item_method.captures(source_text)
        .and_then(|capture| capture.name("body"))
        .map(|capture| capture.as_str())?;
    let return_statement = crate::regex_cache::cached_regex(r"(?s)\breturn\s+([^;]+);").ok()?;
    let raw_reference = return_statement.captures(body)
        .and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str().trim())?;
    let reference = resolve_block_drop_reference(raw_reference, field_registry_map)?;

    let count = if reference.is_empty() {
        0
    } else {
        let quantity_method = crate::regex_cache::cached_regex(
            r"(?s)\bquantityDropped\s*\([^)]*\)\s*\{\s*return\s+(\d+)\s*;",
        ).ok()?;
        quantity_method.captures(source_text)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<i64>().ok())
            .unwrap_or(1)
            .max(0)
    };
    Some((reference, count))
}


fn apply_block_drop_updates(
    definition: &mut Map<String, Value>,
    source_text: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> bool {
    let Some((drop, amount)) = extract_block_drop(source_text, field_registry_map) else {
        return false;
    };
    definition.insert("customDrop".to_owned(), json!(drop));
    definition.insert("dropAmount".to_owned(), json!(amount));
    definition.insert("useLootTableForDrops".to_owned(), json!(false));
    true
}

/// Extract source-authored block settings for the desktop content editor.
/// These values mirror the fields used by the native MCreator block builder,
/// but remain separate metadata so the browser does not present them as lore.
pub fn source_block_properties(source: &BlockSource) -> Map<String, Value> {
    source_block_properties_with_registry_map(source, &BTreeMap::new())
}

pub fn source_block_properties_with_registry_map(
    source: &BlockSource,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Map<String, Value> {
    let text = &source.source_text;
    let mut properties = Map::new();

    let source_hardness = number_after(text, &[
        r"(?i)\.strength\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.destroyTime\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.hardness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"\bsetHardness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let unbreakable = crate::regex_cache::cached_regex(r"(?i)\bsetBlockUnbreakable\s*\(\s*\)")
        .expect("static legacy unbreakable block regex")
        .is_match(text)
        || source_hardness.is_some_and(|value| value < 0.0);
    let hardness = if unbreakable {
        -1.0
    } else {
        source_hardness.unwrap_or(1.0).max(0.0)
    };
    let modern_resistance = number_after(text, &[
        r"(?i)\.strength\s*\(\s*-?\d+(?:\.\d+)?[fFdD]?\s*,\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.explosionResistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.resistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let legacy_resistance = number_after(text, &[
        r"\bsetResistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    // Forge multiplies the legacy setter argument by three internally.
    let resistance = modern_resistance
        .or_else(|| legacy_resistance.map(|value| value * 3.0))
        .unwrap_or(1.0)
        .max(0.0);
    let friction = number_after(text, &[
        r"(?i)\.friction\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.slipperiness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\b(?:this\s*\.\s*)?slipperiness\s*=\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?s)\bgetSlipperiness\s*\([^)]*\)\s*\{[^{}]*\breturn\s+(-?\d+(?:\.\d+)?)[fFdD]?\s*;",
    ]).map(|value| value.clamp(0.0, 1.0));
    let speed_factor = number_after(text, &[
        r"(?i)\.speedFactor\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.velocityMultiplier\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]).map(|value| value.clamp(0.0, 100.0));
    let jump_factor = number_after(text, &[
        r"(?i)\.jumpFactor\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.jumpVelocityMultiplier\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]).map(|value| value.clamp(0.0, 100.0));
    let modern_light = number_after(text, &[
        r"(?i)\.lightLevel\s*\(\s*\(\s*\)\s*->\s*(?:\(\s*)?(-?\d+)",
        r"(?i)\.lightLevel\s*\(\s*(?:\(\s*[A-Za-z_$][\w$]*\s*\)|[A-Za-z_$][\w$]*)\s*->\s*(?:\(\s*)?(-?\d+)",
    ]);
    let legacy_light = number_after(text, &[
        r"\bsetLightLevel\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let light = if let Some(value) = modern_light {
        value.clamp(0.0, 15.0)
    } else {
        (legacy_light.unwrap_or(0.0).clamp(0.0, 1.0) * 15.0).floor()
    };

    properties.insert("hardness".to_owned(), json!(hardness));
    properties.insert("unbreakable".to_owned(), json!(unbreakable));
    properties.insert("resistance".to_owned(), json!(resistance));
    if let Some(friction) = friction {
        properties.insert("friction".to_owned(), json!(friction));
    }
    if let Some(speed_factor) = speed_factor {
        properties.insert("speed_factor".to_owned(), json!(speed_factor));
    }
    if let Some(jump_factor) = jump_factor {
        properties.insert("jump_factor".to_owned(), json!(jump_factor));
    }
    properties.insert("light_level".to_owned(), json!(light));

    for (property, methods) in [
        ("no_collision", &["noCollission", "noCollision"][..]),
        ("no_occlusion", &["noOcclusion"][..]),
        ("ignited_by_lava", &["ignitedByLava"][..]),
        ("is_air", &["air"][..]),
        ("replaceable", &["replaceable"][..]),
        ("force_solid_on", &["forceSolidOn"][..]),
        ("force_solid_off", &["forceSolidOff"][..]),
        ("no_terrain_particles", &["noTerrainParticles"][..]),
        ("dynamic_shape", &["dynamicShape"][..]),
        ("no_loot_table", &["noLootTable"][..]),
        ("liquid", &["liquid"][..]),
    ] {
        if methods.iter().any(|method| builder_method_present(text, method)) {
            properties.insert(property.to_owned(), json!(true));
        }
    }

    for (property, method) in [
        ("emissive_rendering", "emissiveRendering"),
        ("is_suffocating", "isSuffocating"),
        ("is_view_blocking", "isViewBlocking"),
        ("is_redstone_conductor", "isRedstoneConductor"),
        ("has_post_process", "hasPostProcess"),
        ("is_valid_spawn", "isValidSpawn"),
    ] {
        if let Some(value) = builder_boolean_predicate(text, method) {
            properties.insert(property.to_owned(), json!(value));
        }
    }

    if let Some(value) = builder_enum_argument(text, "mapColor") {
        properties.insert("map_color".to_owned(), json!(value));
    }
    for (property, method) in [
        ("push_reaction", "pushReaction"),
        ("instrument", "instrument"),
        ("offset_type", "offsetType"),
    ] {
        if let Some(value) = builder_enum_value(text, method) {
            properties.insert(property.to_owned(), json!(value));
        }
    }
    let harvest_level = number_after(text, &[
        r#"(?i)\bsetHarvestLevel\s*\(\s*["'][^"']+["']\s*,\s*(\d+)"#,
        r#"(?i)\bharvestLevel\s*\(\s*(\d+)"#,
    ]).unwrap_or(0.0).clamp(0.0, 10.0) as u32;
    properties.insert("harvest_level".to_owned(), json!(harvest_level));
    properties.insert(
        "has_gravity".to_owned(),
        json!(
            text.contains("SandBlock")
                || text.contains("FallingBlock")
                || text.contains("BlockFalling")
                || source.superclass.contains("FallingBlock")
                || source.superclass.contains("BlockFalling")
                || source.class_name.contains("Sand")
        ),
    );
    properties.insert(
        "waterloggable".to_owned(),
        json!(text.contains("waterlogged") || text.contains("WATERLOGGED")),
    );
    properties.insert("has_block_item".to_owned(), json!(true));
    properties.insert("max_stack_size".to_owned(), json!(64));
    properties.insert(
        "requires_correct_tool".to_owned(),
        json!(text.contains("setHarvestLevel") || text.contains("requiresCorrectToolForDrops")),
    );
    let legacy_random_ticks = crate::regex_cache::cached_regex(r"(?i)\bsetTickRandomly\s*\(\s*(true|false)\s*\)")
        .expect("static legacy random tick flag regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().eq_ignore_ascii_case("true"));
    let legacy_random_tick_call = crate::regex_cache::cached_regex(r"(?i)\bsetTickRandomly\s*\(")
        .expect("static legacy random tick setter regex")
        .is_match(text);
    let random_ticks = legacy_random_ticks.unwrap_or_else(|| {
        legacy_random_tick_call || text.contains("randomTicks") || text.contains("tickRandomly")
    });
    properties.insert("random_ticks".to_owned(), json!(random_ticks));
    if !properties.contains_key("replaceable") {
        properties.insert(
            "replaceable".to_owned(),
            json!(text.contains("replaceable") || text.contains("REPLACEABLE")),
        );
    }
    if let Some(value) = number_after(text, &[r"\bsetLightOpacity\s*\(\s*(\d+)\s*\)"]) {
        properties.insert("light_opacity".to_owned(), json!(value as i64));
    }

    if let Some(sound) = block_sound_type(text) {
        properties.insert("step_sound".to_owned(), json!(sound));
    }

    let destroy_tool = if text.contains("BlockTags.MINEABLE_WITH_PICKAXE") || text.contains("pickaxe") {
        Some("Pickaxe")
    } else if text.contains("BlockTags.MINEABLE_WITH_AXE") || text.contains("axe") {
        Some("Axe")
    } else if text.contains("BlockTags.MINEABLE_WITH_SHOVEL") || text.contains("shovel") {
        Some("Shovel")
    } else {
        None
    };
    if let Some(tool) = destroy_tool {
        properties.insert("destroy_tool".to_owned(), json!(tool));
    }
    if let Some((drop, amount)) = extract_block_drop(text, field_registry_map) {
        properties.insert("custom_drop".to_owned(), json!(drop));
        properties.insert("drop_amount".to_owned(), json!(amount));
        properties.insert("use_loot_table_for_drops".to_owned(), json!(false));
    }
    properties
}

fn block_display(registry: &str) -> String {
    registry.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars=word.chars();
            match chars.next() {
                Some(first) => {
                    let mut out=first.to_ascii_uppercase().to_string();
                    out.extend(chars.map(|ch|ch.to_ascii_lowercase()));
                    out
                },
                None => String::new()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn placeholder_png() -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+iZ1sAAAAASUVORK5CYII="
    ).expect("embedded PNG is valid")
}

/// Build a native MCreator block element from recovered source properties and model-derived fields.
pub fn build_block_element(
    template: &Value,
    source: &BlockSource,
    model_info: &Value,
    texture_fields: &BTreeMap<String,String>,
    imported_fv: i64,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> (Value, Vec<String>) {
    let mut definition=template.get("definition").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut warnings=Vec::new();
    let registry=&source.registry_name;

    definition.insert("name".to_owned(),json!(block_display(registry)));
    definition.insert("creativeTabs".to_owned(),json!(["BUILDING_BLOCKS"]));
    let recovered = source_block_properties_with_registry_map(source, field_registry_map);
    let mcreator_hardness = recovered.get("hardness").and_then(Value::as_f64).unwrap_or(1.0).max(0.0);
    definition.insert("hardness".to_owned(), json!(mcreator_hardness));
    definition.insert("resistance".to_owned(), recovered.get("resistance").cloned().unwrap_or(json!(1.0)));
    let light = recovered.get("light_level").and_then(Value::as_f64).unwrap_or(0.0);
    definition.insert("luminance".to_owned(),json!({"fixedValue":light}));
    definition.insert("hasGravity".to_owned(),recovered.get("has_gravity").cloned().unwrap_or(json!(false)));
    definition.insert("isWaterloggable".to_owned(),recovered.get("waterloggable").cloned().unwrap_or(json!(false)));
    definition.insert("hasBlockItem".to_owned(),json!(true));
    definition.insert("maxStackSize".to_owned(),json!(64));
    definition.insert("rarity".to_owned(),json!("COMMON"));

    for key in ["renderType","customModelName","texture","textureTop","textureBottom","textureLeft","textureFront","textureRight","textureBack"] {
        if let Some(value)=model_info.get(key) {
            definition.insert(key.to_owned(),value.clone());
        }
    }
    // Cross/crop geometry is a pair of alpha-cutout planes, not an opaque
    // cube. Without these fields MCreator renders the texture background and
    // marks the block as an occluding full cube, hiding the block below it.
    let is_cross_model = model_info.get("renderType").and_then(Value::as_i64) == Some(12)
        || model_info.get("customModelName").and_then(Value::as_str) == Some("Cross model");
    if is_cross_model {
        definition.insert("hasTransparency".to_owned(), json!(true));
        definition.insert("transparencyType".to_owned(), json!("CUTOUT"));
        definition.insert("hasCustomOpacity".to_owned(), json!(true));
        definition.insert("lightOpacity".to_owned(), json!(0));
    }
    for (key,value) in texture_fields {
        definition.insert(key.clone(),json!(value));
    }
    if let Some(texture)=texture_fields.get("texture") {
        definition.insert("itemTexture".to_owned(),json!(texture));
        definition.insert("particleTexture".to_owned(),json!(texture));
    }

    if let Some(value) = recovered.get("light_opacity") {
        definition.insert("lightOpacity".to_owned(), value.clone());
    }
    if recovered.get("requires_correct_tool").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("requiresCorrectTool".to_owned(),json!(true));
    }
    if let Some(value) = recovered.get("destroy_tool") {
        definition.insert("destroyTool".to_owned(), value.clone());
    }
    if recovered.get("random_ticks").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("tickRandomly".to_owned(), json!(true));
    }
    if recovered.get("replaceable").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("isReplaceable".to_owned(), json!(true));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_PICKAXE") || source.source_text.contains("pickaxe") {
        definition.insert("destroyTool".to_owned(),json!("Pickaxe"));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_AXE") || source.source_text.contains("axe") {
        definition.insert("destroyTool".to_owned(),json!("Axe"));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_SHOVEL") || source.source_text.contains("shovel") {
        definition.insert("destroyTool".to_owned(),json!("Shovel"));
    }
    if source.source_text.contains("randomTicks") || source.source_text.contains("tickRandomly") {
        definition.insert("tickRandomly".to_owned(),json!(true));
    }
    if source.source_text.contains("replaceable") || source.source_text.contains("REPLACEABLE") {
        definition.insert("isReplaceable".to_owned(),json!(true));
    }
    if model_info.as_object().is_none_or(Map::is_empty) {
        warnings.push("No block model/blockstate JSON could be resolved; template render defaults were retained.".to_owned());
    }
    let has_static_drop = apply_block_drop_updates(&mut definition, &source.source_text, field_registry_map);
    if !has_static_drop && (source.source_text.contains("getDrops") || source.source_text.contains("getDrop")) {
        warnings.push("Custom block drop behavior was detected but could not be reduced to a static ItemStack; its loot behavior needs manual reconstruction.".to_owned());
    }

    let fv=template.get("_fv").and_then(Value::as_i64).unwrap_or(imported_fv).clamp(0,89);
    (json!({"_fv":fv,"_type":"block","definition":definition}),warnings)
}

/// Export registered Java block classes with blockstate/model JSON and texture resources.
pub fn export_blocks_to_workspace(
    source_roots:&[PathBuf],
    workspace_root:&Path,
    source_modid:&str,
    imported_fv:i64
)->Result<BlockWorkspaceExportReport>{
    let workspace_root=fs::canonicalize(workspace_root).unwrap_or_else(|_|workspace_root.to_path_buf());
    let workspace_file=workspace_file(&workspace_root)?;
    let bytes=fs::read(&workspace_file)?;
    let mut workspace:Value=serde_json::from_slice(&bytes)?;
    let target_modid=workspace.get("workspaceSettings").and_then(|v|v.get("modid")).and_then(Value::as_str)
        .filter(|s|!s.trim().is_empty()).unwrap_or("converted_mod").to_owned();
    let discovered: Vec<BlockSource> = discover_block_sources(source_roots)?
        .into_iter()
        .filter(|source| !is_plant_source(source))
        .collect();
    let template=definition_template(&workspace_root)?;
    let field_registry_map = crate::recipe_bridge::source_field_registered_names(source_roots, source_modid);
    let localization = crate::localization::LocalizationCatalog::load(source_roots, &field_registry_map);
    let creative_tabs = crate::localization::CreativeTabCatalog::load(source_roots);

    let mut report=BlockWorkspaceExportReport{
        workspace_file:workspace_file.clone(),discovered:discovered.len(),exported:0,skipped:0,records:Vec::new(),warnings:Vec::new()
    };
    let mut existing=HashSet::<String>::new();
    let mut used=HashSet::<String>::new();
    for item in workspace.get("mod_elements").and_then(Value::as_array).into_iter().flatten(){
        if item.get("type").and_then(Value::as_str)==Some("block"){
            existing.insert(item.get("registry_name").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase());
        }
        if let Some(name)=item.get("name").and_then(Value::as_str){used.insert(name.to_ascii_lowercase());}
    }

    let texture_root=workspace_root.join("src/main/resources/assets").join(&target_modid).join("textures");
    let output_elements=workspace_root.join("elements");
    fs::create_dir_all(&texture_root)?;
    fs::create_dir_all(&output_elements)?;

    for source in discovered{
        let registry=source.registry_name.to_ascii_lowercase();
        if existing.contains(&registry){report.skipped+=1;continue;}
        let copied=crate::block_model_bridge::copy_source_block_model_resources(source_roots,source_modid,&target_modid,&registry,&workspace_root)?;
        let info=crate::block_model_bridge::mcreator_block_model_info(source_roots,source_modid,&registry);
        let model_path=info.get("modelPath").and_then(Value::as_str).map(Path::new);
        let mut textures=BTreeMap::<String,String>::new();
        for key in ["texture","textureTop","textureBottom","textureLeft","textureFront","textureRight","textureBack"]{
            let raw=info.get(key).and_then(Value::as_str).unwrap_or("");
            if raw.is_empty(){continue;}
            let resolved=crate::block_model_bridge::copy_model_ref_texture_to_workspace(
                model_path,raw,&texture_root,"block",&registry
            )?;
            if !resolved.starts_with("minecraft:") {
                let target=texture_root.join("block").join(format!("{resolved}.png"));
                if !target.is_file() {
                    fs::create_dir_all(target.parent().unwrap())?;
                    fs::write(&target,placeholder_png())?;
                    report.warnings.push(format!("Model texture '{}' for {} could not be copied; generated placeholder '{}'.",raw,registry,target.file_name().unwrap_or_default().to_string_lossy()));
                }
            }
            textures.insert(key.to_owned(),resolved);
        }

        if !textures.contains_key("texture") {
            let raw_stem=registry.clone();
            let target=texture_root.join("block").join(format!("{raw_stem}.png"));
            if !target.exists(){fs::write(&target,placeholder_png())?;}
            textures.insert("texture".to_owned(),raw_stem.clone());
            report.warnings.push(format!("No usable block texture resolved for {}; generated placeholder icon.",registry));
        }

        let name_base=source.class_name.strip_prefix("Block").unwrap_or(&source.class_name);
        let mut element_name=pascal(name_base);
        if element_name.is_empty(){element_name=pascal(&registry);}
        let base=element_name.clone();
        let mut suffix=2;
        while !used.insert(element_name.to_ascii_lowercase()){
            element_name=format!("{base}{suffix}");
            suffix+=1;
        }

        let (mut element,mut warnings)=build_block_element(&template,&source,&info,&textures,imported_fv,&field_registry_map);
        let display = localization.translated_name(&registry, &block_display(&registry));
        if let Some(definition) = element.get_mut("definition").and_then(Value::as_object_mut) {
            apply_block_sound_bindings(definition, &source.source_text, &source.registry_name, &workspace);
            if definition.contains_key("name") {
                definition.insert("name".to_owned(), json!(display));
            }
            if let Some(tab) = creative_tabs.resolve(&source.class_name, &source.source_text) {
                definition.insert("creativeTabs".to_owned(), json!([tab]));
            }
            let information = localization.item_information(&source.source_text, &registry);
            if !information.is_empty() && definition.contains_key("specialInformation") {
                definition.insert("specialInformation".to_owned(), json!({"fixedValue": information}));
            }
        }
        if source.source_text.trim().is_empty() {
            warnings.push("Block class and registry ID were recovered from compiled bytecode only; source-defined state properties, hardness, drops, and special behavior may need manual reconstruction.".to_owned());
        }
        let element_path=output_elements.join(format!("{element_name}.mod.json"));
        fs::write(&element_path,format!("{}\n",serde_json::to_string_pretty(&element)?))
            .with_context(||format!("Writing block element {}",element_path.display()))?;
        let mut metadata=BTreeSet::<String>::new();
        for path in &copied{
            metadata.insert(path.strip_prefix(&workspace_root).unwrap_or(path).to_string_lossy().replace('\\',"/"));
        }
        for value in textures.values(){
            if value.starts_with("minecraft:"){continue;}
            let path=texture_root.join("block").join(format!("{value}.png"));
            if path.is_file(){
                metadata.insert(path.strip_prefix(&workspace_root).unwrap_or(&path).to_string_lossy().replace('\\',"/"));
                let sidecar=PathBuf::from(format!("{}.mcmeta",path.display()));
                if sidecar.is_file(){
                    metadata.insert(sidecar.strip_prefix(&workspace_root).unwrap_or(&sidecar).to_string_lossy().replace('\\',"/"));
                }
            }
        }
        let descriptor=json!({
            "name":element_name,"type":"block","compiles":true,"locked_code":false,
            "registry_name":registry,
            "metadata":{"files":metadata.iter().cloned().collect::<Vec<_>>()},
            "path":format!("~/{}/Blocks",source_modid.replace('-',"_")),
            "mojmodelbridge_generated":true,
            "mojmodelbridge_source_modid":source_modid,
            "mojmodelbridge_source_class":source.class_name,
            "mojmodelbridge_source_path":source.source_path
        });
        workspace["mod_elements"].as_array_mut().expect("workspace mod_elements array").push(descriptor);
        if !workspace.get("language_map").is_some_and(Value::is_object){workspace["language_map"]=json!({});}
        if !workspace["language_map"].get("en_us").is_some_and(Value::is_object){workspace["language_map"]["en_us"]=json!({});}
        let language=workspace["language_map"]["en_us"].as_object_mut().unwrap();
        language.insert(format!("block.{target_modid}.{registry}"),json!(display));
        language.insert(format!("block.{target_modid}.{registry}.name"),json!(display));
        language.insert(format!("block.{target_modid}.{element_name}"),json!(display));
        language.insert(format!("block.{target_modid}.{element_name}.name"),json!(display));

        report.exported+=1;
        report.warnings.extend(warnings.clone());
        report.records.push(BlockExportRecord{
            class_name:source.class_name,element_name,registry_name:registry,
            render_type:info.get("renderType").and_then(Value::as_i64).unwrap_or(0),
            textures,source_resources:metadata.into_iter().collect(),warnings
        });
        existing.insert(source.registry_name.to_ascii_lowercase());
    }

    fs::write(&workspace_file,format!("{}\n",serde_json::to_string_pretty(&workspace)?))
        .with_context(||format!("Writing workspace descriptor {}",workspace_file.display()))?;
    Ok(report)
}

#[cfg(test)]
mod tests{
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn discovers_legacy_and_modern_registered_block_classes(){
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("Registry.java"),r#"
            public class Registry {
                public static Block DEMO = new DemoBlock();
                public static void register(){ GameRegistry.registerBlock(DEMO,"demo_block"); }
            }
            class DemoBlock extends Block { }
            class ModernBlock extends Block { }
            class ModernRegistry {
                static final RegistryObject<Block> MODERN = BLOCKS.register("modern",()->new ModernBlock());
            }
        "#).unwrap();
        let found=discover_block_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),2);
        assert!(found.iter().any(|b|b.class_name=="DemoBlock"&&b.registry_name=="demo_block"));
        assert!(found.iter().any(|b|b.class_name=="ModernBlock"&&b.registry_name=="modern"));
    }

    #[test]
    fn isolates_properties_for_multiple_block_classes_in_one_source_file() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Registry.java"), r#"
            class Registry {
                static Block STONE = new StoneBlock();
                static Block RUBY = new RubyBlock();
                static void register() {
                    GameRegistry.registerBlock(STONE, "stone");
                    GameRegistry.registerBlock(RUBY, "ruby");
                }
            }
            class StoneBlock extends Block {
                StoneBlock() { setHarvestLevel("pickaxe", 1); }
            }
            class RubyBaseBlock extends Block {
                RubyBaseBlock() { setHardness(4.0F); }
            }
            class RubyBlock extends RubyBaseBlock {
                RubyBlock() { setHarvestLevel("pickaxe", 2); }
            }
        "#).unwrap();

        let found = discover_block_sources(&[temp.path().to_path_buf()]).unwrap();
        let stone = found.iter().find(|block| block.registry_name == "stone").unwrap();
        let ruby = found.iter().find(|block| block.registry_name == "ruby").unwrap();

        assert!(!stone.source_text.contains("class RubyBlock"));
        assert!(!ruby.source_text.contains("class StoneBlock"));
        let stone_properties = source_block_properties(stone);
        let ruby_properties = source_block_properties(ruby);
        assert_eq!(stone_properties["harvest_level"], 1);
        assert_eq!(ruby_properties["harvest_level"], 2);
        assert_eq!(ruby_properties["hardness"], 4.0);
    }

    #[test]
    fn recognizes_intermediate_block_bases_and_inline_legacy_registrations() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Registry.java"), r#"
            class Registry {
                static void register() {
                    GameRegistry.registerBlock(new RubyOre(), "ruby_ore");
                    GameRegistry.registerBlock(BlockGem.class, "block_gem");
                }
            }
            class BlockOre extends Block { }
            class RubyOre extends BlockOre { }
            class BlockGem extends Block { }
        "#).unwrap();

        let found = discover_block_sources(&[temp.path().to_path_buf()]).unwrap();
        assert_eq!(found.len(), 2);
        assert!(found.iter().any(|block| block.class_name == "RubyOre" && block.registry_name == "ruby_ore"));
        assert!(found.iter().any(|block| block.class_name == "BlockGem" && block.registry_name == "block_gem"));
    }

    #[test]
    fn plant_like_subclasses_are_not_emitted_as_regular_blocks() {
        let plant = BlockSource {
            class_name: "RubyFlower".to_owned(),
            superclass: "BlockFlower".to_owned(),
            registry_name: "ruby_flower".to_owned(),
            source_path: "RubyFlower.java".to_owned(),
            source_text: String::new(),
        };
        let ordinary = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: String::new(),
        };
        assert!(is_plant_source(&plant));
        assert!(!is_plant_source(&ordinary));
    }

    #[test]
    fn excludes_plant_subclasses_from_block_elements() {
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("Registry.java"),r#"
            public class Registry {
                public static Block FLOWER = new RubyFlower();
                public static void register() {
                    GameRegistry.registerBlock(FLOWER, "ruby_flower");
                }
            }
            class RubyFlower extends BlockFlower { }
        "#).unwrap();
        let found=discover_block_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),1);
        assert!(is_plant_source(&found[0]));
    }

    #[test]
    fn exposes_source_block_properties_as_editable_metadata() {
        let source = BlockSource {
            class_name: "GlowStoneBlock".to_owned(),
            superclass: "FallingBlock".to_owned(),
            registry_name: "glow_stone".to_owned(),
            source_path: "GlowStoneBlock.java".to_owned(),
            source_text: r#"
                new BlockBehaviour.Properties()
                    .strength(3.5F, 12.0F)
                    .lightLevel(() -> 11)
                    .requiresCorrectToolForDrops()
                    .randomTicks()
                    .sound(SoundType.METAL);
                setLightOpacity(4);
                BlockTags.MINEABLE_WITH_PICKAXE;
                waterlogged = true;
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["hardness"], 3.5);
        assert_eq!(properties["resistance"], 12.0);
        assert_eq!(properties["light_level"], 11.0);
        assert_eq!(properties["has_gravity"], true);
        assert_eq!(properties["requires_correct_tool"], true);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["step_sound"], "METAL");
        assert_eq!(properties["light_opacity"], 4);
        assert_eq!(properties["destroy_tool"], "Pickaxe");
    }


    #[test]
    fn mcreator_block_export_uses_normalized_legacy_light_emission() {
        let source = BlockSource {
            class_name: "LegacyGlowBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_glow".to_owned(),
            source_path: "LegacyGlowBlock.java".to_owned(),
            source_text: "setLightLevel(0.8F); setBlockUnbreakable();".to_owned(),
        };
        let template: Value = serde_json::from_str(
            include_str!("../assets/mcreator_templates/BlockSchema.mod.json")
        ).unwrap();
        let (element, _) = build_block_element(
            &template,
            &source,
            &json!({}),
            &BTreeMap::new(),
            89,
            &BTreeMap::new(),
        );
        assert_eq!(element["definition"]["luminance"]["fixedValue"], 12.0);
        assert_eq!(element["definition"]["hardness"], 0.0);
    }

    #[test]
    fn recovers_extended_neoforge_block_behaviour_properties() {
        let source = BlockSource {
            class_name: "SpecialBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "special_block".to_owned(),
            source_path: "SpecialBlock.java".to_owned(),
            source_text: r#"
                BlockBehaviour.Properties.of()
                    .destroyTime(4.0F)
                    .explosionResistance(18.0F)
                    .friction(0.91F)
                    .speedFactor(0.7F)
                    .jumpFactor(1.2F)
                    .lightLevel(state -> 13)
                    .noCollission()
                    .noOcclusion()
                    .ignitedByLava()
                    .replaceable()
                    .forceSolidOff()
                    .noTerrainParticles()
                    .mapColor(DyeColor.ORANGE)
                    .pushReaction(PushReaction.DESTROY)
                    .instrument(NoteBlockInstrument.BELL)
                    .offsetType(BlockBehaviour.OffsetType.XYZ)
                    .emissiveRendering((state, level, pos) -> true)
                    .isSuffocating((state, level, pos) -> false)
                    .isViewBlocking((state, level, pos) -> false)
                    .isRedstoneConductor((state, level, pos) -> true)
                    .hasPostProcess((state, level, pos) -> true);
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["hardness"], 4.0);
        assert_eq!(properties["resistance"], 18.0);
        assert_eq!(properties["friction"], 0.91);
        assert_eq!(properties["speed_factor"], 0.7);
        assert_eq!(properties["jump_factor"], 1.2);
        assert_eq!(properties["light_level"], 13.0);
        assert_eq!(properties["no_collision"], true);
        assert_eq!(properties["no_occlusion"], true);
        assert_eq!(properties["ignited_by_lava"], true);
        assert_eq!(properties["replaceable"], true);
        assert_eq!(properties["force_solid_off"], true);
        assert_eq!(properties["no_terrain_particles"], true);
        assert_eq!(properties["map_color"], "DyeColor.ORANGE");
        assert_eq!(properties["push_reaction"], "DESTROY");
        assert_eq!(properties["instrument"], "BELL");
        assert_eq!(properties["offset_type"], "XYZ");
        assert_eq!(properties["emissive_rendering"], true);
        assert_eq!(properties["is_suffocating"], false);
        assert_eq!(properties["is_view_blocking"], false);
        assert_eq!(properties["is_redstone_conductor"], true);
        assert_eq!(properties["has_post_process"], true);
    }

    #[test]
    fn recovers_dynamic_shape_liquid_and_loot_table_flags() {
        let source = BlockSource {
            class_name: "SpecialShapeBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "special_shape".to_owned(),
            source_path: "SpecialShapeBlock.java".to_owned(),
            source_text: r#"
                BlockBehaviour.Properties.of()
                    .dynamicShape()
                    .liquid()
                    .noLootTable()
                    .isValidSpawn((state, level, pos, entityType) -> false);
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["dynamic_shape"], true);
        assert_eq!(properties["liquid"], true);
        assert_eq!(properties["no_loot_table"], true);
        assert_eq!(properties["is_valid_spawn"], false);
    }

    #[test]
    fn converts_common_legacy_block_constructor_properties() {
        let source = BlockSource {
            class_name: "LegacyBedrock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_bedrock".to_owned(),
            source_path: "LegacyBedrock.java".to_owned(),
            source_text: "setBlockUnbreakable(); setTickRandomly(true); setLightLevel(0.8F);".to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["unbreakable"], true);
        assert_eq!(properties["hardness"], -1.0);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["light_level"], 12.0);

        let disabled = BlockSource {
            class_name: "NoRandomTicks".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "no_random_ticks".to_owned(),
            source_path: "NoRandomTicks.java".to_owned(),
            source_text: "setTickRandomly(false);".to_owned(),
        };
        assert_eq!(source_block_properties(&disabled)["random_ticks"], false);

        let half_light = BlockSource {
            class_name: "HalfLightBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "half_light".to_owned(),
            source_path: "HalfLightBlock.java".to_owned(),
            source_text: "setLightLevel(0.5F);".to_owned(),
        };
        assert_eq!(source_block_properties(&half_light)["light_level"], 7.0);

        let legacy_wood_sound = BlockSource {
            class_name: "WoodSoundBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "wood_sound".to_owned(),
            source_path: "WoodSoundBlock.java".to_owned(),
            source_text: "setStepSound(Block.soundTypeWood);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_wood_sound)["step_sound"], "WOOD");

        let legacy_gravel_sound = BlockSource {
            class_name: "GravelSoundBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "gravel_sound".to_owned(),
            source_path: "GravelSoundBlock.java".to_owned(),
            source_text: "setStepSound(Block.soundTypeGravel);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_gravel_sound)["step_sound"], "GRAVEL");

        let slippery_ice = BlockSource {
            class_name: "SlipperyIce".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "slippery_ice".to_owned(),
            source_path: "SlipperyIce.java".to_owned(),
            source_text: "this.slipperiness = 0.98F;".to_owned(),
        };
        assert_eq!(source_block_properties(&slippery_ice)["friction"], 0.98);

        let legacy_resistance = BlockSource {
            class_name: "BlastResistantBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "blast_resistant".to_owned(),
            source_path: "BlastResistantBlock.java".to_owned(),
            source_text: "setResistance(5.0F);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_resistance)["resistance"], 15.0);

        let constant_method_ice = BlockSource {
            class_name: "ConstantMethodIce".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "constant_method_ice".to_owned(),
            source_path: "ConstantMethodIce.java".to_owned(),
            source_text: "public float getSlipperiness(IBlockState state, IBlockAccess world, BlockPos pos) { return 0.98F; }".to_owned(),
        };
        assert_eq!(source_block_properties(&constant_method_ice)["friction"], 0.98);
    }

    #[test]
    fn recovers_legacy_get_item_dropped_and_quantity_dropped_overrides() {
        let vanilla = BlockSource {
            class_name: "LegacyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_ore".to_owned(),
            source_path: "LegacyOre.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return Item.getItemFromBlock(Blocks.DIAMOND_BLOCK); } public int quantityDropped(Random random) { return 3; }".to_owned(),
        };
        let properties = source_block_properties_with_registry_map(&vanilla, &BTreeMap::new());
        assert_eq!(properties["custom_drop"], "Items.DIAMOND_BLOCK");
        assert_eq!(properties["drop_amount"], 3);

        let custom = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return ModItems.RUBY; }".to_owned(),
        };
        let fields = BTreeMap::from([(
            "RUBY".to_owned(),
            BTreeSet::from(["ruby".to_owned()]),
        )]);
        let properties = source_block_properties_with_registry_map(&custom, &fields);
        assert_eq!(properties["custom_drop"], "Items.RUBY");
        assert_eq!(properties["drop_amount"], 1);

        let none = BlockSource {
            class_name: "NoDrop".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "no_drop".to_owned(),
            source_path: "NoDrop.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return Items.AIR; }".to_owned(),
        };
        let properties = source_block_properties_with_registry_map(&none, &BTreeMap::new());
        assert_eq!(properties["custom_drop"], "");
        assert_eq!(properties["drop_amount"], 0);
    }

    #[test]
    fn infers_block_properties_and_model_textures_into_template(){
        let source=BlockSource{
            class_name:"DemoBlock".to_owned(),superclass:"Block".to_owned(),registry_name:"demo_block".to_owned(),
            source_path:"DemoBlock.java".to_owned(),
            source_text:"new BlockBehaviour.Properties().strength(2.5F, 6.0F).lightLevel(() -> 12).requiresCorrectToolForDrops();".to_owned()
        };
        let template:Value=serde_json::from_str(include_str!("../assets/mcreator_templates/BlockSchema.mod.json")).unwrap();
        let info=json!({"renderType":11,"customModelName":"Single texture","texture":"demo_block","modelPath":"block.json"});
        let textures=BTreeMap::from([("texture".to_owned(),"demo_block".to_owned())]);
        let (element,warnings)=build_block_element(&template,&source,&info,&textures,89,&BTreeMap::new());
        assert!(warnings.is_empty());
        assert_eq!(element["_type"],"block");
        assert_eq!(element["definition"]["hardness"],2.5);
        assert_eq!(element["definition"]["resistance"],6.0);
        assert_eq!(element["definition"]["luminance"]["fixedValue"],12.0);
        assert_eq!(element["definition"]["renderType"],11);
        assert_eq!(element["definition"]["texture"],"demo_block");
        assert_eq!(element["definition"]["requiresCorrectTool"],true);

        let cross_info=json!({
            "renderType":12,
            "customModelName":"Cross model",
            "texture":"demo_cross_plant"
        });
        let (cross_element,cross_warnings)=build_block_element(
            &template,&source,&cross_info,&textures,89,&BTreeMap::new()
        );
        assert!(cross_warnings.is_empty());
        assert_eq!(cross_element["definition"]["hasTransparency"],true);
        assert_eq!(cross_element["definition"]["transparencyType"],"CUTOUT");
        assert_eq!(cross_element["definition"]["hasCustomOpacity"],true);
        assert_eq!(cross_element["definition"]["lightOpacity"],0);

        let normal_info=json!({
            "renderType":11,
            "customModelName":"Single texture",
            "texture":"demo_block"
        });
        let (normal_element,_) = build_block_element(
            &template,&source,&normal_info,&textures,89,&BTreeMap::new()
        );
        assert_eq!(normal_element["definition"]["hasTransparency"],false);
        assert_eq!(normal_element["definition"]["transparencyType"],"SOLID");
    }

    #[test]
    fn infers_block_sound_event_and_normalizes_explicit_sound_types() {
        let workspace = json!({
            "sound_elements": [
                {"name": "ambient_wind"},
                {"name": "ruby_ore_step"},
                {"name": "stone_break"}
            ]
        });
        let mut definition = Map::new();
        for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
            definition.insert(key.to_owned(), json!("CUSTOM:old"));
        }
        apply_block_sound_bindings(
            &mut definition,
            "Ruby ore block walking",
            "ruby_ore",
            &workspace,
        );
        assert_eq!(definition["soundOnStep"], "ruby_ore_step");
        assert_eq!(definition["isCustomSoundType"], false);
        for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
            assert_eq!(definition[key], "");
        }

        apply_block_sound_bindings(
            &mut definition,
            ".sound(SoundType.CLOTH)",
            "ruby_ore",
            &workspace,
        );
        assert_eq!(definition["soundOnStep"], "WOOL");
    }

    #[test]
    fn maps_legacy_and_modern_block_sound_types_to_mcreator_values() {
        for (source, expected) in [
            ("SoundType.CLOTH", "WOOL"),
            ("SoundType.SLIME_BLOCK", "SLIME"),
            ("SoundType.BAMBOO_SAPLING", "BAMBOO"),
            ("SoundType.FLOWERING_AZALEA", "PLANT"),
            ("SoundType.ROOTED_DIRT", "GROUND"),
            ("SoundType.WET_GRASS", "GRASS"),
            ("SoundType.POWDER_SNOW", "POWDER_SNOW"),
        ] {
            assert_eq!(block_sound_type(source), Some(expected), "{source}");
        }
        assert_eq!(block_sound_type("woodSoundType"), Some("WOOD"));
        assert_eq!(block_sound_type("SoundType.UNKNOWN"), Some("STONE"));
        assert_eq!(block_sound_type("no sound configured"), None);
    }

    #[test]
    fn recovers_static_custom_block_drops_and_explicit_empty_drops() {
        let item_source = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "return new ItemStack(RUBY, 3);".to_owned(),
        };
        let registry = BTreeMap::from([(
            "RUBY".to_owned(),
            BTreeSet::from(["ruby_gem".to_owned()]),
        )]);
        let template: Value = serde_json::from_str(include_str!(
            "../assets/mcreator_templates/BlockSchema.mod.json"
        )).unwrap();
        let (element, warnings) = build_block_element(
            &template,
            &item_source,
            &json!({"renderType": 11, "customModelName": "Single texture", "texture": "ruby_ore"}),
            &BTreeMap::new(),
            89,
            &registry,
        );
        assert!(warnings.is_empty());
        assert_eq!(element["definition"]["customDrop"], "Items.RUBY_GEM");
        assert_eq!(element["definition"]["dropAmount"], 3);
        assert_eq!(element["definition"]["useLootTableForDrops"], false);

        let empty_source = BlockSource {
            source_text: "return Collections.emptyList();".to_owned(),
            ..item_source
        };
        let (empty, warnings) = build_block_element(
            &template,
            &empty_source,
            &json!({"renderType": 11, "customModelName": "Single texture", "texture": "ruby_ore"}),
            &BTreeMap::new(),
            89,
            &BTreeMap::new(),
        );
        assert!(warnings.is_empty());
        assert_eq!(empty["definition"]["customDrop"], "");
        assert_eq!(empty["definition"]["dropAmount"], 0);
        assert_eq!(empty["definition"]["useLootTableForDrops"], false);
    }

    #[test]
    fn exports_registered_block_with_blockstate_model_texture_and_manifest(){
        let temp=tempdir().unwrap();
        let source=temp.path().join("source");
        let workspace=temp.path().join("workspace");
        let assets=source.join("assets/demo");
        for directory in [
            assets.join("blockstates"),assets.join("models/block"),assets.join("textures/block")
        ]{fs::create_dir_all(&directory).unwrap();}
        fs::write(source.join("Registry.java"),r#"
            public class Registry {
                public static Block DEMO = new DemoBlock();
                public static void register(){ GameRegistry.registerBlock(DEMO,"demo_block"); }
            }
            class DemoBlock extends Block { }
        "#).unwrap();
        fs::write(assets.join("blockstates/demo_block.json"),br#"{"variants":{"":{"model":"demo:block/demo_block"}}}"#).unwrap();
        fs::write(assets.join("models/block/demo_block.json"),br#"{"parent":"minecraft:block/cube_all","textures":{"all":"demo:block/demo_block"}}"#).unwrap();
        fs::write(assets.join("textures/block/demo_block.png"),b"png").unwrap();
        fs::create_dir_all(&workspace).unwrap();
        fs::write(workspace.join("test.mcreator"),serde_json::to_vec(&json!({
            "mcreatorVersion":202600,"workspaceSettings":{"modid":"converted"},"mod_elements":[]
        })).unwrap()).unwrap();

        let report=export_blocks_to_workspace(&[source],&workspace,"demo",89).unwrap();
        assert_eq!(report.discovered,1);
        assert_eq!(report.exported,1);
        let element:Value=serde_json::from_slice(&fs::read(workspace.join("elements/DemoBlock.mod.json")).unwrap()).unwrap();
        assert_eq!(element["_type"],"block");
        assert_eq!(element["definition"]["renderType"],11);
        assert_eq!(element["definition"]["texture"],"demo_block");
        assert!(workspace.join("src/main/resources/assets/converted/blockstates/demo_block.json").is_file());
        assert!(workspace.join("src/main/resources/assets/converted/models/block/demo_block.json").is_file());
        assert!(workspace.join("src/main/resources/assets/converted/textures/block/demo_block.png").is_file());
    }
}
).next().unwrap_or(internal_name);
    if let Some(info) = index.classes.get(simple) {
        if let Some(class) = index.parsed_class_paths.get(&info.path) {
            return Some(class.as_ref());
        }
    }
    index.parsed_classes.values()
        .find(|class| class.this_name() == Some(internal_name)
            || class.this_name().and_then(|name| name.rsplit('/').next()) == Some(simple))
        .map(AsRef::as_ref)
}

fn compiled_block_lambda_constant(
    index: &CompiledRegistryIndex,
    owner: &str,
    method_name: &str,
) -> Option<CompiledBlockValue> {
    let class = compiled_block_class_for_name(index, owner)?;
    let method = class.methods.iter().find(|method| method.name == method_name)?;
    let instructions = decode_instructions(&method.code.as_ref()?.code).ok()?;
    let mut returns = Vec::new();
    let mut last = None;
    for instruction in &instructions {
        if let Some(value) = compiled_block_literal(class, instruction) {
            last = Some(value);
        } else if matches!(instruction.opcode, 0xb2) {
            let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            if let Some((field_owner, field_name, _)) = class.member_reference(cp_index) {
                let simple_owner = field_owner.rsplit('/').next().unwrap_or(&field_owner)
                    .rsplit('
    let files = files_java(source_roots);
    let mut texts = Vec::<String>::new();
    let mut class_texts = BTreeMap::<String, String>::new();
    let mut class_paths = BTreeMap::<String, PathBuf>::new();
    let mut parents = BTreeMap::<String, String>::new();
    let mut field_classes = BTreeMap::<String, String>::new();

    for path in &files {
        let Ok(bytes) = fs::read(path) else { continue };
        let text = strip_comments(&String::from_utf8_lossy(&bytes));
        for (class, parent, class_source) in class_headers(&text) {
            class_texts.entry(class.clone()).or_insert(class_source);
            class_paths.entry(class.clone()).or_insert_with(|| path.clone());
            parents.insert(class, parent);
        }
        for (field, class) in constructor_assignments(&text) {
            field_classes.insert(field, class);
        }
        texts.push(text);
    }

    let combined = texts.join("\n");
    let compiled = crate::compiled_registry::scan_compiled_registrations(source_roots)?;
    for (class, info) in &compiled.classes {
        class_paths.entry(class.clone()).or_insert_with(|| info.path.clone());
        parents.entry(class.clone()).or_insert_with(|| info.superclass.clone());
    }
    let field_ids = field_registry_map(&combined);
    let mut class_ids = BTreeMap::<String, BTreeSet<String>>::new();

    for (field, class) in &field_classes {
        if let Some(registry) = field_ids.get(field) {
            class_ids.entry(class.clone()).or_default().insert(registry.clone());
        }
    }
    for (class, registry) in legacy_block_registrations(&combined, &field_classes) {
        class_ids.entry(class).or_default().insert(registry);
    }
    for (class, registry) in modern_block_registrations(&combined) {
        class_ids.entry(class).or_default().insert(registry);
    }
    for (class, registries) in &compiled.registries {
        class_ids.entry(class.clone()).or_default().extend(registries.iter().cloned());
    }

    let mut output = Vec::new();
    for (class, registries) in class_ids {
        let Some(superclass) = parents.get(&class) else { continue };
        if !is_block_class(superclass, &parents, 0) { continue; }
        let mut source_text = class_texts.get(&class).cloned().unwrap_or_default();
        // Include only this block's source and its custom ancestor chain. This
        // preserves inherited constructor settings without leaking sibling blocks.
        let mut parent_name = simple_name(superclass);
        let mut visited_parents = HashSet::<String>::new();
        for _ in 0..12 {
            if parent_name.is_empty() || !visited_parents.insert(parent_name.clone()) {
                break;
            }
            if let Some(parent_source) = class_texts.get(&parent_name)
                .filter(|text| !text.trim().is_empty())
            {
                source_text.push('\n');
                source_text.push_str(parent_source);
            }
            let Some(next) = parents.get(&parent_name) else { break };
            parent_name = simple_name(next);
        }
        let Some(source_path) = class_paths.get(&class) else { continue };
        for registry in registries {
            let source = BlockSource {
                class_name:class.clone(),
                superclass:superclass.clone(),
                registry_name:registry,
                source_path:source_path.to_string_lossy().replace('\\', "/"),
                source_text:source_text.clone(),
            };
            output.push(source);
        }
    }
    output.sort_by(|a,b| a.registry_name.cmp(&b.registry_name).then(a.class_name.cmp(&b.class_name)));
    Ok(output)
}

fn definition_template(root: &Path) -> Result<Value> {
    let elements = root.join("elements");
    if elements.is_dir() {
        let mut candidates: Vec<PathBuf> = fs::read_dir(elements)?.filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("json"))
            .collect();
        candidates.sort();
        for path in candidates {
            let Ok(bytes) = fs::read(&path) else { continue };
            let Ok(value) = serde_json::from_slice::<Value>(&bytes) else { continue };
            if value.get("_type").and_then(Value::as_str) == Some("block")
                && value.get("definition").is_some_and(Value::is_object) {
                return Ok(value);
            }
        }
    }
    serde_json::from_str(include_str!("../assets/mcreator_templates/BlockSchema.mod.json"))
        .context("Parsing embedded MCreator block schema")
}

fn workspace_file(root: &Path) -> Result<PathBuf> {
    let mut candidates = Vec::<(i64,usize,PathBuf)>::new();
    for entry in fs::read_dir(root)? {
        let path=entry?.path();
        if path.extension().and_then(|value|value.to_str()) != Some("mcreator") { continue; }
        let Ok(bytes)=fs::read(&path) else {continue};
        let Ok(value)=serde_json::from_slice::<Value>(&bytes) else {continue};
        if !value.get("workspaceSettings").is_some_and(Value::is_object)
            || !value.get("mod_elements").is_some_and(Value::is_array) { continue; }
        candidates.push((
            value.get("mcreatorVersion").and_then(Value::as_i64).unwrap_or(0),
            value.get("mod_elements").and_then(Value::as_array).map(Vec::len).unwrap_or(0),
            path
        ));
    }
    candidates.sort_by_key(|(version,count,path)|(*version,*count,path.to_string_lossy().to_ascii_lowercase()));
    candidates.pop().map(|(_,_,path)|path)
        .ok_or_else(||anyhow::anyhow!("No valid .mcreator workspace file in {}",root.display()))
}

fn number_after(source: &str, patterns: &[&str]) -> Option<f64> {
    for pattern in patterns {
        let regex=crate::regex_cache::cached_regex(pattern).ok()?;
        if let Some(capture)=regex.captures(source) {
            if let Some(value)=capture.get(1).and_then(|m|m.as_str().parse::<f64>().ok()) {
                if value.is_finite() {return Some(value);}
            }
        }
    }
    None
}


fn builder_method_present(source: &str, method: &str) -> bool {
    let pattern = format!(r"(?i)\.\s*{}\s*\(\s*\)", regex::escape(method));
    crate::regex_cache::cached_regex(&pattern)
        .is_ok_and(|expression| expression.is_match(source))
}

fn builder_enum_argument(source: &str, method: &str) -> Option<String> {
    let pattern = format!(
        r"(?i)\.\s*{}\s*\(\s*((?:[A-Za-z_$][\w$]*\s*\.\s*)*[A-Za-z_$][\w$]*)\s*\)",
        regex::escape(method),
    );
    crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().split_whitespace().collect::<String>())
}

fn builder_enum_value(source: &str, method: &str) -> Option<String> {
    let pattern = format!(
        r"(?i)\.\s*{}\s*\(\s*(?:[A-Za-z_$][\w$]*\s*\.\s*)*([A-Za-z_$][\w$]*)\s*\)",
        regex::escape(method),
    );
    crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_uppercase())
}

fn builder_boolean_predicate(source: &str, method: &str) -> Option<bool> {
    let pattern = format!(
        r"(?is)\.\s*{}\s*\(\s*(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*->\s*(true|false)",
        regex::escape(method),
    );
    let raw = crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)?
        .get(1)?
        .as_str();
    Some(raw.eq_ignore_ascii_case("true"))
}

fn block_sound_type(source_text: &str) -> Option<&'static str> {
    if source_text.contains("woodSoundType") {
        return Some("WOOD");
    }

    // 1.7.10 and 1.8.9 use Block.soundTypeStone / soundTypeWood / etc.
    // 1.12.2 uses setSoundType(SoundType.*), which is matched below.
    let legacy_pattern = crate::regex_cache::cached_regex(
        r"(?i)(?:\bBlock\s*\.\s*)?soundType([A-Za-z0-9_]+)\b",
    ).ok()?;
    if let Some(raw) = legacy_pattern.captures(source_text).and_then(|capture| capture.get(1)) {
        return Some(match raw.as_str().to_ascii_uppercase().as_str() {
            "STONE" => "STONE",
            "WOOD" => "WOOD",
            "GRAVEL" => "GRAVEL",
            "GRASS" => "GRASS",
            "PISTON" => "PISTON",
            "METAL" => "METAL",
            "GLASS" => "GLASS",
            "CLOTH" => "WOOL",
            "SAND" => "SAND",
            "SNOW" => "SNOW",
            "LADDER" => "LADDER",
            "ANVIL" => "ANVIL",
            _ => "STONE",
        });
    }
    if crate::regex_cache::cached_regex(r"(?i)\b(?:Block\s*\.\s*)?SLIME_SOUND\b")
        .ok()?.is_match(source_text)
    {
        return Some("SLIME");
    }

    let pattern = crate::regex_cache::cached_regex(
        r"(?:net\.minecraft\.world\.level\.block\.)?SoundType\.([A-Za-z0-9_]+)",
    ).ok()?;
    let raw = pattern.captures(source_text)?.get(1)?.as_str().to_ascii_uppercase();
    Some(match raw.as_str() {
        "STONE" => "STONE",
        "GRASS" | "WET_GRASS" => "GRASS",
        "WOOD" => "WOOD",
        "LEAVES" => "LEAVES",
        "GRAVEL" => "GRAVEL",
        "GLASS" => "GLASS",
        "METAL" => "METAL",
        "PISTON" => "PISTON",
        "CLOTH" => "WOOL",
        "SAND" => "SAND",
        "SNOW" => "SNOW",
        "LADDER" => "LADDER",
        "ANVIL" => "ANVIL",
        "SLIME_BLOCK" => "SLIME",
        "HONEY_BLOCK" => "HONEY",
        "NETHERRACK" => "NETHERRACK",
        "NETHER_BRICKS" => "NETHER_BRICKS",
        "BONE_BLOCK" => "BONE",
        "NETHERITE_BLOCK" => "NETHERITE",
        "BAMBOO" | "BAMBOO_SAPLING" => "BAMBOO",
        "CROP" | "FLOWERING_AZALEA" | "FUNGUS" => "PLANT",
        "ROOTED_DIRT" => "GROUND",
        "SCULK" => "SCULK",
        "CANDLE" => "CANDLE",
        "AMETHYST" => "AMETHYST",
        "COPPER" => "COPPER",
        "POWDER_SNOW" => "POWDER_SNOW",
        _ => "STONE",
    })
}



fn compact_sound_token(value: &str) -> String {
    value.chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase())
        .collect()
}

/// Port of the old exporter sound inventory scoring. MCreator workspaces
/// store imported sound events as sound_elements; retain each exact element
/// name so the target schema can bind it without inventing a resource ID.
fn infer_block_sound_event(source_text: &str, registry: &str, workspace: &Value) -> Option<String> {
    let inventory = workspace.get("sound_elements").and_then(Value::as_array)?;
    let source_compact = compact_sound_token(source_text);
    let registry_compact = compact_sound_token(registry);
    let role_terms = ["step", "walk", "foot", "stone", "grass", "wood", "metal", "block"];
    let mut best: Option<(i32, String)> = None;

    for item in inventory {
        let Some(name) = item.get("name").and_then(Value::as_str)
            .map(str::trim).filter(|name| !name.is_empty()) else { continue };
        let candidate_compact = compact_sound_token(name);
        let candidate_lower = name.to_ascii_lowercase();
        let mut score = 0;

        if !registry_compact.is_empty()
            && (candidate_compact.contains(&registry_compact)
                || registry_compact.contains(&candidate_compact))
        {
            score += 8;
        }
        if role_terms.iter().any(|term| source_compact.contains(term)) {
            score += 5;
        }
        if role_terms.iter().any(|term| candidate_lower.contains(term)) {
            score += 4;
        }
        let shared_characters = candidate_compact.chars().collect::<BTreeSet<_>>()
            .into_iter().filter(|ch| source_compact.contains(*ch)).count();
        score += shared_characters.min(5) as i32;

        if best.as_ref().is_none_or(|(best_score, _)| score > *best_score) {
            best = Some((score, name.to_owned()));
        }
    }
    best.map(|(_, name)| name)
}

fn apply_block_sound_bindings(
    definition: &mut Map<String, Value>,
    source_text: &str,
    registry: &str,
    workspace: &Value,
) {
    let has_inventory = workspace.get("sound_elements").and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty());
    if !has_inventory {
        return;
    }

    let sound = block_sound_type(source_text)
        .map(str::to_owned)
        .or_else(|| infer_block_sound_event(source_text, registry, workspace))
        .unwrap_or_else(|| "STONE".to_owned());
    definition.insert("soundOnStep".to_owned(), json!(sound));
    definition.insert("isCustomSoundType".to_owned(), json!(false));
    for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
        definition.insert(key.to_owned(), json!(""));
    }
}


/// Recover the statically identifiable ItemStack emitted by a block's drop
/// routine. Dynamic loot tables remain untouched instead of guessing an item.
fn resolve_block_drop_reference(
    raw_reference: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Option<String> {
    let mut reference = raw_reference.trim().trim_end_matches(';').trim().to_owned();
    if reference.is_empty() {
        return None;
    }

    // Item.getItemFromBlock(Blocks.X) is common in legacy getItemDropped overrides.
    if let Some(position) = reference.find("getItemFromBlock") {
        let open = reference[position..].find('(').map(|offset| position + offset)?;
        let (arguments, _) =
            crate::source::java::extract_balanced(&reference, open, '(', ')').ok()?;
        reference = crate::source::java::split_top_level(&arguments, ',')
            .first()?.trim().to_owned();
    }

    if reference.eq_ignore_ascii_case("null")
        || reference.eq_ignore_ascii_case("Items.AIR")
        || reference.eq_ignore_ascii_case("Blocks.AIR")
    {
        return Some(String::new());
    }

    let field = reference.rsplit('.').next().unwrap_or(reference.as_str()).trim();
    if field.eq_ignore_ascii_case("this") || field.eq_ignore_ascii_case("self") {
        return Some(String::new());
    }

    // Explicit vanilla registry owners stay canonical.
    if let Some((owner, name)) = reference.split_once('.') {
        if owner.eq_ignore_ascii_case("Items") || owner.eq_ignore_ascii_case("Blocks") {
            return Some(format!("Items.{name}"));
        }
    }

    let registries = field_registry_map.iter()
        .find(|(registered_field, _)| registered_field.eq_ignore_ascii_case(field))
        .map(|(_, registries)| registries)?;
    let registry = registries.iter().next()?;
    let token = registry.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch.to_ascii_uppercase() } else { '_' })
        .collect::<String>();
    Some(format!("Items.{token}"))
}

fn extract_block_drop(
    source_text: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Option<(String, i64)> {
    if source_text.contains("Collections.emptyList") {
        return Some((String::new(), 0));
    }

    // Newer legacy sources often construct ItemStacks directly in getDrops().
    let constructor = crate::regex_cache::cached_regex(r"\bnew\s+ItemStack\s*\(").ok()?;
    if let Some(found) = constructor.find(source_text) {
        let open = source_text[found.start()..found.end()].rfind('(')? + found.start();
        let (raw_arguments, _) =
            crate::source::java::extract_balanced(source_text, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&raw_arguments, ',');
        let raw_reference = arguments.first()?.trim();
        let count = match arguments.get(1) {
            Some(value) => value.trim().parse::<i64>().ok()?.max(0),
            None => 1,
        };
        let reference = resolve_block_drop_reference(raw_reference, field_registry_map)?;
        return Some((reference, count));
    }

    // 1.7.10–1.12.2 commonly override getItemDropped() and quantityDropped()
    // independently. Only static return references/counts are safely portable.
    let item_method = crate::regex_cache::cached_regex(
        r"(?s)\bgetItemDropped\s*\([^)]*\)\s*\{(?P<body>[^{}]*)\}",
    ).ok()?;
    let body = item_method.captures(source_text)
        .and_then(|capture| capture.name("body"))
        .map(|capture| capture.as_str())?;
    let return_statement = crate::regex_cache::cached_regex(r"(?s)\breturn\s+([^;]+);").ok()?;
    let raw_reference = return_statement.captures(body)
        .and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str().trim())?;
    let reference = resolve_block_drop_reference(raw_reference, field_registry_map)?;

    let count = if reference.is_empty() {
        0
    } else {
        let quantity_method = crate::regex_cache::cached_regex(
            r"(?s)\bquantityDropped\s*\([^)]*\)\s*\{\s*return\s+(\d+)\s*;",
        ).ok()?;
        quantity_method.captures(source_text)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<i64>().ok())
            .unwrap_or(1)
            .max(0)
    };
    Some((reference, count))
}


fn apply_block_drop_updates(
    definition: &mut Map<String, Value>,
    source_text: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> bool {
    let Some((drop, amount)) = extract_block_drop(source_text, field_registry_map) else {
        return false;
    };
    definition.insert("customDrop".to_owned(), json!(drop));
    definition.insert("dropAmount".to_owned(), json!(amount));
    definition.insert("useLootTableForDrops".to_owned(), json!(false));
    true
}

/// Extract source-authored block settings for the desktop content editor.
/// These values mirror the fields used by the native MCreator block builder,
/// but remain separate metadata so the browser does not present them as lore.
pub fn source_block_properties(source: &BlockSource) -> Map<String, Value> {
    source_block_properties_with_registry_map(source, &BTreeMap::new())
}

pub fn source_block_properties_with_registry_map(
    source: &BlockSource,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Map<String, Value> {
    let text = &source.source_text;
    let mut properties = Map::new();

    let source_hardness = number_after(text, &[
        r"(?i)\.strength\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.destroyTime\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.hardness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"\bsetHardness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let unbreakable = crate::regex_cache::cached_regex(r"(?i)\bsetBlockUnbreakable\s*\(\s*\)")
        .expect("static legacy unbreakable block regex")
        .is_match(text)
        || source_hardness.is_some_and(|value| value < 0.0);
    let hardness = if unbreakable {
        -1.0
    } else {
        source_hardness.unwrap_or(1.0).max(0.0)
    };
    let modern_resistance = number_after(text, &[
        r"(?i)\.strength\s*\(\s*-?\d+(?:\.\d+)?[fFdD]?\s*,\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.explosionResistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.resistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let legacy_resistance = number_after(text, &[
        r"\bsetResistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    // Forge multiplies the legacy setter argument by three internally.
    let resistance = modern_resistance
        .or_else(|| legacy_resistance.map(|value| value * 3.0))
        .unwrap_or(1.0)
        .max(0.0);
    let friction = number_after(text, &[
        r"(?i)\.friction\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.slipperiness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\b(?:this\s*\.\s*)?slipperiness\s*=\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?s)\bgetSlipperiness\s*\([^)]*\)\s*\{[^{}]*\breturn\s+(-?\d+(?:\.\d+)?)[fFdD]?\s*;",
    ]).map(|value| value.clamp(0.0, 1.0));
    let speed_factor = number_after(text, &[
        r"(?i)\.speedFactor\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.velocityMultiplier\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]).map(|value| value.clamp(0.0, 100.0));
    let jump_factor = number_after(text, &[
        r"(?i)\.jumpFactor\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.jumpVelocityMultiplier\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]).map(|value| value.clamp(0.0, 100.0));
    let modern_light = number_after(text, &[
        r"(?i)\.lightLevel\s*\(\s*\(\s*\)\s*->\s*(?:\(\s*)?(-?\d+)",
        r"(?i)\.lightLevel\s*\(\s*(?:\(\s*[A-Za-z_$][\w$]*\s*\)|[A-Za-z_$][\w$]*)\s*->\s*(?:\(\s*)?(-?\d+)",
    ]);
    let legacy_light = number_after(text, &[
        r"\bsetLightLevel\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let light = if let Some(value) = modern_light {
        value.clamp(0.0, 15.0)
    } else {
        (legacy_light.unwrap_or(0.0).clamp(0.0, 1.0) * 15.0).floor()
    };

    properties.insert("hardness".to_owned(), json!(hardness));
    properties.insert("unbreakable".to_owned(), json!(unbreakable));
    properties.insert("resistance".to_owned(), json!(resistance));
    if let Some(friction) = friction {
        properties.insert("friction".to_owned(), json!(friction));
    }
    if let Some(speed_factor) = speed_factor {
        properties.insert("speed_factor".to_owned(), json!(speed_factor));
    }
    if let Some(jump_factor) = jump_factor {
        properties.insert("jump_factor".to_owned(), json!(jump_factor));
    }
    properties.insert("light_level".to_owned(), json!(light));

    for (property, methods) in [
        ("no_collision", &["noCollission", "noCollision"][..]),
        ("no_occlusion", &["noOcclusion"][..]),
        ("ignited_by_lava", &["ignitedByLava"][..]),
        ("is_air", &["air"][..]),
        ("replaceable", &["replaceable"][..]),
        ("force_solid_on", &["forceSolidOn"][..]),
        ("force_solid_off", &["forceSolidOff"][..]),
        ("no_terrain_particles", &["noTerrainParticles"][..]),
        ("dynamic_shape", &["dynamicShape"][..]),
        ("no_loot_table", &["noLootTable"][..]),
        ("liquid", &["liquid"][..]),
    ] {
        if methods.iter().any(|method| builder_method_present(text, method)) {
            properties.insert(property.to_owned(), json!(true));
        }
    }

    for (property, method) in [
        ("emissive_rendering", "emissiveRendering"),
        ("is_suffocating", "isSuffocating"),
        ("is_view_blocking", "isViewBlocking"),
        ("is_redstone_conductor", "isRedstoneConductor"),
        ("has_post_process", "hasPostProcess"),
        ("is_valid_spawn", "isValidSpawn"),
    ] {
        if let Some(value) = builder_boolean_predicate(text, method) {
            properties.insert(property.to_owned(), json!(value));
        }
    }

    if let Some(value) = builder_enum_argument(text, "mapColor") {
        properties.insert("map_color".to_owned(), json!(value));
    }
    for (property, method) in [
        ("push_reaction", "pushReaction"),
        ("instrument", "instrument"),
        ("offset_type", "offsetType"),
    ] {
        if let Some(value) = builder_enum_value(text, method) {
            properties.insert(property.to_owned(), json!(value));
        }
    }
    let harvest_level = number_after(text, &[
        r#"(?i)\bsetHarvestLevel\s*\(\s*["'][^"']+["']\s*,\s*(\d+)"#,
        r#"(?i)\bharvestLevel\s*\(\s*(\d+)"#,
    ]).unwrap_or(0.0).clamp(0.0, 10.0) as u32;
    properties.insert("harvest_level".to_owned(), json!(harvest_level));
    properties.insert(
        "has_gravity".to_owned(),
        json!(
            text.contains("SandBlock")
                || text.contains("FallingBlock")
                || text.contains("BlockFalling")
                || source.superclass.contains("FallingBlock")
                || source.superclass.contains("BlockFalling")
                || source.class_name.contains("Sand")
        ),
    );
    properties.insert(
        "waterloggable".to_owned(),
        json!(text.contains("waterlogged") || text.contains("WATERLOGGED")),
    );
    properties.insert("has_block_item".to_owned(), json!(true));
    properties.insert("max_stack_size".to_owned(), json!(64));
    properties.insert(
        "requires_correct_tool".to_owned(),
        json!(text.contains("setHarvestLevel") || text.contains("requiresCorrectToolForDrops")),
    );
    let legacy_random_ticks = crate::regex_cache::cached_regex(r"(?i)\bsetTickRandomly\s*\(\s*(true|false)\s*\)")
        .expect("static legacy random tick flag regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().eq_ignore_ascii_case("true"));
    let legacy_random_tick_call = crate::regex_cache::cached_regex(r"(?i)\bsetTickRandomly\s*\(")
        .expect("static legacy random tick setter regex")
        .is_match(text);
    let random_ticks = legacy_random_ticks.unwrap_or_else(|| {
        legacy_random_tick_call || text.contains("randomTicks") || text.contains("tickRandomly")
    });
    properties.insert("random_ticks".to_owned(), json!(random_ticks));
    if !properties.contains_key("replaceable") {
        properties.insert(
            "replaceable".to_owned(),
            json!(text.contains("replaceable") || text.contains("REPLACEABLE")),
        );
    }
    if let Some(value) = number_after(text, &[r"\bsetLightOpacity\s*\(\s*(\d+)\s*\)"]) {
        properties.insert("light_opacity".to_owned(), json!(value as i64));
    }

    if let Some(sound) = block_sound_type(text) {
        properties.insert("step_sound".to_owned(), json!(sound));
    }

    let destroy_tool = if text.contains("BlockTags.MINEABLE_WITH_PICKAXE") || text.contains("pickaxe") {
        Some("Pickaxe")
    } else if text.contains("BlockTags.MINEABLE_WITH_AXE") || text.contains("axe") {
        Some("Axe")
    } else if text.contains("BlockTags.MINEABLE_WITH_SHOVEL") || text.contains("shovel") {
        Some("Shovel")
    } else {
        None
    };
    if let Some(tool) = destroy_tool {
        properties.insert("destroy_tool".to_owned(), json!(tool));
    }
    if let Some((drop, amount)) = extract_block_drop(text, field_registry_map) {
        properties.insert("custom_drop".to_owned(), json!(drop));
        properties.insert("drop_amount".to_owned(), json!(amount));
        properties.insert("use_loot_table_for_drops".to_owned(), json!(false));
    }
    properties
}

fn block_display(registry: &str) -> String {
    registry.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars=word.chars();
            match chars.next() {
                Some(first) => {
                    let mut out=first.to_ascii_uppercase().to_string();
                    out.extend(chars.map(|ch|ch.to_ascii_lowercase()));
                    out
                },
                None => String::new()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn placeholder_png() -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+iZ1sAAAAASUVORK5CYII="
    ).expect("embedded PNG is valid")
}

/// Build a native MCreator block element from recovered source properties and model-derived fields.
pub fn build_block_element(
    template: &Value,
    source: &BlockSource,
    model_info: &Value,
    texture_fields: &BTreeMap<String,String>,
    imported_fv: i64,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> (Value, Vec<String>) {
    let mut definition=template.get("definition").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut warnings=Vec::new();
    let registry=&source.registry_name;

    definition.insert("name".to_owned(),json!(block_display(registry)));
    definition.insert("creativeTabs".to_owned(),json!(["BUILDING_BLOCKS"]));
    let recovered = source_block_properties_with_registry_map(source, field_registry_map);
    let mcreator_hardness = recovered.get("hardness").and_then(Value::as_f64).unwrap_or(1.0).max(0.0);
    definition.insert("hardness".to_owned(), json!(mcreator_hardness));
    definition.insert("resistance".to_owned(), recovered.get("resistance").cloned().unwrap_or(json!(1.0)));
    let light = recovered.get("light_level").and_then(Value::as_f64).unwrap_or(0.0);
    definition.insert("luminance".to_owned(),json!({"fixedValue":light}));
    definition.insert("hasGravity".to_owned(),recovered.get("has_gravity").cloned().unwrap_or(json!(false)));
    definition.insert("isWaterloggable".to_owned(),recovered.get("waterloggable").cloned().unwrap_or(json!(false)));
    definition.insert("hasBlockItem".to_owned(),json!(true));
    definition.insert("maxStackSize".to_owned(),json!(64));
    definition.insert("rarity".to_owned(),json!("COMMON"));

    for key in ["renderType","customModelName","texture","textureTop","textureBottom","textureLeft","textureFront","textureRight","textureBack"] {
        if let Some(value)=model_info.get(key) {
            definition.insert(key.to_owned(),value.clone());
        }
    }
    // Cross/crop geometry is a pair of alpha-cutout planes, not an opaque
    // cube. Without these fields MCreator renders the texture background and
    // marks the block as an occluding full cube, hiding the block below it.
    let is_cross_model = model_info.get("renderType").and_then(Value::as_i64) == Some(12)
        || model_info.get("customModelName").and_then(Value::as_str) == Some("Cross model");
    if is_cross_model {
        definition.insert("hasTransparency".to_owned(), json!(true));
        definition.insert("transparencyType".to_owned(), json!("CUTOUT"));
        definition.insert("hasCustomOpacity".to_owned(), json!(true));
        definition.insert("lightOpacity".to_owned(), json!(0));
    }
    for (key,value) in texture_fields {
        definition.insert(key.clone(),json!(value));
    }
    if let Some(texture)=texture_fields.get("texture") {
        definition.insert("itemTexture".to_owned(),json!(texture));
        definition.insert("particleTexture".to_owned(),json!(texture));
    }

    if let Some(value) = recovered.get("light_opacity") {
        definition.insert("lightOpacity".to_owned(), value.clone());
    }
    if recovered.get("requires_correct_tool").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("requiresCorrectTool".to_owned(),json!(true));
    }
    if let Some(value) = recovered.get("destroy_tool") {
        definition.insert("destroyTool".to_owned(), value.clone());
    }
    if recovered.get("random_ticks").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("tickRandomly".to_owned(), json!(true));
    }
    if recovered.get("replaceable").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("isReplaceable".to_owned(), json!(true));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_PICKAXE") || source.source_text.contains("pickaxe") {
        definition.insert("destroyTool".to_owned(),json!("Pickaxe"));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_AXE") || source.source_text.contains("axe") {
        definition.insert("destroyTool".to_owned(),json!("Axe"));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_SHOVEL") || source.source_text.contains("shovel") {
        definition.insert("destroyTool".to_owned(),json!("Shovel"));
    }
    if source.source_text.contains("randomTicks") || source.source_text.contains("tickRandomly") {
        definition.insert("tickRandomly".to_owned(),json!(true));
    }
    if source.source_text.contains("replaceable") || source.source_text.contains("REPLACEABLE") {
        definition.insert("isReplaceable".to_owned(),json!(true));
    }
    if model_info.as_object().is_none_or(Map::is_empty) {
        warnings.push("No block model/blockstate JSON could be resolved; template render defaults were retained.".to_owned());
    }
    let has_static_drop = apply_block_drop_updates(&mut definition, &source.source_text, field_registry_map);
    if !has_static_drop && (source.source_text.contains("getDrops") || source.source_text.contains("getDrop")) {
        warnings.push("Custom block drop behavior was detected but could not be reduced to a static ItemStack; its loot behavior needs manual reconstruction.".to_owned());
    }

    let fv=template.get("_fv").and_then(Value::as_i64).unwrap_or(imported_fv).clamp(0,89);
    (json!({"_fv":fv,"_type":"block","definition":definition}),warnings)
}

/// Export registered Java block classes with blockstate/model JSON and texture resources.
pub fn export_blocks_to_workspace(
    source_roots:&[PathBuf],
    workspace_root:&Path,
    source_modid:&str,
    imported_fv:i64
)->Result<BlockWorkspaceExportReport>{
    let workspace_root=fs::canonicalize(workspace_root).unwrap_or_else(|_|workspace_root.to_path_buf());
    let workspace_file=workspace_file(&workspace_root)?;
    let bytes=fs::read(&workspace_file)?;
    let mut workspace:Value=serde_json::from_slice(&bytes)?;
    let target_modid=workspace.get("workspaceSettings").and_then(|v|v.get("modid")).and_then(Value::as_str)
        .filter(|s|!s.trim().is_empty()).unwrap_or("converted_mod").to_owned();
    let discovered: Vec<BlockSource> = discover_block_sources(source_roots)?
        .into_iter()
        .filter(|source| !is_plant_source(source))
        .collect();
    let template=definition_template(&workspace_root)?;
    let field_registry_map = crate::recipe_bridge::source_field_registered_names(source_roots, source_modid);
    let localization = crate::localization::LocalizationCatalog::load(source_roots, &field_registry_map);
    let creative_tabs = crate::localization::CreativeTabCatalog::load(source_roots);

    let mut report=BlockWorkspaceExportReport{
        workspace_file:workspace_file.clone(),discovered:discovered.len(),exported:0,skipped:0,records:Vec::new(),warnings:Vec::new()
    };
    let mut existing=HashSet::<String>::new();
    let mut used=HashSet::<String>::new();
    for item in workspace.get("mod_elements").and_then(Value::as_array).into_iter().flatten(){
        if item.get("type").and_then(Value::as_str)==Some("block"){
            existing.insert(item.get("registry_name").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase());
        }
        if let Some(name)=item.get("name").and_then(Value::as_str){used.insert(name.to_ascii_lowercase());}
    }

    let texture_root=workspace_root.join("src/main/resources/assets").join(&target_modid).join("textures");
    let output_elements=workspace_root.join("elements");
    fs::create_dir_all(&texture_root)?;
    fs::create_dir_all(&output_elements)?;

    for source in discovered{
        let registry=source.registry_name.to_ascii_lowercase();
        if existing.contains(&registry){report.skipped+=1;continue;}
        let copied=crate::block_model_bridge::copy_source_block_model_resources(source_roots,source_modid,&target_modid,&registry,&workspace_root)?;
        let info=crate::block_model_bridge::mcreator_block_model_info(source_roots,source_modid,&registry);
        let model_path=info.get("modelPath").and_then(Value::as_str).map(Path::new);
        let mut textures=BTreeMap::<String,String>::new();
        for key in ["texture","textureTop","textureBottom","textureLeft","textureFront","textureRight","textureBack"]{
            let raw=info.get(key).and_then(Value::as_str).unwrap_or("");
            if raw.is_empty(){continue;}
            let resolved=crate::block_model_bridge::copy_model_ref_texture_to_workspace(
                model_path,raw,&texture_root,"block",&registry
            )?;
            if !resolved.starts_with("minecraft:") {
                let target=texture_root.join("block").join(format!("{resolved}.png"));
                if !target.is_file() {
                    fs::create_dir_all(target.parent().unwrap())?;
                    fs::write(&target,placeholder_png())?;
                    report.warnings.push(format!("Model texture '{}' for {} could not be copied; generated placeholder '{}'.",raw,registry,target.file_name().unwrap_or_default().to_string_lossy()));
                }
            }
            textures.insert(key.to_owned(),resolved);
        }

        if !textures.contains_key("texture") {
            let raw_stem=registry.clone();
            let target=texture_root.join("block").join(format!("{raw_stem}.png"));
            if !target.exists(){fs::write(&target,placeholder_png())?;}
            textures.insert("texture".to_owned(),raw_stem.clone());
            report.warnings.push(format!("No usable block texture resolved for {}; generated placeholder icon.",registry));
        }

        let name_base=source.class_name.strip_prefix("Block").unwrap_or(&source.class_name);
        let mut element_name=pascal(name_base);
        if element_name.is_empty(){element_name=pascal(&registry);}
        let base=element_name.clone();
        let mut suffix=2;
        while !used.insert(element_name.to_ascii_lowercase()){
            element_name=format!("{base}{suffix}");
            suffix+=1;
        }

        let (mut element,mut warnings)=build_block_element(&template,&source,&info,&textures,imported_fv,&field_registry_map);
        let display = localization.translated_name(&registry, &block_display(&registry));
        if let Some(definition) = element.get_mut("definition").and_then(Value::as_object_mut) {
            apply_block_sound_bindings(definition, &source.source_text, &source.registry_name, &workspace);
            if definition.contains_key("name") {
                definition.insert("name".to_owned(), json!(display));
            }
            if let Some(tab) = creative_tabs.resolve(&source.class_name, &source.source_text) {
                definition.insert("creativeTabs".to_owned(), json!([tab]));
            }
            let information = localization.item_information(&source.source_text, &registry);
            if !information.is_empty() && definition.contains_key("specialInformation") {
                definition.insert("specialInformation".to_owned(), json!({"fixedValue": information}));
            }
        }
        if source.source_text.trim().is_empty() {
            warnings.push("Block class and registry ID were recovered from compiled bytecode only; source-defined state properties, hardness, drops, and special behavior may need manual reconstruction.".to_owned());
        }
        let element_path=output_elements.join(format!("{element_name}.mod.json"));
        fs::write(&element_path,format!("{}\n",serde_json::to_string_pretty(&element)?))
            .with_context(||format!("Writing block element {}",element_path.display()))?;
        let mut metadata=BTreeSet::<String>::new();
        for path in &copied{
            metadata.insert(path.strip_prefix(&workspace_root).unwrap_or(path).to_string_lossy().replace('\\',"/"));
        }
        for value in textures.values(){
            if value.starts_with("minecraft:"){continue;}
            let path=texture_root.join("block").join(format!("{value}.png"));
            if path.is_file(){
                metadata.insert(path.strip_prefix(&workspace_root).unwrap_or(&path).to_string_lossy().replace('\\',"/"));
                let sidecar=PathBuf::from(format!("{}.mcmeta",path.display()));
                if sidecar.is_file(){
                    metadata.insert(sidecar.strip_prefix(&workspace_root).unwrap_or(&sidecar).to_string_lossy().replace('\\',"/"));
                }
            }
        }
        let descriptor=json!({
            "name":element_name,"type":"block","compiles":true,"locked_code":false,
            "registry_name":registry,
            "metadata":{"files":metadata.iter().cloned().collect::<Vec<_>>()},
            "path":format!("~/{}/Blocks",source_modid.replace('-',"_")),
            "mojmodelbridge_generated":true,
            "mojmodelbridge_source_modid":source_modid,
            "mojmodelbridge_source_class":source.class_name,
            "mojmodelbridge_source_path":source.source_path
        });
        workspace["mod_elements"].as_array_mut().expect("workspace mod_elements array").push(descriptor);
        if !workspace.get("language_map").is_some_and(Value::is_object){workspace["language_map"]=json!({});}
        if !workspace["language_map"].get("en_us").is_some_and(Value::is_object){workspace["language_map"]["en_us"]=json!({});}
        let language=workspace["language_map"]["en_us"].as_object_mut().unwrap();
        language.insert(format!("block.{target_modid}.{registry}"),json!(display));
        language.insert(format!("block.{target_modid}.{registry}.name"),json!(display));
        language.insert(format!("block.{target_modid}.{element_name}"),json!(display));
        language.insert(format!("block.{target_modid}.{element_name}.name"),json!(display));

        report.exported+=1;
        report.warnings.extend(warnings.clone());
        report.records.push(BlockExportRecord{
            class_name:source.class_name,element_name,registry_name:registry,
            render_type:info.get("renderType").and_then(Value::as_i64).unwrap_or(0),
            textures,source_resources:metadata.into_iter().collect(),warnings
        });
        existing.insert(source.registry_name.to_ascii_lowercase());
    }

    fs::write(&workspace_file,format!("{}\n",serde_json::to_string_pretty(&workspace)?))
        .with_context(||format!("Writing workspace descriptor {}",workspace_file.display()))?;
    Ok(report)
}

#[cfg(test)]
mod tests{
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn discovers_legacy_and_modern_registered_block_classes(){
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("Registry.java"),r#"
            public class Registry {
                public static Block DEMO = new DemoBlock();
                public static void register(){ GameRegistry.registerBlock(DEMO,"demo_block"); }
            }
            class DemoBlock extends Block { }
            class ModernBlock extends Block { }
            class ModernRegistry {
                static final RegistryObject<Block> MODERN = BLOCKS.register("modern",()->new ModernBlock());
            }
        "#).unwrap();
        let found=discover_block_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),2);
        assert!(found.iter().any(|b|b.class_name=="DemoBlock"&&b.registry_name=="demo_block"));
        assert!(found.iter().any(|b|b.class_name=="ModernBlock"&&b.registry_name=="modern"));
    }

    #[test]
    fn isolates_properties_for_multiple_block_classes_in_one_source_file() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Registry.java"), r#"
            class Registry {
                static Block STONE = new StoneBlock();
                static Block RUBY = new RubyBlock();
                static void register() {
                    GameRegistry.registerBlock(STONE, "stone");
                    GameRegistry.registerBlock(RUBY, "ruby");
                }
            }
            class StoneBlock extends Block {
                StoneBlock() { setHarvestLevel("pickaxe", 1); }
            }
            class RubyBaseBlock extends Block {
                RubyBaseBlock() { setHardness(4.0F); }
            }
            class RubyBlock extends RubyBaseBlock {
                RubyBlock() { setHarvestLevel("pickaxe", 2); }
            }
        "#).unwrap();

        let found = discover_block_sources(&[temp.path().to_path_buf()]).unwrap();
        let stone = found.iter().find(|block| block.registry_name == "stone").unwrap();
        let ruby = found.iter().find(|block| block.registry_name == "ruby").unwrap();

        assert!(!stone.source_text.contains("class RubyBlock"));
        assert!(!ruby.source_text.contains("class StoneBlock"));
        let stone_properties = source_block_properties(stone);
        let ruby_properties = source_block_properties(ruby);
        assert_eq!(stone_properties["harvest_level"], 1);
        assert_eq!(ruby_properties["harvest_level"], 2);
        assert_eq!(ruby_properties["hardness"], 4.0);
    }

    #[test]
    fn recognizes_intermediate_block_bases_and_inline_legacy_registrations() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Registry.java"), r#"
            class Registry {
                static void register() {
                    GameRegistry.registerBlock(new RubyOre(), "ruby_ore");
                    GameRegistry.registerBlock(BlockGem.class, "block_gem");
                }
            }
            class BlockOre extends Block { }
            class RubyOre extends BlockOre { }
            class BlockGem extends Block { }
        "#).unwrap();

        let found = discover_block_sources(&[temp.path().to_path_buf()]).unwrap();
        assert_eq!(found.len(), 2);
        assert!(found.iter().any(|block| block.class_name == "RubyOre" && block.registry_name == "ruby_ore"));
        assert!(found.iter().any(|block| block.class_name == "BlockGem" && block.registry_name == "block_gem"));
    }

    #[test]
    fn plant_like_subclasses_are_not_emitted_as_regular_blocks() {
        let plant = BlockSource {
            class_name: "RubyFlower".to_owned(),
            superclass: "BlockFlower".to_owned(),
            registry_name: "ruby_flower".to_owned(),
            source_path: "RubyFlower.java".to_owned(),
            source_text: String::new(),
        };
        let ordinary = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: String::new(),
        };
        assert!(is_plant_source(&plant));
        assert!(!is_plant_source(&ordinary));
    }

    #[test]
    fn excludes_plant_subclasses_from_block_elements() {
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("Registry.java"),r#"
            public class Registry {
                public static Block FLOWER = new RubyFlower();
                public static void register() {
                    GameRegistry.registerBlock(FLOWER, "ruby_flower");
                }
            }
            class RubyFlower extends BlockFlower { }
        "#).unwrap();
        let found=discover_block_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),1);
        assert!(is_plant_source(&found[0]));
    }

    #[test]
    fn exposes_source_block_properties_as_editable_metadata() {
        let source = BlockSource {
            class_name: "GlowStoneBlock".to_owned(),
            superclass: "FallingBlock".to_owned(),
            registry_name: "glow_stone".to_owned(),
            source_path: "GlowStoneBlock.java".to_owned(),
            source_text: r#"
                new BlockBehaviour.Properties()
                    .strength(3.5F, 12.0F)
                    .lightLevel(() -> 11)
                    .requiresCorrectToolForDrops()
                    .randomTicks()
                    .sound(SoundType.METAL);
                setLightOpacity(4);
                BlockTags.MINEABLE_WITH_PICKAXE;
                waterlogged = true;
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["hardness"], 3.5);
        assert_eq!(properties["resistance"], 12.0);
        assert_eq!(properties["light_level"], 11.0);
        assert_eq!(properties["has_gravity"], true);
        assert_eq!(properties["requires_correct_tool"], true);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["step_sound"], "METAL");
        assert_eq!(properties["light_opacity"], 4);
        assert_eq!(properties["destroy_tool"], "Pickaxe");
    }


    #[test]
    fn mcreator_block_export_uses_normalized_legacy_light_emission() {
        let source = BlockSource {
            class_name: "LegacyGlowBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_glow".to_owned(),
            source_path: "LegacyGlowBlock.java".to_owned(),
            source_text: "setLightLevel(0.8F); setBlockUnbreakable();".to_owned(),
        };
        let template: Value = serde_json::from_str(
            include_str!("../assets/mcreator_templates/BlockSchema.mod.json")
        ).unwrap();
        let (element, _) = build_block_element(
            &template,
            &source,
            &json!({}),
            &BTreeMap::new(),
            89,
            &BTreeMap::new(),
        );
        assert_eq!(element["definition"]["luminance"]["fixedValue"], 12.0);
        assert_eq!(element["definition"]["hardness"], 0.0);
    }

    #[test]
    fn recovers_extended_neoforge_block_behaviour_properties() {
        let source = BlockSource {
            class_name: "SpecialBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "special_block".to_owned(),
            source_path: "SpecialBlock.java".to_owned(),
            source_text: r#"
                BlockBehaviour.Properties.of()
                    .destroyTime(4.0F)
                    .explosionResistance(18.0F)
                    .friction(0.91F)
                    .speedFactor(0.7F)
                    .jumpFactor(1.2F)
                    .lightLevel(state -> 13)
                    .noCollission()
                    .noOcclusion()
                    .ignitedByLava()
                    .replaceable()
                    .forceSolidOff()
                    .noTerrainParticles()
                    .mapColor(DyeColor.ORANGE)
                    .pushReaction(PushReaction.DESTROY)
                    .instrument(NoteBlockInstrument.BELL)
                    .offsetType(BlockBehaviour.OffsetType.XYZ)
                    .emissiveRendering((state, level, pos) -> true)
                    .isSuffocating((state, level, pos) -> false)
                    .isViewBlocking((state, level, pos) -> false)
                    .isRedstoneConductor((state, level, pos) -> true)
                    .hasPostProcess((state, level, pos) -> true);
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["hardness"], 4.0);
        assert_eq!(properties["resistance"], 18.0);
        assert_eq!(properties["friction"], 0.91);
        assert_eq!(properties["speed_factor"], 0.7);
        assert_eq!(properties["jump_factor"], 1.2);
        assert_eq!(properties["light_level"], 13.0);
        assert_eq!(properties["no_collision"], true);
        assert_eq!(properties["no_occlusion"], true);
        assert_eq!(properties["ignited_by_lava"], true);
        assert_eq!(properties["replaceable"], true);
        assert_eq!(properties["force_solid_off"], true);
        assert_eq!(properties["no_terrain_particles"], true);
        assert_eq!(properties["map_color"], "DyeColor.ORANGE");
        assert_eq!(properties["push_reaction"], "DESTROY");
        assert_eq!(properties["instrument"], "BELL");
        assert_eq!(properties["offset_type"], "XYZ");
        assert_eq!(properties["emissive_rendering"], true);
        assert_eq!(properties["is_suffocating"], false);
        assert_eq!(properties["is_view_blocking"], false);
        assert_eq!(properties["is_redstone_conductor"], true);
        assert_eq!(properties["has_post_process"], true);
    }

    #[test]
    fn recovers_dynamic_shape_liquid_and_loot_table_flags() {
        let source = BlockSource {
            class_name: "SpecialShapeBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "special_shape".to_owned(),
            source_path: "SpecialShapeBlock.java".to_owned(),
            source_text: r#"
                BlockBehaviour.Properties.of()
                    .dynamicShape()
                    .liquid()
                    .noLootTable()
                    .isValidSpawn((state, level, pos, entityType) -> false);
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["dynamic_shape"], true);
        assert_eq!(properties["liquid"], true);
        assert_eq!(properties["no_loot_table"], true);
        assert_eq!(properties["is_valid_spawn"], false);
    }

    #[test]
    fn converts_common_legacy_block_constructor_properties() {
        let source = BlockSource {
            class_name: "LegacyBedrock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_bedrock".to_owned(),
            source_path: "LegacyBedrock.java".to_owned(),
            source_text: "setBlockUnbreakable(); setTickRandomly(true); setLightLevel(0.8F);".to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["unbreakable"], true);
        assert_eq!(properties["hardness"], -1.0);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["light_level"], 12.0);

        let disabled = BlockSource {
            class_name: "NoRandomTicks".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "no_random_ticks".to_owned(),
            source_path: "NoRandomTicks.java".to_owned(),
            source_text: "setTickRandomly(false);".to_owned(),
        };
        assert_eq!(source_block_properties(&disabled)["random_ticks"], false);

        let half_light = BlockSource {
            class_name: "HalfLightBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "half_light".to_owned(),
            source_path: "HalfLightBlock.java".to_owned(),
            source_text: "setLightLevel(0.5F);".to_owned(),
        };
        assert_eq!(source_block_properties(&half_light)["light_level"], 7.0);

        let legacy_wood_sound = BlockSource {
            class_name: "WoodSoundBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "wood_sound".to_owned(),
            source_path: "WoodSoundBlock.java".to_owned(),
            source_text: "setStepSound(Block.soundTypeWood);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_wood_sound)["step_sound"], "WOOD");

        let legacy_gravel_sound = BlockSource {
            class_name: "GravelSoundBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "gravel_sound".to_owned(),
            source_path: "GravelSoundBlock.java".to_owned(),
            source_text: "setStepSound(Block.soundTypeGravel);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_gravel_sound)["step_sound"], "GRAVEL");

        let slippery_ice = BlockSource {
            class_name: "SlipperyIce".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "slippery_ice".to_owned(),
            source_path: "SlipperyIce.java".to_owned(),
            source_text: "this.slipperiness = 0.98F;".to_owned(),
        };
        assert_eq!(source_block_properties(&slippery_ice)["friction"], 0.98);

        let legacy_resistance = BlockSource {
            class_name: "BlastResistantBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "blast_resistant".to_owned(),
            source_path: "BlastResistantBlock.java".to_owned(),
            source_text: "setResistance(5.0F);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_resistance)["resistance"], 15.0);

        let constant_method_ice = BlockSource {
            class_name: "ConstantMethodIce".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "constant_method_ice".to_owned(),
            source_path: "ConstantMethodIce.java".to_owned(),
            source_text: "public float getSlipperiness(IBlockState state, IBlockAccess world, BlockPos pos) { return 0.98F; }".to_owned(),
        };
        assert_eq!(source_block_properties(&constant_method_ice)["friction"], 0.98);
    }

    #[test]
    fn recovers_legacy_get_item_dropped_and_quantity_dropped_overrides() {
        let vanilla = BlockSource {
            class_name: "LegacyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_ore".to_owned(),
            source_path: "LegacyOre.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return Item.getItemFromBlock(Blocks.DIAMOND_BLOCK); } public int quantityDropped(Random random) { return 3; }".to_owned(),
        };
        let properties = source_block_properties_with_registry_map(&vanilla, &BTreeMap::new());
        assert_eq!(properties["custom_drop"], "Items.DIAMOND_BLOCK");
        assert_eq!(properties["drop_amount"], 3);

        let custom = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return ModItems.RUBY; }".to_owned(),
        };
        let fields = BTreeMap::from([(
            "RUBY".to_owned(),
            BTreeSet::from(["ruby".to_owned()]),
        )]);
        let properties = source_block_properties_with_registry_map(&custom, &fields);
        assert_eq!(properties["custom_drop"], "Items.RUBY");
        assert_eq!(properties["drop_amount"], 1);

        let none = BlockSource {
            class_name: "NoDrop".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "no_drop".to_owned(),
            source_path: "NoDrop.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return Items.AIR; }".to_owned(),
        };
        let properties = source_block_properties_with_registry_map(&none, &BTreeMap::new());
        assert_eq!(properties["custom_drop"], "");
        assert_eq!(properties["drop_amount"], 0);
    }

    #[test]
    fn infers_block_properties_and_model_textures_into_template(){
        let source=BlockSource{
            class_name:"DemoBlock".to_owned(),superclass:"Block".to_owned(),registry_name:"demo_block".to_owned(),
            source_path:"DemoBlock.java".to_owned(),
            source_text:"new BlockBehaviour.Properties().strength(2.5F, 6.0F).lightLevel(() -> 12).requiresCorrectToolForDrops();".to_owned()
        };
        let template:Value=serde_json::from_str(include_str!("../assets/mcreator_templates/BlockSchema.mod.json")).unwrap();
        let info=json!({"renderType":11,"customModelName":"Single texture","texture":"demo_block","modelPath":"block.json"});
        let textures=BTreeMap::from([("texture".to_owned(),"demo_block".to_owned())]);
        let (element,warnings)=build_block_element(&template,&source,&info,&textures,89,&BTreeMap::new());
        assert!(warnings.is_empty());
        assert_eq!(element["_type"],"block");
        assert_eq!(element["definition"]["hardness"],2.5);
        assert_eq!(element["definition"]["resistance"],6.0);
        assert_eq!(element["definition"]["luminance"]["fixedValue"],12.0);
        assert_eq!(element["definition"]["renderType"],11);
        assert_eq!(element["definition"]["texture"],"demo_block");
        assert_eq!(element["definition"]["requiresCorrectTool"],true);

        let cross_info=json!({
            "renderType":12,
            "customModelName":"Cross model",
            "texture":"demo_cross_plant"
        });
        let (cross_element,cross_warnings)=build_block_element(
            &template,&source,&cross_info,&textures,89,&BTreeMap::new()
        );
        assert!(cross_warnings.is_empty());
        assert_eq!(cross_element["definition"]["hasTransparency"],true);
        assert_eq!(cross_element["definition"]["transparencyType"],"CUTOUT");
        assert_eq!(cross_element["definition"]["hasCustomOpacity"],true);
        assert_eq!(cross_element["definition"]["lightOpacity"],0);

        let normal_info=json!({
            "renderType":11,
            "customModelName":"Single texture",
            "texture":"demo_block"
        });
        let (normal_element,_) = build_block_element(
            &template,&source,&normal_info,&textures,89,&BTreeMap::new()
        );
        assert_eq!(normal_element["definition"]["hasTransparency"],false);
        assert_eq!(normal_element["definition"]["transparencyType"],"SOLID");
    }

    #[test]
    fn infers_block_sound_event_and_normalizes_explicit_sound_types() {
        let workspace = json!({
            "sound_elements": [
                {"name": "ambient_wind"},
                {"name": "ruby_ore_step"},
                {"name": "stone_break"}
            ]
        });
        let mut definition = Map::new();
        for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
            definition.insert(key.to_owned(), json!("CUSTOM:old"));
        }
        apply_block_sound_bindings(
            &mut definition,
            "Ruby ore block walking",
            "ruby_ore",
            &workspace,
        );
        assert_eq!(definition["soundOnStep"], "ruby_ore_step");
        assert_eq!(definition["isCustomSoundType"], false);
        for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
            assert_eq!(definition[key], "");
        }

        apply_block_sound_bindings(
            &mut definition,
            ".sound(SoundType.CLOTH)",
            "ruby_ore",
            &workspace,
        );
        assert_eq!(definition["soundOnStep"], "WOOL");
    }

    #[test]
    fn maps_legacy_and_modern_block_sound_types_to_mcreator_values() {
        for (source, expected) in [
            ("SoundType.CLOTH", "WOOL"),
            ("SoundType.SLIME_BLOCK", "SLIME"),
            ("SoundType.BAMBOO_SAPLING", "BAMBOO"),
            ("SoundType.FLOWERING_AZALEA", "PLANT"),
            ("SoundType.ROOTED_DIRT", "GROUND"),
            ("SoundType.WET_GRASS", "GRASS"),
            ("SoundType.POWDER_SNOW", "POWDER_SNOW"),
        ] {
            assert_eq!(block_sound_type(source), Some(expected), "{source}");
        }
        assert_eq!(block_sound_type("woodSoundType"), Some("WOOD"));
        assert_eq!(block_sound_type("SoundType.UNKNOWN"), Some("STONE"));
        assert_eq!(block_sound_type("no sound configured"), None);
    }

    #[test]
    fn recovers_static_custom_block_drops_and_explicit_empty_drops() {
        let item_source = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "return new ItemStack(RUBY, 3);".to_owned(),
        };
        let registry = BTreeMap::from([(
            "RUBY".to_owned(),
            BTreeSet::from(["ruby_gem".to_owned()]),
        )]);
        let template: Value = serde_json::from_str(include_str!(
            "../assets/mcreator_templates/BlockSchema.mod.json"
        )).unwrap();
        let (element, warnings) = build_block_element(
            &template,
            &item_source,
            &json!({"renderType": 11, "customModelName": "Single texture", "texture": "ruby_ore"}),
            &BTreeMap::new(),
            89,
            &registry,
        );
        assert!(warnings.is_empty());
        assert_eq!(element["definition"]["customDrop"], "Items.RUBY_GEM");
        assert_eq!(element["definition"]["dropAmount"], 3);
        assert_eq!(element["definition"]["useLootTableForDrops"], false);

        let empty_source = BlockSource {
            source_text: "return Collections.emptyList();".to_owned(),
            ..item_source
        };
        let (empty, warnings) = build_block_element(
            &template,
            &empty_source,
            &json!({"renderType": 11, "customModelName": "Single texture", "texture": "ruby_ore"}),
            &BTreeMap::new(),
            89,
            &BTreeMap::new(),
        );
        assert!(warnings.is_empty());
        assert_eq!(empty["definition"]["customDrop"], "");
        assert_eq!(empty["definition"]["dropAmount"], 0);
        assert_eq!(empty["definition"]["useLootTableForDrops"], false);
    }

    #[test]
    fn exports_registered_block_with_blockstate_model_texture_and_manifest(){
        let temp=tempdir().unwrap();
        let source=temp.path().join("source");
        let workspace=temp.path().join("workspace");
        let assets=source.join("assets/demo");
        for directory in [
            assets.join("blockstates"),assets.join("models/block"),assets.join("textures/block")
        ]{fs::create_dir_all(&directory).unwrap();}
        fs::write(source.join("Registry.java"),r#"
            public class Registry {
                public static Block DEMO = new DemoBlock();
                public static void register(){ GameRegistry.registerBlock(DEMO,"demo_block"); }
            }
            class DemoBlock extends Block { }
        "#).unwrap();
        fs::write(assets.join("blockstates/demo_block.json"),br#"{"variants":{"":{"model":"demo:block/demo_block"}}}"#).unwrap();
        fs::write(assets.join("models/block/demo_block.json"),br#"{"parent":"minecraft:block/cube_all","textures":{"all":"demo:block/demo_block"}}"#).unwrap();
        fs::write(assets.join("textures/block/demo_block.png"),b"png").unwrap();
        fs::create_dir_all(&workspace).unwrap();
        fs::write(workspace.join("test.mcreator"),serde_json::to_vec(&json!({
            "mcreatorVersion":202600,"workspaceSettings":{"modid":"converted"},"mod_elements":[]
        })).unwrap()).unwrap();

        let report=export_blocks_to_workspace(&[source],&workspace,"demo",89).unwrap();
        assert_eq!(report.discovered,1);
        assert_eq!(report.exported,1);
        let element:Value=serde_json::from_slice(&fs::read(workspace.join("elements/DemoBlock.mod.json")).unwrap()).unwrap();
        assert_eq!(element["_type"],"block");
        assert_eq!(element["definition"]["renderType"],11);
        assert_eq!(element["definition"]["texture"],"demo_block");
        assert!(workspace.join("src/main/resources/assets/converted/blockstates/demo_block.json").is_file());
        assert!(workspace.join("src/main/resources/assets/converted/models/block/demo_block.json").is_file());
        assert!(workspace.join("src/main/resources/assets/converted/textures/block/demo_block.png").is_file());
    }
}
).next().unwrap_or(&field_owner);
                last = Some(CompiledBlockValue::Enum(format!("{simple_owner}.{field_name}")));
            }
        } else if matches!(instruction.opcode, 0xac..=0xb0) {
            if let Some(value) = last.take() {
                returns.push(value);
            }
        }
    }
    let first = returns.first()?.clone();
    returns.iter().all(|value| *value == first).then_some(first)
}

fn compiled_block_record_property(
    properties: &mut Map<String, Value>,
    key: &str,
    value: Option<&CompiledBlockValue>,
) {
    match key {
        "hardness" | "resistance" | "light_level" | "friction" | "speed_factor" | "jump_factor" => {
            if let Some(value) = compiled_block_number(value) {
                properties.insert(key.to_owned(), json!(value));
            }
        }
        "light_opacity" | "harvest_level" => {
            if let Some(value) = compiled_block_number(value) {
                properties.insert(key.to_owned(), json!(value.round() as i64));
            }
        }
        "random_ticks" | "requires_correct_tool" | "no_collision" | "no_occlusion" |
        "ignited_by_lava" | "replaceable" | "is_air" | "force_solid_on" | "force_solid_off" |
        "no_terrain_particles" | "dynamic_shape" | "liquid" | "no_loot_table" |
        "emissive_rendering" | "is_suffocating" | "is_view_blocking" |
        "is_redstone_conductor" | "has_post_process" | "is_valid_spawn" => {
            if let Some(value) = compiled_block_bool(value) {
                properties.insert(key.to_owned(), json!(value));
            }
        }
        "map_color" | "push_reaction" | "instrument" | "offset_type" | "step_sound" | "destroy_tool" => {
            if let Some(value) = compiled_block_enum(value) {
                properties.insert(key.to_owned(), json!(value));
            }
        }
        _ => {}
    }
}

fn compiled_block_record_call(
    index: &CompiledRegistryIndex,
    class: &ClassFile,
    name: &str,
    args: &[CompiledBlockValue],
    properties: &mut Map<String, Value>,
) {
    let first = args.first();
    let lower_tool = args.first().and_then(|value| compiled_block_enum(Some(value)))
        .unwrap_or_default().to_ascii_lowercase();

    match name {
        "setBlockUnbreakable" | "func_149722_s" => {
            properties.insert("hardness".to_owned(), json!(-1.0));
            properties.insert("unbreakable".to_owned(), json!(true));
        }
        "setHardness" | "func_149711_c" | "destroyTime" | "hardness" => {
            compiled_block_record_property(properties, "hardness", first);
        }
        "setResistance" | "func_149752_b" | "func_149712_f" => {
            if let Some(value) = compiled_block_number(first) {
                properties.insert("resistance".to_owned(), json!(value.max(0.0) * 3.0));
            }
        }
        "strength" => {
            compiled_block_record_property(properties, "hardness", args.first());
            compiled_block_record_property(properties, "resistance", args.get(1));
        }
        "explosionResistance" | "resistance" => {
            compiled_block_record_property(properties, "resistance", first);
        }
        "setLightLevel" | "func_149715_a" => {
            if let Some(value) = compiled_block_number(first) {
                properties.insert(
                    "light_level".to_owned(),
                    json!((value.clamp(0.0, 1.0) * 15.0).floor()),
                );
            }
        }
        "lightLevel" => {
            let value = match first {
                Some(CompiledBlockValue::Lambda { owner, method }) => {
                    compiled_block_lambda_constant(index, owner, method)
                }
                Some(value) => Some(value.clone()),
                None => None,
            };
            compiled_block_record_property(properties, "light_level", value.as_ref());
        }
        "setLightOpacity" | "func_149717_k" | "lightBlock" => {
            compiled_block_record_property(properties, "light_opacity", first);
        }
        "setHarvestLevel" | "func_149713_g" => {
            if let Some(level) = compiled_block_number(args.get(1)) {
                properties.insert("harvest_level".to_owned(), json!(level.round() as u32));
            }
            if lower_tool.contains("pickaxe") {
                properties.insert("destroy_tool".to_owned(), json!("Pickaxe"));
            } else if lower_tool.contains("axe") {
                properties.insert("destroy_tool".to_owned(), json!("Axe"));
            } else if lower_tool.contains("shovel") {
                properties.insert("destroy_tool".to_owned(), json!("Shovel"));
            }
            properties.insert("requires_correct_tool".to_owned(), json!(true));
        }
        "setTickRandomly" | "func_149663_c" => {
            if let Some(value) = compiled_block_bool(first) {
                properties.insert("random_ticks".to_owned(), json!(value));
            }
        }
        "setStepSound" | "setSoundType" | "func_149672_a" => {
            if let Some(value) = compiled_block_enum(first) {
                properties.insert("step_sound".to_owned(), json!(value));
            }
        }
        "getSlipperiness" | "func_149712_f" => {
            // Handled from a getter return below; do not interpret its receiver as a setting.
        }
        "friction" | "slipperiness" => {
            compiled_block_record_property(properties, "friction", first);
        }
        "speedFactor" | "velocityMultiplier" => {
            compiled_block_record_property(properties, "speed_factor", first);
        }
        "jumpFactor" | "jumpVelocityMultiplier" => {
            compiled_block_record_property(properties, "jump_factor", first);
        }
        "noCollission" | "noCollision" => { properties.insert("no_collision".to_owned(), json!(true)); }
        "noOcclusion" => { properties.insert("no_occlusion".to_owned(), json!(true)); }
        "ignitedByLava" => { properties.insert("ignited_by_lava".to_owned(), json!(true)); }
        "replaceable" => { properties.insert("replaceable".to_owned(), json!(true)); }
        "air" => { properties.insert("is_air".to_owned(), json!(true)); }
        "forceSolidOn" => { properties.insert("force_solid_on".to_owned(), json!(true)); }
        "forceSolidOff" => { properties.insert("force_solid_off".to_owned(), json!(true)); }
        "noTerrainParticles" => { properties.insert("no_terrain_particles".to_owned(), json!(true)); }
        "dynamicShape" => { properties.insert("dynamic_shape".to_owned(), json!(true)); }
        "liquid" => { properties.insert("liquid".to_owned(), json!(true)); }
        "noLootTable" => { properties.insert("no_loot_table".to_owned(), json!(true)); }
        "mapColor" => {
            if let Some(value) = compiled_block_enum(first) {
                properties.insert("map_color".to_owned(), json!(value));
            }
        }
        "pushReaction" => { compiled_block_record_property(properties, "push_reaction", first); }
        "instrument" => { compiled_block_record_property(properties, "instrument", first); }
        "offsetType" => { compiled_block_record_property(properties, "offset_type", first); }
        "emissiveRendering" | "isSuffocating" | "isViewBlocking" |
        "isRedstoneConductor" | "hasPostProcess" | "isValidSpawn" => {
            let value = match first {
                Some(CompiledBlockValue::Lambda { owner, method }) => {
                    compiled_block_lambda_constant(index, owner, method)
                }
                Some(value) => Some(value.clone()),
                None => None,
            };
            let key = match name {
                "emissiveRendering" => "emissive_rendering",
                "isSuffocating" => "is_suffocating",
                "isViewBlocking" => "is_view_blocking",
                "isRedstoneConductor" => "is_redstone_conductor",
                "hasPostProcess" => "has_post_process",
                "isValidSpawn" => "is_valid_spawn",
                _ => unreachable!(),
            };
            compiled_block_record_property(properties, key, value.as_ref());
        }
        _ => {}
    }

    let _ = class;
}

fn compiled_block_run_constructor(
    index: &CompiledRegistryIndex,
    class: &ClassFile,
    method: &MemberInfo,
    arguments: &[CompiledBlockValue],
    properties: &mut Map<String, Value>,
    active: &mut BTreeSet<(String, String)>,
    depth: usize,
) {
    if depth > 12 { return; }
    let Some(internal_name) = class.this_name().map(str::to_owned) else { return };
    let key = (internal_name.clone(), method.descriptor.clone());
    if !active.insert(key.clone()) { return; }

    let Some(code) = method.code.as_ref() else {
        active.remove(&key);
        return;
    };
    let Ok(instructions) = decode_instructions(&code.code) else {
        active.remove(&key);
        return;
    };
    let descriptor = parse_method_descriptor(&method.descriptor).ok();
    let mut locals = vec![CompiledBlockValue::Unknown; code.max_locals as usize];
    if !locals.is_empty() { locals[0] = CompiledBlockValue::This; }
    if let Some(descriptor) = descriptor {
        let mut slot = 1usize;
        for (parameter, value) in descriptor.parameters.iter().zip(arguments.iter()) {
            if let Some(local) = locals.get_mut(slot) {
                *local = value.clone();
            }
            slot = slot.saturating_add(parameter.slots());
        }
    }
    let mut stack = Vec::<CompiledBlockValue>::new();

    for instruction in &instructions {
        if let Some(value) = compiled_block_literal(class, instruction) {
            stack.push(value);
            continue;
        }
        if let Some(local) = compiled_block_local_load(instruction) {
            stack.push(locals.get(local).cloned().unwrap_or(CompiledBlockValue::Unknown));
            continue;
        }
        if let Some(local) = compiled_block_local_store(instruction) {
            let value = compiled_block_pop(&mut stack);
            if let Some(target) = locals.get_mut(local) { *target = value; }
            continue;
        }

        match instruction.opcode {
            0x00 | 0x84 | 0xc0 | 0xc1 | 0xc2 | 0xc3 => {}
            0x01 => stack.push(CompiledBlockValue::Unknown),
            0x57 => { let _ = compiled_block_pop(&mut stack); }
            0x58 => { let _ = compiled_block_pop(&mut stack); let _ = compiled_block_pop(&mut stack); }
            0x59 => {
                let value = stack.last().cloned().unwrap_or(CompiledBlockValue::Unknown);
                stack.push(value);
            }
            0x5a => {
                let top = compiled_block_pop(&mut stack);
                let below = compiled_block_pop(&mut stack);
                stack.push(top.clone());
                stack.push(below);
                stack.push(top);
            }
            0x5f => {
                let top = compiled_block_pop(&mut stack);
                let below = compiled_block_pop(&mut stack);
                stack.push(top);
                stack.push(below);
            }
            0x60..=0x73 => {
                let right = compiled_block_number(Some(&compiled_block_pop(&mut stack)));
                let left = compiled_block_number(Some(&compiled_block_pop(&mut stack)));
                if let (Some(left), Some(right)) = (left, right) {
                    let value = match instruction.opcode {
                        0x60..=0x63 => left + right,
                        0x64..=0x67 => left - right,
                        0x68..=0x6b => left * right,
                        0x6c..=0x6f if right != 0.0 => left / right,
                        0x70..=0x73 if right != 0.0 => left % right,
                        _ => f64::NAN,
                    };
                    stack.push(if value.is_finite() { CompiledBlockValue::Number(value) } else { CompiledBlockValue::Unknown });
                } else {
                    stack.push(CompiledBlockValue::Unknown);
                }
            }
            0xb2 => {
                let Some(index_value) = instruction.operands.get(..2) else { continue };
                let cp_index = u16::from_be_bytes([index_value[0], index_value[1]]);
                if let Some((owner, field, _)) = class.member_reference(cp_index) {
                    let owner = owner.rsplit('/').next().unwrap_or(&owner).rsplit('
    let files = files_java(source_roots);
    let mut texts = Vec::<String>::new();
    let mut class_texts = BTreeMap::<String, String>::new();
    let mut class_paths = BTreeMap::<String, PathBuf>::new();
    let mut parents = BTreeMap::<String, String>::new();
    let mut field_classes = BTreeMap::<String, String>::new();

    for path in &files {
        let Ok(bytes) = fs::read(path) else { continue };
        let text = strip_comments(&String::from_utf8_lossy(&bytes));
        for (class, parent, class_source) in class_headers(&text) {
            class_texts.entry(class.clone()).or_insert(class_source);
            class_paths.entry(class.clone()).or_insert_with(|| path.clone());
            parents.insert(class, parent);
        }
        for (field, class) in constructor_assignments(&text) {
            field_classes.insert(field, class);
        }
        texts.push(text);
    }

    let combined = texts.join("\n");
    let compiled = crate::compiled_registry::scan_compiled_registrations(source_roots)?;
    for (class, info) in &compiled.classes {
        class_paths.entry(class.clone()).or_insert_with(|| info.path.clone());
        parents.entry(class.clone()).or_insert_with(|| info.superclass.clone());
    }
    let field_ids = field_registry_map(&combined);
    let mut class_ids = BTreeMap::<String, BTreeSet<String>>::new();

    for (field, class) in &field_classes {
        if let Some(registry) = field_ids.get(field) {
            class_ids.entry(class.clone()).or_default().insert(registry.clone());
        }
    }
    for (class, registry) in legacy_block_registrations(&combined, &field_classes) {
        class_ids.entry(class).or_default().insert(registry);
    }
    for (class, registry) in modern_block_registrations(&combined) {
        class_ids.entry(class).or_default().insert(registry);
    }
    for (class, registries) in &compiled.registries {
        class_ids.entry(class.clone()).or_default().extend(registries.iter().cloned());
    }

    let mut output = Vec::new();
    for (class, registries) in class_ids {
        let Some(superclass) = parents.get(&class) else { continue };
        if !is_block_class(superclass, &parents, 0) { continue; }
        let mut source_text = class_texts.get(&class).cloned().unwrap_or_default();
        // Include only this block's source and its custom ancestor chain. This
        // preserves inherited constructor settings without leaking sibling blocks.
        let mut parent_name = simple_name(superclass);
        let mut visited_parents = HashSet::<String>::new();
        for _ in 0..12 {
            if parent_name.is_empty() || !visited_parents.insert(parent_name.clone()) {
                break;
            }
            if let Some(parent_source) = class_texts.get(&parent_name)
                .filter(|text| !text.trim().is_empty())
            {
                source_text.push('\n');
                source_text.push_str(parent_source);
            }
            let Some(next) = parents.get(&parent_name) else { break };
            parent_name = simple_name(next);
        }
        let Some(source_path) = class_paths.get(&class) else { continue };
        for registry in registries {
            let source = BlockSource {
                class_name:class.clone(),
                superclass:superclass.clone(),
                registry_name:registry,
                source_path:source_path.to_string_lossy().replace('\\', "/"),
                source_text:source_text.clone(),
            };
            output.push(source);
        }
    }
    output.sort_by(|a,b| a.registry_name.cmp(&b.registry_name).then(a.class_name.cmp(&b.class_name)));
    Ok(output)
}

fn definition_template(root: &Path) -> Result<Value> {
    let elements = root.join("elements");
    if elements.is_dir() {
        let mut candidates: Vec<PathBuf> = fs::read_dir(elements)?.filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("json"))
            .collect();
        candidates.sort();
        for path in candidates {
            let Ok(bytes) = fs::read(&path) else { continue };
            let Ok(value) = serde_json::from_slice::<Value>(&bytes) else { continue };
            if value.get("_type").and_then(Value::as_str) == Some("block")
                && value.get("definition").is_some_and(Value::is_object) {
                return Ok(value);
            }
        }
    }
    serde_json::from_str(include_str!("../assets/mcreator_templates/BlockSchema.mod.json"))
        .context("Parsing embedded MCreator block schema")
}

fn workspace_file(root: &Path) -> Result<PathBuf> {
    let mut candidates = Vec::<(i64,usize,PathBuf)>::new();
    for entry in fs::read_dir(root)? {
        let path=entry?.path();
        if path.extension().and_then(|value|value.to_str()) != Some("mcreator") { continue; }
        let Ok(bytes)=fs::read(&path) else {continue};
        let Ok(value)=serde_json::from_slice::<Value>(&bytes) else {continue};
        if !value.get("workspaceSettings").is_some_and(Value::is_object)
            || !value.get("mod_elements").is_some_and(Value::is_array) { continue; }
        candidates.push((
            value.get("mcreatorVersion").and_then(Value::as_i64).unwrap_or(0),
            value.get("mod_elements").and_then(Value::as_array).map(Vec::len).unwrap_or(0),
            path
        ));
    }
    candidates.sort_by_key(|(version,count,path)|(*version,*count,path.to_string_lossy().to_ascii_lowercase()));
    candidates.pop().map(|(_,_,path)|path)
        .ok_or_else(||anyhow::anyhow!("No valid .mcreator workspace file in {}",root.display()))
}

fn number_after(source: &str, patterns: &[&str]) -> Option<f64> {
    for pattern in patterns {
        let regex=crate::regex_cache::cached_regex(pattern).ok()?;
        if let Some(capture)=regex.captures(source) {
            if let Some(value)=capture.get(1).and_then(|m|m.as_str().parse::<f64>().ok()) {
                if value.is_finite() {return Some(value);}
            }
        }
    }
    None
}


fn builder_method_present(source: &str, method: &str) -> bool {
    let pattern = format!(r"(?i)\.\s*{}\s*\(\s*\)", regex::escape(method));
    crate::regex_cache::cached_regex(&pattern)
        .is_ok_and(|expression| expression.is_match(source))
}

fn builder_enum_argument(source: &str, method: &str) -> Option<String> {
    let pattern = format!(
        r"(?i)\.\s*{}\s*\(\s*((?:[A-Za-z_$][\w$]*\s*\.\s*)*[A-Za-z_$][\w$]*)\s*\)",
        regex::escape(method),
    );
    crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().split_whitespace().collect::<String>())
}

fn builder_enum_value(source: &str, method: &str) -> Option<String> {
    let pattern = format!(
        r"(?i)\.\s*{}\s*\(\s*(?:[A-Za-z_$][\w$]*\s*\.\s*)*([A-Za-z_$][\w$]*)\s*\)",
        regex::escape(method),
    );
    crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_uppercase())
}

fn builder_boolean_predicate(source: &str, method: &str) -> Option<bool> {
    let pattern = format!(
        r"(?is)\.\s*{}\s*\(\s*(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*->\s*(true|false)",
        regex::escape(method),
    );
    let raw = crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)?
        .get(1)?
        .as_str();
    Some(raw.eq_ignore_ascii_case("true"))
}

fn block_sound_type(source_text: &str) -> Option<&'static str> {
    if source_text.contains("woodSoundType") {
        return Some("WOOD");
    }

    // 1.7.10 and 1.8.9 use Block.soundTypeStone / soundTypeWood / etc.
    // 1.12.2 uses setSoundType(SoundType.*), which is matched below.
    let legacy_pattern = crate::regex_cache::cached_regex(
        r"(?i)(?:\bBlock\s*\.\s*)?soundType([A-Za-z0-9_]+)\b",
    ).ok()?;
    if let Some(raw) = legacy_pattern.captures(source_text).and_then(|capture| capture.get(1)) {
        return Some(match raw.as_str().to_ascii_uppercase().as_str() {
            "STONE" => "STONE",
            "WOOD" => "WOOD",
            "GRAVEL" => "GRAVEL",
            "GRASS" => "GRASS",
            "PISTON" => "PISTON",
            "METAL" => "METAL",
            "GLASS" => "GLASS",
            "CLOTH" => "WOOL",
            "SAND" => "SAND",
            "SNOW" => "SNOW",
            "LADDER" => "LADDER",
            "ANVIL" => "ANVIL",
            _ => "STONE",
        });
    }
    if crate::regex_cache::cached_regex(r"(?i)\b(?:Block\s*\.\s*)?SLIME_SOUND\b")
        .ok()?.is_match(source_text)
    {
        return Some("SLIME");
    }

    let pattern = crate::regex_cache::cached_regex(
        r"(?:net\.minecraft\.world\.level\.block\.)?SoundType\.([A-Za-z0-9_]+)",
    ).ok()?;
    let raw = pattern.captures(source_text)?.get(1)?.as_str().to_ascii_uppercase();
    Some(match raw.as_str() {
        "STONE" => "STONE",
        "GRASS" | "WET_GRASS" => "GRASS",
        "WOOD" => "WOOD",
        "LEAVES" => "LEAVES",
        "GRAVEL" => "GRAVEL",
        "GLASS" => "GLASS",
        "METAL" => "METAL",
        "PISTON" => "PISTON",
        "CLOTH" => "WOOL",
        "SAND" => "SAND",
        "SNOW" => "SNOW",
        "LADDER" => "LADDER",
        "ANVIL" => "ANVIL",
        "SLIME_BLOCK" => "SLIME",
        "HONEY_BLOCK" => "HONEY",
        "NETHERRACK" => "NETHERRACK",
        "NETHER_BRICKS" => "NETHER_BRICKS",
        "BONE_BLOCK" => "BONE",
        "NETHERITE_BLOCK" => "NETHERITE",
        "BAMBOO" | "BAMBOO_SAPLING" => "BAMBOO",
        "CROP" | "FLOWERING_AZALEA" | "FUNGUS" => "PLANT",
        "ROOTED_DIRT" => "GROUND",
        "SCULK" => "SCULK",
        "CANDLE" => "CANDLE",
        "AMETHYST" => "AMETHYST",
        "COPPER" => "COPPER",
        "POWDER_SNOW" => "POWDER_SNOW",
        _ => "STONE",
    })
}



fn compact_sound_token(value: &str) -> String {
    value.chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase())
        .collect()
}

/// Port of the old exporter sound inventory scoring. MCreator workspaces
/// store imported sound events as sound_elements; retain each exact element
/// name so the target schema can bind it without inventing a resource ID.
fn infer_block_sound_event(source_text: &str, registry: &str, workspace: &Value) -> Option<String> {
    let inventory = workspace.get("sound_elements").and_then(Value::as_array)?;
    let source_compact = compact_sound_token(source_text);
    let registry_compact = compact_sound_token(registry);
    let role_terms = ["step", "walk", "foot", "stone", "grass", "wood", "metal", "block"];
    let mut best: Option<(i32, String)> = None;

    for item in inventory {
        let Some(name) = item.get("name").and_then(Value::as_str)
            .map(str::trim).filter(|name| !name.is_empty()) else { continue };
        let candidate_compact = compact_sound_token(name);
        let candidate_lower = name.to_ascii_lowercase();
        let mut score = 0;

        if !registry_compact.is_empty()
            && (candidate_compact.contains(&registry_compact)
                || registry_compact.contains(&candidate_compact))
        {
            score += 8;
        }
        if role_terms.iter().any(|term| source_compact.contains(term)) {
            score += 5;
        }
        if role_terms.iter().any(|term| candidate_lower.contains(term)) {
            score += 4;
        }
        let shared_characters = candidate_compact.chars().collect::<BTreeSet<_>>()
            .into_iter().filter(|ch| source_compact.contains(*ch)).count();
        score += shared_characters.min(5) as i32;

        if best.as_ref().is_none_or(|(best_score, _)| score > *best_score) {
            best = Some((score, name.to_owned()));
        }
    }
    best.map(|(_, name)| name)
}

fn apply_block_sound_bindings(
    definition: &mut Map<String, Value>,
    source_text: &str,
    registry: &str,
    workspace: &Value,
) {
    let has_inventory = workspace.get("sound_elements").and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty());
    if !has_inventory {
        return;
    }

    let sound = block_sound_type(source_text)
        .map(str::to_owned)
        .or_else(|| infer_block_sound_event(source_text, registry, workspace))
        .unwrap_or_else(|| "STONE".to_owned());
    definition.insert("soundOnStep".to_owned(), json!(sound));
    definition.insert("isCustomSoundType".to_owned(), json!(false));
    for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
        definition.insert(key.to_owned(), json!(""));
    }
}


/// Recover the statically identifiable ItemStack emitted by a block's drop
/// routine. Dynamic loot tables remain untouched instead of guessing an item.
fn resolve_block_drop_reference(
    raw_reference: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Option<String> {
    let mut reference = raw_reference.trim().trim_end_matches(';').trim().to_owned();
    if reference.is_empty() {
        return None;
    }

    // Item.getItemFromBlock(Blocks.X) is common in legacy getItemDropped overrides.
    if let Some(position) = reference.find("getItemFromBlock") {
        let open = reference[position..].find('(').map(|offset| position + offset)?;
        let (arguments, _) =
            crate::source::java::extract_balanced(&reference, open, '(', ')').ok()?;
        reference = crate::source::java::split_top_level(&arguments, ',')
            .first()?.trim().to_owned();
    }

    if reference.eq_ignore_ascii_case("null")
        || reference.eq_ignore_ascii_case("Items.AIR")
        || reference.eq_ignore_ascii_case("Blocks.AIR")
    {
        return Some(String::new());
    }

    let field = reference.rsplit('.').next().unwrap_or(reference.as_str()).trim();
    if field.eq_ignore_ascii_case("this") || field.eq_ignore_ascii_case("self") {
        return Some(String::new());
    }

    // Explicit vanilla registry owners stay canonical.
    if let Some((owner, name)) = reference.split_once('.') {
        if owner.eq_ignore_ascii_case("Items") || owner.eq_ignore_ascii_case("Blocks") {
            return Some(format!("Items.{name}"));
        }
    }

    let registries = field_registry_map.iter()
        .find(|(registered_field, _)| registered_field.eq_ignore_ascii_case(field))
        .map(|(_, registries)| registries)?;
    let registry = registries.iter().next()?;
    let token = registry.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch.to_ascii_uppercase() } else { '_' })
        .collect::<String>();
    Some(format!("Items.{token}"))
}

fn extract_block_drop(
    source_text: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Option<(String, i64)> {
    if source_text.contains("Collections.emptyList") {
        return Some((String::new(), 0));
    }

    // Newer legacy sources often construct ItemStacks directly in getDrops().
    let constructor = crate::regex_cache::cached_regex(r"\bnew\s+ItemStack\s*\(").ok()?;
    if let Some(found) = constructor.find(source_text) {
        let open = source_text[found.start()..found.end()].rfind('(')? + found.start();
        let (raw_arguments, _) =
            crate::source::java::extract_balanced(source_text, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&raw_arguments, ',');
        let raw_reference = arguments.first()?.trim();
        let count = match arguments.get(1) {
            Some(value) => value.trim().parse::<i64>().ok()?.max(0),
            None => 1,
        };
        let reference = resolve_block_drop_reference(raw_reference, field_registry_map)?;
        return Some((reference, count));
    }

    // 1.7.10–1.12.2 commonly override getItemDropped() and quantityDropped()
    // independently. Only static return references/counts are safely portable.
    let item_method = crate::regex_cache::cached_regex(
        r"(?s)\bgetItemDropped\s*\([^)]*\)\s*\{(?P<body>[^{}]*)\}",
    ).ok()?;
    let body = item_method.captures(source_text)
        .and_then(|capture| capture.name("body"))
        .map(|capture| capture.as_str())?;
    let return_statement = crate::regex_cache::cached_regex(r"(?s)\breturn\s+([^;]+);").ok()?;
    let raw_reference = return_statement.captures(body)
        .and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str().trim())?;
    let reference = resolve_block_drop_reference(raw_reference, field_registry_map)?;

    let count = if reference.is_empty() {
        0
    } else {
        let quantity_method = crate::regex_cache::cached_regex(
            r"(?s)\bquantityDropped\s*\([^)]*\)\s*\{\s*return\s+(\d+)\s*;",
        ).ok()?;
        quantity_method.captures(source_text)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<i64>().ok())
            .unwrap_or(1)
            .max(0)
    };
    Some((reference, count))
}


fn apply_block_drop_updates(
    definition: &mut Map<String, Value>,
    source_text: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> bool {
    let Some((drop, amount)) = extract_block_drop(source_text, field_registry_map) else {
        return false;
    };
    definition.insert("customDrop".to_owned(), json!(drop));
    definition.insert("dropAmount".to_owned(), json!(amount));
    definition.insert("useLootTableForDrops".to_owned(), json!(false));
    true
}

/// Extract source-authored block settings for the desktop content editor.
/// These values mirror the fields used by the native MCreator block builder,
/// but remain separate metadata so the browser does not present them as lore.
pub fn source_block_properties(source: &BlockSource) -> Map<String, Value> {
    source_block_properties_with_registry_map(source, &BTreeMap::new())
}

pub fn source_block_properties_with_registry_map(
    source: &BlockSource,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Map<String, Value> {
    let text = &source.source_text;
    let mut properties = Map::new();

    let source_hardness = number_after(text, &[
        r"(?i)\.strength\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.destroyTime\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.hardness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"\bsetHardness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let unbreakable = crate::regex_cache::cached_regex(r"(?i)\bsetBlockUnbreakable\s*\(\s*\)")
        .expect("static legacy unbreakable block regex")
        .is_match(text)
        || source_hardness.is_some_and(|value| value < 0.0);
    let hardness = if unbreakable {
        -1.0
    } else {
        source_hardness.unwrap_or(1.0).max(0.0)
    };
    let modern_resistance = number_after(text, &[
        r"(?i)\.strength\s*\(\s*-?\d+(?:\.\d+)?[fFdD]?\s*,\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.explosionResistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.resistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let legacy_resistance = number_after(text, &[
        r"\bsetResistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    // Forge multiplies the legacy setter argument by three internally.
    let resistance = modern_resistance
        .or_else(|| legacy_resistance.map(|value| value * 3.0))
        .unwrap_or(1.0)
        .max(0.0);
    let friction = number_after(text, &[
        r"(?i)\.friction\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.slipperiness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\b(?:this\s*\.\s*)?slipperiness\s*=\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?s)\bgetSlipperiness\s*\([^)]*\)\s*\{[^{}]*\breturn\s+(-?\d+(?:\.\d+)?)[fFdD]?\s*;",
    ]).map(|value| value.clamp(0.0, 1.0));
    let speed_factor = number_after(text, &[
        r"(?i)\.speedFactor\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.velocityMultiplier\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]).map(|value| value.clamp(0.0, 100.0));
    let jump_factor = number_after(text, &[
        r"(?i)\.jumpFactor\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.jumpVelocityMultiplier\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]).map(|value| value.clamp(0.0, 100.0));
    let modern_light = number_after(text, &[
        r"(?i)\.lightLevel\s*\(\s*\(\s*\)\s*->\s*(?:\(\s*)?(-?\d+)",
        r"(?i)\.lightLevel\s*\(\s*(?:\(\s*[A-Za-z_$][\w$]*\s*\)|[A-Za-z_$][\w$]*)\s*->\s*(?:\(\s*)?(-?\d+)",
    ]);
    let legacy_light = number_after(text, &[
        r"\bsetLightLevel\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let light = if let Some(value) = modern_light {
        value.clamp(0.0, 15.0)
    } else {
        (legacy_light.unwrap_or(0.0).clamp(0.0, 1.0) * 15.0).floor()
    };

    properties.insert("hardness".to_owned(), json!(hardness));
    properties.insert("unbreakable".to_owned(), json!(unbreakable));
    properties.insert("resistance".to_owned(), json!(resistance));
    if let Some(friction) = friction {
        properties.insert("friction".to_owned(), json!(friction));
    }
    if let Some(speed_factor) = speed_factor {
        properties.insert("speed_factor".to_owned(), json!(speed_factor));
    }
    if let Some(jump_factor) = jump_factor {
        properties.insert("jump_factor".to_owned(), json!(jump_factor));
    }
    properties.insert("light_level".to_owned(), json!(light));

    for (property, methods) in [
        ("no_collision", &["noCollission", "noCollision"][..]),
        ("no_occlusion", &["noOcclusion"][..]),
        ("ignited_by_lava", &["ignitedByLava"][..]),
        ("is_air", &["air"][..]),
        ("replaceable", &["replaceable"][..]),
        ("force_solid_on", &["forceSolidOn"][..]),
        ("force_solid_off", &["forceSolidOff"][..]),
        ("no_terrain_particles", &["noTerrainParticles"][..]),
        ("dynamic_shape", &["dynamicShape"][..]),
        ("no_loot_table", &["noLootTable"][..]),
        ("liquid", &["liquid"][..]),
    ] {
        if methods.iter().any(|method| builder_method_present(text, method)) {
            properties.insert(property.to_owned(), json!(true));
        }
    }

    for (property, method) in [
        ("emissive_rendering", "emissiveRendering"),
        ("is_suffocating", "isSuffocating"),
        ("is_view_blocking", "isViewBlocking"),
        ("is_redstone_conductor", "isRedstoneConductor"),
        ("has_post_process", "hasPostProcess"),
        ("is_valid_spawn", "isValidSpawn"),
    ] {
        if let Some(value) = builder_boolean_predicate(text, method) {
            properties.insert(property.to_owned(), json!(value));
        }
    }

    if let Some(value) = builder_enum_argument(text, "mapColor") {
        properties.insert("map_color".to_owned(), json!(value));
    }
    for (property, method) in [
        ("push_reaction", "pushReaction"),
        ("instrument", "instrument"),
        ("offset_type", "offsetType"),
    ] {
        if let Some(value) = builder_enum_value(text, method) {
            properties.insert(property.to_owned(), json!(value));
        }
    }
    let harvest_level = number_after(text, &[
        r#"(?i)\bsetHarvestLevel\s*\(\s*["'][^"']+["']\s*,\s*(\d+)"#,
        r#"(?i)\bharvestLevel\s*\(\s*(\d+)"#,
    ]).unwrap_or(0.0).clamp(0.0, 10.0) as u32;
    properties.insert("harvest_level".to_owned(), json!(harvest_level));
    properties.insert(
        "has_gravity".to_owned(),
        json!(
            text.contains("SandBlock")
                || text.contains("FallingBlock")
                || text.contains("BlockFalling")
                || source.superclass.contains("FallingBlock")
                || source.superclass.contains("BlockFalling")
                || source.class_name.contains("Sand")
        ),
    );
    properties.insert(
        "waterloggable".to_owned(),
        json!(text.contains("waterlogged") || text.contains("WATERLOGGED")),
    );
    properties.insert("has_block_item".to_owned(), json!(true));
    properties.insert("max_stack_size".to_owned(), json!(64));
    properties.insert(
        "requires_correct_tool".to_owned(),
        json!(text.contains("setHarvestLevel") || text.contains("requiresCorrectToolForDrops")),
    );
    let legacy_random_ticks = crate::regex_cache::cached_regex(r"(?i)\bsetTickRandomly\s*\(\s*(true|false)\s*\)")
        .expect("static legacy random tick flag regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().eq_ignore_ascii_case("true"));
    let legacy_random_tick_call = crate::regex_cache::cached_regex(r"(?i)\bsetTickRandomly\s*\(")
        .expect("static legacy random tick setter regex")
        .is_match(text);
    let random_ticks = legacy_random_ticks.unwrap_or_else(|| {
        legacy_random_tick_call || text.contains("randomTicks") || text.contains("tickRandomly")
    });
    properties.insert("random_ticks".to_owned(), json!(random_ticks));
    if !properties.contains_key("replaceable") {
        properties.insert(
            "replaceable".to_owned(),
            json!(text.contains("replaceable") || text.contains("REPLACEABLE")),
        );
    }
    if let Some(value) = number_after(text, &[r"\bsetLightOpacity\s*\(\s*(\d+)\s*\)"]) {
        properties.insert("light_opacity".to_owned(), json!(value as i64));
    }

    if let Some(sound) = block_sound_type(text) {
        properties.insert("step_sound".to_owned(), json!(sound));
    }

    let destroy_tool = if text.contains("BlockTags.MINEABLE_WITH_PICKAXE") || text.contains("pickaxe") {
        Some("Pickaxe")
    } else if text.contains("BlockTags.MINEABLE_WITH_AXE") || text.contains("axe") {
        Some("Axe")
    } else if text.contains("BlockTags.MINEABLE_WITH_SHOVEL") || text.contains("shovel") {
        Some("Shovel")
    } else {
        None
    };
    if let Some(tool) = destroy_tool {
        properties.insert("destroy_tool".to_owned(), json!(tool));
    }
    if let Some((drop, amount)) = extract_block_drop(text, field_registry_map) {
        properties.insert("custom_drop".to_owned(), json!(drop));
        properties.insert("drop_amount".to_owned(), json!(amount));
        properties.insert("use_loot_table_for_drops".to_owned(), json!(false));
    }
    properties
}

fn block_display(registry: &str) -> String {
    registry.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars=word.chars();
            match chars.next() {
                Some(first) => {
                    let mut out=first.to_ascii_uppercase().to_string();
                    out.extend(chars.map(|ch|ch.to_ascii_lowercase()));
                    out
                },
                None => String::new()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn placeholder_png() -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+iZ1sAAAAASUVORK5CYII="
    ).expect("embedded PNG is valid")
}

/// Build a native MCreator block element from recovered source properties and model-derived fields.
pub fn build_block_element(
    template: &Value,
    source: &BlockSource,
    model_info: &Value,
    texture_fields: &BTreeMap<String,String>,
    imported_fv: i64,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> (Value, Vec<String>) {
    let mut definition=template.get("definition").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut warnings=Vec::new();
    let registry=&source.registry_name;

    definition.insert("name".to_owned(),json!(block_display(registry)));
    definition.insert("creativeTabs".to_owned(),json!(["BUILDING_BLOCKS"]));
    let recovered = source_block_properties_with_registry_map(source, field_registry_map);
    let mcreator_hardness = recovered.get("hardness").and_then(Value::as_f64).unwrap_or(1.0).max(0.0);
    definition.insert("hardness".to_owned(), json!(mcreator_hardness));
    definition.insert("resistance".to_owned(), recovered.get("resistance").cloned().unwrap_or(json!(1.0)));
    let light = recovered.get("light_level").and_then(Value::as_f64).unwrap_or(0.0);
    definition.insert("luminance".to_owned(),json!({"fixedValue":light}));
    definition.insert("hasGravity".to_owned(),recovered.get("has_gravity").cloned().unwrap_or(json!(false)));
    definition.insert("isWaterloggable".to_owned(),recovered.get("waterloggable").cloned().unwrap_or(json!(false)));
    definition.insert("hasBlockItem".to_owned(),json!(true));
    definition.insert("maxStackSize".to_owned(),json!(64));
    definition.insert("rarity".to_owned(),json!("COMMON"));

    for key in ["renderType","customModelName","texture","textureTop","textureBottom","textureLeft","textureFront","textureRight","textureBack"] {
        if let Some(value)=model_info.get(key) {
            definition.insert(key.to_owned(),value.clone());
        }
    }
    // Cross/crop geometry is a pair of alpha-cutout planes, not an opaque
    // cube. Without these fields MCreator renders the texture background and
    // marks the block as an occluding full cube, hiding the block below it.
    let is_cross_model = model_info.get("renderType").and_then(Value::as_i64) == Some(12)
        || model_info.get("customModelName").and_then(Value::as_str) == Some("Cross model");
    if is_cross_model {
        definition.insert("hasTransparency".to_owned(), json!(true));
        definition.insert("transparencyType".to_owned(), json!("CUTOUT"));
        definition.insert("hasCustomOpacity".to_owned(), json!(true));
        definition.insert("lightOpacity".to_owned(), json!(0));
    }
    for (key,value) in texture_fields {
        definition.insert(key.clone(),json!(value));
    }
    if let Some(texture)=texture_fields.get("texture") {
        definition.insert("itemTexture".to_owned(),json!(texture));
        definition.insert("particleTexture".to_owned(),json!(texture));
    }

    if let Some(value) = recovered.get("light_opacity") {
        definition.insert("lightOpacity".to_owned(), value.clone());
    }
    if recovered.get("requires_correct_tool").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("requiresCorrectTool".to_owned(),json!(true));
    }
    if let Some(value) = recovered.get("destroy_tool") {
        definition.insert("destroyTool".to_owned(), value.clone());
    }
    if recovered.get("random_ticks").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("tickRandomly".to_owned(), json!(true));
    }
    if recovered.get("replaceable").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("isReplaceable".to_owned(), json!(true));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_PICKAXE") || source.source_text.contains("pickaxe") {
        definition.insert("destroyTool".to_owned(),json!("Pickaxe"));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_AXE") || source.source_text.contains("axe") {
        definition.insert("destroyTool".to_owned(),json!("Axe"));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_SHOVEL") || source.source_text.contains("shovel") {
        definition.insert("destroyTool".to_owned(),json!("Shovel"));
    }
    if source.source_text.contains("randomTicks") || source.source_text.contains("tickRandomly") {
        definition.insert("tickRandomly".to_owned(),json!(true));
    }
    if source.source_text.contains("replaceable") || source.source_text.contains("REPLACEABLE") {
        definition.insert("isReplaceable".to_owned(),json!(true));
    }
    if model_info.as_object().is_none_or(Map::is_empty) {
        warnings.push("No block model/blockstate JSON could be resolved; template render defaults were retained.".to_owned());
    }
    let has_static_drop = apply_block_drop_updates(&mut definition, &source.source_text, field_registry_map);
    if !has_static_drop && (source.source_text.contains("getDrops") || source.source_text.contains("getDrop")) {
        warnings.push("Custom block drop behavior was detected but could not be reduced to a static ItemStack; its loot behavior needs manual reconstruction.".to_owned());
    }

    let fv=template.get("_fv").and_then(Value::as_i64).unwrap_or(imported_fv).clamp(0,89);
    (json!({"_fv":fv,"_type":"block","definition":definition}),warnings)
}

/// Export registered Java block classes with blockstate/model JSON and texture resources.
pub fn export_blocks_to_workspace(
    source_roots:&[PathBuf],
    workspace_root:&Path,
    source_modid:&str,
    imported_fv:i64
)->Result<BlockWorkspaceExportReport>{
    let workspace_root=fs::canonicalize(workspace_root).unwrap_or_else(|_|workspace_root.to_path_buf());
    let workspace_file=workspace_file(&workspace_root)?;
    let bytes=fs::read(&workspace_file)?;
    let mut workspace:Value=serde_json::from_slice(&bytes)?;
    let target_modid=workspace.get("workspaceSettings").and_then(|v|v.get("modid")).and_then(Value::as_str)
        .filter(|s|!s.trim().is_empty()).unwrap_or("converted_mod").to_owned();
    let discovered: Vec<BlockSource> = discover_block_sources(source_roots)?
        .into_iter()
        .filter(|source| !is_plant_source(source))
        .collect();
    let template=definition_template(&workspace_root)?;
    let field_registry_map = crate::recipe_bridge::source_field_registered_names(source_roots, source_modid);
    let localization = crate::localization::LocalizationCatalog::load(source_roots, &field_registry_map);
    let creative_tabs = crate::localization::CreativeTabCatalog::load(source_roots);

    let mut report=BlockWorkspaceExportReport{
        workspace_file:workspace_file.clone(),discovered:discovered.len(),exported:0,skipped:0,records:Vec::new(),warnings:Vec::new()
    };
    let mut existing=HashSet::<String>::new();
    let mut used=HashSet::<String>::new();
    for item in workspace.get("mod_elements").and_then(Value::as_array).into_iter().flatten(){
        if item.get("type").and_then(Value::as_str)==Some("block"){
            existing.insert(item.get("registry_name").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase());
        }
        if let Some(name)=item.get("name").and_then(Value::as_str){used.insert(name.to_ascii_lowercase());}
    }

    let texture_root=workspace_root.join("src/main/resources/assets").join(&target_modid).join("textures");
    let output_elements=workspace_root.join("elements");
    fs::create_dir_all(&texture_root)?;
    fs::create_dir_all(&output_elements)?;

    for source in discovered{
        let registry=source.registry_name.to_ascii_lowercase();
        if existing.contains(&registry){report.skipped+=1;continue;}
        let copied=crate::block_model_bridge::copy_source_block_model_resources(source_roots,source_modid,&target_modid,&registry,&workspace_root)?;
        let info=crate::block_model_bridge::mcreator_block_model_info(source_roots,source_modid,&registry);
        let model_path=info.get("modelPath").and_then(Value::as_str).map(Path::new);
        let mut textures=BTreeMap::<String,String>::new();
        for key in ["texture","textureTop","textureBottom","textureLeft","textureFront","textureRight","textureBack"]{
            let raw=info.get(key).and_then(Value::as_str).unwrap_or("");
            if raw.is_empty(){continue;}
            let resolved=crate::block_model_bridge::copy_model_ref_texture_to_workspace(
                model_path,raw,&texture_root,"block",&registry
            )?;
            if !resolved.starts_with("minecraft:") {
                let target=texture_root.join("block").join(format!("{resolved}.png"));
                if !target.is_file() {
                    fs::create_dir_all(target.parent().unwrap())?;
                    fs::write(&target,placeholder_png())?;
                    report.warnings.push(format!("Model texture '{}' for {} could not be copied; generated placeholder '{}'.",raw,registry,target.file_name().unwrap_or_default().to_string_lossy()));
                }
            }
            textures.insert(key.to_owned(),resolved);
        }

        if !textures.contains_key("texture") {
            let raw_stem=registry.clone();
            let target=texture_root.join("block").join(format!("{raw_stem}.png"));
            if !target.exists(){fs::write(&target,placeholder_png())?;}
            textures.insert("texture".to_owned(),raw_stem.clone());
            report.warnings.push(format!("No usable block texture resolved for {}; generated placeholder icon.",registry));
        }

        let name_base=source.class_name.strip_prefix("Block").unwrap_or(&source.class_name);
        let mut element_name=pascal(name_base);
        if element_name.is_empty(){element_name=pascal(&registry);}
        let base=element_name.clone();
        let mut suffix=2;
        while !used.insert(element_name.to_ascii_lowercase()){
            element_name=format!("{base}{suffix}");
            suffix+=1;
        }

        let (mut element,mut warnings)=build_block_element(&template,&source,&info,&textures,imported_fv,&field_registry_map);
        let display = localization.translated_name(&registry, &block_display(&registry));
        if let Some(definition) = element.get_mut("definition").and_then(Value::as_object_mut) {
            apply_block_sound_bindings(definition, &source.source_text, &source.registry_name, &workspace);
            if definition.contains_key("name") {
                definition.insert("name".to_owned(), json!(display));
            }
            if let Some(tab) = creative_tabs.resolve(&source.class_name, &source.source_text) {
                definition.insert("creativeTabs".to_owned(), json!([tab]));
            }
            let information = localization.item_information(&source.source_text, &registry);
            if !information.is_empty() && definition.contains_key("specialInformation") {
                definition.insert("specialInformation".to_owned(), json!({"fixedValue": information}));
            }
        }
        if source.source_text.trim().is_empty() {
            warnings.push("Block class and registry ID were recovered from compiled bytecode only; source-defined state properties, hardness, drops, and special behavior may need manual reconstruction.".to_owned());
        }
        let element_path=output_elements.join(format!("{element_name}.mod.json"));
        fs::write(&element_path,format!("{}\n",serde_json::to_string_pretty(&element)?))
            .with_context(||format!("Writing block element {}",element_path.display()))?;
        let mut metadata=BTreeSet::<String>::new();
        for path in &copied{
            metadata.insert(path.strip_prefix(&workspace_root).unwrap_or(path).to_string_lossy().replace('\\',"/"));
        }
        for value in textures.values(){
            if value.starts_with("minecraft:"){continue;}
            let path=texture_root.join("block").join(format!("{value}.png"));
            if path.is_file(){
                metadata.insert(path.strip_prefix(&workspace_root).unwrap_or(&path).to_string_lossy().replace('\\',"/"));
                let sidecar=PathBuf::from(format!("{}.mcmeta",path.display()));
                if sidecar.is_file(){
                    metadata.insert(sidecar.strip_prefix(&workspace_root).unwrap_or(&sidecar).to_string_lossy().replace('\\',"/"));
                }
            }
        }
        let descriptor=json!({
            "name":element_name,"type":"block","compiles":true,"locked_code":false,
            "registry_name":registry,
            "metadata":{"files":metadata.iter().cloned().collect::<Vec<_>>()},
            "path":format!("~/{}/Blocks",source_modid.replace('-',"_")),
            "mojmodelbridge_generated":true,
            "mojmodelbridge_source_modid":source_modid,
            "mojmodelbridge_source_class":source.class_name,
            "mojmodelbridge_source_path":source.source_path
        });
        workspace["mod_elements"].as_array_mut().expect("workspace mod_elements array").push(descriptor);
        if !workspace.get("language_map").is_some_and(Value::is_object){workspace["language_map"]=json!({});}
        if !workspace["language_map"].get("en_us").is_some_and(Value::is_object){workspace["language_map"]["en_us"]=json!({});}
        let language=workspace["language_map"]["en_us"].as_object_mut().unwrap();
        language.insert(format!("block.{target_modid}.{registry}"),json!(display));
        language.insert(format!("block.{target_modid}.{registry}.name"),json!(display));
        language.insert(format!("block.{target_modid}.{element_name}"),json!(display));
        language.insert(format!("block.{target_modid}.{element_name}.name"),json!(display));

        report.exported+=1;
        report.warnings.extend(warnings.clone());
        report.records.push(BlockExportRecord{
            class_name:source.class_name,element_name,registry_name:registry,
            render_type:info.get("renderType").and_then(Value::as_i64).unwrap_or(0),
            textures,source_resources:metadata.into_iter().collect(),warnings
        });
        existing.insert(source.registry_name.to_ascii_lowercase());
    }

    fs::write(&workspace_file,format!("{}\n",serde_json::to_string_pretty(&workspace)?))
        .with_context(||format!("Writing workspace descriptor {}",workspace_file.display()))?;
    Ok(report)
}

#[cfg(test)]
mod tests{
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn discovers_legacy_and_modern_registered_block_classes(){
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("Registry.java"),r#"
            public class Registry {
                public static Block DEMO = new DemoBlock();
                public static void register(){ GameRegistry.registerBlock(DEMO,"demo_block"); }
            }
            class DemoBlock extends Block { }
            class ModernBlock extends Block { }
            class ModernRegistry {
                static final RegistryObject<Block> MODERN = BLOCKS.register("modern",()->new ModernBlock());
            }
        "#).unwrap();
        let found=discover_block_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),2);
        assert!(found.iter().any(|b|b.class_name=="DemoBlock"&&b.registry_name=="demo_block"));
        assert!(found.iter().any(|b|b.class_name=="ModernBlock"&&b.registry_name=="modern"));
    }

    #[test]
    fn isolates_properties_for_multiple_block_classes_in_one_source_file() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Registry.java"), r#"
            class Registry {
                static Block STONE = new StoneBlock();
                static Block RUBY = new RubyBlock();
                static void register() {
                    GameRegistry.registerBlock(STONE, "stone");
                    GameRegistry.registerBlock(RUBY, "ruby");
                }
            }
            class StoneBlock extends Block {
                StoneBlock() { setHarvestLevel("pickaxe", 1); }
            }
            class RubyBaseBlock extends Block {
                RubyBaseBlock() { setHardness(4.0F); }
            }
            class RubyBlock extends RubyBaseBlock {
                RubyBlock() { setHarvestLevel("pickaxe", 2); }
            }
        "#).unwrap();

        let found = discover_block_sources(&[temp.path().to_path_buf()]).unwrap();
        let stone = found.iter().find(|block| block.registry_name == "stone").unwrap();
        let ruby = found.iter().find(|block| block.registry_name == "ruby").unwrap();

        assert!(!stone.source_text.contains("class RubyBlock"));
        assert!(!ruby.source_text.contains("class StoneBlock"));
        let stone_properties = source_block_properties(stone);
        let ruby_properties = source_block_properties(ruby);
        assert_eq!(stone_properties["harvest_level"], 1);
        assert_eq!(ruby_properties["harvest_level"], 2);
        assert_eq!(ruby_properties["hardness"], 4.0);
    }

    #[test]
    fn recognizes_intermediate_block_bases_and_inline_legacy_registrations() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Registry.java"), r#"
            class Registry {
                static void register() {
                    GameRegistry.registerBlock(new RubyOre(), "ruby_ore");
                    GameRegistry.registerBlock(BlockGem.class, "block_gem");
                }
            }
            class BlockOre extends Block { }
            class RubyOre extends BlockOre { }
            class BlockGem extends Block { }
        "#).unwrap();

        let found = discover_block_sources(&[temp.path().to_path_buf()]).unwrap();
        assert_eq!(found.len(), 2);
        assert!(found.iter().any(|block| block.class_name == "RubyOre" && block.registry_name == "ruby_ore"));
        assert!(found.iter().any(|block| block.class_name == "BlockGem" && block.registry_name == "block_gem"));
    }

    #[test]
    fn plant_like_subclasses_are_not_emitted_as_regular_blocks() {
        let plant = BlockSource {
            class_name: "RubyFlower".to_owned(),
            superclass: "BlockFlower".to_owned(),
            registry_name: "ruby_flower".to_owned(),
            source_path: "RubyFlower.java".to_owned(),
            source_text: String::new(),
        };
        let ordinary = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: String::new(),
        };
        assert!(is_plant_source(&plant));
        assert!(!is_plant_source(&ordinary));
    }

    #[test]
    fn excludes_plant_subclasses_from_block_elements() {
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("Registry.java"),r#"
            public class Registry {
                public static Block FLOWER = new RubyFlower();
                public static void register() {
                    GameRegistry.registerBlock(FLOWER, "ruby_flower");
                }
            }
            class RubyFlower extends BlockFlower { }
        "#).unwrap();
        let found=discover_block_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),1);
        assert!(is_plant_source(&found[0]));
    }

    #[test]
    fn exposes_source_block_properties_as_editable_metadata() {
        let source = BlockSource {
            class_name: "GlowStoneBlock".to_owned(),
            superclass: "FallingBlock".to_owned(),
            registry_name: "glow_stone".to_owned(),
            source_path: "GlowStoneBlock.java".to_owned(),
            source_text: r#"
                new BlockBehaviour.Properties()
                    .strength(3.5F, 12.0F)
                    .lightLevel(() -> 11)
                    .requiresCorrectToolForDrops()
                    .randomTicks()
                    .sound(SoundType.METAL);
                setLightOpacity(4);
                BlockTags.MINEABLE_WITH_PICKAXE;
                waterlogged = true;
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["hardness"], 3.5);
        assert_eq!(properties["resistance"], 12.0);
        assert_eq!(properties["light_level"], 11.0);
        assert_eq!(properties["has_gravity"], true);
        assert_eq!(properties["requires_correct_tool"], true);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["step_sound"], "METAL");
        assert_eq!(properties["light_opacity"], 4);
        assert_eq!(properties["destroy_tool"], "Pickaxe");
    }


    #[test]
    fn mcreator_block_export_uses_normalized_legacy_light_emission() {
        let source = BlockSource {
            class_name: "LegacyGlowBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_glow".to_owned(),
            source_path: "LegacyGlowBlock.java".to_owned(),
            source_text: "setLightLevel(0.8F); setBlockUnbreakable();".to_owned(),
        };
        let template: Value = serde_json::from_str(
            include_str!("../assets/mcreator_templates/BlockSchema.mod.json")
        ).unwrap();
        let (element, _) = build_block_element(
            &template,
            &source,
            &json!({}),
            &BTreeMap::new(),
            89,
            &BTreeMap::new(),
        );
        assert_eq!(element["definition"]["luminance"]["fixedValue"], 12.0);
        assert_eq!(element["definition"]["hardness"], 0.0);
    }

    #[test]
    fn recovers_extended_neoforge_block_behaviour_properties() {
        let source = BlockSource {
            class_name: "SpecialBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "special_block".to_owned(),
            source_path: "SpecialBlock.java".to_owned(),
            source_text: r#"
                BlockBehaviour.Properties.of()
                    .destroyTime(4.0F)
                    .explosionResistance(18.0F)
                    .friction(0.91F)
                    .speedFactor(0.7F)
                    .jumpFactor(1.2F)
                    .lightLevel(state -> 13)
                    .noCollission()
                    .noOcclusion()
                    .ignitedByLava()
                    .replaceable()
                    .forceSolidOff()
                    .noTerrainParticles()
                    .mapColor(DyeColor.ORANGE)
                    .pushReaction(PushReaction.DESTROY)
                    .instrument(NoteBlockInstrument.BELL)
                    .offsetType(BlockBehaviour.OffsetType.XYZ)
                    .emissiveRendering((state, level, pos) -> true)
                    .isSuffocating((state, level, pos) -> false)
                    .isViewBlocking((state, level, pos) -> false)
                    .isRedstoneConductor((state, level, pos) -> true)
                    .hasPostProcess((state, level, pos) -> true);
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["hardness"], 4.0);
        assert_eq!(properties["resistance"], 18.0);
        assert_eq!(properties["friction"], 0.91);
        assert_eq!(properties["speed_factor"], 0.7);
        assert_eq!(properties["jump_factor"], 1.2);
        assert_eq!(properties["light_level"], 13.0);
        assert_eq!(properties["no_collision"], true);
        assert_eq!(properties["no_occlusion"], true);
        assert_eq!(properties["ignited_by_lava"], true);
        assert_eq!(properties["replaceable"], true);
        assert_eq!(properties["force_solid_off"], true);
        assert_eq!(properties["no_terrain_particles"], true);
        assert_eq!(properties["map_color"], "DyeColor.ORANGE");
        assert_eq!(properties["push_reaction"], "DESTROY");
        assert_eq!(properties["instrument"], "BELL");
        assert_eq!(properties["offset_type"], "XYZ");
        assert_eq!(properties["emissive_rendering"], true);
        assert_eq!(properties["is_suffocating"], false);
        assert_eq!(properties["is_view_blocking"], false);
        assert_eq!(properties["is_redstone_conductor"], true);
        assert_eq!(properties["has_post_process"], true);
    }

    #[test]
    fn recovers_dynamic_shape_liquid_and_loot_table_flags() {
        let source = BlockSource {
            class_name: "SpecialShapeBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "special_shape".to_owned(),
            source_path: "SpecialShapeBlock.java".to_owned(),
            source_text: r#"
                BlockBehaviour.Properties.of()
                    .dynamicShape()
                    .liquid()
                    .noLootTable()
                    .isValidSpawn((state, level, pos, entityType) -> false);
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["dynamic_shape"], true);
        assert_eq!(properties["liquid"], true);
        assert_eq!(properties["no_loot_table"], true);
        assert_eq!(properties["is_valid_spawn"], false);
    }

    #[test]
    fn converts_common_legacy_block_constructor_properties() {
        let source = BlockSource {
            class_name: "LegacyBedrock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_bedrock".to_owned(),
            source_path: "LegacyBedrock.java".to_owned(),
            source_text: "setBlockUnbreakable(); setTickRandomly(true); setLightLevel(0.8F);".to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["unbreakable"], true);
        assert_eq!(properties["hardness"], -1.0);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["light_level"], 12.0);

        let disabled = BlockSource {
            class_name: "NoRandomTicks".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "no_random_ticks".to_owned(),
            source_path: "NoRandomTicks.java".to_owned(),
            source_text: "setTickRandomly(false);".to_owned(),
        };
        assert_eq!(source_block_properties(&disabled)["random_ticks"], false);

        let half_light = BlockSource {
            class_name: "HalfLightBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "half_light".to_owned(),
            source_path: "HalfLightBlock.java".to_owned(),
            source_text: "setLightLevel(0.5F);".to_owned(),
        };
        assert_eq!(source_block_properties(&half_light)["light_level"], 7.0);

        let legacy_wood_sound = BlockSource {
            class_name: "WoodSoundBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "wood_sound".to_owned(),
            source_path: "WoodSoundBlock.java".to_owned(),
            source_text: "setStepSound(Block.soundTypeWood);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_wood_sound)["step_sound"], "WOOD");

        let legacy_gravel_sound = BlockSource {
            class_name: "GravelSoundBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "gravel_sound".to_owned(),
            source_path: "GravelSoundBlock.java".to_owned(),
            source_text: "setStepSound(Block.soundTypeGravel);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_gravel_sound)["step_sound"], "GRAVEL");

        let slippery_ice = BlockSource {
            class_name: "SlipperyIce".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "slippery_ice".to_owned(),
            source_path: "SlipperyIce.java".to_owned(),
            source_text: "this.slipperiness = 0.98F;".to_owned(),
        };
        assert_eq!(source_block_properties(&slippery_ice)["friction"], 0.98);

        let legacy_resistance = BlockSource {
            class_name: "BlastResistantBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "blast_resistant".to_owned(),
            source_path: "BlastResistantBlock.java".to_owned(),
            source_text: "setResistance(5.0F);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_resistance)["resistance"], 15.0);

        let constant_method_ice = BlockSource {
            class_name: "ConstantMethodIce".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "constant_method_ice".to_owned(),
            source_path: "ConstantMethodIce.java".to_owned(),
            source_text: "public float getSlipperiness(IBlockState state, IBlockAccess world, BlockPos pos) { return 0.98F; }".to_owned(),
        };
        assert_eq!(source_block_properties(&constant_method_ice)["friction"], 0.98);
    }

    #[test]
    fn recovers_legacy_get_item_dropped_and_quantity_dropped_overrides() {
        let vanilla = BlockSource {
            class_name: "LegacyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_ore".to_owned(),
            source_path: "LegacyOre.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return Item.getItemFromBlock(Blocks.DIAMOND_BLOCK); } public int quantityDropped(Random random) { return 3; }".to_owned(),
        };
        let properties = source_block_properties_with_registry_map(&vanilla, &BTreeMap::new());
        assert_eq!(properties["custom_drop"], "Items.DIAMOND_BLOCK");
        assert_eq!(properties["drop_amount"], 3);

        let custom = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return ModItems.RUBY; }".to_owned(),
        };
        let fields = BTreeMap::from([(
            "RUBY".to_owned(),
            BTreeSet::from(["ruby".to_owned()]),
        )]);
        let properties = source_block_properties_with_registry_map(&custom, &fields);
        assert_eq!(properties["custom_drop"], "Items.RUBY");
        assert_eq!(properties["drop_amount"], 1);

        let none = BlockSource {
            class_name: "NoDrop".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "no_drop".to_owned(),
            source_path: "NoDrop.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return Items.AIR; }".to_owned(),
        };
        let properties = source_block_properties_with_registry_map(&none, &BTreeMap::new());
        assert_eq!(properties["custom_drop"], "");
        assert_eq!(properties["drop_amount"], 0);
    }

    #[test]
    fn infers_block_properties_and_model_textures_into_template(){
        let source=BlockSource{
            class_name:"DemoBlock".to_owned(),superclass:"Block".to_owned(),registry_name:"demo_block".to_owned(),
            source_path:"DemoBlock.java".to_owned(),
            source_text:"new BlockBehaviour.Properties().strength(2.5F, 6.0F).lightLevel(() -> 12).requiresCorrectToolForDrops();".to_owned()
        };
        let template:Value=serde_json::from_str(include_str!("../assets/mcreator_templates/BlockSchema.mod.json")).unwrap();
        let info=json!({"renderType":11,"customModelName":"Single texture","texture":"demo_block","modelPath":"block.json"});
        let textures=BTreeMap::from([("texture".to_owned(),"demo_block".to_owned())]);
        let (element,warnings)=build_block_element(&template,&source,&info,&textures,89,&BTreeMap::new());
        assert!(warnings.is_empty());
        assert_eq!(element["_type"],"block");
        assert_eq!(element["definition"]["hardness"],2.5);
        assert_eq!(element["definition"]["resistance"],6.0);
        assert_eq!(element["definition"]["luminance"]["fixedValue"],12.0);
        assert_eq!(element["definition"]["renderType"],11);
        assert_eq!(element["definition"]["texture"],"demo_block");
        assert_eq!(element["definition"]["requiresCorrectTool"],true);

        let cross_info=json!({
            "renderType":12,
            "customModelName":"Cross model",
            "texture":"demo_cross_plant"
        });
        let (cross_element,cross_warnings)=build_block_element(
            &template,&source,&cross_info,&textures,89,&BTreeMap::new()
        );
        assert!(cross_warnings.is_empty());
        assert_eq!(cross_element["definition"]["hasTransparency"],true);
        assert_eq!(cross_element["definition"]["transparencyType"],"CUTOUT");
        assert_eq!(cross_element["definition"]["hasCustomOpacity"],true);
        assert_eq!(cross_element["definition"]["lightOpacity"],0);

        let normal_info=json!({
            "renderType":11,
            "customModelName":"Single texture",
            "texture":"demo_block"
        });
        let (normal_element,_) = build_block_element(
            &template,&source,&normal_info,&textures,89,&BTreeMap::new()
        );
        assert_eq!(normal_element["definition"]["hasTransparency"],false);
        assert_eq!(normal_element["definition"]["transparencyType"],"SOLID");
    }

    #[test]
    fn infers_block_sound_event_and_normalizes_explicit_sound_types() {
        let workspace = json!({
            "sound_elements": [
                {"name": "ambient_wind"},
                {"name": "ruby_ore_step"},
                {"name": "stone_break"}
            ]
        });
        let mut definition = Map::new();
        for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
            definition.insert(key.to_owned(), json!("CUSTOM:old"));
        }
        apply_block_sound_bindings(
            &mut definition,
            "Ruby ore block walking",
            "ruby_ore",
            &workspace,
        );
        assert_eq!(definition["soundOnStep"], "ruby_ore_step");
        assert_eq!(definition["isCustomSoundType"], false);
        for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
            assert_eq!(definition[key], "");
        }

        apply_block_sound_bindings(
            &mut definition,
            ".sound(SoundType.CLOTH)",
            "ruby_ore",
            &workspace,
        );
        assert_eq!(definition["soundOnStep"], "WOOL");
    }

    #[test]
    fn maps_legacy_and_modern_block_sound_types_to_mcreator_values() {
        for (source, expected) in [
            ("SoundType.CLOTH", "WOOL"),
            ("SoundType.SLIME_BLOCK", "SLIME"),
            ("SoundType.BAMBOO_SAPLING", "BAMBOO"),
            ("SoundType.FLOWERING_AZALEA", "PLANT"),
            ("SoundType.ROOTED_DIRT", "GROUND"),
            ("SoundType.WET_GRASS", "GRASS"),
            ("SoundType.POWDER_SNOW", "POWDER_SNOW"),
        ] {
            assert_eq!(block_sound_type(source), Some(expected), "{source}");
        }
        assert_eq!(block_sound_type("woodSoundType"), Some("WOOD"));
        assert_eq!(block_sound_type("SoundType.UNKNOWN"), Some("STONE"));
        assert_eq!(block_sound_type("no sound configured"), None);
    }

    #[test]
    fn recovers_static_custom_block_drops_and_explicit_empty_drops() {
        let item_source = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "return new ItemStack(RUBY, 3);".to_owned(),
        };
        let registry = BTreeMap::from([(
            "RUBY".to_owned(),
            BTreeSet::from(["ruby_gem".to_owned()]),
        )]);
        let template: Value = serde_json::from_str(include_str!(
            "../assets/mcreator_templates/BlockSchema.mod.json"
        )).unwrap();
        let (element, warnings) = build_block_element(
            &template,
            &item_source,
            &json!({"renderType": 11, "customModelName": "Single texture", "texture": "ruby_ore"}),
            &BTreeMap::new(),
            89,
            &registry,
        );
        assert!(warnings.is_empty());
        assert_eq!(element["definition"]["customDrop"], "Items.RUBY_GEM");
        assert_eq!(element["definition"]["dropAmount"], 3);
        assert_eq!(element["definition"]["useLootTableForDrops"], false);

        let empty_source = BlockSource {
            source_text: "return Collections.emptyList();".to_owned(),
            ..item_source
        };
        let (empty, warnings) = build_block_element(
            &template,
            &empty_source,
            &json!({"renderType": 11, "customModelName": "Single texture", "texture": "ruby_ore"}),
            &BTreeMap::new(),
            89,
            &BTreeMap::new(),
        );
        assert!(warnings.is_empty());
        assert_eq!(empty["definition"]["customDrop"], "");
        assert_eq!(empty["definition"]["dropAmount"], 0);
        assert_eq!(empty["definition"]["useLootTableForDrops"], false);
    }

    #[test]
    fn exports_registered_block_with_blockstate_model_texture_and_manifest(){
        let temp=tempdir().unwrap();
        let source=temp.path().join("source");
        let workspace=temp.path().join("workspace");
        let assets=source.join("assets/demo");
        for directory in [
            assets.join("blockstates"),assets.join("models/block"),assets.join("textures/block")
        ]{fs::create_dir_all(&directory).unwrap();}
        fs::write(source.join("Registry.java"),r#"
            public class Registry {
                public static Block DEMO = new DemoBlock();
                public static void register(){ GameRegistry.registerBlock(DEMO,"demo_block"); }
            }
            class DemoBlock extends Block { }
        "#).unwrap();
        fs::write(assets.join("blockstates/demo_block.json"),br#"{"variants":{"":{"model":"demo:block/demo_block"}}}"#).unwrap();
        fs::write(assets.join("models/block/demo_block.json"),br#"{"parent":"minecraft:block/cube_all","textures":{"all":"demo:block/demo_block"}}"#).unwrap();
        fs::write(assets.join("textures/block/demo_block.png"),b"png").unwrap();
        fs::create_dir_all(&workspace).unwrap();
        fs::write(workspace.join("test.mcreator"),serde_json::to_vec(&json!({
            "mcreatorVersion":202600,"workspaceSettings":{"modid":"converted"},"mod_elements":[]
        })).unwrap()).unwrap();

        let report=export_blocks_to_workspace(&[source],&workspace,"demo",89).unwrap();
        assert_eq!(report.discovered,1);
        assert_eq!(report.exported,1);
        let element:Value=serde_json::from_slice(&fs::read(workspace.join("elements/DemoBlock.mod.json")).unwrap()).unwrap();
        assert_eq!(element["_type"],"block");
        assert_eq!(element["definition"]["renderType"],11);
        assert_eq!(element["definition"]["texture"],"demo_block");
        assert!(workspace.join("src/main/resources/assets/converted/blockstates/demo_block.json").is_file());
        assert!(workspace.join("src/main/resources/assets/converted/models/block/demo_block.json").is_file());
        assert!(workspace.join("src/main/resources/assets/converted/textures/block/demo_block.png").is_file());
    }
}
).next().unwrap_or(&owner);
                    stack.push(CompiledBlockValue::Enum(format!("{owner}.{field}")));
                } else {
                    stack.push(CompiledBlockValue::Unknown);
                }
            }
            0xb3 => { let _ = compiled_block_pop(&mut stack); }
            0xb4 => {
                let _ = compiled_block_pop(&mut stack);
                stack.push(CompiledBlockValue::Unknown);
            }
            0xb5 => {
                let _ = compiled_block_pop(&mut stack);
                let _ = compiled_block_pop(&mut stack);
            }
            0xbb => {
                let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                stack.push(class.class_name(cp_index)
                    .map(|name| CompiledBlockValue::Enum(name.to_owned()))
                    .unwrap_or(CompiledBlockValue::Unknown));
            }
            0xb6..=0xb9 => {
                let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                let Some((owner, name, method_descriptor)) = class.member_reference(cp_index) else { continue };
                let Some(parsed_descriptor) = parse_method_descriptor(&method_descriptor).ok() else { continue };
                let args = compiled_block_pop_args(&mut stack, parsed_descriptor.argument_value_count());
                let receiver = if instruction.opcode == 0xb8 {
                    CompiledBlockValue::Unknown
                } else {
                    compiled_block_pop(&mut stack)
                };

                if name == "<init>" {
                    if let Some(parent) = compiled_block_class_for_name(index, &owner) {
                        if parent.this_name() != Some(internal_name.as_str()) {
                            if let Some(parent_constructor) = parent.methods.iter()
                                .find(|candidate| candidate.name == "<init>" && candidate.descriptor == method_descriptor)
                            {
                                compiled_block_run_constructor(
                                    index, parent, parent_constructor, &args, properties, active, depth + 1
                                );
                            }
                        }
                    }
                    continue;
                }

                compiled_block_record_call(index, class, &name, &args, properties);
                if !matches!(parsed_descriptor.return_type, JvmType::Void) {
                    if parsed_descriptor.return_type.is_reference() && !matches!(receiver, CompiledBlockValue::Unknown) {
                        stack.push(receiver);
                    } else {
                        stack.push(CompiledBlockValue::Unknown);
                    }
                }
            }
            0xba => {
                let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                let Some((bootstrap_index, _, descriptor)) = class.invoke_dynamic(cp_index) else {
                    stack.push(CompiledBlockValue::Unknown);
                    continue;
                };
                let captured = parse_method_descriptor(&descriptor)
                    .map(|parsed| parsed.argument_value_count()).unwrap_or(0);
                let _ = compiled_block_pop_args(&mut stack, captured);
                let lambda = class.bootstrap_methods.get(bootstrap_index as usize).and_then(|bootstrap| {
                    bootstrap.arguments.iter().find_map(|argument| {
                        let ConstantPoolEntry::MethodHandle { reference_index, .. } =
                            class.constant_pool.get(*argument as usize)?.as_ref()? else { return None };
                        class.member_reference(*reference_index)
                            .map(|(owner, method, _)| CompiledBlockValue::Lambda { owner, method })
                    })
                });
                stack.push(lambda.unwrap_or(CompiledBlockValue::Unknown));
            }
            0xac..=0xb1 | 0xbf => break,
            _ => {}
        }
    }
    active.remove(&key);
}

fn compiled_block_return_constant(class: &ClassFile, method: &MemberInfo) -> Option<CompiledBlockValue> {
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let mut last = None;
    let mut returns = Vec::new();
    for instruction in &instructions {
        if let Some(value) = compiled_block_literal(class, instruction) {
            last = Some(value);
        } else if instruction.opcode == 0xb2 {
            let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            if let Some((owner, field, _)) = class.member_reference(cp_index) {
                let owner = owner.rsplit('/').next().unwrap_or(&owner).rsplit('
    let files = files_java(source_roots);
    let mut texts = Vec::<String>::new();
    let mut class_texts = BTreeMap::<String, String>::new();
    let mut class_paths = BTreeMap::<String, PathBuf>::new();
    let mut parents = BTreeMap::<String, String>::new();
    let mut field_classes = BTreeMap::<String, String>::new();

    for path in &files {
        let Ok(bytes) = fs::read(path) else { continue };
        let text = strip_comments(&String::from_utf8_lossy(&bytes));
        for (class, parent, class_source) in class_headers(&text) {
            class_texts.entry(class.clone()).or_insert(class_source);
            class_paths.entry(class.clone()).or_insert_with(|| path.clone());
            parents.insert(class, parent);
        }
        for (field, class) in constructor_assignments(&text) {
            field_classes.insert(field, class);
        }
        texts.push(text);
    }

    let combined = texts.join("\n");
    let compiled = crate::compiled_registry::scan_compiled_registrations(source_roots)?;
    for (class, info) in &compiled.classes {
        class_paths.entry(class.clone()).or_insert_with(|| info.path.clone());
        parents.entry(class.clone()).or_insert_with(|| info.superclass.clone());
    }
    let field_ids = field_registry_map(&combined);
    let mut class_ids = BTreeMap::<String, BTreeSet<String>>::new();

    for (field, class) in &field_classes {
        if let Some(registry) = field_ids.get(field) {
            class_ids.entry(class.clone()).or_default().insert(registry.clone());
        }
    }
    for (class, registry) in legacy_block_registrations(&combined, &field_classes) {
        class_ids.entry(class).or_default().insert(registry);
    }
    for (class, registry) in modern_block_registrations(&combined) {
        class_ids.entry(class).or_default().insert(registry);
    }
    for (class, registries) in &compiled.registries {
        class_ids.entry(class.clone()).or_default().extend(registries.iter().cloned());
    }

    let mut output = Vec::new();
    for (class, registries) in class_ids {
        let Some(superclass) = parents.get(&class) else { continue };
        if !is_block_class(superclass, &parents, 0) { continue; }
        let mut source_text = class_texts.get(&class).cloned().unwrap_or_default();
        // Include only this block's source and its custom ancestor chain. This
        // preserves inherited constructor settings without leaking sibling blocks.
        let mut parent_name = simple_name(superclass);
        let mut visited_parents = HashSet::<String>::new();
        for _ in 0..12 {
            if parent_name.is_empty() || !visited_parents.insert(parent_name.clone()) {
                break;
            }
            if let Some(parent_source) = class_texts.get(&parent_name)
                .filter(|text| !text.trim().is_empty())
            {
                source_text.push('\n');
                source_text.push_str(parent_source);
            }
            let Some(next) = parents.get(&parent_name) else { break };
            parent_name = simple_name(next);
        }
        let Some(source_path) = class_paths.get(&class) else { continue };
        for registry in registries {
            let source = BlockSource {
                class_name:class.clone(),
                superclass:superclass.clone(),
                registry_name:registry,
                source_path:source_path.to_string_lossy().replace('\\', "/"),
                source_text:source_text.clone(),
            };
            output.push(source);
        }
    }
    output.sort_by(|a,b| a.registry_name.cmp(&b.registry_name).then(a.class_name.cmp(&b.class_name)));
    Ok(output)
}

fn definition_template(root: &Path) -> Result<Value> {
    let elements = root.join("elements");
    if elements.is_dir() {
        let mut candidates: Vec<PathBuf> = fs::read_dir(elements)?.filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("json"))
            .collect();
        candidates.sort();
        for path in candidates {
            let Ok(bytes) = fs::read(&path) else { continue };
            let Ok(value) = serde_json::from_slice::<Value>(&bytes) else { continue };
            if value.get("_type").and_then(Value::as_str) == Some("block")
                && value.get("definition").is_some_and(Value::is_object) {
                return Ok(value);
            }
        }
    }
    serde_json::from_str(include_str!("../assets/mcreator_templates/BlockSchema.mod.json"))
        .context("Parsing embedded MCreator block schema")
}

fn workspace_file(root: &Path) -> Result<PathBuf> {
    let mut candidates = Vec::<(i64,usize,PathBuf)>::new();
    for entry in fs::read_dir(root)? {
        let path=entry?.path();
        if path.extension().and_then(|value|value.to_str()) != Some("mcreator") { continue; }
        let Ok(bytes)=fs::read(&path) else {continue};
        let Ok(value)=serde_json::from_slice::<Value>(&bytes) else {continue};
        if !value.get("workspaceSettings").is_some_and(Value::is_object)
            || !value.get("mod_elements").is_some_and(Value::is_array) { continue; }
        candidates.push((
            value.get("mcreatorVersion").and_then(Value::as_i64).unwrap_or(0),
            value.get("mod_elements").and_then(Value::as_array).map(Vec::len).unwrap_or(0),
            path
        ));
    }
    candidates.sort_by_key(|(version,count,path)|(*version,*count,path.to_string_lossy().to_ascii_lowercase()));
    candidates.pop().map(|(_,_,path)|path)
        .ok_or_else(||anyhow::anyhow!("No valid .mcreator workspace file in {}",root.display()))
}

fn number_after(source: &str, patterns: &[&str]) -> Option<f64> {
    for pattern in patterns {
        let regex=crate::regex_cache::cached_regex(pattern).ok()?;
        if let Some(capture)=regex.captures(source) {
            if let Some(value)=capture.get(1).and_then(|m|m.as_str().parse::<f64>().ok()) {
                if value.is_finite() {return Some(value);}
            }
        }
    }
    None
}


fn builder_method_present(source: &str, method: &str) -> bool {
    let pattern = format!(r"(?i)\.\s*{}\s*\(\s*\)", regex::escape(method));
    crate::regex_cache::cached_regex(&pattern)
        .is_ok_and(|expression| expression.is_match(source))
}

fn builder_enum_argument(source: &str, method: &str) -> Option<String> {
    let pattern = format!(
        r"(?i)\.\s*{}\s*\(\s*((?:[A-Za-z_$][\w$]*\s*\.\s*)*[A-Za-z_$][\w$]*)\s*\)",
        regex::escape(method),
    );
    crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().split_whitespace().collect::<String>())
}

fn builder_enum_value(source: &str, method: &str) -> Option<String> {
    let pattern = format!(
        r"(?i)\.\s*{}\s*\(\s*(?:[A-Za-z_$][\w$]*\s*\.\s*)*([A-Za-z_$][\w$]*)\s*\)",
        regex::escape(method),
    );
    crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_uppercase())
}

fn builder_boolean_predicate(source: &str, method: &str) -> Option<bool> {
    let pattern = format!(
        r"(?is)\.\s*{}\s*\(\s*(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*->\s*(true|false)",
        regex::escape(method),
    );
    let raw = crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)?
        .get(1)?
        .as_str();
    Some(raw.eq_ignore_ascii_case("true"))
}

fn block_sound_type(source_text: &str) -> Option<&'static str> {
    if source_text.contains("woodSoundType") {
        return Some("WOOD");
    }

    // 1.7.10 and 1.8.9 use Block.soundTypeStone / soundTypeWood / etc.
    // 1.12.2 uses setSoundType(SoundType.*), which is matched below.
    let legacy_pattern = crate::regex_cache::cached_regex(
        r"(?i)(?:\bBlock\s*\.\s*)?soundType([A-Za-z0-9_]+)\b",
    ).ok()?;
    if let Some(raw) = legacy_pattern.captures(source_text).and_then(|capture| capture.get(1)) {
        return Some(match raw.as_str().to_ascii_uppercase().as_str() {
            "STONE" => "STONE",
            "WOOD" => "WOOD",
            "GRAVEL" => "GRAVEL",
            "GRASS" => "GRASS",
            "PISTON" => "PISTON",
            "METAL" => "METAL",
            "GLASS" => "GLASS",
            "CLOTH" => "WOOL",
            "SAND" => "SAND",
            "SNOW" => "SNOW",
            "LADDER" => "LADDER",
            "ANVIL" => "ANVIL",
            _ => "STONE",
        });
    }
    if crate::regex_cache::cached_regex(r"(?i)\b(?:Block\s*\.\s*)?SLIME_SOUND\b")
        .ok()?.is_match(source_text)
    {
        return Some("SLIME");
    }

    let pattern = crate::regex_cache::cached_regex(
        r"(?:net\.minecraft\.world\.level\.block\.)?SoundType\.([A-Za-z0-9_]+)",
    ).ok()?;
    let raw = pattern.captures(source_text)?.get(1)?.as_str().to_ascii_uppercase();
    Some(match raw.as_str() {
        "STONE" => "STONE",
        "GRASS" | "WET_GRASS" => "GRASS",
        "WOOD" => "WOOD",
        "LEAVES" => "LEAVES",
        "GRAVEL" => "GRAVEL",
        "GLASS" => "GLASS",
        "METAL" => "METAL",
        "PISTON" => "PISTON",
        "CLOTH" => "WOOL",
        "SAND" => "SAND",
        "SNOW" => "SNOW",
        "LADDER" => "LADDER",
        "ANVIL" => "ANVIL",
        "SLIME_BLOCK" => "SLIME",
        "HONEY_BLOCK" => "HONEY",
        "NETHERRACK" => "NETHERRACK",
        "NETHER_BRICKS" => "NETHER_BRICKS",
        "BONE_BLOCK" => "BONE",
        "NETHERITE_BLOCK" => "NETHERITE",
        "BAMBOO" | "BAMBOO_SAPLING" => "BAMBOO",
        "CROP" | "FLOWERING_AZALEA" | "FUNGUS" => "PLANT",
        "ROOTED_DIRT" => "GROUND",
        "SCULK" => "SCULK",
        "CANDLE" => "CANDLE",
        "AMETHYST" => "AMETHYST",
        "COPPER" => "COPPER",
        "POWDER_SNOW" => "POWDER_SNOW",
        _ => "STONE",
    })
}



fn compact_sound_token(value: &str) -> String {
    value.chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase())
        .collect()
}

/// Port of the old exporter sound inventory scoring. MCreator workspaces
/// store imported sound events as sound_elements; retain each exact element
/// name so the target schema can bind it without inventing a resource ID.
fn infer_block_sound_event(source_text: &str, registry: &str, workspace: &Value) -> Option<String> {
    let inventory = workspace.get("sound_elements").and_then(Value::as_array)?;
    let source_compact = compact_sound_token(source_text);
    let registry_compact = compact_sound_token(registry);
    let role_terms = ["step", "walk", "foot", "stone", "grass", "wood", "metal", "block"];
    let mut best: Option<(i32, String)> = None;

    for item in inventory {
        let Some(name) = item.get("name").and_then(Value::as_str)
            .map(str::trim).filter(|name| !name.is_empty()) else { continue };
        let candidate_compact = compact_sound_token(name);
        let candidate_lower = name.to_ascii_lowercase();
        let mut score = 0;

        if !registry_compact.is_empty()
            && (candidate_compact.contains(&registry_compact)
                || registry_compact.contains(&candidate_compact))
        {
            score += 8;
        }
        if role_terms.iter().any(|term| source_compact.contains(term)) {
            score += 5;
        }
        if role_terms.iter().any(|term| candidate_lower.contains(term)) {
            score += 4;
        }
        let shared_characters = candidate_compact.chars().collect::<BTreeSet<_>>()
            .into_iter().filter(|ch| source_compact.contains(*ch)).count();
        score += shared_characters.min(5) as i32;

        if best.as_ref().is_none_or(|(best_score, _)| score > *best_score) {
            best = Some((score, name.to_owned()));
        }
    }
    best.map(|(_, name)| name)
}

fn apply_block_sound_bindings(
    definition: &mut Map<String, Value>,
    source_text: &str,
    registry: &str,
    workspace: &Value,
) {
    let has_inventory = workspace.get("sound_elements").and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty());
    if !has_inventory {
        return;
    }

    let sound = block_sound_type(source_text)
        .map(str::to_owned)
        .or_else(|| infer_block_sound_event(source_text, registry, workspace))
        .unwrap_or_else(|| "STONE".to_owned());
    definition.insert("soundOnStep".to_owned(), json!(sound));
    definition.insert("isCustomSoundType".to_owned(), json!(false));
    for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
        definition.insert(key.to_owned(), json!(""));
    }
}


/// Recover the statically identifiable ItemStack emitted by a block's drop
/// routine. Dynamic loot tables remain untouched instead of guessing an item.
fn resolve_block_drop_reference(
    raw_reference: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Option<String> {
    let mut reference = raw_reference.trim().trim_end_matches(';').trim().to_owned();
    if reference.is_empty() {
        return None;
    }

    // Item.getItemFromBlock(Blocks.X) is common in legacy getItemDropped overrides.
    if let Some(position) = reference.find("getItemFromBlock") {
        let open = reference[position..].find('(').map(|offset| position + offset)?;
        let (arguments, _) =
            crate::source::java::extract_balanced(&reference, open, '(', ')').ok()?;
        reference = crate::source::java::split_top_level(&arguments, ',')
            .first()?.trim().to_owned();
    }

    if reference.eq_ignore_ascii_case("null")
        || reference.eq_ignore_ascii_case("Items.AIR")
        || reference.eq_ignore_ascii_case("Blocks.AIR")
    {
        return Some(String::new());
    }

    let field = reference.rsplit('.').next().unwrap_or(reference.as_str()).trim();
    if field.eq_ignore_ascii_case("this") || field.eq_ignore_ascii_case("self") {
        return Some(String::new());
    }

    // Explicit vanilla registry owners stay canonical.
    if let Some((owner, name)) = reference.split_once('.') {
        if owner.eq_ignore_ascii_case("Items") || owner.eq_ignore_ascii_case("Blocks") {
            return Some(format!("Items.{name}"));
        }
    }

    let registries = field_registry_map.iter()
        .find(|(registered_field, _)| registered_field.eq_ignore_ascii_case(field))
        .map(|(_, registries)| registries)?;
    let registry = registries.iter().next()?;
    let token = registry.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch.to_ascii_uppercase() } else { '_' })
        .collect::<String>();
    Some(format!("Items.{token}"))
}

fn extract_block_drop(
    source_text: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Option<(String, i64)> {
    if source_text.contains("Collections.emptyList") {
        return Some((String::new(), 0));
    }

    // Newer legacy sources often construct ItemStacks directly in getDrops().
    let constructor = crate::regex_cache::cached_regex(r"\bnew\s+ItemStack\s*\(").ok()?;
    if let Some(found) = constructor.find(source_text) {
        let open = source_text[found.start()..found.end()].rfind('(')? + found.start();
        let (raw_arguments, _) =
            crate::source::java::extract_balanced(source_text, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&raw_arguments, ',');
        let raw_reference = arguments.first()?.trim();
        let count = match arguments.get(1) {
            Some(value) => value.trim().parse::<i64>().ok()?.max(0),
            None => 1,
        };
        let reference = resolve_block_drop_reference(raw_reference, field_registry_map)?;
        return Some((reference, count));
    }

    // 1.7.10–1.12.2 commonly override getItemDropped() and quantityDropped()
    // independently. Only static return references/counts are safely portable.
    let item_method = crate::regex_cache::cached_regex(
        r"(?s)\bgetItemDropped\s*\([^)]*\)\s*\{(?P<body>[^{}]*)\}",
    ).ok()?;
    let body = item_method.captures(source_text)
        .and_then(|capture| capture.name("body"))
        .map(|capture| capture.as_str())?;
    let return_statement = crate::regex_cache::cached_regex(r"(?s)\breturn\s+([^;]+);").ok()?;
    let raw_reference = return_statement.captures(body)
        .and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str().trim())?;
    let reference = resolve_block_drop_reference(raw_reference, field_registry_map)?;

    let count = if reference.is_empty() {
        0
    } else {
        let quantity_method = crate::regex_cache::cached_regex(
            r"(?s)\bquantityDropped\s*\([^)]*\)\s*\{\s*return\s+(\d+)\s*;",
        ).ok()?;
        quantity_method.captures(source_text)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<i64>().ok())
            .unwrap_or(1)
            .max(0)
    };
    Some((reference, count))
}


fn apply_block_drop_updates(
    definition: &mut Map<String, Value>,
    source_text: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> bool {
    let Some((drop, amount)) = extract_block_drop(source_text, field_registry_map) else {
        return false;
    };
    definition.insert("customDrop".to_owned(), json!(drop));
    definition.insert("dropAmount".to_owned(), json!(amount));
    definition.insert("useLootTableForDrops".to_owned(), json!(false));
    true
}

/// Extract source-authored block settings for the desktop content editor.
/// These values mirror the fields used by the native MCreator block builder,
/// but remain separate metadata so the browser does not present them as lore.
pub fn source_block_properties(source: &BlockSource) -> Map<String, Value> {
    source_block_properties_with_registry_map(source, &BTreeMap::new())
}

pub fn source_block_properties_with_registry_map(
    source: &BlockSource,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Map<String, Value> {
    let text = &source.source_text;
    let mut properties = Map::new();

    let source_hardness = number_after(text, &[
        r"(?i)\.strength\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.destroyTime\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.hardness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"\bsetHardness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let unbreakable = crate::regex_cache::cached_regex(r"(?i)\bsetBlockUnbreakable\s*\(\s*\)")
        .expect("static legacy unbreakable block regex")
        .is_match(text)
        || source_hardness.is_some_and(|value| value < 0.0);
    let hardness = if unbreakable {
        -1.0
    } else {
        source_hardness.unwrap_or(1.0).max(0.0)
    };
    let modern_resistance = number_after(text, &[
        r"(?i)\.strength\s*\(\s*-?\d+(?:\.\d+)?[fFdD]?\s*,\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.explosionResistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.resistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let legacy_resistance = number_after(text, &[
        r"\bsetResistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    // Forge multiplies the legacy setter argument by three internally.
    let resistance = modern_resistance
        .or_else(|| legacy_resistance.map(|value| value * 3.0))
        .unwrap_or(1.0)
        .max(0.0);
    let friction = number_after(text, &[
        r"(?i)\.friction\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.slipperiness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\b(?:this\s*\.\s*)?slipperiness\s*=\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?s)\bgetSlipperiness\s*\([^)]*\)\s*\{[^{}]*\breturn\s+(-?\d+(?:\.\d+)?)[fFdD]?\s*;",
    ]).map(|value| value.clamp(0.0, 1.0));
    let speed_factor = number_after(text, &[
        r"(?i)\.speedFactor\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.velocityMultiplier\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]).map(|value| value.clamp(0.0, 100.0));
    let jump_factor = number_after(text, &[
        r"(?i)\.jumpFactor\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.jumpVelocityMultiplier\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]).map(|value| value.clamp(0.0, 100.0));
    let modern_light = number_after(text, &[
        r"(?i)\.lightLevel\s*\(\s*\(\s*\)\s*->\s*(?:\(\s*)?(-?\d+)",
        r"(?i)\.lightLevel\s*\(\s*(?:\(\s*[A-Za-z_$][\w$]*\s*\)|[A-Za-z_$][\w$]*)\s*->\s*(?:\(\s*)?(-?\d+)",
    ]);
    let legacy_light = number_after(text, &[
        r"\bsetLightLevel\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let light = if let Some(value) = modern_light {
        value.clamp(0.0, 15.0)
    } else {
        (legacy_light.unwrap_or(0.0).clamp(0.0, 1.0) * 15.0).floor()
    };

    properties.insert("hardness".to_owned(), json!(hardness));
    properties.insert("unbreakable".to_owned(), json!(unbreakable));
    properties.insert("resistance".to_owned(), json!(resistance));
    if let Some(friction) = friction {
        properties.insert("friction".to_owned(), json!(friction));
    }
    if let Some(speed_factor) = speed_factor {
        properties.insert("speed_factor".to_owned(), json!(speed_factor));
    }
    if let Some(jump_factor) = jump_factor {
        properties.insert("jump_factor".to_owned(), json!(jump_factor));
    }
    properties.insert("light_level".to_owned(), json!(light));

    for (property, methods) in [
        ("no_collision", &["noCollission", "noCollision"][..]),
        ("no_occlusion", &["noOcclusion"][..]),
        ("ignited_by_lava", &["ignitedByLava"][..]),
        ("is_air", &["air"][..]),
        ("replaceable", &["replaceable"][..]),
        ("force_solid_on", &["forceSolidOn"][..]),
        ("force_solid_off", &["forceSolidOff"][..]),
        ("no_terrain_particles", &["noTerrainParticles"][..]),
        ("dynamic_shape", &["dynamicShape"][..]),
        ("no_loot_table", &["noLootTable"][..]),
        ("liquid", &["liquid"][..]),
    ] {
        if methods.iter().any(|method| builder_method_present(text, method)) {
            properties.insert(property.to_owned(), json!(true));
        }
    }

    for (property, method) in [
        ("emissive_rendering", "emissiveRendering"),
        ("is_suffocating", "isSuffocating"),
        ("is_view_blocking", "isViewBlocking"),
        ("is_redstone_conductor", "isRedstoneConductor"),
        ("has_post_process", "hasPostProcess"),
        ("is_valid_spawn", "isValidSpawn"),
    ] {
        if let Some(value) = builder_boolean_predicate(text, method) {
            properties.insert(property.to_owned(), json!(value));
        }
    }

    if let Some(value) = builder_enum_argument(text, "mapColor") {
        properties.insert("map_color".to_owned(), json!(value));
    }
    for (property, method) in [
        ("push_reaction", "pushReaction"),
        ("instrument", "instrument"),
        ("offset_type", "offsetType"),
    ] {
        if let Some(value) = builder_enum_value(text, method) {
            properties.insert(property.to_owned(), json!(value));
        }
    }
    let harvest_level = number_after(text, &[
        r#"(?i)\bsetHarvestLevel\s*\(\s*["'][^"']+["']\s*,\s*(\d+)"#,
        r#"(?i)\bharvestLevel\s*\(\s*(\d+)"#,
    ]).unwrap_or(0.0).clamp(0.0, 10.0) as u32;
    properties.insert("harvest_level".to_owned(), json!(harvest_level));
    properties.insert(
        "has_gravity".to_owned(),
        json!(
            text.contains("SandBlock")
                || text.contains("FallingBlock")
                || text.contains("BlockFalling")
                || source.superclass.contains("FallingBlock")
                || source.superclass.contains("BlockFalling")
                || source.class_name.contains("Sand")
        ),
    );
    properties.insert(
        "waterloggable".to_owned(),
        json!(text.contains("waterlogged") || text.contains("WATERLOGGED")),
    );
    properties.insert("has_block_item".to_owned(), json!(true));
    properties.insert("max_stack_size".to_owned(), json!(64));
    properties.insert(
        "requires_correct_tool".to_owned(),
        json!(text.contains("setHarvestLevel") || text.contains("requiresCorrectToolForDrops")),
    );
    let legacy_random_ticks = crate::regex_cache::cached_regex(r"(?i)\bsetTickRandomly\s*\(\s*(true|false)\s*\)")
        .expect("static legacy random tick flag regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().eq_ignore_ascii_case("true"));
    let legacy_random_tick_call = crate::regex_cache::cached_regex(r"(?i)\bsetTickRandomly\s*\(")
        .expect("static legacy random tick setter regex")
        .is_match(text);
    let random_ticks = legacy_random_ticks.unwrap_or_else(|| {
        legacy_random_tick_call || text.contains("randomTicks") || text.contains("tickRandomly")
    });
    properties.insert("random_ticks".to_owned(), json!(random_ticks));
    if !properties.contains_key("replaceable") {
        properties.insert(
            "replaceable".to_owned(),
            json!(text.contains("replaceable") || text.contains("REPLACEABLE")),
        );
    }
    if let Some(value) = number_after(text, &[r"\bsetLightOpacity\s*\(\s*(\d+)\s*\)"]) {
        properties.insert("light_opacity".to_owned(), json!(value as i64));
    }

    if let Some(sound) = block_sound_type(text) {
        properties.insert("step_sound".to_owned(), json!(sound));
    }

    let destroy_tool = if text.contains("BlockTags.MINEABLE_WITH_PICKAXE") || text.contains("pickaxe") {
        Some("Pickaxe")
    } else if text.contains("BlockTags.MINEABLE_WITH_AXE") || text.contains("axe") {
        Some("Axe")
    } else if text.contains("BlockTags.MINEABLE_WITH_SHOVEL") || text.contains("shovel") {
        Some("Shovel")
    } else {
        None
    };
    if let Some(tool) = destroy_tool {
        properties.insert("destroy_tool".to_owned(), json!(tool));
    }
    if let Some((drop, amount)) = extract_block_drop(text, field_registry_map) {
        properties.insert("custom_drop".to_owned(), json!(drop));
        properties.insert("drop_amount".to_owned(), json!(amount));
        properties.insert("use_loot_table_for_drops".to_owned(), json!(false));
    }
    properties
}

fn block_display(registry: &str) -> String {
    registry.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars=word.chars();
            match chars.next() {
                Some(first) => {
                    let mut out=first.to_ascii_uppercase().to_string();
                    out.extend(chars.map(|ch|ch.to_ascii_lowercase()));
                    out
                },
                None => String::new()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn placeholder_png() -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+iZ1sAAAAASUVORK5CYII="
    ).expect("embedded PNG is valid")
}

/// Build a native MCreator block element from recovered source properties and model-derived fields.
pub fn build_block_element(
    template: &Value,
    source: &BlockSource,
    model_info: &Value,
    texture_fields: &BTreeMap<String,String>,
    imported_fv: i64,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> (Value, Vec<String>) {
    let mut definition=template.get("definition").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut warnings=Vec::new();
    let registry=&source.registry_name;

    definition.insert("name".to_owned(),json!(block_display(registry)));
    definition.insert("creativeTabs".to_owned(),json!(["BUILDING_BLOCKS"]));
    let recovered = source_block_properties_with_registry_map(source, field_registry_map);
    let mcreator_hardness = recovered.get("hardness").and_then(Value::as_f64).unwrap_or(1.0).max(0.0);
    definition.insert("hardness".to_owned(), json!(mcreator_hardness));
    definition.insert("resistance".to_owned(), recovered.get("resistance").cloned().unwrap_or(json!(1.0)));
    let light = recovered.get("light_level").and_then(Value::as_f64).unwrap_or(0.0);
    definition.insert("luminance".to_owned(),json!({"fixedValue":light}));
    definition.insert("hasGravity".to_owned(),recovered.get("has_gravity").cloned().unwrap_or(json!(false)));
    definition.insert("isWaterloggable".to_owned(),recovered.get("waterloggable").cloned().unwrap_or(json!(false)));
    definition.insert("hasBlockItem".to_owned(),json!(true));
    definition.insert("maxStackSize".to_owned(),json!(64));
    definition.insert("rarity".to_owned(),json!("COMMON"));

    for key in ["renderType","customModelName","texture","textureTop","textureBottom","textureLeft","textureFront","textureRight","textureBack"] {
        if let Some(value)=model_info.get(key) {
            definition.insert(key.to_owned(),value.clone());
        }
    }
    // Cross/crop geometry is a pair of alpha-cutout planes, not an opaque
    // cube. Without these fields MCreator renders the texture background and
    // marks the block as an occluding full cube, hiding the block below it.
    let is_cross_model = model_info.get("renderType").and_then(Value::as_i64) == Some(12)
        || model_info.get("customModelName").and_then(Value::as_str) == Some("Cross model");
    if is_cross_model {
        definition.insert("hasTransparency".to_owned(), json!(true));
        definition.insert("transparencyType".to_owned(), json!("CUTOUT"));
        definition.insert("hasCustomOpacity".to_owned(), json!(true));
        definition.insert("lightOpacity".to_owned(), json!(0));
    }
    for (key,value) in texture_fields {
        definition.insert(key.clone(),json!(value));
    }
    if let Some(texture)=texture_fields.get("texture") {
        definition.insert("itemTexture".to_owned(),json!(texture));
        definition.insert("particleTexture".to_owned(),json!(texture));
    }

    if let Some(value) = recovered.get("light_opacity") {
        definition.insert("lightOpacity".to_owned(), value.clone());
    }
    if recovered.get("requires_correct_tool").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("requiresCorrectTool".to_owned(),json!(true));
    }
    if let Some(value) = recovered.get("destroy_tool") {
        definition.insert("destroyTool".to_owned(), value.clone());
    }
    if recovered.get("random_ticks").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("tickRandomly".to_owned(), json!(true));
    }
    if recovered.get("replaceable").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("isReplaceable".to_owned(), json!(true));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_PICKAXE") || source.source_text.contains("pickaxe") {
        definition.insert("destroyTool".to_owned(),json!("Pickaxe"));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_AXE") || source.source_text.contains("axe") {
        definition.insert("destroyTool".to_owned(),json!("Axe"));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_SHOVEL") || source.source_text.contains("shovel") {
        definition.insert("destroyTool".to_owned(),json!("Shovel"));
    }
    if source.source_text.contains("randomTicks") || source.source_text.contains("tickRandomly") {
        definition.insert("tickRandomly".to_owned(),json!(true));
    }
    if source.source_text.contains("replaceable") || source.source_text.contains("REPLACEABLE") {
        definition.insert("isReplaceable".to_owned(),json!(true));
    }
    if model_info.as_object().is_none_or(Map::is_empty) {
        warnings.push("No block model/blockstate JSON could be resolved; template render defaults were retained.".to_owned());
    }
    let has_static_drop = apply_block_drop_updates(&mut definition, &source.source_text, field_registry_map);
    if !has_static_drop && (source.source_text.contains("getDrops") || source.source_text.contains("getDrop")) {
        warnings.push("Custom block drop behavior was detected but could not be reduced to a static ItemStack; its loot behavior needs manual reconstruction.".to_owned());
    }

    let fv=template.get("_fv").and_then(Value::as_i64).unwrap_or(imported_fv).clamp(0,89);
    (json!({"_fv":fv,"_type":"block","definition":definition}),warnings)
}

/// Export registered Java block classes with blockstate/model JSON and texture resources.
pub fn export_blocks_to_workspace(
    source_roots:&[PathBuf],
    workspace_root:&Path,
    source_modid:&str,
    imported_fv:i64
)->Result<BlockWorkspaceExportReport>{
    let workspace_root=fs::canonicalize(workspace_root).unwrap_or_else(|_|workspace_root.to_path_buf());
    let workspace_file=workspace_file(&workspace_root)?;
    let bytes=fs::read(&workspace_file)?;
    let mut workspace:Value=serde_json::from_slice(&bytes)?;
    let target_modid=workspace.get("workspaceSettings").and_then(|v|v.get("modid")).and_then(Value::as_str)
        .filter(|s|!s.trim().is_empty()).unwrap_or("converted_mod").to_owned();
    let discovered: Vec<BlockSource> = discover_block_sources(source_roots)?
        .into_iter()
        .filter(|source| !is_plant_source(source))
        .collect();
    let template=definition_template(&workspace_root)?;
    let field_registry_map = crate::recipe_bridge::source_field_registered_names(source_roots, source_modid);
    let localization = crate::localization::LocalizationCatalog::load(source_roots, &field_registry_map);
    let creative_tabs = crate::localization::CreativeTabCatalog::load(source_roots);

    let mut report=BlockWorkspaceExportReport{
        workspace_file:workspace_file.clone(),discovered:discovered.len(),exported:0,skipped:0,records:Vec::new(),warnings:Vec::new()
    };
    let mut existing=HashSet::<String>::new();
    let mut used=HashSet::<String>::new();
    for item in workspace.get("mod_elements").and_then(Value::as_array).into_iter().flatten(){
        if item.get("type").and_then(Value::as_str)==Some("block"){
            existing.insert(item.get("registry_name").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase());
        }
        if let Some(name)=item.get("name").and_then(Value::as_str){used.insert(name.to_ascii_lowercase());}
    }

    let texture_root=workspace_root.join("src/main/resources/assets").join(&target_modid).join("textures");
    let output_elements=workspace_root.join("elements");
    fs::create_dir_all(&texture_root)?;
    fs::create_dir_all(&output_elements)?;

    for source in discovered{
        let registry=source.registry_name.to_ascii_lowercase();
        if existing.contains(&registry){report.skipped+=1;continue;}
        let copied=crate::block_model_bridge::copy_source_block_model_resources(source_roots,source_modid,&target_modid,&registry,&workspace_root)?;
        let info=crate::block_model_bridge::mcreator_block_model_info(source_roots,source_modid,&registry);
        let model_path=info.get("modelPath").and_then(Value::as_str).map(Path::new);
        let mut textures=BTreeMap::<String,String>::new();
        for key in ["texture","textureTop","textureBottom","textureLeft","textureFront","textureRight","textureBack"]{
            let raw=info.get(key).and_then(Value::as_str).unwrap_or("");
            if raw.is_empty(){continue;}
            let resolved=crate::block_model_bridge::copy_model_ref_texture_to_workspace(
                model_path,raw,&texture_root,"block",&registry
            )?;
            if !resolved.starts_with("minecraft:") {
                let target=texture_root.join("block").join(format!("{resolved}.png"));
                if !target.is_file() {
                    fs::create_dir_all(target.parent().unwrap())?;
                    fs::write(&target,placeholder_png())?;
                    report.warnings.push(format!("Model texture '{}' for {} could not be copied; generated placeholder '{}'.",raw,registry,target.file_name().unwrap_or_default().to_string_lossy()));
                }
            }
            textures.insert(key.to_owned(),resolved);
        }

        if !textures.contains_key("texture") {
            let raw_stem=registry.clone();
            let target=texture_root.join("block").join(format!("{raw_stem}.png"));
            if !target.exists(){fs::write(&target,placeholder_png())?;}
            textures.insert("texture".to_owned(),raw_stem.clone());
            report.warnings.push(format!("No usable block texture resolved for {}; generated placeholder icon.",registry));
        }

        let name_base=source.class_name.strip_prefix("Block").unwrap_or(&source.class_name);
        let mut element_name=pascal(name_base);
        if element_name.is_empty(){element_name=pascal(&registry);}
        let base=element_name.clone();
        let mut suffix=2;
        while !used.insert(element_name.to_ascii_lowercase()){
            element_name=format!("{base}{suffix}");
            suffix+=1;
        }

        let (mut element,mut warnings)=build_block_element(&template,&source,&info,&textures,imported_fv,&field_registry_map);
        let display = localization.translated_name(&registry, &block_display(&registry));
        if let Some(definition) = element.get_mut("definition").and_then(Value::as_object_mut) {
            apply_block_sound_bindings(definition, &source.source_text, &source.registry_name, &workspace);
            if definition.contains_key("name") {
                definition.insert("name".to_owned(), json!(display));
            }
            if let Some(tab) = creative_tabs.resolve(&source.class_name, &source.source_text) {
                definition.insert("creativeTabs".to_owned(), json!([tab]));
            }
            let information = localization.item_information(&source.source_text, &registry);
            if !information.is_empty() && definition.contains_key("specialInformation") {
                definition.insert("specialInformation".to_owned(), json!({"fixedValue": information}));
            }
        }
        if source.source_text.trim().is_empty() {
            warnings.push("Block class and registry ID were recovered from compiled bytecode only; source-defined state properties, hardness, drops, and special behavior may need manual reconstruction.".to_owned());
        }
        let element_path=output_elements.join(format!("{element_name}.mod.json"));
        fs::write(&element_path,format!("{}\n",serde_json::to_string_pretty(&element)?))
            .with_context(||format!("Writing block element {}",element_path.display()))?;
        let mut metadata=BTreeSet::<String>::new();
        for path in &copied{
            metadata.insert(path.strip_prefix(&workspace_root).unwrap_or(path).to_string_lossy().replace('\\',"/"));
        }
        for value in textures.values(){
            if value.starts_with("minecraft:"){continue;}
            let path=texture_root.join("block").join(format!("{value}.png"));
            if path.is_file(){
                metadata.insert(path.strip_prefix(&workspace_root).unwrap_or(&path).to_string_lossy().replace('\\',"/"));
                let sidecar=PathBuf::from(format!("{}.mcmeta",path.display()));
                if sidecar.is_file(){
                    metadata.insert(sidecar.strip_prefix(&workspace_root).unwrap_or(&sidecar).to_string_lossy().replace('\\',"/"));
                }
            }
        }
        let descriptor=json!({
            "name":element_name,"type":"block","compiles":true,"locked_code":false,
            "registry_name":registry,
            "metadata":{"files":metadata.iter().cloned().collect::<Vec<_>>()},
            "path":format!("~/{}/Blocks",source_modid.replace('-',"_")),
            "mojmodelbridge_generated":true,
            "mojmodelbridge_source_modid":source_modid,
            "mojmodelbridge_source_class":source.class_name,
            "mojmodelbridge_source_path":source.source_path
        });
        workspace["mod_elements"].as_array_mut().expect("workspace mod_elements array").push(descriptor);
        if !workspace.get("language_map").is_some_and(Value::is_object){workspace["language_map"]=json!({});}
        if !workspace["language_map"].get("en_us").is_some_and(Value::is_object){workspace["language_map"]["en_us"]=json!({});}
        let language=workspace["language_map"]["en_us"].as_object_mut().unwrap();
        language.insert(format!("block.{target_modid}.{registry}"),json!(display));
        language.insert(format!("block.{target_modid}.{registry}.name"),json!(display));
        language.insert(format!("block.{target_modid}.{element_name}"),json!(display));
        language.insert(format!("block.{target_modid}.{element_name}.name"),json!(display));

        report.exported+=1;
        report.warnings.extend(warnings.clone());
        report.records.push(BlockExportRecord{
            class_name:source.class_name,element_name,registry_name:registry,
            render_type:info.get("renderType").and_then(Value::as_i64).unwrap_or(0),
            textures,source_resources:metadata.into_iter().collect(),warnings
        });
        existing.insert(source.registry_name.to_ascii_lowercase());
    }

    fs::write(&workspace_file,format!("{}\n",serde_json::to_string_pretty(&workspace)?))
        .with_context(||format!("Writing workspace descriptor {}",workspace_file.display()))?;
    Ok(report)
}

#[cfg(test)]
mod tests{
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn discovers_legacy_and_modern_registered_block_classes(){
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("Registry.java"),r#"
            public class Registry {
                public static Block DEMO = new DemoBlock();
                public static void register(){ GameRegistry.registerBlock(DEMO,"demo_block"); }
            }
            class DemoBlock extends Block { }
            class ModernBlock extends Block { }
            class ModernRegistry {
                static final RegistryObject<Block> MODERN = BLOCKS.register("modern",()->new ModernBlock());
            }
        "#).unwrap();
        let found=discover_block_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),2);
        assert!(found.iter().any(|b|b.class_name=="DemoBlock"&&b.registry_name=="demo_block"));
        assert!(found.iter().any(|b|b.class_name=="ModernBlock"&&b.registry_name=="modern"));
    }

    #[test]
    fn isolates_properties_for_multiple_block_classes_in_one_source_file() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Registry.java"), r#"
            class Registry {
                static Block STONE = new StoneBlock();
                static Block RUBY = new RubyBlock();
                static void register() {
                    GameRegistry.registerBlock(STONE, "stone");
                    GameRegistry.registerBlock(RUBY, "ruby");
                }
            }
            class StoneBlock extends Block {
                StoneBlock() { setHarvestLevel("pickaxe", 1); }
            }
            class RubyBaseBlock extends Block {
                RubyBaseBlock() { setHardness(4.0F); }
            }
            class RubyBlock extends RubyBaseBlock {
                RubyBlock() { setHarvestLevel("pickaxe", 2); }
            }
        "#).unwrap();

        let found = discover_block_sources(&[temp.path().to_path_buf()]).unwrap();
        let stone = found.iter().find(|block| block.registry_name == "stone").unwrap();
        let ruby = found.iter().find(|block| block.registry_name == "ruby").unwrap();

        assert!(!stone.source_text.contains("class RubyBlock"));
        assert!(!ruby.source_text.contains("class StoneBlock"));
        let stone_properties = source_block_properties(stone);
        let ruby_properties = source_block_properties(ruby);
        assert_eq!(stone_properties["harvest_level"], 1);
        assert_eq!(ruby_properties["harvest_level"], 2);
        assert_eq!(ruby_properties["hardness"], 4.0);
    }

    #[test]
    fn recognizes_intermediate_block_bases_and_inline_legacy_registrations() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Registry.java"), r#"
            class Registry {
                static void register() {
                    GameRegistry.registerBlock(new RubyOre(), "ruby_ore");
                    GameRegistry.registerBlock(BlockGem.class, "block_gem");
                }
            }
            class BlockOre extends Block { }
            class RubyOre extends BlockOre { }
            class BlockGem extends Block { }
        "#).unwrap();

        let found = discover_block_sources(&[temp.path().to_path_buf()]).unwrap();
        assert_eq!(found.len(), 2);
        assert!(found.iter().any(|block| block.class_name == "RubyOre" && block.registry_name == "ruby_ore"));
        assert!(found.iter().any(|block| block.class_name == "BlockGem" && block.registry_name == "block_gem"));
    }

    #[test]
    fn plant_like_subclasses_are_not_emitted_as_regular_blocks() {
        let plant = BlockSource {
            class_name: "RubyFlower".to_owned(),
            superclass: "BlockFlower".to_owned(),
            registry_name: "ruby_flower".to_owned(),
            source_path: "RubyFlower.java".to_owned(),
            source_text: String::new(),
        };
        let ordinary = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: String::new(),
        };
        assert!(is_plant_source(&plant));
        assert!(!is_plant_source(&ordinary));
    }

    #[test]
    fn excludes_plant_subclasses_from_block_elements() {
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("Registry.java"),r#"
            public class Registry {
                public static Block FLOWER = new RubyFlower();
                public static void register() {
                    GameRegistry.registerBlock(FLOWER, "ruby_flower");
                }
            }
            class RubyFlower extends BlockFlower { }
        "#).unwrap();
        let found=discover_block_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),1);
        assert!(is_plant_source(&found[0]));
    }

    #[test]
    fn exposes_source_block_properties_as_editable_metadata() {
        let source = BlockSource {
            class_name: "GlowStoneBlock".to_owned(),
            superclass: "FallingBlock".to_owned(),
            registry_name: "glow_stone".to_owned(),
            source_path: "GlowStoneBlock.java".to_owned(),
            source_text: r#"
                new BlockBehaviour.Properties()
                    .strength(3.5F, 12.0F)
                    .lightLevel(() -> 11)
                    .requiresCorrectToolForDrops()
                    .randomTicks()
                    .sound(SoundType.METAL);
                setLightOpacity(4);
                BlockTags.MINEABLE_WITH_PICKAXE;
                waterlogged = true;
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["hardness"], 3.5);
        assert_eq!(properties["resistance"], 12.0);
        assert_eq!(properties["light_level"], 11.0);
        assert_eq!(properties["has_gravity"], true);
        assert_eq!(properties["requires_correct_tool"], true);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["step_sound"], "METAL");
        assert_eq!(properties["light_opacity"], 4);
        assert_eq!(properties["destroy_tool"], "Pickaxe");
    }


    #[test]
    fn mcreator_block_export_uses_normalized_legacy_light_emission() {
        let source = BlockSource {
            class_name: "LegacyGlowBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_glow".to_owned(),
            source_path: "LegacyGlowBlock.java".to_owned(),
            source_text: "setLightLevel(0.8F); setBlockUnbreakable();".to_owned(),
        };
        let template: Value = serde_json::from_str(
            include_str!("../assets/mcreator_templates/BlockSchema.mod.json")
        ).unwrap();
        let (element, _) = build_block_element(
            &template,
            &source,
            &json!({}),
            &BTreeMap::new(),
            89,
            &BTreeMap::new(),
        );
        assert_eq!(element["definition"]["luminance"]["fixedValue"], 12.0);
        assert_eq!(element["definition"]["hardness"], 0.0);
    }

    #[test]
    fn recovers_extended_neoforge_block_behaviour_properties() {
        let source = BlockSource {
            class_name: "SpecialBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "special_block".to_owned(),
            source_path: "SpecialBlock.java".to_owned(),
            source_text: r#"
                BlockBehaviour.Properties.of()
                    .destroyTime(4.0F)
                    .explosionResistance(18.0F)
                    .friction(0.91F)
                    .speedFactor(0.7F)
                    .jumpFactor(1.2F)
                    .lightLevel(state -> 13)
                    .noCollission()
                    .noOcclusion()
                    .ignitedByLava()
                    .replaceable()
                    .forceSolidOff()
                    .noTerrainParticles()
                    .mapColor(DyeColor.ORANGE)
                    .pushReaction(PushReaction.DESTROY)
                    .instrument(NoteBlockInstrument.BELL)
                    .offsetType(BlockBehaviour.OffsetType.XYZ)
                    .emissiveRendering((state, level, pos) -> true)
                    .isSuffocating((state, level, pos) -> false)
                    .isViewBlocking((state, level, pos) -> false)
                    .isRedstoneConductor((state, level, pos) -> true)
                    .hasPostProcess((state, level, pos) -> true);
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["hardness"], 4.0);
        assert_eq!(properties["resistance"], 18.0);
        assert_eq!(properties["friction"], 0.91);
        assert_eq!(properties["speed_factor"], 0.7);
        assert_eq!(properties["jump_factor"], 1.2);
        assert_eq!(properties["light_level"], 13.0);
        assert_eq!(properties["no_collision"], true);
        assert_eq!(properties["no_occlusion"], true);
        assert_eq!(properties["ignited_by_lava"], true);
        assert_eq!(properties["replaceable"], true);
        assert_eq!(properties["force_solid_off"], true);
        assert_eq!(properties["no_terrain_particles"], true);
        assert_eq!(properties["map_color"], "DyeColor.ORANGE");
        assert_eq!(properties["push_reaction"], "DESTROY");
        assert_eq!(properties["instrument"], "BELL");
        assert_eq!(properties["offset_type"], "XYZ");
        assert_eq!(properties["emissive_rendering"], true);
        assert_eq!(properties["is_suffocating"], false);
        assert_eq!(properties["is_view_blocking"], false);
        assert_eq!(properties["is_redstone_conductor"], true);
        assert_eq!(properties["has_post_process"], true);
    }

    #[test]
    fn recovers_dynamic_shape_liquid_and_loot_table_flags() {
        let source = BlockSource {
            class_name: "SpecialShapeBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "special_shape".to_owned(),
            source_path: "SpecialShapeBlock.java".to_owned(),
            source_text: r#"
                BlockBehaviour.Properties.of()
                    .dynamicShape()
                    .liquid()
                    .noLootTable()
                    .isValidSpawn((state, level, pos, entityType) -> false);
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["dynamic_shape"], true);
        assert_eq!(properties["liquid"], true);
        assert_eq!(properties["no_loot_table"], true);
        assert_eq!(properties["is_valid_spawn"], false);
    }

    #[test]
    fn converts_common_legacy_block_constructor_properties() {
        let source = BlockSource {
            class_name: "LegacyBedrock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_bedrock".to_owned(),
            source_path: "LegacyBedrock.java".to_owned(),
            source_text: "setBlockUnbreakable(); setTickRandomly(true); setLightLevel(0.8F);".to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["unbreakable"], true);
        assert_eq!(properties["hardness"], -1.0);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["light_level"], 12.0);

        let disabled = BlockSource {
            class_name: "NoRandomTicks".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "no_random_ticks".to_owned(),
            source_path: "NoRandomTicks.java".to_owned(),
            source_text: "setTickRandomly(false);".to_owned(),
        };
        assert_eq!(source_block_properties(&disabled)["random_ticks"], false);

        let half_light = BlockSource {
            class_name: "HalfLightBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "half_light".to_owned(),
            source_path: "HalfLightBlock.java".to_owned(),
            source_text: "setLightLevel(0.5F);".to_owned(),
        };
        assert_eq!(source_block_properties(&half_light)["light_level"], 7.0);

        let legacy_wood_sound = BlockSource {
            class_name: "WoodSoundBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "wood_sound".to_owned(),
            source_path: "WoodSoundBlock.java".to_owned(),
            source_text: "setStepSound(Block.soundTypeWood);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_wood_sound)["step_sound"], "WOOD");

        let legacy_gravel_sound = BlockSource {
            class_name: "GravelSoundBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "gravel_sound".to_owned(),
            source_path: "GravelSoundBlock.java".to_owned(),
            source_text: "setStepSound(Block.soundTypeGravel);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_gravel_sound)["step_sound"], "GRAVEL");

        let slippery_ice = BlockSource {
            class_name: "SlipperyIce".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "slippery_ice".to_owned(),
            source_path: "SlipperyIce.java".to_owned(),
            source_text: "this.slipperiness = 0.98F;".to_owned(),
        };
        assert_eq!(source_block_properties(&slippery_ice)["friction"], 0.98);

        let legacy_resistance = BlockSource {
            class_name: "BlastResistantBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "blast_resistant".to_owned(),
            source_path: "BlastResistantBlock.java".to_owned(),
            source_text: "setResistance(5.0F);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_resistance)["resistance"], 15.0);

        let constant_method_ice = BlockSource {
            class_name: "ConstantMethodIce".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "constant_method_ice".to_owned(),
            source_path: "ConstantMethodIce.java".to_owned(),
            source_text: "public float getSlipperiness(IBlockState state, IBlockAccess world, BlockPos pos) { return 0.98F; }".to_owned(),
        };
        assert_eq!(source_block_properties(&constant_method_ice)["friction"], 0.98);
    }

    #[test]
    fn recovers_legacy_get_item_dropped_and_quantity_dropped_overrides() {
        let vanilla = BlockSource {
            class_name: "LegacyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_ore".to_owned(),
            source_path: "LegacyOre.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return Item.getItemFromBlock(Blocks.DIAMOND_BLOCK); } public int quantityDropped(Random random) { return 3; }".to_owned(),
        };
        let properties = source_block_properties_with_registry_map(&vanilla, &BTreeMap::new());
        assert_eq!(properties["custom_drop"], "Items.DIAMOND_BLOCK");
        assert_eq!(properties["drop_amount"], 3);

        let custom = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return ModItems.RUBY; }".to_owned(),
        };
        let fields = BTreeMap::from([(
            "RUBY".to_owned(),
            BTreeSet::from(["ruby".to_owned()]),
        )]);
        let properties = source_block_properties_with_registry_map(&custom, &fields);
        assert_eq!(properties["custom_drop"], "Items.RUBY");
        assert_eq!(properties["drop_amount"], 1);

        let none = BlockSource {
            class_name: "NoDrop".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "no_drop".to_owned(),
            source_path: "NoDrop.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return Items.AIR; }".to_owned(),
        };
        let properties = source_block_properties_with_registry_map(&none, &BTreeMap::new());
        assert_eq!(properties["custom_drop"], "");
        assert_eq!(properties["drop_amount"], 0);
    }

    #[test]
    fn infers_block_properties_and_model_textures_into_template(){
        let source=BlockSource{
            class_name:"DemoBlock".to_owned(),superclass:"Block".to_owned(),registry_name:"demo_block".to_owned(),
            source_path:"DemoBlock.java".to_owned(),
            source_text:"new BlockBehaviour.Properties().strength(2.5F, 6.0F).lightLevel(() -> 12).requiresCorrectToolForDrops();".to_owned()
        };
        let template:Value=serde_json::from_str(include_str!("../assets/mcreator_templates/BlockSchema.mod.json")).unwrap();
        let info=json!({"renderType":11,"customModelName":"Single texture","texture":"demo_block","modelPath":"block.json"});
        let textures=BTreeMap::from([("texture".to_owned(),"demo_block".to_owned())]);
        let (element,warnings)=build_block_element(&template,&source,&info,&textures,89,&BTreeMap::new());
        assert!(warnings.is_empty());
        assert_eq!(element["_type"],"block");
        assert_eq!(element["definition"]["hardness"],2.5);
        assert_eq!(element["definition"]["resistance"],6.0);
        assert_eq!(element["definition"]["luminance"]["fixedValue"],12.0);
        assert_eq!(element["definition"]["renderType"],11);
        assert_eq!(element["definition"]["texture"],"demo_block");
        assert_eq!(element["definition"]["requiresCorrectTool"],true);

        let cross_info=json!({
            "renderType":12,
            "customModelName":"Cross model",
            "texture":"demo_cross_plant"
        });
        let (cross_element,cross_warnings)=build_block_element(
            &template,&source,&cross_info,&textures,89,&BTreeMap::new()
        );
        assert!(cross_warnings.is_empty());
        assert_eq!(cross_element["definition"]["hasTransparency"],true);
        assert_eq!(cross_element["definition"]["transparencyType"],"CUTOUT");
        assert_eq!(cross_element["definition"]["hasCustomOpacity"],true);
        assert_eq!(cross_element["definition"]["lightOpacity"],0);

        let normal_info=json!({
            "renderType":11,
            "customModelName":"Single texture",
            "texture":"demo_block"
        });
        let (normal_element,_) = build_block_element(
            &template,&source,&normal_info,&textures,89,&BTreeMap::new()
        );
        assert_eq!(normal_element["definition"]["hasTransparency"],false);
        assert_eq!(normal_element["definition"]["transparencyType"],"SOLID");
    }

    #[test]
    fn infers_block_sound_event_and_normalizes_explicit_sound_types() {
        let workspace = json!({
            "sound_elements": [
                {"name": "ambient_wind"},
                {"name": "ruby_ore_step"},
                {"name": "stone_break"}
            ]
        });
        let mut definition = Map::new();
        for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
            definition.insert(key.to_owned(), json!("CUSTOM:old"));
        }
        apply_block_sound_bindings(
            &mut definition,
            "Ruby ore block walking",
            "ruby_ore",
            &workspace,
        );
        assert_eq!(definition["soundOnStep"], "ruby_ore_step");
        assert_eq!(definition["isCustomSoundType"], false);
        for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
            assert_eq!(definition[key], "");
        }

        apply_block_sound_bindings(
            &mut definition,
            ".sound(SoundType.CLOTH)",
            "ruby_ore",
            &workspace,
        );
        assert_eq!(definition["soundOnStep"], "WOOL");
    }

    #[test]
    fn maps_legacy_and_modern_block_sound_types_to_mcreator_values() {
        for (source, expected) in [
            ("SoundType.CLOTH", "WOOL"),
            ("SoundType.SLIME_BLOCK", "SLIME"),
            ("SoundType.BAMBOO_SAPLING", "BAMBOO"),
            ("SoundType.FLOWERING_AZALEA", "PLANT"),
            ("SoundType.ROOTED_DIRT", "GROUND"),
            ("SoundType.WET_GRASS", "GRASS"),
            ("SoundType.POWDER_SNOW", "POWDER_SNOW"),
        ] {
            assert_eq!(block_sound_type(source), Some(expected), "{source}");
        }
        assert_eq!(block_sound_type("woodSoundType"), Some("WOOD"));
        assert_eq!(block_sound_type("SoundType.UNKNOWN"), Some("STONE"));
        assert_eq!(block_sound_type("no sound configured"), None);
    }

    #[test]
    fn recovers_static_custom_block_drops_and_explicit_empty_drops() {
        let item_source = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "return new ItemStack(RUBY, 3);".to_owned(),
        };
        let registry = BTreeMap::from([(
            "RUBY".to_owned(),
            BTreeSet::from(["ruby_gem".to_owned()]),
        )]);
        let template: Value = serde_json::from_str(include_str!(
            "../assets/mcreator_templates/BlockSchema.mod.json"
        )).unwrap();
        let (element, warnings) = build_block_element(
            &template,
            &item_source,
            &json!({"renderType": 11, "customModelName": "Single texture", "texture": "ruby_ore"}),
            &BTreeMap::new(),
            89,
            &registry,
        );
        assert!(warnings.is_empty());
        assert_eq!(element["definition"]["customDrop"], "Items.RUBY_GEM");
        assert_eq!(element["definition"]["dropAmount"], 3);
        assert_eq!(element["definition"]["useLootTableForDrops"], false);

        let empty_source = BlockSource {
            source_text: "return Collections.emptyList();".to_owned(),
            ..item_source
        };
        let (empty, warnings) = build_block_element(
            &template,
            &empty_source,
            &json!({"renderType": 11, "customModelName": "Single texture", "texture": "ruby_ore"}),
            &BTreeMap::new(),
            89,
            &BTreeMap::new(),
        );
        assert!(warnings.is_empty());
        assert_eq!(empty["definition"]["customDrop"], "");
        assert_eq!(empty["definition"]["dropAmount"], 0);
        assert_eq!(empty["definition"]["useLootTableForDrops"], false);
    }

    #[test]
    fn exports_registered_block_with_blockstate_model_texture_and_manifest(){
        let temp=tempdir().unwrap();
        let source=temp.path().join("source");
        let workspace=temp.path().join("workspace");
        let assets=source.join("assets/demo");
        for directory in [
            assets.join("blockstates"),assets.join("models/block"),assets.join("textures/block")
        ]{fs::create_dir_all(&directory).unwrap();}
        fs::write(source.join("Registry.java"),r#"
            public class Registry {
                public static Block DEMO = new DemoBlock();
                public static void register(){ GameRegistry.registerBlock(DEMO,"demo_block"); }
            }
            class DemoBlock extends Block { }
        "#).unwrap();
        fs::write(assets.join("blockstates/demo_block.json"),br#"{"variants":{"":{"model":"demo:block/demo_block"}}}"#).unwrap();
        fs::write(assets.join("models/block/demo_block.json"),br#"{"parent":"minecraft:block/cube_all","textures":{"all":"demo:block/demo_block"}}"#).unwrap();
        fs::write(assets.join("textures/block/demo_block.png"),b"png").unwrap();
        fs::create_dir_all(&workspace).unwrap();
        fs::write(workspace.join("test.mcreator"),serde_json::to_vec(&json!({
            "mcreatorVersion":202600,"workspaceSettings":{"modid":"converted"},"mod_elements":[]
        })).unwrap()).unwrap();

        let report=export_blocks_to_workspace(&[source],&workspace,"demo",89).unwrap();
        assert_eq!(report.discovered,1);
        assert_eq!(report.exported,1);
        let element:Value=serde_json::from_slice(&fs::read(workspace.join("elements/DemoBlock.mod.json")).unwrap()).unwrap();
        assert_eq!(element["_type"],"block");
        assert_eq!(element["definition"]["renderType"],11);
        assert_eq!(element["definition"]["texture"],"demo_block");
        assert!(workspace.join("src/main/resources/assets/converted/blockstates/demo_block.json").is_file());
        assert!(workspace.join("src/main/resources/assets/converted/models/block/demo_block.json").is_file());
        assert!(workspace.join("src/main/resources/assets/converted/textures/block/demo_block.png").is_file());
    }
}
).next().unwrap_or(&owner);
                last = Some(CompiledBlockValue::Enum(format!("{owner}.{field}")));
            }
        } else if matches!(instruction.opcode, 0xac..=0xb0) {
            if let Some(value) = last.take() { returns.push(value); }
        }
    }
    let first = returns.first()?.clone();
    returns.iter().all(|value| *value == first).then_some(first)
}

fn compiled_block_property_values(
    index: &CompiledRegistryIndex,
    class_name: &str,
) -> Map<String, Value> {
    let mut properties = Map::new();
    let mut active = BTreeSet::new();
    let Some(class) = compiled_block_class_for_name(index, class_name) else { return properties };
    let constructors: Vec<_> = class.methods.iter()
        .filter(|method| method.name == "<init>")
        .collect();
    let mut ordered = constructors.clone();
    ordered.sort_by_key(|method| !method.descriptor.starts_with("()"));
    if ordered.is_empty() { return properties; }
    for method in ordered {
        compiled_block_run_constructor(
            index, class, method, &[], &mut properties, &mut active, 0
        );
    }

    // Slipperiness is commonly overridden as a getter instead of assigned in
    // the constructor in 1.7.10–1.12.2 blocks.
    for method in class.methods.iter().filter(|method| {
        matches!(method.name.as_str(), "getSlipperiness" | "func_149712_f")
    }) {
        if let Some(value) = compiled_block_return_constant(class, method) {
            compiled_block_record_property(&mut properties, "friction", Some(&value));
        }
    }
    properties
}

fn compiled_block_number_text(value: &Value) -> Option<String> {
    let number = value.as_f64()?;
    if !number.is_finite() { return None; }
    if (number.fract()).abs() < f64::EPSILON {
        Some(format!("{number:.0}"))
    } else {
        Some(format!("{number}"))
    }
}

fn compiled_block_property_source(index: &CompiledRegistryIndex, class_name: &str) -> String {
    let properties = compiled_block_property_values(index, class_name);
    if properties.is_empty() { return String::new(); }
    let mut output = String::from("\n/* Recovered from compiled block constructor bytecode. */\n");

    let hardness = properties.get("hardness").and_then(compiled_block_number_text);
    let resistance = properties.get("resistance").and_then(compiled_block_number_text);
    match (hardness, resistance) {
        (Some(hardness), Some(resistance)) => output.push_str(&format!(".strength({hardness}F, {resistance}F);\n")),
        (Some(hardness), None) => output.push_str(&format!(".destroyTime({hardness}F);\n")),
        (None, Some(resistance)) => output.push_str(&format!(".explosionResistance({resistance}F);\n")),
        _ => {}
    }
    for (key, method) in [
        ("light_level", "lightLevel"),
        ("friction", "friction"),
        ("speed_factor", "speedFactor"),
        ("jump_factor", "jumpFactor"),
    ] {
        if let Some(value) = properties.get(key).and_then(compiled_block_number_text) {
            output.push_str(&format!(".{method}(() -> {value});\n"));
        }
    }
    for (key, method) in [
        ("light_opacity", "setLightOpacity"),
        ("harvest_level", "harvestLevel"),
    ] {
        if let Some(value) = properties.get(key).and_then(Value::as_i64) {
            output.push_str(&format!("{method}({value});\n"));
        }
    }
    for (key, method) in [
        ("requires_correct_tool", "requiresCorrectToolForDrops"),
        ("random_ticks", "randomTicks"),
        ("no_collision", "noCollission"),
        ("no_occlusion", "noOcclusion"),
        ("ignited_by_lava", "ignitedByLava"),
        ("replaceable", "replaceable"),
        ("is_air", "air"),
        ("force_solid_on", "forceSolidOn"),
        ("force_solid_off", "forceSolidOff"),
        ("no_terrain_particles", "noTerrainParticles"),
        ("dynamic_shape", "dynamicShape"),
        ("liquid", "liquid"),
        ("no_loot_table", "noLootTable"),
    ] {
        if properties.get(key).and_then(Value::as_bool).unwrap_or(false) {
            output.push_str(&format!(".{method}();\n"));
        }
    }
    for (key, method) in [
        ("map_color", "mapColor"),
        ("push_reaction", "pushReaction"),
        ("instrument", "instrument"),
        ("offset_type", "offsetType"),
        ("step_sound", "sound"),
    ] {
        if let Some(value) = properties.get(key).and_then(Value::as_str) {
            let value = if key == "step_sound" && !value.contains('.') {
                format!("SoundType.{value}")
            } else {
                value.to_owned()
            };
            output.push_str(&format!(".{method}({value});\n"));
        }
    }
    for (key, method, parameters) in [
        ("emissive_rendering", "emissiveRendering", "state, level, pos"),
        ("is_suffocating", "isSuffocating", "state, level, pos"),
        ("is_view_blocking", "isViewBlocking", "state, level, pos"),
        ("is_redstone_conductor", "isRedstoneConductor", "state, level, pos"),
        ("has_post_process", "hasPostProcess", "state, level, pos"),
        ("is_valid_spawn", "isValidSpawn", "state, level, pos, entityType"),
    ] {
        if let Some(value) = properties.get(key).and_then(Value::as_bool) {
            output.push_str(&format!(".{method}(({parameters}) -> {value});\n"));
        }
    }
    if properties.get("unbreakable").and_then(Value::as_bool).unwrap_or(false) {
        output.push_str("setBlockUnbreakable();\n");
    }
    if let Some(tool) = properties.get("destroy_tool").and_then(Value::as_str) {
        output.push_str(&format!("/* {tool} */\n"));
    }
    output
}

/// Discover registered Java Block subclasses from legacy GameRegistry and modern BLOCKS.register calls.
pub fn discover_block_sources(source_roots: &[PathBuf]) -> Result<Vec<BlockSource>> {
    let files = files_java(source_roots);
    let mut texts = Vec::<String>::new();
    let mut class_texts = BTreeMap::<String, String>::new();
    let mut class_paths = BTreeMap::<String, PathBuf>::new();
    let mut parents = BTreeMap::<String, String>::new();
    let mut field_classes = BTreeMap::<String, String>::new();

    for path in &files {
        let Ok(bytes) = fs::read(path) else { continue };
        let text = strip_comments(&String::from_utf8_lossy(&bytes));
        for (class, parent, class_source) in class_headers(&text) {
            class_texts.entry(class.clone()).or_insert(class_source);
            class_paths.entry(class.clone()).or_insert_with(|| path.clone());
            parents.insert(class, parent);
        }
        for (field, class) in constructor_assignments(&text) {
            field_classes.insert(field, class);
        }
        texts.push(text);
    }

    let combined = texts.join("\n");
    let compiled = crate::compiled_registry::scan_compiled_registrations(source_roots)?;
    for (class, info) in &compiled.classes {
        class_paths.entry(class.clone()).or_insert_with(|| info.path.clone());
        parents.entry(class.clone()).or_insert_with(|| info.superclass.clone());
    }
    let field_ids = field_registry_map(&combined);
    let mut class_ids = BTreeMap::<String, BTreeSet<String>>::new();

    for (field, class) in &field_classes {
        if let Some(registry) = field_ids.get(field) {
            class_ids.entry(class.clone()).or_default().insert(registry.clone());
        }
    }
    for (class, registry) in legacy_block_registrations(&combined, &field_classes) {
        class_ids.entry(class).or_default().insert(registry);
    }
    for (class, registry) in modern_block_registrations(&combined) {
        class_ids.entry(class).or_default().insert(registry);
    }
    for (class, registries) in &compiled.registries {
        class_ids.entry(class.clone()).or_default().extend(registries.iter().cloned());
    }

    let mut output = Vec::new();
    for (class, registries) in class_ids {
        let Some(superclass) = parents.get(&class) else { continue };
        if !is_block_class(superclass, &parents, 0) { continue; }
        let mut source_text = class_texts.get(&class).cloned().unwrap_or_default();
        // Include only this block's source and its custom ancestor chain. This
        // preserves inherited constructor settings without leaking sibling blocks.
        let mut parent_name = simple_name(superclass);
        let mut visited_parents = HashSet::<String>::new();
        for _ in 0..12 {
            if parent_name.is_empty() || !visited_parents.insert(parent_name.clone()) {
                break;
            }
            if let Some(parent_source) = class_texts.get(&parent_name)
                .filter(|text| !text.trim().is_empty())
            {
                source_text.push('\n');
                source_text.push_str(parent_source);
            }
            let Some(next) = parents.get(&parent_name) else { break };
            parent_name = simple_name(next);
        }
        let Some(source_path) = class_paths.get(&class) else { continue };
        for registry in registries {
            let source = BlockSource {
                class_name:class.clone(),
                superclass:superclass.clone(),
                registry_name:registry,
                source_path:source_path.to_string_lossy().replace('\\', "/"),
                source_text:source_text.clone(),
            };
            output.push(source);
        }
    }
    output.sort_by(|a,b| a.registry_name.cmp(&b.registry_name).then(a.class_name.cmp(&b.class_name)));
    Ok(output)
}

fn definition_template(root: &Path) -> Result<Value> {
    let elements = root.join("elements");
    if elements.is_dir() {
        let mut candidates: Vec<PathBuf> = fs::read_dir(elements)?.filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("json"))
            .collect();
        candidates.sort();
        for path in candidates {
            let Ok(bytes) = fs::read(&path) else { continue };
            let Ok(value) = serde_json::from_slice::<Value>(&bytes) else { continue };
            if value.get("_type").and_then(Value::as_str) == Some("block")
                && value.get("definition").is_some_and(Value::is_object) {
                return Ok(value);
            }
        }
    }
    serde_json::from_str(include_str!("../assets/mcreator_templates/BlockSchema.mod.json"))
        .context("Parsing embedded MCreator block schema")
}

fn workspace_file(root: &Path) -> Result<PathBuf> {
    let mut candidates = Vec::<(i64,usize,PathBuf)>::new();
    for entry in fs::read_dir(root)? {
        let path=entry?.path();
        if path.extension().and_then(|value|value.to_str()) != Some("mcreator") { continue; }
        let Ok(bytes)=fs::read(&path) else {continue};
        let Ok(value)=serde_json::from_slice::<Value>(&bytes) else {continue};
        if !value.get("workspaceSettings").is_some_and(Value::is_object)
            || !value.get("mod_elements").is_some_and(Value::is_array) { continue; }
        candidates.push((
            value.get("mcreatorVersion").and_then(Value::as_i64).unwrap_or(0),
            value.get("mod_elements").and_then(Value::as_array).map(Vec::len).unwrap_or(0),
            path
        ));
    }
    candidates.sort_by_key(|(version,count,path)|(*version,*count,path.to_string_lossy().to_ascii_lowercase()));
    candidates.pop().map(|(_,_,path)|path)
        .ok_or_else(||anyhow::anyhow!("No valid .mcreator workspace file in {}",root.display()))
}

fn number_after(source: &str, patterns: &[&str]) -> Option<f64> {
    for pattern in patterns {
        let regex=crate::regex_cache::cached_regex(pattern).ok()?;
        if let Some(capture)=regex.captures(source) {
            if let Some(value)=capture.get(1).and_then(|m|m.as_str().parse::<f64>().ok()) {
                if value.is_finite() {return Some(value);}
            }
        }
    }
    None
}


fn builder_method_present(source: &str, method: &str) -> bool {
    let pattern = format!(r"(?i)\.\s*{}\s*\(\s*\)", regex::escape(method));
    crate::regex_cache::cached_regex(&pattern)
        .is_ok_and(|expression| expression.is_match(source))
}

fn builder_enum_argument(source: &str, method: &str) -> Option<String> {
    let pattern = format!(
        r"(?i)\.\s*{}\s*\(\s*((?:[A-Za-z_$][\w$]*\s*\.\s*)*[A-Za-z_$][\w$]*)\s*\)",
        regex::escape(method),
    );
    crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().split_whitespace().collect::<String>())
}

fn builder_enum_value(source: &str, method: &str) -> Option<String> {
    let pattern = format!(
        r"(?i)\.\s*{}\s*\(\s*(?:[A-Za-z_$][\w$]*\s*\.\s*)*([A-Za-z_$][\w$]*)\s*\)",
        regex::escape(method),
    );
    crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_uppercase())
}

fn builder_boolean_predicate(source: &str, method: &str) -> Option<bool> {
    let pattern = format!(
        r"(?is)\.\s*{}\s*\(\s*(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*->\s*(true|false)",
        regex::escape(method),
    );
    let raw = crate::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)?
        .get(1)?
        .as_str();
    Some(raw.eq_ignore_ascii_case("true"))
}

fn block_sound_type(source_text: &str) -> Option<&'static str> {
    if source_text.contains("woodSoundType") {
        return Some("WOOD");
    }

    // 1.7.10 and 1.8.9 use Block.soundTypeStone / soundTypeWood / etc.
    // 1.12.2 uses setSoundType(SoundType.*), which is matched below.
    let legacy_pattern = crate::regex_cache::cached_regex(
        r"(?i)(?:\bBlock\s*\.\s*)?soundType([A-Za-z0-9_]+)\b",
    ).ok()?;
    if let Some(raw) = legacy_pattern.captures(source_text).and_then(|capture| capture.get(1)) {
        return Some(match raw.as_str().to_ascii_uppercase().as_str() {
            "STONE" => "STONE",
            "WOOD" => "WOOD",
            "GRAVEL" => "GRAVEL",
            "GRASS" => "GRASS",
            "PISTON" => "PISTON",
            "METAL" => "METAL",
            "GLASS" => "GLASS",
            "CLOTH" => "WOOL",
            "SAND" => "SAND",
            "SNOW" => "SNOW",
            "LADDER" => "LADDER",
            "ANVIL" => "ANVIL",
            _ => "STONE",
        });
    }
    if crate::regex_cache::cached_regex(r"(?i)\b(?:Block\s*\.\s*)?SLIME_SOUND\b")
        .ok()?.is_match(source_text)
    {
        return Some("SLIME");
    }

    let pattern = crate::regex_cache::cached_regex(
        r"(?:net\.minecraft\.world\.level\.block\.)?SoundType\.([A-Za-z0-9_]+)",
    ).ok()?;
    let raw = pattern.captures(source_text)?.get(1)?.as_str().to_ascii_uppercase();
    Some(match raw.as_str() {
        "STONE" => "STONE",
        "GRASS" | "WET_GRASS" => "GRASS",
        "WOOD" => "WOOD",
        "LEAVES" => "LEAVES",
        "GRAVEL" => "GRAVEL",
        "GLASS" => "GLASS",
        "METAL" => "METAL",
        "PISTON" => "PISTON",
        "CLOTH" => "WOOL",
        "SAND" => "SAND",
        "SNOW" => "SNOW",
        "LADDER" => "LADDER",
        "ANVIL" => "ANVIL",
        "SLIME_BLOCK" => "SLIME",
        "HONEY_BLOCK" => "HONEY",
        "NETHERRACK" => "NETHERRACK",
        "NETHER_BRICKS" => "NETHER_BRICKS",
        "BONE_BLOCK" => "BONE",
        "NETHERITE_BLOCK" => "NETHERITE",
        "BAMBOO" | "BAMBOO_SAPLING" => "BAMBOO",
        "CROP" | "FLOWERING_AZALEA" | "FUNGUS" => "PLANT",
        "ROOTED_DIRT" => "GROUND",
        "SCULK" => "SCULK",
        "CANDLE" => "CANDLE",
        "AMETHYST" => "AMETHYST",
        "COPPER" => "COPPER",
        "POWDER_SNOW" => "POWDER_SNOW",
        _ => "STONE",
    })
}



fn compact_sound_token(value: &str) -> String {
    value.chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase())
        .collect()
}

/// Port of the old exporter sound inventory scoring. MCreator workspaces
/// store imported sound events as sound_elements; retain each exact element
/// name so the target schema can bind it without inventing a resource ID.
fn infer_block_sound_event(source_text: &str, registry: &str, workspace: &Value) -> Option<String> {
    let inventory = workspace.get("sound_elements").and_then(Value::as_array)?;
    let source_compact = compact_sound_token(source_text);
    let registry_compact = compact_sound_token(registry);
    let role_terms = ["step", "walk", "foot", "stone", "grass", "wood", "metal", "block"];
    let mut best: Option<(i32, String)> = None;

    for item in inventory {
        let Some(name) = item.get("name").and_then(Value::as_str)
            .map(str::trim).filter(|name| !name.is_empty()) else { continue };
        let candidate_compact = compact_sound_token(name);
        let candidate_lower = name.to_ascii_lowercase();
        let mut score = 0;

        if !registry_compact.is_empty()
            && (candidate_compact.contains(&registry_compact)
                || registry_compact.contains(&candidate_compact))
        {
            score += 8;
        }
        if role_terms.iter().any(|term| source_compact.contains(term)) {
            score += 5;
        }
        if role_terms.iter().any(|term| candidate_lower.contains(term)) {
            score += 4;
        }
        let shared_characters = candidate_compact.chars().collect::<BTreeSet<_>>()
            .into_iter().filter(|ch| source_compact.contains(*ch)).count();
        score += shared_characters.min(5) as i32;

        if best.as_ref().is_none_or(|(best_score, _)| score > *best_score) {
            best = Some((score, name.to_owned()));
        }
    }
    best.map(|(_, name)| name)
}

fn apply_block_sound_bindings(
    definition: &mut Map<String, Value>,
    source_text: &str,
    registry: &str,
    workspace: &Value,
) {
    let has_inventory = workspace.get("sound_elements").and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty());
    if !has_inventory {
        return;
    }

    let sound = block_sound_type(source_text)
        .map(str::to_owned)
        .or_else(|| infer_block_sound_event(source_text, registry, workspace))
        .unwrap_or_else(|| "STONE".to_owned());
    definition.insert("soundOnStep".to_owned(), json!(sound));
    definition.insert("isCustomSoundType".to_owned(), json!(false));
    for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
        definition.insert(key.to_owned(), json!(""));
    }
}


/// Recover the statically identifiable ItemStack emitted by a block's drop
/// routine. Dynamic loot tables remain untouched instead of guessing an item.
fn resolve_block_drop_reference(
    raw_reference: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Option<String> {
    let mut reference = raw_reference.trim().trim_end_matches(';').trim().to_owned();
    if reference.is_empty() {
        return None;
    }

    // Item.getItemFromBlock(Blocks.X) is common in legacy getItemDropped overrides.
    if let Some(position) = reference.find("getItemFromBlock") {
        let open = reference[position..].find('(').map(|offset| position + offset)?;
        let (arguments, _) =
            crate::source::java::extract_balanced(&reference, open, '(', ')').ok()?;
        reference = crate::source::java::split_top_level(&arguments, ',')
            .first()?.trim().to_owned();
    }

    if reference.eq_ignore_ascii_case("null")
        || reference.eq_ignore_ascii_case("Items.AIR")
        || reference.eq_ignore_ascii_case("Blocks.AIR")
    {
        return Some(String::new());
    }

    let field = reference.rsplit('.').next().unwrap_or(reference.as_str()).trim();
    if field.eq_ignore_ascii_case("this") || field.eq_ignore_ascii_case("self") {
        return Some(String::new());
    }

    // Explicit vanilla registry owners stay canonical.
    if let Some((owner, name)) = reference.split_once('.') {
        if owner.eq_ignore_ascii_case("Items") || owner.eq_ignore_ascii_case("Blocks") {
            return Some(format!("Items.{name}"));
        }
    }

    let registries = field_registry_map.iter()
        .find(|(registered_field, _)| registered_field.eq_ignore_ascii_case(field))
        .map(|(_, registries)| registries)?;
    let registry = registries.iter().next()?;
    let token = registry.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch.to_ascii_uppercase() } else { '_' })
        .collect::<String>();
    Some(format!("Items.{token}"))
}

fn extract_block_drop(
    source_text: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Option<(String, i64)> {
    if source_text.contains("Collections.emptyList") {
        return Some((String::new(), 0));
    }

    // Newer legacy sources often construct ItemStacks directly in getDrops().
    let constructor = crate::regex_cache::cached_regex(r"\bnew\s+ItemStack\s*\(").ok()?;
    if let Some(found) = constructor.find(source_text) {
        let open = source_text[found.start()..found.end()].rfind('(')? + found.start();
        let (raw_arguments, _) =
            crate::source::java::extract_balanced(source_text, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&raw_arguments, ',');
        let raw_reference = arguments.first()?.trim();
        let count = match arguments.get(1) {
            Some(value) => value.trim().parse::<i64>().ok()?.max(0),
            None => 1,
        };
        let reference = resolve_block_drop_reference(raw_reference, field_registry_map)?;
        return Some((reference, count));
    }

    // 1.7.10–1.12.2 commonly override getItemDropped() and quantityDropped()
    // independently. Only static return references/counts are safely portable.
    let item_method = crate::regex_cache::cached_regex(
        r"(?s)\bgetItemDropped\s*\([^)]*\)\s*\{(?P<body>[^{}]*)\}",
    ).ok()?;
    let body = item_method.captures(source_text)
        .and_then(|capture| capture.name("body"))
        .map(|capture| capture.as_str())?;
    let return_statement = crate::regex_cache::cached_regex(r"(?s)\breturn\s+([^;]+);").ok()?;
    let raw_reference = return_statement.captures(body)
        .and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str().trim())?;
    let reference = resolve_block_drop_reference(raw_reference, field_registry_map)?;

    let count = if reference.is_empty() {
        0
    } else {
        let quantity_method = crate::regex_cache::cached_regex(
            r"(?s)\bquantityDropped\s*\([^)]*\)\s*\{\s*return\s+(\d+)\s*;",
        ).ok()?;
        quantity_method.captures(source_text)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<i64>().ok())
            .unwrap_or(1)
            .max(0)
    };
    Some((reference, count))
}


fn apply_block_drop_updates(
    definition: &mut Map<String, Value>,
    source_text: &str,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> bool {
    let Some((drop, amount)) = extract_block_drop(source_text, field_registry_map) else {
        return false;
    };
    definition.insert("customDrop".to_owned(), json!(drop));
    definition.insert("dropAmount".to_owned(), json!(amount));
    definition.insert("useLootTableForDrops".to_owned(), json!(false));
    true
}

/// Extract source-authored block settings for the desktop content editor.
/// These values mirror the fields used by the native MCreator block builder,
/// but remain separate metadata so the browser does not present them as lore.
pub fn source_block_properties(source: &BlockSource) -> Map<String, Value> {
    source_block_properties_with_registry_map(source, &BTreeMap::new())
}

pub fn source_block_properties_with_registry_map(
    source: &BlockSource,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> Map<String, Value> {
    let text = &source.source_text;
    let mut properties = Map::new();

    let source_hardness = number_after(text, &[
        r"(?i)\.strength\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.destroyTime\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.hardness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"\bsetHardness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let unbreakable = crate::regex_cache::cached_regex(r"(?i)\bsetBlockUnbreakable\s*\(\s*\)")
        .expect("static legacy unbreakable block regex")
        .is_match(text)
        || source_hardness.is_some_and(|value| value < 0.0);
    let hardness = if unbreakable {
        -1.0
    } else {
        source_hardness.unwrap_or(1.0).max(0.0)
    };
    let modern_resistance = number_after(text, &[
        r"(?i)\.strength\s*\(\s*-?\d+(?:\.\d+)?[fFdD]?\s*,\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.explosionResistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.resistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let legacy_resistance = number_after(text, &[
        r"\bsetResistance\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    // Forge multiplies the legacy setter argument by three internally.
    let resistance = modern_resistance
        .or_else(|| legacy_resistance.map(|value| value * 3.0))
        .unwrap_or(1.0)
        .max(0.0);
    let friction = number_after(text, &[
        r"(?i)\.friction\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.slipperiness\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\b(?:this\s*\.\s*)?slipperiness\s*=\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?s)\bgetSlipperiness\s*\([^)]*\)\s*\{[^{}]*\breturn\s+(-?\d+(?:\.\d+)?)[fFdD]?\s*;",
    ]).map(|value| value.clamp(0.0, 1.0));
    let speed_factor = number_after(text, &[
        r"(?i)\.speedFactor\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.velocityMultiplier\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]).map(|value| value.clamp(0.0, 100.0));
    let jump_factor = number_after(text, &[
        r"(?i)\.jumpFactor\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
        r"(?i)\.jumpVelocityMultiplier\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]).map(|value| value.clamp(0.0, 100.0));
    let modern_light = number_after(text, &[
        r"(?i)\.lightLevel\s*\(\s*\(\s*\)\s*->\s*(?:\(\s*)?(-?\d+)",
        r"(?i)\.lightLevel\s*\(\s*(?:\(\s*[A-Za-z_$][\w$]*\s*\)|[A-Za-z_$][\w$]*)\s*->\s*(?:\(\s*)?(-?\d+)",
    ]);
    let legacy_light = number_after(text, &[
        r"\bsetLightLevel\s*\(\s*(-?\d+(?:\.\d+)?)[fFdD]?",
    ]);
    let light = if let Some(value) = modern_light {
        value.clamp(0.0, 15.0)
    } else {
        (legacy_light.unwrap_or(0.0).clamp(0.0, 1.0) * 15.0).floor()
    };

    properties.insert("hardness".to_owned(), json!(hardness));
    properties.insert("unbreakable".to_owned(), json!(unbreakable));
    properties.insert("resistance".to_owned(), json!(resistance));
    if let Some(friction) = friction {
        properties.insert("friction".to_owned(), json!(friction));
    }
    if let Some(speed_factor) = speed_factor {
        properties.insert("speed_factor".to_owned(), json!(speed_factor));
    }
    if let Some(jump_factor) = jump_factor {
        properties.insert("jump_factor".to_owned(), json!(jump_factor));
    }
    properties.insert("light_level".to_owned(), json!(light));

    for (property, methods) in [
        ("no_collision", &["noCollission", "noCollision"][..]),
        ("no_occlusion", &["noOcclusion"][..]),
        ("ignited_by_lava", &["ignitedByLava"][..]),
        ("is_air", &["air"][..]),
        ("replaceable", &["replaceable"][..]),
        ("force_solid_on", &["forceSolidOn"][..]),
        ("force_solid_off", &["forceSolidOff"][..]),
        ("no_terrain_particles", &["noTerrainParticles"][..]),
        ("dynamic_shape", &["dynamicShape"][..]),
        ("no_loot_table", &["noLootTable"][..]),
        ("liquid", &["liquid"][..]),
    ] {
        if methods.iter().any(|method| builder_method_present(text, method)) {
            properties.insert(property.to_owned(), json!(true));
        }
    }

    for (property, method) in [
        ("emissive_rendering", "emissiveRendering"),
        ("is_suffocating", "isSuffocating"),
        ("is_view_blocking", "isViewBlocking"),
        ("is_redstone_conductor", "isRedstoneConductor"),
        ("has_post_process", "hasPostProcess"),
        ("is_valid_spawn", "isValidSpawn"),
    ] {
        if let Some(value) = builder_boolean_predicate(text, method) {
            properties.insert(property.to_owned(), json!(value));
        }
    }

    if let Some(value) = builder_enum_argument(text, "mapColor") {
        properties.insert("map_color".to_owned(), json!(value));
    }
    for (property, method) in [
        ("push_reaction", "pushReaction"),
        ("instrument", "instrument"),
        ("offset_type", "offsetType"),
    ] {
        if let Some(value) = builder_enum_value(text, method) {
            properties.insert(property.to_owned(), json!(value));
        }
    }
    let harvest_level = number_after(text, &[
        r#"(?i)\bsetHarvestLevel\s*\(\s*["'][^"']+["']\s*,\s*(\d+)"#,
        r#"(?i)\bharvestLevel\s*\(\s*(\d+)"#,
    ]).unwrap_or(0.0).clamp(0.0, 10.0) as u32;
    properties.insert("harvest_level".to_owned(), json!(harvest_level));
    properties.insert(
        "has_gravity".to_owned(),
        json!(
            text.contains("SandBlock")
                || text.contains("FallingBlock")
                || text.contains("BlockFalling")
                || source.superclass.contains("FallingBlock")
                || source.superclass.contains("BlockFalling")
                || source.class_name.contains("Sand")
        ),
    );
    properties.insert(
        "waterloggable".to_owned(),
        json!(text.contains("waterlogged") || text.contains("WATERLOGGED")),
    );
    properties.insert("has_block_item".to_owned(), json!(true));
    properties.insert("max_stack_size".to_owned(), json!(64));
    properties.insert(
        "requires_correct_tool".to_owned(),
        json!(text.contains("setHarvestLevel") || text.contains("requiresCorrectToolForDrops")),
    );
    let legacy_random_ticks = crate::regex_cache::cached_regex(r"(?i)\bsetTickRandomly\s*\(\s*(true|false)\s*\)")
        .expect("static legacy random tick flag regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().eq_ignore_ascii_case("true"));
    let legacy_random_tick_call = crate::regex_cache::cached_regex(r"(?i)\bsetTickRandomly\s*\(")
        .expect("static legacy random tick setter regex")
        .is_match(text);
    let random_ticks = legacy_random_ticks.unwrap_or_else(|| {
        legacy_random_tick_call || text.contains("randomTicks") || text.contains("tickRandomly")
    });
    properties.insert("random_ticks".to_owned(), json!(random_ticks));
    if !properties.contains_key("replaceable") {
        properties.insert(
            "replaceable".to_owned(),
            json!(text.contains("replaceable") || text.contains("REPLACEABLE")),
        );
    }
    if let Some(value) = number_after(text, &[r"\bsetLightOpacity\s*\(\s*(\d+)\s*\)"]) {
        properties.insert("light_opacity".to_owned(), json!(value as i64));
    }

    if let Some(sound) = block_sound_type(text) {
        properties.insert("step_sound".to_owned(), json!(sound));
    }

    let destroy_tool = if text.contains("BlockTags.MINEABLE_WITH_PICKAXE") || text.contains("pickaxe") {
        Some("Pickaxe")
    } else if text.contains("BlockTags.MINEABLE_WITH_AXE") || text.contains("axe") {
        Some("Axe")
    } else if text.contains("BlockTags.MINEABLE_WITH_SHOVEL") || text.contains("shovel") {
        Some("Shovel")
    } else {
        None
    };
    if let Some(tool) = destroy_tool {
        properties.insert("destroy_tool".to_owned(), json!(tool));
    }
    if let Some((drop, amount)) = extract_block_drop(text, field_registry_map) {
        properties.insert("custom_drop".to_owned(), json!(drop));
        properties.insert("drop_amount".to_owned(), json!(amount));
        properties.insert("use_loot_table_for_drops".to_owned(), json!(false));
    }
    properties
}

fn block_display(registry: &str) -> String {
    registry.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars=word.chars();
            match chars.next() {
                Some(first) => {
                    let mut out=first.to_ascii_uppercase().to_string();
                    out.extend(chars.map(|ch|ch.to_ascii_lowercase()));
                    out
                },
                None => String::new()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn placeholder_png() -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+iZ1sAAAAASUVORK5CYII="
    ).expect("embedded PNG is valid")
}

/// Build a native MCreator block element from recovered source properties and model-derived fields.
pub fn build_block_element(
    template: &Value,
    source: &BlockSource,
    model_info: &Value,
    texture_fields: &BTreeMap<String,String>,
    imported_fv: i64,
    field_registry_map: &BTreeMap<String, BTreeSet<String>>,
) -> (Value, Vec<String>) {
    let mut definition=template.get("definition").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut warnings=Vec::new();
    let registry=&source.registry_name;

    definition.insert("name".to_owned(),json!(block_display(registry)));
    definition.insert("creativeTabs".to_owned(),json!(["BUILDING_BLOCKS"]));
    let recovered = source_block_properties_with_registry_map(source, field_registry_map);
    let mcreator_hardness = recovered.get("hardness").and_then(Value::as_f64).unwrap_or(1.0).max(0.0);
    definition.insert("hardness".to_owned(), json!(mcreator_hardness));
    definition.insert("resistance".to_owned(), recovered.get("resistance").cloned().unwrap_or(json!(1.0)));
    let light = recovered.get("light_level").and_then(Value::as_f64).unwrap_or(0.0);
    definition.insert("luminance".to_owned(),json!({"fixedValue":light}));
    definition.insert("hasGravity".to_owned(),recovered.get("has_gravity").cloned().unwrap_or(json!(false)));
    definition.insert("isWaterloggable".to_owned(),recovered.get("waterloggable").cloned().unwrap_or(json!(false)));
    definition.insert("hasBlockItem".to_owned(),json!(true));
    definition.insert("maxStackSize".to_owned(),json!(64));
    definition.insert("rarity".to_owned(),json!("COMMON"));

    for key in ["renderType","customModelName","texture","textureTop","textureBottom","textureLeft","textureFront","textureRight","textureBack"] {
        if let Some(value)=model_info.get(key) {
            definition.insert(key.to_owned(),value.clone());
        }
    }
    // Cross/crop geometry is a pair of alpha-cutout planes, not an opaque
    // cube. Without these fields MCreator renders the texture background and
    // marks the block as an occluding full cube, hiding the block below it.
    let is_cross_model = model_info.get("renderType").and_then(Value::as_i64) == Some(12)
        || model_info.get("customModelName").and_then(Value::as_str) == Some("Cross model");
    if is_cross_model {
        definition.insert("hasTransparency".to_owned(), json!(true));
        definition.insert("transparencyType".to_owned(), json!("CUTOUT"));
        definition.insert("hasCustomOpacity".to_owned(), json!(true));
        definition.insert("lightOpacity".to_owned(), json!(0));
    }
    for (key,value) in texture_fields {
        definition.insert(key.clone(),json!(value));
    }
    if let Some(texture)=texture_fields.get("texture") {
        definition.insert("itemTexture".to_owned(),json!(texture));
        definition.insert("particleTexture".to_owned(),json!(texture));
    }

    if let Some(value) = recovered.get("light_opacity") {
        definition.insert("lightOpacity".to_owned(), value.clone());
    }
    if recovered.get("requires_correct_tool").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("requiresCorrectTool".to_owned(),json!(true));
    }
    if let Some(value) = recovered.get("destroy_tool") {
        definition.insert("destroyTool".to_owned(), value.clone());
    }
    if recovered.get("random_ticks").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("tickRandomly".to_owned(), json!(true));
    }
    if recovered.get("replaceable").and_then(Value::as_bool).unwrap_or(false) {
        definition.insert("isReplaceable".to_owned(), json!(true));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_PICKAXE") || source.source_text.contains("pickaxe") {
        definition.insert("destroyTool".to_owned(),json!("Pickaxe"));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_AXE") || source.source_text.contains("axe") {
        definition.insert("destroyTool".to_owned(),json!("Axe"));
    }
    if source.source_text.contains("BlockTags.MINEABLE_WITH_SHOVEL") || source.source_text.contains("shovel") {
        definition.insert("destroyTool".to_owned(),json!("Shovel"));
    }
    if source.source_text.contains("randomTicks") || source.source_text.contains("tickRandomly") {
        definition.insert("tickRandomly".to_owned(),json!(true));
    }
    if source.source_text.contains("replaceable") || source.source_text.contains("REPLACEABLE") {
        definition.insert("isReplaceable".to_owned(),json!(true));
    }
    if model_info.as_object().is_none_or(Map::is_empty) {
        warnings.push("No block model/blockstate JSON could be resolved; template render defaults were retained.".to_owned());
    }
    let has_static_drop = apply_block_drop_updates(&mut definition, &source.source_text, field_registry_map);
    if !has_static_drop && (source.source_text.contains("getDrops") || source.source_text.contains("getDrop")) {
        warnings.push("Custom block drop behavior was detected but could not be reduced to a static ItemStack; its loot behavior needs manual reconstruction.".to_owned());
    }

    let fv=template.get("_fv").and_then(Value::as_i64).unwrap_or(imported_fv).clamp(0,89);
    (json!({"_fv":fv,"_type":"block","definition":definition}),warnings)
}

/// Export registered Java block classes with blockstate/model JSON and texture resources.
pub fn export_blocks_to_workspace(
    source_roots:&[PathBuf],
    workspace_root:&Path,
    source_modid:&str,
    imported_fv:i64
)->Result<BlockWorkspaceExportReport>{
    let workspace_root=fs::canonicalize(workspace_root).unwrap_or_else(|_|workspace_root.to_path_buf());
    let workspace_file=workspace_file(&workspace_root)?;
    let bytes=fs::read(&workspace_file)?;
    let mut workspace:Value=serde_json::from_slice(&bytes)?;
    let target_modid=workspace.get("workspaceSettings").and_then(|v|v.get("modid")).and_then(Value::as_str)
        .filter(|s|!s.trim().is_empty()).unwrap_or("converted_mod").to_owned();
    let discovered: Vec<BlockSource> = discover_block_sources(source_roots)?
        .into_iter()
        .filter(|source| !is_plant_source(source))
        .collect();
    let template=definition_template(&workspace_root)?;
    let field_registry_map = crate::recipe_bridge::source_field_registered_names(source_roots, source_modid);
    let localization = crate::localization::LocalizationCatalog::load(source_roots, &field_registry_map);
    let creative_tabs = crate::localization::CreativeTabCatalog::load(source_roots);

    let mut report=BlockWorkspaceExportReport{
        workspace_file:workspace_file.clone(),discovered:discovered.len(),exported:0,skipped:0,records:Vec::new(),warnings:Vec::new()
    };
    let mut existing=HashSet::<String>::new();
    let mut used=HashSet::<String>::new();
    for item in workspace.get("mod_elements").and_then(Value::as_array).into_iter().flatten(){
        if item.get("type").and_then(Value::as_str)==Some("block"){
            existing.insert(item.get("registry_name").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase());
        }
        if let Some(name)=item.get("name").and_then(Value::as_str){used.insert(name.to_ascii_lowercase());}
    }

    let texture_root=workspace_root.join("src/main/resources/assets").join(&target_modid).join("textures");
    let output_elements=workspace_root.join("elements");
    fs::create_dir_all(&texture_root)?;
    fs::create_dir_all(&output_elements)?;

    for source in discovered{
        let registry=source.registry_name.to_ascii_lowercase();
        if existing.contains(&registry){report.skipped+=1;continue;}
        let copied=crate::block_model_bridge::copy_source_block_model_resources(source_roots,source_modid,&target_modid,&registry,&workspace_root)?;
        let info=crate::block_model_bridge::mcreator_block_model_info(source_roots,source_modid,&registry);
        let model_path=info.get("modelPath").and_then(Value::as_str).map(Path::new);
        let mut textures=BTreeMap::<String,String>::new();
        for key in ["texture","textureTop","textureBottom","textureLeft","textureFront","textureRight","textureBack"]{
            let raw=info.get(key).and_then(Value::as_str).unwrap_or("");
            if raw.is_empty(){continue;}
            let resolved=crate::block_model_bridge::copy_model_ref_texture_to_workspace(
                model_path,raw,&texture_root,"block",&registry
            )?;
            if !resolved.starts_with("minecraft:") {
                let target=texture_root.join("block").join(format!("{resolved}.png"));
                if !target.is_file() {
                    fs::create_dir_all(target.parent().unwrap())?;
                    fs::write(&target,placeholder_png())?;
                    report.warnings.push(format!("Model texture '{}' for {} could not be copied; generated placeholder '{}'.",raw,registry,target.file_name().unwrap_or_default().to_string_lossy()));
                }
            }
            textures.insert(key.to_owned(),resolved);
        }

        if !textures.contains_key("texture") {
            let raw_stem=registry.clone();
            let target=texture_root.join("block").join(format!("{raw_stem}.png"));
            if !target.exists(){fs::write(&target,placeholder_png())?;}
            textures.insert("texture".to_owned(),raw_stem.clone());
            report.warnings.push(format!("No usable block texture resolved for {}; generated placeholder icon.",registry));
        }

        let name_base=source.class_name.strip_prefix("Block").unwrap_or(&source.class_name);
        let mut element_name=pascal(name_base);
        if element_name.is_empty(){element_name=pascal(&registry);}
        let base=element_name.clone();
        let mut suffix=2;
        while !used.insert(element_name.to_ascii_lowercase()){
            element_name=format!("{base}{suffix}");
            suffix+=1;
        }

        let (mut element,mut warnings)=build_block_element(&template,&source,&info,&textures,imported_fv,&field_registry_map);
        let display = localization.translated_name(&registry, &block_display(&registry));
        if let Some(definition) = element.get_mut("definition").and_then(Value::as_object_mut) {
            apply_block_sound_bindings(definition, &source.source_text, &source.registry_name, &workspace);
            if definition.contains_key("name") {
                definition.insert("name".to_owned(), json!(display));
            }
            if let Some(tab) = creative_tabs.resolve(&source.class_name, &source.source_text) {
                definition.insert("creativeTabs".to_owned(), json!([tab]));
            }
            let information = localization.item_information(&source.source_text, &registry);
            if !information.is_empty() && definition.contains_key("specialInformation") {
                definition.insert("specialInformation".to_owned(), json!({"fixedValue": information}));
            }
        }
        if source.source_text.trim().is_empty() {
            warnings.push("Block class and registry ID were recovered from compiled bytecode only; source-defined state properties, hardness, drops, and special behavior may need manual reconstruction.".to_owned());
        }
        let element_path=output_elements.join(format!("{element_name}.mod.json"));
        fs::write(&element_path,format!("{}\n",serde_json::to_string_pretty(&element)?))
            .with_context(||format!("Writing block element {}",element_path.display()))?;
        let mut metadata=BTreeSet::<String>::new();
        for path in &copied{
            metadata.insert(path.strip_prefix(&workspace_root).unwrap_or(path).to_string_lossy().replace('\\',"/"));
        }
        for value in textures.values(){
            if value.starts_with("minecraft:"){continue;}
            let path=texture_root.join("block").join(format!("{value}.png"));
            if path.is_file(){
                metadata.insert(path.strip_prefix(&workspace_root).unwrap_or(&path).to_string_lossy().replace('\\',"/"));
                let sidecar=PathBuf::from(format!("{}.mcmeta",path.display()));
                if sidecar.is_file(){
                    metadata.insert(sidecar.strip_prefix(&workspace_root).unwrap_or(&sidecar).to_string_lossy().replace('\\',"/"));
                }
            }
        }
        let descriptor=json!({
            "name":element_name,"type":"block","compiles":true,"locked_code":false,
            "registry_name":registry,
            "metadata":{"files":metadata.iter().cloned().collect::<Vec<_>>()},
            "path":format!("~/{}/Blocks",source_modid.replace('-',"_")),
            "mojmodelbridge_generated":true,
            "mojmodelbridge_source_modid":source_modid,
            "mojmodelbridge_source_class":source.class_name,
            "mojmodelbridge_source_path":source.source_path
        });
        workspace["mod_elements"].as_array_mut().expect("workspace mod_elements array").push(descriptor);
        if !workspace.get("language_map").is_some_and(Value::is_object){workspace["language_map"]=json!({});}
        if !workspace["language_map"].get("en_us").is_some_and(Value::is_object){workspace["language_map"]["en_us"]=json!({});}
        let language=workspace["language_map"]["en_us"].as_object_mut().unwrap();
        language.insert(format!("block.{target_modid}.{registry}"),json!(display));
        language.insert(format!("block.{target_modid}.{registry}.name"),json!(display));
        language.insert(format!("block.{target_modid}.{element_name}"),json!(display));
        language.insert(format!("block.{target_modid}.{element_name}.name"),json!(display));

        report.exported+=1;
        report.warnings.extend(warnings.clone());
        report.records.push(BlockExportRecord{
            class_name:source.class_name,element_name,registry_name:registry,
            render_type:info.get("renderType").and_then(Value::as_i64).unwrap_or(0),
            textures,source_resources:metadata.into_iter().collect(),warnings
        });
        existing.insert(source.registry_name.to_ascii_lowercase());
    }

    fs::write(&workspace_file,format!("{}\n",serde_json::to_string_pretty(&workspace)?))
        .with_context(||format!("Writing workspace descriptor {}",workspace_file.display()))?;
    Ok(report)
}

#[cfg(test)]
mod tests{
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn discovers_legacy_and_modern_registered_block_classes(){
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("Registry.java"),r#"
            public class Registry {
                public static Block DEMO = new DemoBlock();
                public static void register(){ GameRegistry.registerBlock(DEMO,"demo_block"); }
            }
            class DemoBlock extends Block { }
            class ModernBlock extends Block { }
            class ModernRegistry {
                static final RegistryObject<Block> MODERN = BLOCKS.register("modern",()->new ModernBlock());
            }
        "#).unwrap();
        let found=discover_block_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),2);
        assert!(found.iter().any(|b|b.class_name=="DemoBlock"&&b.registry_name=="demo_block"));
        assert!(found.iter().any(|b|b.class_name=="ModernBlock"&&b.registry_name=="modern"));
    }

    #[test]
    fn isolates_properties_for_multiple_block_classes_in_one_source_file() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Registry.java"), r#"
            class Registry {
                static Block STONE = new StoneBlock();
                static Block RUBY = new RubyBlock();
                static void register() {
                    GameRegistry.registerBlock(STONE, "stone");
                    GameRegistry.registerBlock(RUBY, "ruby");
                }
            }
            class StoneBlock extends Block {
                StoneBlock() { setHarvestLevel("pickaxe", 1); }
            }
            class RubyBaseBlock extends Block {
                RubyBaseBlock() { setHardness(4.0F); }
            }
            class RubyBlock extends RubyBaseBlock {
                RubyBlock() { setHarvestLevel("pickaxe", 2); }
            }
        "#).unwrap();

        let found = discover_block_sources(&[temp.path().to_path_buf()]).unwrap();
        let stone = found.iter().find(|block| block.registry_name == "stone").unwrap();
        let ruby = found.iter().find(|block| block.registry_name == "ruby").unwrap();

        assert!(!stone.source_text.contains("class RubyBlock"));
        assert!(!ruby.source_text.contains("class StoneBlock"));
        let stone_properties = source_block_properties(stone);
        let ruby_properties = source_block_properties(ruby);
        assert_eq!(stone_properties["harvest_level"], 1);
        assert_eq!(ruby_properties["harvest_level"], 2);
        assert_eq!(ruby_properties["hardness"], 4.0);
    }

    #[test]
    fn recognizes_intermediate_block_bases_and_inline_legacy_registrations() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Registry.java"), r#"
            class Registry {
                static void register() {
                    GameRegistry.registerBlock(new RubyOre(), "ruby_ore");
                    GameRegistry.registerBlock(BlockGem.class, "block_gem");
                }
            }
            class BlockOre extends Block { }
            class RubyOre extends BlockOre { }
            class BlockGem extends Block { }
        "#).unwrap();

        let found = discover_block_sources(&[temp.path().to_path_buf()]).unwrap();
        assert_eq!(found.len(), 2);
        assert!(found.iter().any(|block| block.class_name == "RubyOre" && block.registry_name == "ruby_ore"));
        assert!(found.iter().any(|block| block.class_name == "BlockGem" && block.registry_name == "block_gem"));
    }

    #[test]
    fn plant_like_subclasses_are_not_emitted_as_regular_blocks() {
        let plant = BlockSource {
            class_name: "RubyFlower".to_owned(),
            superclass: "BlockFlower".to_owned(),
            registry_name: "ruby_flower".to_owned(),
            source_path: "RubyFlower.java".to_owned(),
            source_text: String::new(),
        };
        let ordinary = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: String::new(),
        };
        assert!(is_plant_source(&plant));
        assert!(!is_plant_source(&ordinary));
    }

    #[test]
    fn excludes_plant_subclasses_from_block_elements() {
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("Registry.java"),r#"
            public class Registry {
                public static Block FLOWER = new RubyFlower();
                public static void register() {
                    GameRegistry.registerBlock(FLOWER, "ruby_flower");
                }
            }
            class RubyFlower extends BlockFlower { }
        "#).unwrap();
        let found=discover_block_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),1);
        assert!(is_plant_source(&found[0]));
    }

    #[test]
    fn exposes_source_block_properties_as_editable_metadata() {
        let source = BlockSource {
            class_name: "GlowStoneBlock".to_owned(),
            superclass: "FallingBlock".to_owned(),
            registry_name: "glow_stone".to_owned(),
            source_path: "GlowStoneBlock.java".to_owned(),
            source_text: r#"
                new BlockBehaviour.Properties()
                    .strength(3.5F, 12.0F)
                    .lightLevel(() -> 11)
                    .requiresCorrectToolForDrops()
                    .randomTicks()
                    .sound(SoundType.METAL);
                setLightOpacity(4);
                BlockTags.MINEABLE_WITH_PICKAXE;
                waterlogged = true;
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["hardness"], 3.5);
        assert_eq!(properties["resistance"], 12.0);
        assert_eq!(properties["light_level"], 11.0);
        assert_eq!(properties["has_gravity"], true);
        assert_eq!(properties["requires_correct_tool"], true);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["step_sound"], "METAL");
        assert_eq!(properties["light_opacity"], 4);
        assert_eq!(properties["destroy_tool"], "Pickaxe");
    }


    #[test]
    fn mcreator_block_export_uses_normalized_legacy_light_emission() {
        let source = BlockSource {
            class_name: "LegacyGlowBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_glow".to_owned(),
            source_path: "LegacyGlowBlock.java".to_owned(),
            source_text: "setLightLevel(0.8F); setBlockUnbreakable();".to_owned(),
        };
        let template: Value = serde_json::from_str(
            include_str!("../assets/mcreator_templates/BlockSchema.mod.json")
        ).unwrap();
        let (element, _) = build_block_element(
            &template,
            &source,
            &json!({}),
            &BTreeMap::new(),
            89,
            &BTreeMap::new(),
        );
        assert_eq!(element["definition"]["luminance"]["fixedValue"], 12.0);
        assert_eq!(element["definition"]["hardness"], 0.0);
    }

    #[test]
    fn recovers_extended_neoforge_block_behaviour_properties() {
        let source = BlockSource {
            class_name: "SpecialBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "special_block".to_owned(),
            source_path: "SpecialBlock.java".to_owned(),
            source_text: r#"
                BlockBehaviour.Properties.of()
                    .destroyTime(4.0F)
                    .explosionResistance(18.0F)
                    .friction(0.91F)
                    .speedFactor(0.7F)
                    .jumpFactor(1.2F)
                    .lightLevel(state -> 13)
                    .noCollission()
                    .noOcclusion()
                    .ignitedByLava()
                    .replaceable()
                    .forceSolidOff()
                    .noTerrainParticles()
                    .mapColor(DyeColor.ORANGE)
                    .pushReaction(PushReaction.DESTROY)
                    .instrument(NoteBlockInstrument.BELL)
                    .offsetType(BlockBehaviour.OffsetType.XYZ)
                    .emissiveRendering((state, level, pos) -> true)
                    .isSuffocating((state, level, pos) -> false)
                    .isViewBlocking((state, level, pos) -> false)
                    .isRedstoneConductor((state, level, pos) -> true)
                    .hasPostProcess((state, level, pos) -> true);
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["hardness"], 4.0);
        assert_eq!(properties["resistance"], 18.0);
        assert_eq!(properties["friction"], 0.91);
        assert_eq!(properties["speed_factor"], 0.7);
        assert_eq!(properties["jump_factor"], 1.2);
        assert_eq!(properties["light_level"], 13.0);
        assert_eq!(properties["no_collision"], true);
        assert_eq!(properties["no_occlusion"], true);
        assert_eq!(properties["ignited_by_lava"], true);
        assert_eq!(properties["replaceable"], true);
        assert_eq!(properties["force_solid_off"], true);
        assert_eq!(properties["no_terrain_particles"], true);
        assert_eq!(properties["map_color"], "DyeColor.ORANGE");
        assert_eq!(properties["push_reaction"], "DESTROY");
        assert_eq!(properties["instrument"], "BELL");
        assert_eq!(properties["offset_type"], "XYZ");
        assert_eq!(properties["emissive_rendering"], true);
        assert_eq!(properties["is_suffocating"], false);
        assert_eq!(properties["is_view_blocking"], false);
        assert_eq!(properties["is_redstone_conductor"], true);
        assert_eq!(properties["has_post_process"], true);
    }

    #[test]
    fn recovers_dynamic_shape_liquid_and_loot_table_flags() {
        let source = BlockSource {
            class_name: "SpecialShapeBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "special_shape".to_owned(),
            source_path: "SpecialShapeBlock.java".to_owned(),
            source_text: r#"
                BlockBehaviour.Properties.of()
                    .dynamicShape()
                    .liquid()
                    .noLootTable()
                    .isValidSpawn((state, level, pos, entityType) -> false);
            "#.to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["dynamic_shape"], true);
        assert_eq!(properties["liquid"], true);
        assert_eq!(properties["no_loot_table"], true);
        assert_eq!(properties["is_valid_spawn"], false);
    }

    #[test]
    fn converts_common_legacy_block_constructor_properties() {
        let source = BlockSource {
            class_name: "LegacyBedrock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_bedrock".to_owned(),
            source_path: "LegacyBedrock.java".to_owned(),
            source_text: "setBlockUnbreakable(); setTickRandomly(true); setLightLevel(0.8F);".to_owned(),
        };
        let properties = source_block_properties(&source);
        assert_eq!(properties["unbreakable"], true);
        assert_eq!(properties["hardness"], -1.0);
        assert_eq!(properties["random_ticks"], true);
        assert_eq!(properties["light_level"], 12.0);

        let disabled = BlockSource {
            class_name: "NoRandomTicks".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "no_random_ticks".to_owned(),
            source_path: "NoRandomTicks.java".to_owned(),
            source_text: "setTickRandomly(false);".to_owned(),
        };
        assert_eq!(source_block_properties(&disabled)["random_ticks"], false);

        let half_light = BlockSource {
            class_name: "HalfLightBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "half_light".to_owned(),
            source_path: "HalfLightBlock.java".to_owned(),
            source_text: "setLightLevel(0.5F);".to_owned(),
        };
        assert_eq!(source_block_properties(&half_light)["light_level"], 7.0);

        let legacy_wood_sound = BlockSource {
            class_name: "WoodSoundBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "wood_sound".to_owned(),
            source_path: "WoodSoundBlock.java".to_owned(),
            source_text: "setStepSound(Block.soundTypeWood);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_wood_sound)["step_sound"], "WOOD");

        let legacy_gravel_sound = BlockSource {
            class_name: "GravelSoundBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "gravel_sound".to_owned(),
            source_path: "GravelSoundBlock.java".to_owned(),
            source_text: "setStepSound(Block.soundTypeGravel);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_gravel_sound)["step_sound"], "GRAVEL");

        let slippery_ice = BlockSource {
            class_name: "SlipperyIce".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "slippery_ice".to_owned(),
            source_path: "SlipperyIce.java".to_owned(),
            source_text: "this.slipperiness = 0.98F;".to_owned(),
        };
        assert_eq!(source_block_properties(&slippery_ice)["friction"], 0.98);

        let legacy_resistance = BlockSource {
            class_name: "BlastResistantBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "blast_resistant".to_owned(),
            source_path: "BlastResistantBlock.java".to_owned(),
            source_text: "setResistance(5.0F);".to_owned(),
        };
        assert_eq!(source_block_properties(&legacy_resistance)["resistance"], 15.0);

        let constant_method_ice = BlockSource {
            class_name: "ConstantMethodIce".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "constant_method_ice".to_owned(),
            source_path: "ConstantMethodIce.java".to_owned(),
            source_text: "public float getSlipperiness(IBlockState state, IBlockAccess world, BlockPos pos) { return 0.98F; }".to_owned(),
        };
        assert_eq!(source_block_properties(&constant_method_ice)["friction"], 0.98);
    }

    #[test]
    fn recovers_legacy_get_item_dropped_and_quantity_dropped_overrides() {
        let vanilla = BlockSource {
            class_name: "LegacyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "legacy_ore".to_owned(),
            source_path: "LegacyOre.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return Item.getItemFromBlock(Blocks.DIAMOND_BLOCK); } public int quantityDropped(Random random) { return 3; }".to_owned(),
        };
        let properties = source_block_properties_with_registry_map(&vanilla, &BTreeMap::new());
        assert_eq!(properties["custom_drop"], "Items.DIAMOND_BLOCK");
        assert_eq!(properties["drop_amount"], 3);

        let custom = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return ModItems.RUBY; }".to_owned(),
        };
        let fields = BTreeMap::from([(
            "RUBY".to_owned(),
            BTreeSet::from(["ruby".to_owned()]),
        )]);
        let properties = source_block_properties_with_registry_map(&custom, &fields);
        assert_eq!(properties["custom_drop"], "Items.RUBY");
        assert_eq!(properties["drop_amount"], 1);

        let none = BlockSource {
            class_name: "NoDrop".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "no_drop".to_owned(),
            source_path: "NoDrop.java".to_owned(),
            source_text: "public Item getItemDropped(IBlockState state, Random random, int fortune) { return Items.AIR; }".to_owned(),
        };
        let properties = source_block_properties_with_registry_map(&none, &BTreeMap::new());
        assert_eq!(properties["custom_drop"], "");
        assert_eq!(properties["drop_amount"], 0);
    }

    #[test]
    fn infers_block_properties_and_model_textures_into_template(){
        let source=BlockSource{
            class_name:"DemoBlock".to_owned(),superclass:"Block".to_owned(),registry_name:"demo_block".to_owned(),
            source_path:"DemoBlock.java".to_owned(),
            source_text:"new BlockBehaviour.Properties().strength(2.5F, 6.0F).lightLevel(() -> 12).requiresCorrectToolForDrops();".to_owned()
        };
        let template:Value=serde_json::from_str(include_str!("../assets/mcreator_templates/BlockSchema.mod.json")).unwrap();
        let info=json!({"renderType":11,"customModelName":"Single texture","texture":"demo_block","modelPath":"block.json"});
        let textures=BTreeMap::from([("texture".to_owned(),"demo_block".to_owned())]);
        let (element,warnings)=build_block_element(&template,&source,&info,&textures,89,&BTreeMap::new());
        assert!(warnings.is_empty());
        assert_eq!(element["_type"],"block");
        assert_eq!(element["definition"]["hardness"],2.5);
        assert_eq!(element["definition"]["resistance"],6.0);
        assert_eq!(element["definition"]["luminance"]["fixedValue"],12.0);
        assert_eq!(element["definition"]["renderType"],11);
        assert_eq!(element["definition"]["texture"],"demo_block");
        assert_eq!(element["definition"]["requiresCorrectTool"],true);

        let cross_info=json!({
            "renderType":12,
            "customModelName":"Cross model",
            "texture":"demo_cross_plant"
        });
        let (cross_element,cross_warnings)=build_block_element(
            &template,&source,&cross_info,&textures,89,&BTreeMap::new()
        );
        assert!(cross_warnings.is_empty());
        assert_eq!(cross_element["definition"]["hasTransparency"],true);
        assert_eq!(cross_element["definition"]["transparencyType"],"CUTOUT");
        assert_eq!(cross_element["definition"]["hasCustomOpacity"],true);
        assert_eq!(cross_element["definition"]["lightOpacity"],0);

        let normal_info=json!({
            "renderType":11,
            "customModelName":"Single texture",
            "texture":"demo_block"
        });
        let (normal_element,_) = build_block_element(
            &template,&source,&normal_info,&textures,89,&BTreeMap::new()
        );
        assert_eq!(normal_element["definition"]["hasTransparency"],false);
        assert_eq!(normal_element["definition"]["transparencyType"],"SOLID");
    }

    #[test]
    fn infers_block_sound_event_and_normalizes_explicit_sound_types() {
        let workspace = json!({
            "sound_elements": [
                {"name": "ambient_wind"},
                {"name": "ruby_ore_step"},
                {"name": "stone_break"}
            ]
        });
        let mut definition = Map::new();
        for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
            definition.insert(key.to_owned(), json!("CUSTOM:old"));
        }
        apply_block_sound_bindings(
            &mut definition,
            "Ruby ore block walking",
            "ruby_ore",
            &workspace,
        );
        assert_eq!(definition["soundOnStep"], "ruby_ore_step");
        assert_eq!(definition["isCustomSoundType"], false);
        for key in ["breakSound", "fallSound", "hitSound", "placeSound", "stepSound"] {
            assert_eq!(definition[key], "");
        }

        apply_block_sound_bindings(
            &mut definition,
            ".sound(SoundType.CLOTH)",
            "ruby_ore",
            &workspace,
        );
        assert_eq!(definition["soundOnStep"], "WOOL");
    }

    #[test]
    fn maps_legacy_and_modern_block_sound_types_to_mcreator_values() {
        for (source, expected) in [
            ("SoundType.CLOTH", "WOOL"),
            ("SoundType.SLIME_BLOCK", "SLIME"),
            ("SoundType.BAMBOO_SAPLING", "BAMBOO"),
            ("SoundType.FLOWERING_AZALEA", "PLANT"),
            ("SoundType.ROOTED_DIRT", "GROUND"),
            ("SoundType.WET_GRASS", "GRASS"),
            ("SoundType.POWDER_SNOW", "POWDER_SNOW"),
        ] {
            assert_eq!(block_sound_type(source), Some(expected), "{source}");
        }
        assert_eq!(block_sound_type("woodSoundType"), Some("WOOD"));
        assert_eq!(block_sound_type("SoundType.UNKNOWN"), Some("STONE"));
        assert_eq!(block_sound_type("no sound configured"), None);
    }

    #[test]
    fn recovers_static_custom_block_drops_and_explicit_empty_drops() {
        let item_source = BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "return new ItemStack(RUBY, 3);".to_owned(),
        };
        let registry = BTreeMap::from([(
            "RUBY".to_owned(),
            BTreeSet::from(["ruby_gem".to_owned()]),
        )]);
        let template: Value = serde_json::from_str(include_str!(
            "../assets/mcreator_templates/BlockSchema.mod.json"
        )).unwrap();
        let (element, warnings) = build_block_element(
            &template,
            &item_source,
            &json!({"renderType": 11, "customModelName": "Single texture", "texture": "ruby_ore"}),
            &BTreeMap::new(),
            89,
            &registry,
        );
        assert!(warnings.is_empty());
        assert_eq!(element["definition"]["customDrop"], "Items.RUBY_GEM");
        assert_eq!(element["definition"]["dropAmount"], 3);
        assert_eq!(element["definition"]["useLootTableForDrops"], false);

        let empty_source = BlockSource {
            source_text: "return Collections.emptyList();".to_owned(),
            ..item_source
        };
        let (empty, warnings) = build_block_element(
            &template,
            &empty_source,
            &json!({"renderType": 11, "customModelName": "Single texture", "texture": "ruby_ore"}),
            &BTreeMap::new(),
            89,
            &BTreeMap::new(),
        );
        assert!(warnings.is_empty());
        assert_eq!(empty["definition"]["customDrop"], "");
        assert_eq!(empty["definition"]["dropAmount"], 0);
        assert_eq!(empty["definition"]["useLootTableForDrops"], false);
    }

    #[test]
    fn exports_registered_block_with_blockstate_model_texture_and_manifest(){
        let temp=tempdir().unwrap();
        let source=temp.path().join("source");
        let workspace=temp.path().join("workspace");
        let assets=source.join("assets/demo");
        for directory in [
            assets.join("blockstates"),assets.join("models/block"),assets.join("textures/block")
        ]{fs::create_dir_all(&directory).unwrap();}
        fs::write(source.join("Registry.java"),r#"
            public class Registry {
                public static Block DEMO = new DemoBlock();
                public static void register(){ GameRegistry.registerBlock(DEMO,"demo_block"); }
            }
            class DemoBlock extends Block { }
        "#).unwrap();
        fs::write(assets.join("blockstates/demo_block.json"),br#"{"variants":{"":{"model":"demo:block/demo_block"}}}"#).unwrap();
        fs::write(assets.join("models/block/demo_block.json"),br#"{"parent":"minecraft:block/cube_all","textures":{"all":"demo:block/demo_block"}}"#).unwrap();
        fs::write(assets.join("textures/block/demo_block.png"),b"png").unwrap();
        fs::create_dir_all(&workspace).unwrap();
        fs::write(workspace.join("test.mcreator"),serde_json::to_vec(&json!({
            "mcreatorVersion":202600,"workspaceSettings":{"modid":"converted"},"mod_elements":[]
        })).unwrap()).unwrap();

        let report=export_blocks_to_workspace(&[source],&workspace,"demo",89).unwrap();
        assert_eq!(report.discovered,1);
        assert_eq!(report.exported,1);
        let element:Value=serde_json::from_slice(&fs::read(workspace.join("elements/DemoBlock.mod.json")).unwrap()).unwrap();
        assert_eq!(element["_type"],"block");
        assert_eq!(element["definition"]["renderType"],11);
        assert_eq!(element["definition"]["texture"],"demo_block");
        assert!(workspace.join("src/main/resources/assets/converted/blockstates/demo_block.json").is_file());
        assert!(workspace.join("src/main/resources/assets/converted/models/block/demo_block.json").is_file());
        assert!(workspace.join("src/main/resources/assets/converted/textures/block/demo_block.png").is_file());
    }
}
