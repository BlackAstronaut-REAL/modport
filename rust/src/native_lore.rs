//! Legacy tooltip/lore recovery for native Minecraft items.
//!
//! Mirrors oldVer/mcreator_content_export.py::_extract_tooltip_strings:
//! collect tooltip/list add calls, preserve adjacent Java string fragments,
//! and retain vanilla formatting codes for faithful native tooltip rendering.

use regex::Regex;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use walkdir::WalkDir;

static TOOLTIP_ADD: OnceLock<Regex> = OnceLock::new();
static FORMATTING: OnceLock<Regex> = OnceLock::new();
static JAVA_STRING: OnceLock<Regex> = OnceLock::new();

fn extract_component_lore_expression(expression: &str) -> Vec<String> {
    let Ok(component_call) = crate::regex_cache::cached_regex(
        r"\b(?:Component|MutableComponent)\s*\.\s*literal\s*\("
    ) else { return Vec::new(); };
    let string_pattern = JAVA_STRING.get_or_init(|| {
        crate::regex_cache::cached_regex(r#""((?:\\.|[^"\\])*)""#)
            .expect("static Java string regex")
    });
    let formatting_pattern = FORMATTING.get_or_init(|| {
        crate::regex_cache::cached_regex(
            r"\b(?:TextFmt|TextFormatting|EnumChatFormatting|ChatFormatting|Formatting)\s*\.\s*([A-Za-z_][A-Za-z0-9_]*)"
        ).expect("static tooltip formatting regex")
    });

    let mut result = Vec::new();
    for call in component_call.find_iter(expression) {
        let Some(open_rel) = expression[call.start()..call.end()].rfind('(') else { continue; };
        let open = call.start() + open_rel;
        let Ok((arguments, end)) = crate::source::java::extract_balanced(expression, open, '(', ')') else {
            continue;
        };
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        let Some(value_expression) = arguments.first() else { continue; };
        let mut line = String::new();
        for matched in string_pattern.captures_iter(value_expression) {
            if let Some(raw) = matched.get(1) {
                line.push_str(&decode_java_string(raw.as_str()));
            }
        }
        if line.trim().is_empty() { continue; }

        // Formatting may be applied after literal construction:
        // Component.literal("text").withStyle(ChatFormatting.GOLD)
        // or through a Style lambda. Preserve every recognized style code.
        let style_suffix = &expression[end..];
        let mut style_codes = String::new();
        for matched in formatting_pattern.captures_iter(style_suffix) {
            if let Some(name) = matched.get(1).map(|value| value.as_str()) {
                if let Some(code) = formatting_code(name) {
                    style_codes.push('§');
                    style_codes.push(code);
                }
            }
        }
        if !style_codes.is_empty() && !line.starts_with('§') {
            line = format!("{style_codes}{line}");
        }
        if !result.contains(&line) {
            result.push(line);
        }
    }
    result
}

pub fn extract_legacy_lore(source_text: &str) -> Vec<String> {
    let call_pattern = TOOLTIP_ADD.get_or_init(|| {
        crate::regex_cache::cached_regex(r"(?i)\b(?:[A-Za-z_$][A-Za-z0-9_$]*(?:tooltip|lore|description|info)[A-Za-z0-9_$]*|(?:tooltip|lore|description|info)[A-Za-z0-9_$]*|list|par\d+List)\s*\.\s*add\s*\(")
            .expect("static tooltip add regex")
    });
    let formatting_pattern = FORMATTING.get_or_init(|| {
        crate::regex_cache::cached_regex(r"\b(?:TextFmt|TextFormatting|EnumChatFormatting|ChatFormatting|Formatting)\s*\.\s*([A-Za-z_][A-Za-z0-9_]*)")
            .expect("static tooltip formatting regex")
    });
    let string_pattern = JAVA_STRING.get_or_init(|| {
        crate::regex_cache::cached_regex(r#""((?:\\.|[^"\\])*)""#).expect("static Java string regex")
    });

    let mut result = Vec::new();
    for call in call_pattern.find_iter(source_text) {
        let Some(open_rel) = source_text[call.start()..call.end()].rfind('(') else { continue };
        let open = call.start() + open_rel;
        let Ok((expression, _)) = crate::source::java::extract_balanced(source_text, open, '(', ')') else {
            continue;
        };

        // Modern NeoForge tooltips build styled Components instead of strings.
        // Handle their post-literal withStyle calls directly, and do not flatten
        // those expressions into "text§c" via the legacy string concatenator.
        let component_lore = extract_component_lore_expression(&expression);
        if !component_lore.is_empty() {
            for line in component_lore {
                if !result.contains(&line) { result.push(line); }
            }
            continue;
        }

        let mut rewritten = String::with_capacity(expression.len());
        let mut cursor = 0usize;
        for matched in formatting_pattern.captures_iter(&expression) {
            let Some(full) = matched.get(0) else { continue };
            let name = matched.get(1).map(|value| value.as_str()).unwrap_or("");
            let Some(code) = formatting_code(name) else { continue };
            rewritten.push_str(&expression[cursor..full.start()]);
            rewritten.push_str(&format!("\"§{code}\""));
            cursor = full.end();
        }
        rewritten.push_str(&expression[cursor..]);

        let mut line = String::new();
        for matched in string_pattern.captures_iter(&rewritten) {
            let Some(raw) = matched.get(1) else { continue };
            line.push_str(&decode_java_string(raw.as_str()));
        }
        // Keep whitespace at fragment boundaries; a trailing space can be
        // intentional when adjacent styled Java strings form one sentence.
        if !line.trim().is_empty() && !result.contains(&line) {
            result.push(line);
        }
    }
    result
}

/// Parse tooltip text supplied directly to an item-description constructor.
/// The registry belongs to the instance, so the caller associates these lines
/// with the matching ItemInit field instead of the shared description class.
pub fn extract_legacy_constructor_lore(class_name: &str, arguments: &[String]) -> Vec<String> {
    let formatting_pattern = FORMATTING.get_or_init(|| {
        crate::regex_cache::cached_regex(
            r"\b(?:TextFmt|TextFormatting|EnumChatFormatting|ChatFormatting|Formatting)\s*\.\s*([A-Za-z_][A-Za-z0-9_]*)"
        ).expect("static constructor tooltip formatting regex")
    });
    let string_pattern = JAVA_STRING.get_or_init(|| {
        crate::regex_cache::cached_regex(r#""((?:\\.|[^"\\])*)""#)
            .expect("static Java string regex")
    });
    let class_name = class_name.to_ascii_lowercase();
    let description_class = class_name.contains("description")
        || class_name.contains("tooltip")
        || class_name.contains("lore");
    let mut result = Vec::new();

    for argument in arguments {
        let mut rewritten = String::with_capacity(argument.len());
        let mut cursor = 0usize;
        let mut has_format_reference = false;
        for matched in formatting_pattern.captures_iter(argument) {
            let Some(full) = matched.get(0) else { continue };
            let name = matched.get(1).map(|value| value.as_str()).unwrap_or("");
            let Some(code) = formatting_code(name) else { continue };
            rewritten.push_str(&argument[cursor..full.start()]);
            rewritten.push_str(&format!("\"§{code}\""));
            cursor = full.end();
            has_format_reference = true;
        }
        rewritten.push_str(&argument[cursor..]);

        let mut line = String::new();
        for matched in string_pattern.captures_iter(&rewritten) {
            if let Some(raw) = matched.get(1) {
                line.push_str(&decode_java_string(raw.as_str()));
            }
        }
        let formatted_text = line.chars().collect::<Vec<_>>().windows(2).any(|pair| {
            (pair[0] == '§' || pair[0] == '&')
                && (color_name(pair[1].to_ascii_lowercase()).is_some()
                    || matches!(pair[1].to_ascii_lowercase(), 'k' | 'l' | 'm' | 'n' | 'o' | 'r'))
        });
        if !line.trim().is_empty()
            && (description_class || has_format_reference || formatted_text)
            && !result.contains(&line)
        {
            result.push(line);
        }
    }
    result
}

/// Recover formatted tooltip lines directly from a compiled legacy item class.
///
/// Legacy mods often ship without Java source. In those builds the tooltip strings
/// and TextFormatting enum references still live in the class constant pool and
/// bytecode for addInformation/appendHoverText.
fn read_compiled_lore_class_bytes(class_path: &Path) -> Option<Vec<u8>> {
    let path_text = class_path.to_string_lossy();
    if let Some((archive_path, entry_path)) = path_text.split_once("!/") {
        let file = fs::File::open(archive_path).ok()?;
        let mut archive = zip::ZipArchive::new(file).ok()?;
        let mut entry = archive.by_name(entry_path).ok()?;
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut bytes).ok()?;
        return Some(bytes);
    }
    fs::read(class_path).ok()
}

pub fn extract_compiled_legacy_lore(class_path: &Path) -> Vec<String> {
    let Some(bytes) = read_compiled_lore_class_bytes(class_path) else { return Vec::new(); };
    let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) else { return Vec::new(); };
    extract_compiled_legacy_lore_from_class(&class)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledItemInstance {
    pub class_name: String,
    pub registry_name: String,
    pub lore: Vec<String>,
}

#[derive(Debug, Clone)]
struct CompiledItemObject {
    class_name: String,
    registry_name: Option<String>,
    lore: Vec<String>,
}

#[derive(Debug, Clone)]
enum LoreValue {
    Text(String),
    Builder(String),
    Format(char),
    Item(CompiledItemObject),
    Unknown,
}

impl LoreValue {
    fn render(&self) -> String {
        match self {
            Self::Text(value) | Self::Builder(value) => value.clone(),
            Self::Format(code) => format!("§{code}"),
            Self::Item(_) | Self::Unknown => String::new(),
        }
    }

    fn append_to(&mut self, value: &LoreValue) {
        let suffix = value.render();
        match self {
            Self::Text(current) | Self::Builder(current) => current.push_str(&suffix),
            Self::Format(code) => {
                let mut current = format!("§{code}");
                current.push_str(&suffix);
                *self = Self::Text(current);
            }
            Self::Unknown => *self = Self::Text(suffix),
            Self::Item(_) => {}
        }
    }
}

fn pop_lore_value(stack: &mut Vec<LoreValue>) -> LoreValue {
    stack.pop().unwrap_or(LoreValue::Unknown)
}

fn compiled_lore_string(class: &crate::bytecode::ClassFile, operands: &[u8], wide: bool) -> LoreValue {
    let index = if wide && operands.len() >= 2 {
        u16::from_be_bytes([operands[0], operands[1]])
    } else {
        operands.first().copied().unwrap_or_default() as u16
    };
    match class.constant(index) {
        Some(crate::bytecode::ConstantValue::String(value)) if !value.contains('\u{0001}') => {
            LoreValue::Text(value)
        }
        _ => LoreValue::Unknown,
    }
}

fn record_compiled_lore_line(line: LoreValue, lines: &mut Vec<String>) {
    let rendered = line.render();
    if !rendered.trim().is_empty() && !lines.contains(&rendered) {
        lines.push(rendered);
    }
}

fn merge_direct_formatting_receiver(receiver: &LoreValue, value: &LoreValue) -> LoreValue {
    let LoreValue::Format(code) = receiver else {
        return value.clone();
    };
    let mut text = value.render();
    // Some older transformers emit the formatting constant adjacent to the
    // literal instead of materializing a StringBuilder. When the literal
    // already starts with a formatting pair, the explicit enum field is the
    // authoritative color for this tooltip entry.
    if text.starts_with('§') && text.len() >= 3 {
        let mut chars = text.chars();
        let _ = chars.next();
        let _ = chars.next();
        text = chars.collect();
    }
    LoreValue::Text(format!("§{code}{text}"))
}

fn extract_compiled_legacy_lore_from_class(class: &crate::bytecode::ClassFile) -> Vec<String> {
    use crate::bytecode::parse_method_descriptor;

    let mut result = Vec::new();
    for method in &class.methods {
        let name = method.name.to_ascii_lowercase();
        let descriptor = method.descriptor.to_ascii_lowercase();
        let tooltip_named = [
            "addinformation",
            "func_77624_a",
            "appendhovertext",
            "m_6792_",
        ].iter().any(|candidate| name == *candidate);
        if !tooltip_named && !descriptor.contains("java/util/list") {
            continue;
        }
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue; };

        // Track the portion of JVM values used by legacy tooltip code. javac
        // commonly builds entries with StringBuilder.append, stores partial
        // strings in locals, and passes only the finished value to List.add.
        let mut stack = Vec::<LoreValue>::new();
        let mut locals = vec![LoreValue::Unknown; code.max_locals.max(4) as usize];
        let mut method_lines = Vec::new();

        for instruction in instructions {
            let op = instruction.opcode;
            match op {
                0x12 => stack.push(compiled_lore_string(class, &instruction.operands, false)),
                0x13 => stack.push(compiled_lore_string(class, &instruction.operands, true)),
                0x01 | 0x02..=0x0f | 0x10 | 0x11 => stack.push(LoreValue::Unknown),

                // Local loads, including the compact _0.._3 forms.
                0x19 | 0x15..=0x18 => {
                    let index = instruction.operands.first().copied().unwrap_or_default() as usize;
                    stack.push(locals.get(index).cloned().unwrap_or(LoreValue::Unknown));
                }
                0x2a..=0x2d => {
                    let index = (op - 0x2a) as usize;
                    stack.push(locals.get(index).cloned().unwrap_or(LoreValue::Unknown));
                }
                0x1a..=0x29 => stack.push(LoreValue::Unknown),

                // Local stores.
                0x3a | 0x36..=0x39 => {
                    let index = instruction.operands.first().copied().unwrap_or_default() as usize;
                    let value = pop_lore_value(&mut stack);
                    if let Some(local) = locals.get_mut(index) { *local = value; }
                }
                0x4b..=0x4e => {
                    let index = (op - 0x4b) as usize;
                    let value = pop_lore_value(&mut stack);
                    if let Some(local) = locals.get_mut(index) { *local = value; }
                }
                0x3b..=0x4a => { let _ = pop_lore_value(&mut stack); }

                // Stack manipulation used by new StringBuilder expressions.
                0x57 => { let _ = pop_lore_value(&mut stack); }
                0x58 => { let _ = pop_lore_value(&mut stack); let _ = pop_lore_value(&mut stack); }
                0x59 => {
                    if let Some(value) = stack.last().cloned() { stack.push(value); }
                }
                0x5a => {
                    if stack.len() >= 2 {
                        let value = stack.pop().unwrap();
                        let below = stack.len() - 1;
                        stack.insert(below, value.clone());
                        stack.push(value);
                    }
                }
                0x5b..=0x5f => {
                    if let Some(value) = stack.last().cloned() { stack.push(value); }
                }

                // Formatting enum/static fields and StringBuilder allocation.
                0xb2 if instruction.operands.len() == 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let value = if let Some((owner, field, _)) = class.member_reference(index) {
                        let owner = owner.to_ascii_lowercase();
                        if owner.contains("textformatting")
                            || owner.contains("enumchatformatting")
                            || owner.contains("chatformatting")
                            || owner.ends_with("/formatting")
                            || owner.ends_with("/textfmt")
                        {
                            formatting_code(&field).map(LoreValue::Format).unwrap_or(LoreValue::Unknown)
                        } else {
                            LoreValue::Unknown
                        }
                    } else {
                        LoreValue::Unknown
                    };
                    stack.push(value);
                }
                0xb3 => { let _ = pop_lore_value(&mut stack); }
                0xb4 => {
                    let _ = pop_lore_value(&mut stack);
                    stack.push(LoreValue::Unknown);
                }
                0xb5 => { let _ = pop_lore_value(&mut stack); let _ = pop_lore_value(&mut stack); }
                0xbb if instruction.operands.len() == 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let owner = match class.constant_pool.get(index as usize).and_then(Option::as_ref) {
                        Some(crate::bytecode::ConstantPoolEntry::Class { name_index }) => {
                            class.utf8(*name_index).unwrap_or("").to_ascii_lowercase()
                        }
                        _ => String::new(),
                    };
                    if owner.ends_with("stringbuilder") || owner.ends_with("stringbuffer") {
                        stack.push(LoreValue::Builder(String::new()));
                    } else {
                        stack.push(LoreValue::Unknown);
                    }
                }

                // Resolve receiver/arguments and collect only values passed to List.add.
                0xb6 | 0xb7 | 0xb8 | 0xb9 if instruction.operands.len() >= 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let Some((owner, called, descriptor)) = class.member_reference(index) else {
                        stack.clear();
                        continue;
                    };
                    let Ok(signature) = parse_method_descriptor(&descriptor) else {
                        stack.clear();
                        continue;
                    };
                    let mut arguments = Vec::with_capacity(signature.argument_value_count());
                    for _ in 0..signature.argument_value_count() {
                        arguments.push(pop_lore_value(&mut stack));
                    }
                    arguments.reverse();
                    let is_static = op == 0xb8;
                    let receiver = if is_static { LoreValue::Unknown } else { pop_lore_value(&mut stack) };
                    let owner_lower = owner.to_ascii_lowercase();

                    if called == "literal" && is_static && owner_lower.ends_with("/component") {
                        // Component.literal(String) is the modern bytecode form
                        // used by NeoForge items and tooltip helper methods.
                        let value = arguments.first().map(LoreValue::render).unwrap_or_default();
                        stack.push(LoreValue::Text(value));
                    } else if called == "withStyle" {
                        let mut value = receiver.render();
                        if let Some(LoreValue::Format(code)) = arguments.first() {
                            if !value.starts_with(&format!("§{code}")) {
                                value = format!("§{code}{value}");
                            }
                        }
                        stack.push(LoreValue::Text(value));
                    } else if called == "<init>" && (owner_lower.ends_with("stringbuilder") || owner_lower.ends_with("stringbuffer")) {
                        let initial = arguments.first().map(LoreValue::render).unwrap_or_default();
                        // javac's duplicated reference remains on the stack after initialization.
                        if let Some(LoreValue::Builder(value)) = stack.last_mut() {
                            *value = initial;
                        }
                    } else if called == "add"
                        && (owner_lower.ends_with("/list")
                            || owner_lower.ends_with("/collection")
                            || owner_lower.ends_with("/arraylist"))
                    {
                        if let Some(value) = arguments.first() {
                            let line = merge_direct_formatting_receiver(&receiver, value);
                            record_compiled_lore_line(line, &mut method_lines);
                        }
                        if signature.return_type != crate::bytecode::JvmType::Void {
                            stack.push(LoreValue::Unknown);
                        }
                    } else if (owner_lower.ends_with("stringbuilder") || owner_lower.ends_with("stringbuffer"))
                        && called == "append"
                    {
                        let mut builder = receiver;
                        if let Some(argument) = arguments.first() {
                            builder.append_to(argument);
                        }
                        stack.push(builder);
                    } else if (owner_lower == "java/lang/string" || owner_lower.ends_with("/string"))
                        && called == "concat"
                    {
                        let mut combined = receiver;
                        if let Some(argument) = arguments.first() {
                            combined.append_to(argument);
                        }
                        stack.push(combined);
                    } else if called == "toString" {
                        stack.push(LoreValue::Text(receiver.render()));
                    } else if owner_lower == "java/lang/string" && called == "valueOf" {
                        stack.push(LoreValue::Text(arguments.first().map(LoreValue::render).unwrap_or_default()));
                    } else if signature.return_type != crate::bytecode::JvmType::Void {
                        stack.push(LoreValue::Unknown);
                    }
                }

                // Preserve both conditional tooltip alternatives without executing just one branch.
                0x99..=0x9e | 0xc6 | 0xc7 => { let _ = pop_lore_value(&mut stack); }
                0x9f..=0xa6 => { let _ = pop_lore_value(&mut stack); let _ = pop_lore_value(&mut stack); }
                0xaa | 0xab => { let _ = pop_lore_value(&mut stack); }

                // Casts preserve symbolic string values.
                0xc0 => {}
                0xc1 => { let _ = pop_lore_value(&mut stack); stack.push(LoreValue::Unknown); }

                0x84 | 0x00 | 0xa7 | 0xa8 | 0xa9 | 0xb1 | 0xac..=0xb0 | 0xc8 | 0xc9 => {}
                _ => {}
            }
        }

        for line in method_lines {
            if !result.contains(&line) {
                result.push(line);
            }
        }
    }
    result
}

fn simple_compiled_item_name(value: &str) -> String {
    value.rsplit('/').next().unwrap_or(value).rsplit('
    Some(match name.to_ascii_uppercase().as_str() {
        "BLACK" => '0',
        "DARK_BLUE" => '1',
        "DARK_GREEN" => '2',
        "DARK_AQUA" => '3',
        "DARK_RED" => '4',
        "DARK_PURPLE" => '5',
        "GOLD" => '6',
        "GRAY" => '7',
        "DARK_GRAY" => '8',
        "BLUE" => '9',
        "GREEN" => 'a',
        "AQUA" => 'b',
        "RED" => 'c',
        "LIGHT_PURPLE" => 'd',
        "YELLOW" => 'e',
        "WHITE" => 'f',
        "OBFUSCATED" => 'k',
        "BOLD" => 'l',
        "STRIKETHROUGH" => 'm',
        "UNDERLINE" => 'n',
        "ITALIC" => 'o',
        "RESET" => 'r',
        _ => return None,
    })
}

fn decode_java_string(raw: &str) -> String {
    let mut output = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            output.push(ch);
            continue;
        }
        let Some(escaped) = chars.next() else {
            output.push('\\');
            break;
        };
        match escaped {
            'n' => output.push('\n'),
            'r' => output.push('\r'),
            't' => output.push('\t'),
            'b' => output.push('\u{0008}'),
            'f' => output.push('\u{000c}'),
            '"' => output.push('"'),
            '\'' => output.push('\''),
            '\\' => output.push('\\'),
            'u' => {
                let mut digits = String::new();
                for _ in 0..4 {
                    if let Some(digit) = chars.next() { digits.push(digit); }
                }
                if let Ok(value) = u32::from_str_radix(&digits, 16) {
                    if let Some(value) = char::from_u32(value) {
                        output.push(value);
                    } else {
                        output.push_str("\\u");
                        output.push_str(&digits);
                    }
                } else {
                    output.push_str("\\u");
                    output.push_str(&digits);
                }
            }
            other => {
                // Preserve unknown Java escapes as written rather than losing
                // potentially meaningful mod-specific tooltip content.
                output.push('\\');
                output.push(other);
            }
        }
    }
    output
}

#[derive(Debug, Clone, Default)]
pub struct LegacyLanguageLoreIndex {
    descriptions: BTreeMap<String, Vec<String>>,
}

impl LegacyLanguageLoreIndex {
    /// Walk source roots once and index all English tooltip/description strings.
    pub fn load(source_roots: &[PathBuf], source_modid: &str) -> Self {
        let mut descriptions = BTreeMap::<String, Vec<String>>::new();
        let mut language_files = Vec::new();
        let mut java_files = Vec::new();

        for root in source_roots {
            if !root.exists() { continue; }
            for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
                if !entry.file_type().is_file() { continue; }
                let path = entry.into_path();
                let name = path.file_name().and_then(|value| value.to_str()).unwrap_or("");
                if path.extension().and_then(|value| value.to_str()).is_some_and(|value| value.eq_ignore_ascii_case("lang"))
                    && path.file_stem().and_then(|value| value.to_str()).is_some_and(|value| value.eq_ignore_ascii_case("en_us")) {
                    language_files.push(path);
                } else if name.eq_ignore_ascii_case("en_us.json") {
                    language_files.push(path);
                } else if path.extension().and_then(|value| value.to_str()).is_some_and(|value| value.eq_ignore_ascii_case("java")) {
                    java_files.push(path);
                }
            }
        }
        language_files.sort();
        java_files.sort();

        for path in language_files {
            let Ok(bytes) = fs::read(&path) else { continue };
            if path.extension().and_then(|value| value.to_str()).is_some_and(|value| value.eq_ignore_ascii_case("json")) {
                let Ok(Value::Object(values)) = serde_json::from_slice::<Value>(&bytes) else { continue };
                for (key, value) in values {
                    if let Some(value) = value.as_str() {
                        add_description(&mut descriptions, &key, value);
                    }
                }
            } else {
                let text = String::from_utf8_lossy(&bytes);
                for line in text.lines() {
                    let line = line.trim_start_matches('\u{feff}').trim();
                    if line.is_empty() || line.starts_with('#') { continue; }
                    let Some((key, value)) = line.split_once('=') else { continue };
                    add_description(&mut descriptions, key, &decode_java_string(value));
                }
            }
        }

        // Older Forge code often creates localization entries in Java instead
        // of packaging en_US.lang; recover addStringLocalization once per mod.
        let localize = crate::regex_cache::cached_regex(
            r#"(?is)\baddStringLocalization\s*\(\s*["']([^"']+)["']\s*,\s*["'](?:en_US|en_us)["']\s*,\s*["']((?:\\.|[^"'\\])*)["']\s*\)"#
        ).expect("static Java localization regex");
        for path in java_files {
            let Ok(bytes) = fs::read(path) else { continue };
            let source = crate::source::java::strip_java_comments(&String::from_utf8_lossy(&bytes));
            for capture in localize.captures_iter(&source) {
                let key = capture.get(1).map(|value| value.as_str()).unwrap_or("");
                let value = capture.get(2).map(|value| value.as_str()).unwrap_or("");
                add_description(&mut descriptions, key, &decode_java_string(value));
            }
        }

        let _ = source_modid;
        Self { descriptions }
    }

    /// Resolve pre-indexed descriptions for one registry entry without rescanning files.
    pub fn for_registry(&self, registry: &str) -> Vec<String> {
        let compact = compact_registry(registry);
        let mut variants = vec![compact.clone()];
        for suffix in ["ingot", "ore", "block", "item", "tool", "sword", "staff", "bow", "helmet", "chestplate", "leggings", "boots"] {
            if compact.ends_with(suffix) && compact.len() > suffix.len() {
                variants.push(compact[..compact.len() - suffix.len()].to_owned());
            }
        }
        let mut result = Vec::new();
        for variant in variants {
            if let Some(values) = self.descriptions.get(&variant) {
                for value in values {
                    if !result.contains(value) { result.push(value.clone()); }
                }
            }
        }
        result
    }
}

pub fn extract_language_descriptions(
    source_roots: &[PathBuf],
    registry: &str,
    source_modid: &str,
) -> Vec<String> {
    LegacyLanguageLoreIndex::load(source_roots, source_modid).for_registry(registry)
}

fn add_description(
    descriptions: &mut BTreeMap<String, Vec<String>>,
    translation_key: &str,
    value: &str,
) {
    if value.trim().is_empty() { return; }
    let lowered = translation_key.trim().to_ascii_lowercase();
    let tokens: Vec<&str> = lowered.split(['.', ':']).filter(|token| !token.is_empty()).collect();
    let is_description = tokens.iter().any(|token| {
        matches!(*token, "desc" | "description" | "tooltip" | "info")
    });
    if !is_description { return; }

    let mut candidates: Vec<&str> = tokens.clone();
    if candidates.last().is_some_and(|token| {
        matches!(*token, "name" | "desc" | "description" | "tooltip")
    }) {
        candidates.pop();
    }
    for candidate in candidates.into_iter()
        .filter(|token| !matches!(*token, "item" | "tile" | "block" | "entity" | "biome" | "dimension" | "tooltip"))
        .rev().take(2)
    {
        let key = compact_registry(candidate);
        if key.is_empty() { continue; }
        let values = descriptions.entry(key).or_default();
        let clean = value.trim().to_owned();
        if !values.contains(&clean) { values.push(clean); }
    }
}

fn compact_registry(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct LoreStyle {
    color: Option<&'static str>,
    bold: bool,
    italic: bool,
    underlined: bool,
    strikethrough: bool,
    obfuscated: bool,
}

pub fn lore_component_expressions(line: &str) -> Vec<String> {
    let mut output = Vec::new();
    let mut style = LoreStyle::default();
    let mut segment = String::new();
    let chars: Vec<char> = line.chars().collect();
    let mut index = 0usize;

    while index < chars.len() {
        let marker = chars[index];
        let ampersand_format_code = marker == '&' && chars.get(index + 1).is_some_and(|code| {
            color_name(code.to_ascii_lowercase()).is_some()
                || matches!(code.to_ascii_lowercase(), 'k' | 'l' | 'm' | 'n' | 'o' | 'r')
        });
        if (marker == '\u{00a7}' || ampersand_format_code) && index + 1 < chars.len() {
            flush_segment(&mut output, &mut segment, style);
            index += 1;
            let code = chars[index].to_ascii_lowercase();
            if let Some(color) = color_name(code) {
                style = LoreStyle { color: Some(color), ..LoreStyle::default() };
            } else {
                match code {
                    'k' => style.obfuscated = true,
                    'l' => style.bold = true,
                    'm' => style.strikethrough = true,
                    'n' => style.underlined = true,
                    'o' => style.italic = true,
                    'r' => style = LoreStyle::default(),
                    _ => {
                        segment.push('\u{00a7}');
                        segment.push(chars[index]);
                    }
                }
            }
        } else {
            segment.push(chars[index]);
        }
        index += 1;
    }
    flush_segment(&mut output, &mut segment, style);
    output
}

fn color_name(code: char) -> Option<&'static str> {
    Some(match code {
        '0' => "BLACK",
        '1' => "DARK_BLUE",
        '2' => "DARK_GREEN",
        '3' => "DARK_AQUA",
        '4' => "DARK_RED",
        '5' => "DARK_PURPLE",
        '6' => "GOLD",
        '7' => "GRAY",
        '8' => "DARK_GRAY",
        '9' => "BLUE",
        'a' => "GREEN",
        'b' => "AQUA",
        'c' => "RED",
        'd' => "LIGHT_PURPLE",
        'e' => "YELLOW",
        'f' => "WHITE",
        _ => return None,
    })
}

fn flush_segment(output: &mut Vec<String>, segment: &mut String, style: LoreStyle) {
    if segment.is_empty() { return; }
    let escaped = java_string_escape(segment);
    let mut expression = format!("Component.literal(\"{escaped}\")");
    let mut modifiers = Vec::new();
    if let Some(color) = style.color {
        modifiers.push(format!("withColor(ChatFormatting.{color})"));
    }
    if style.bold { modifiers.push("withBold(true)".to_owned()); }
    if style.italic { modifiers.push("withItalic(true)".to_owned()); }
    if style.underlined { modifiers.push("withUnderlined(true)".to_owned()); }
    if style.strikethrough { modifiers.push("withStrikethrough(true)".to_owned()); }
    if style.obfuscated { modifiers.push("withObfuscated(true)".to_owned()); }
    if !modifiers.is_empty() {
        expression.push_str(&format!(".withStyle(style -> style.{})", modifiers.join(".")));
    }
    output.push(expression);
    segment.clear();
}

fn java_string_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            ch if ch.is_control() => escaped.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => escaped.push(ch),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_legacy_tooltip_lines_and_all_vanilla_formatting_codes() {
        let source = r#"
            public void addInformation(List<String> tooltip) {
                tooltip.add(TextFormatting.GOLD + "Legendary " + EnumChatFormatting.BOLD + "Ruby");
                tooltip.add(ChatFormatting.ITALIC + "Ancient");
                tooltip.add(Formatting.DARK_PURPLE + "Magic" + Formatting.RESET + " power");
                tooltip.add(TextFormatting.STRIKETHROUGH + "Deprecated");
                list.add("Plain text");
                par1List.add(EnumChatFormatting.YELLOW + "Unique");
                tooltip.add(TextFormatting.GOLD + "Legendary " + EnumChatFormatting.BOLD + "Ruby");
            }
        "#;
        assert_eq!(
            extract_legacy_lore(source),
            vec![
                "§6Legendary §lRuby",
                "§oAncient",
                "§5Magic§r power",
                "§mDeprecated",
                "Plain text",
                "§eUnique",
            ]
        );
    }

    #[test]
    fn recognizes_standalone_and_prefixed_tooltip_collection_names() {
        let source = r#"
            public void addInformation(List<String> tooltip) {
                tooltip.add("Legacy tooltip");
            }
            public void appendHoverText(List<Component> tooltipComponents) {
                tooltipComponents.add(Component.literal("Modern tooltip")
                    .withStyle(ChatFormatting.GOLD));
            }
        "#;
        assert_eq!(
            extract_legacy_lore(source),
            vec!["Legacy tooltip", "§6Modern tooltip"]
        );
    }

    #[test]
    fn recovers_compiled_tooltip_strings_and_formatting_fields_in_bytecode_order() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 0,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("java/util/List".to_owned())),
                Some(ConstantPoolEntry::Class { name_index: 1 }),
                Some(ConstantPoolEntry::Utf8("add".to_owned())),
                Some(ConstantPoolEntry::Utf8("(Ljava/lang/Object;)Z".to_owned())),
                Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 }),
                Some(ConstantPoolEntry::InterfaceMethodref { class_index: 2, name_and_type_index: 5 }),
                Some(ConstantPoolEntry::Utf8("xol/lostinfinity/client/TextFmt".to_owned())),
                Some(ConstantPoolEntry::Class { name_index: 7 }),
                Some(ConstantPoolEntry::Utf8("Gold".to_owned())),
                Some(ConstantPoolEntry::Utf8("Ljava/lang/String;".to_owned())),
                Some(ConstantPoolEntry::NameAndType { name_index: 9, descriptor_index: 10 }),
                Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 11 }),
                Some(ConstantPoolEntry::Utf8("Filtration active".to_owned())),
                Some(ConstantPoolEntry::String { string_index: 13 }),
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0,
                name: "addInformation".to_owned(),
                descriptor: "(Ljava/util/List;)V".to_owned(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    code: vec![
                        0xb2, 0x00, 0x0c, // TextFormatting.RED
                        0x12, 0x0e,       // LDC "§cFiltration active"
                        0xb9, 0x00, 0x06, 0x01, 0x00, // List.add
                        0xb1,             // RETURN
                    ],
                    ..CodeAttribute::default()
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        assert_eq!(
            extract_compiled_legacy_lore_from_class(&class),
            vec!["§6Filtration active"]
        );
        class.methods.clear();
        assert!(extract_compiled_legacy_lore_from_class(&class).is_empty());
    }

    #[test]
    fn extracts_real_lost_infinity_formatted_item_lore_from_compiled_bytecode() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let class_path = fixture.join(
            "xol/lostinfinity/item/weapon/ItemAbyssalCurse.class"
        );
        let lore = extract_compiled_legacy_lore(&class_path);

        assert!(lore.iter().any(|line| {
            line.contains("Deals 100% Max Health Damage") && line.starts_with("§c")
        }), "the Red tooltip line should retain its legacy color: {lore:?}");
        assert!(lore.iter().any(|line| {
            line.contains("Applies Blood Toxin.") && line.starts_with("§2")
        }), "the Dark_Green tooltip line should retain its legacy color: {lore:?}");
        assert!(lore.iter().any(|line| {
            line.contains("If Blood Toxin is already applied")
                && line.starts_with("§6")
        }), "the Gold tooltip line should be retained: {lore:?}");
    }

    #[test]
    fn recovers_legacy_language_description_keys_and_java_localization_calls() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("source");
        let lang = root.join("assets/demo/lang/en_US.lang");
        std::fs::create_dir_all(lang.parent().unwrap()).unwrap();
        std::fs::write(&lang, "item.ruby_sword.desc=First translated line\nitem.ruby_sword.tooltip=Second translated line\nitem.ruby_sword.name=Ruby Sword\n").unwrap();
        let json_lang = root.join("assets/demo/lang/en_us.json");
        std::fs::write(&json_lang, r#"{"item.ruby_sword.description":"Third translated line","item.ruby_sword.name":"Ruby Sword"}"#).unwrap();
        std::fs::write(root.join("Localization.java"), r#"
            LanguageRegistry.instance().addStringLocalization("item.ruby_sword.info", "en_US", "Fourth translated line");
        "#).unwrap();

        let lore = extract_language_descriptions(&[root], "ruby_sword", "demo");
        assert_eq!(lore, vec![
            "First translated line",
            "Second translated line",
            "Third translated line",
            "Fourth translated line",
        ]);
    }

    #[test]
    fn turns_legacy_format_codes_into_native_component_styles() {
        let expressions = lore_component_expressions("§6Gold §lBold§r Plain §oItalic");
        assert_eq!(expressions.len(), 4);
        assert!(expressions[0].contains("ChatFormatting.GOLD"));
        assert!(expressions[1].contains("withBold(true)"));
        assert_eq!(expressions[2], "Component.literal(\" Plain \")");
        assert!(expressions[3].contains("withItalic(true)"));
        let ampersand = lore_component_expressions("&6Gold &lBold");
        assert_eq!(ampersand.len(), 2);
        assert!(ampersand[0].contains("ChatFormatting.GOLD"));
        assert!(ampersand[1].contains("withBold(true)"));
    }

    #[test]
    fn extracts_modern_component_literal_lore_with_styles_applied_after_the_text() {
        let source = r#"
            public void appendHoverText(List<Component> tooltip) {
                tooltipComponents.add(Component.literal("Legendary sword").withStyle(ChatFormatting.GOLD));
                tooltipComponents.add(Component.literal("Ancient").withStyle(style ->
                    style.withColor(ChatFormatting.DARK_PURPLE).withItalic(true)));
                tooltipComponents.add(Component.literal("Plain component"));
            }
        "#;
        assert_eq!(
            extract_legacy_lore(source),
            vec![
                "§6Legendary sword",
                "§5Ancient",
                "Plain component",
            ]
        );
    }

    #[test]
    fn preserves_escaped_java_strings_and_ignores_unrecognized_format_constants() {
        let source = r#"
            tooltip.add(TextFormatting.GOLD + "Line\nOne");
            tooltip.add(TextFormatting.NOT_A_REAL_CODE + "Fallback");
        "#;
        let lore = extract_legacy_lore(source);
        assert_eq!(lore[0], "§6Line\nOne");
        assert_eq!(lore[1], "Fallback");
    }
}
).next().unwrap_or(value).to_owned()
}

fn looks_like_registry_name(value: &str) -> bool {
    let value = value.trim().trim_matches('"').trim_matches('\'');
    !value.is_empty()
        && value.len() <= 128
        && !value.chars().any(char::is_whitespace)
        && value.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-' | '/' | ':'))
        && !value.to_ascii_lowercase().starts_with("assets/")
        && !value.to_ascii_lowercase().starts_with("textures/")
}

fn item_registration_field(descriptor: &str) -> bool {
    let lower = descriptor.to_ascii_lowercase();
    let field_type = lower.trim_start_matches('l').trim_end_matches(';');
    let simple = field_type.rsplit('/').next().unwrap_or(field_type);
    simple == "item"
        || ((simple.starts_with("item") || simple.ends_with("item")) && !simple.contains("stack"))
}

/// Walk static initializers to recover per-instance item registrations. Legacy
/// mods commonly initialize one ItemBasicDescription instance with a registry
/// name and tooltip, then publish that instance through a shared item list.
pub fn extract_compiled_item_instances(
    index: &crate::compiled_registry::CompiledRegistryIndex,
) -> Vec<CompiledItemInstance> {
    let mut instances = BTreeMap::<(String, String), CompiledItemInstance>::new();
    for class in index.parsed_classes.values() {
        for instance in extract_compiled_item_instances_from_class(class) {
            let key = (instance.class_name.clone(), instance.registry_name.clone());
            let entry = instances.entry(key).or_insert_with(|| instance.clone());
            for line in instance.lore {
                if !entry.lore.contains(&line) {
                    entry.lore.push(line);
                }
            }
        }
    }
    instances.into_values().collect()
}

fn extract_compiled_item_instances_from_class(
    class: &crate::bytecode::ClassFile,
) -> Vec<CompiledItemInstance> {
    use crate::bytecode::{parse_method_descriptor, JvmType};

    let mut found = BTreeMap::<(String, String), CompiledItemInstance>::new();
    for method in class.methods.iter().filter(|method| method.name == "<clinit>") {
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue };
        let mut stack = Vec::<LoreValue>::new();
        let mut locals = vec![LoreValue::Unknown; code.max_locals.max(4) as usize];

        for instruction in instructions {
            let op = instruction.opcode;
            match op {
                0x12 | 0x13 => stack.push(compiled_lore_string(
                    class, &instruction.operands, op == 0x13
                )),
                0x01 | 0x02..=0x11 => stack.push(LoreValue::Unknown),
                0x19 | 0x15..=0x18 => {
                    let slot = instruction.operands.first().copied().unwrap_or_default() as usize;
                    stack.push(locals.get(slot).cloned().unwrap_or(LoreValue::Unknown));
                }
                0x2a..=0x2d => {
                    let slot = (op - 0x2a) as usize;
                    stack.push(locals.get(slot).cloned().unwrap_or(LoreValue::Unknown));
                }
                0x1a..=0x29 => stack.push(LoreValue::Unknown),
                0x3a | 0x36..=0x39 => {
                    let slot = instruction.operands.first().copied().unwrap_or_default() as usize;
                    let value = pop_lore_value(&mut stack);
                    if let Some(local) = locals.get_mut(slot) { *local = value; }
                }
                0x4b..=0x4e => {
                    let slot = (op - 0x4b) as usize;
                    let value = pop_lore_value(&mut stack);
                    if let Some(local) = locals.get_mut(slot) { *local = value; }
                }
                0x3b..=0x4a => { let _ = pop_lore_value(&mut stack); }
                0x57 => { let _ = pop_lore_value(&mut stack); }
                0x58 => { let _ = pop_lore_value(&mut stack); let _ = pop_lore_value(&mut stack); }
                0x59 => {
                    if let Some(value) = stack.last().cloned() { stack.push(value); }
                }
                0x5a => {
                    if stack.len() >= 2 {
                        let top = pop_lore_value(&mut stack);
                        let below = stack.len() - 1;
                        stack.insert(below, top.clone());
                        stack.push(top);
                    }
                }
                0x5b..=0x5f => {
                    if let Some(value) = stack.last().cloned() { stack.push(value); }
                }
                0xb2 if instruction.operands.len() == 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let value = if let Some((owner, field, _)) = class.member_reference(index) {
                        let owner = owner.to_ascii_lowercase();
                        if owner.ends_with("/textfmt")
                            || owner.contains("textformatting")
                            || owner.contains("enumchatformatting")
                            || owner.contains("chatformatting")
                            || owner.ends_with("/formatting")
                        {
                            formatting_code(&field).map(LoreValue::Format).unwrap_or(LoreValue::Unknown)
                        } else {
                            LoreValue::Unknown
                        }
                    } else {
                        LoreValue::Unknown
                    };
                    stack.push(value);
                }
                0xb3 if instruction.operands.len() == 2 => {
                    let value = pop_lore_value(&mut stack);
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    if let (Some((_, _, descriptor)), LoreValue::Item(item)) =
                        (class.member_reference(index), value)
                    {
                        if item_registration_field(&descriptor) {
                            if let Some(registry_name) = item.registry_name {
                                let key = (item.class_name.clone(), registry_name.clone());
                                let entry = found.entry(key).or_insert_with(|| CompiledItemInstance {
                                    class_name: simple_compiled_item_name(&item.class_name),
                                    registry_name,
                                    lore: Vec::new(),
                                });
                                for line in item.lore {
                                    if !line.trim().is_empty() && !entry.lore.contains(&line) {
                                        entry.lore.push(line);
                                    }
                                }
                            }
                        }
                    }
                }
                0xb4 => {
                    let _ = pop_lore_value(&mut stack);
                    stack.push(LoreValue::Unknown);
                }
                0xb5 => { let _ = pop_lore_value(&mut stack); let _ = pop_lore_value(&mut stack); }
                0xbb if instruction.operands.len() == 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let owner = match class.constant_pool.get(index as usize).and_then(Option::as_ref) {
                        Some(crate::bytecode::ConstantPoolEntry::Class { name_index }) => {
                            class.utf8(*name_index).unwrap_or("").to_owned()
                        }
                        _ => String::new(),
                    };
                    if owner.to_ascii_lowercase().ends_with("stringbuilder")
                        || owner.to_ascii_lowercase().ends_with("stringbuffer")
                    {
                        stack.push(LoreValue::Builder(String::new()));
                    } else {
                        stack.push(LoreValue::Item(CompiledItemObject {
                            class_name: owner,
                            registry_name: None,
                            lore: Vec::new(),
                        }));
                    }
                }
                0xb6 | 0xb7 | 0xb8 | 0xb9 if instruction.operands.len() >= 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let Some((owner, called, descriptor)) = class.member_reference(index) else {
                        stack.clear();
                        continue;
                    };
                    let Ok(signature) = parse_method_descriptor(&descriptor) else {
                        stack.clear();
                        continue;
                    };
                    let mut arguments = Vec::with_capacity(signature.argument_value_count());
                    for _ in 0..signature.argument_value_count() {
                        arguments.push(pop_lore_value(&mut stack));
                    }
                    arguments.reverse();
                    let is_static = op == 0xb8;
                    let receiver = if is_static { LoreValue::Unknown } else { pop_lore_value(&mut stack) };
                    let owner_lower = owner.to_ascii_lowercase();

                    if is_static && owner_lower.ends_with("/textfmt") && called.eq_ignore_ascii_case("format") {
                        // TextFmt.format converts ampersand codes at runtime; keep
                        // the raw marker because native lore components accept it.
                        stack.push(LoreValue::Text(arguments.first().map(LoreValue::render).unwrap_or_default()));
                    } else if called == "<init>"
                        && (owner_lower.ends_with("stringbuilder") || owner_lower.ends_with("stringbuffer"))
                    {
                        let initial = arguments.first().map(LoreValue::render).unwrap_or_default();
                        if let Some(LoreValue::Builder(value)) = stack.last_mut() {
                            *value = initial;
                        }
                    } else if called == "<init>" {
                        if let LoreValue::Item(mut item) = receiver {
                            let registry_position = arguments.iter().position(|argument| {
                                matches!(argument, LoreValue::Text(value) if looks_like_registry_name(value))
                            });
                            if let Some(position) = registry_position {
                                item.registry_name = arguments.get(position).map(LoreValue::render);
                                let item_type = item.class_name.to_ascii_lowercase();
                                let description_class = item_type.contains("description")
                                    || item_type.contains("tooltip")
                                    || owner_lower.contains("description")
                                    || owner_lower.contains("tooltip");
                                let has_format_marker = arguments.iter().skip(position + 1).any(|argument| {
                                    let text = argument.render();
                                    text.contains('§') || text.chars().collect::<Vec<_>>().windows(2).any(|pair| {
                                        pair[0] == '&'
                                            && (color_name(pair[1].to_ascii_lowercase()).is_some()
                                                || matches!(pair[1].to_ascii_lowercase(), 'k' | 'l' | 'm' | 'n' | 'o' | 'r'))
                                    })
                                });
                                if description_class || has_format_marker {
                                    for argument in arguments.iter().skip(position + 1) {
                                        let line = argument.render();
                                        if !line.trim().is_empty() && !item.lore.contains(&line) {
                                            item.lore.push(line);
                                        }
                                    }
                                }
                                // Javac keeps the duplicated uninitialized reference below
                                // the constructor arguments. Update it with the recovered fields.
                                if let Some(LoreValue::Item(pending)) = stack.last_mut() {
                                    if pending.class_name == item.class_name {
                                        *pending = item;
                                    }
                                } else {
                                    stack.push(LoreValue::Item(item));
                                }
                            }
                        }
                    } else if (owner_lower.ends_with("stringbuilder") || owner_lower.ends_with("stringbuffer"))
                        && called == "append"
                    {
                        let mut builder = receiver;
                        if let Some(argument) = arguments.first() {
                            builder.append_to(argument);
                        }
                        stack.push(builder);
                    } else if (owner_lower == "java/lang/string" || owner_lower.ends_with("/string"))
                        && called == "concat"
                    {
                        let mut combined = receiver;
                        if let Some(argument) = arguments.first() {
                            combined.append_to(argument);
                        }
                        stack.push(combined);
                    } else if called == "toString" {
                        stack.push(LoreValue::Text(receiver.render()));
                    } else if owner_lower == "java/lang/string" && called == "valueOf" {
                        stack.push(LoreValue::Text(arguments.first().map(LoreValue::render).unwrap_or_default()));
                    } else if signature.return_type != JvmType::Void {
                        stack.push(LoreValue::Unknown);
                    }
                }
                0x99..=0x9e | 0xc6 | 0xc7 => { let _ = pop_lore_value(&mut stack); }
                0x9f..=0xa6 => { let _ = pop_lore_value(&mut stack); let _ = pop_lore_value(&mut stack); }
                0xaa | 0xab => { let _ = pop_lore_value(&mut stack); }
                0xc0 => {}
                0xc1 => { let _ = pop_lore_value(&mut stack); stack.push(LoreValue::Unknown); }
                0x84 | 0x00 | 0xa7 | 0xa8 | 0xa9 | 0xb1 | 0xac..=0xb0 | 0xc8 | 0xc9 => {}
                _ => {}
            }
        }
    }
    found.into_values().collect()
}

fn formatting_code(name: &str) -> Option<char> {
    Some(match name.to_ascii_uppercase().as_str() {
        "BLACK" => '0',
        "DARK_BLUE" => '1',
        "DARK_GREEN" => '2',
        "DARK_AQUA" => '3',
        "DARK_RED" => '4',
        "DARK_PURPLE" => '5',
        "GOLD" => '6',
        "GRAY" => '7',
        "DARK_GRAY" => '8',
        "BLUE" => '9',
        "GREEN" => 'a',
        "AQUA" => 'b',
        "RED" => 'c',
        "LIGHT_PURPLE" => 'd',
        "YELLOW" => 'e',
        "WHITE" => 'f',
        "OBFUSCATED" => 'k',
        "BOLD" => 'l',
        "STRIKETHROUGH" => 'm',
        "UNDERLINE" => 'n',
        "ITALIC" => 'o',
        "RESET" => 'r',
        _ => return None,
    })
}

fn decode_java_string(raw: &str) -> String {
    let mut output = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            output.push(ch);
            continue;
        }
        let Some(escaped) = chars.next() else {
            output.push('\\');
            break;
        };
        match escaped {
            'n' => output.push('\n'),
            'r' => output.push('\r'),
            't' => output.push('\t'),
            'b' => output.push('\u{0008}'),
            'f' => output.push('\u{000c}'),
            '"' => output.push('"'),
            '\'' => output.push('\''),
            '\\' => output.push('\\'),
            'u' => {
                let mut digits = String::new();
                for _ in 0..4 {
                    if let Some(digit) = chars.next() { digits.push(digit); }
                }
                if let Ok(value) = u32::from_str_radix(&digits, 16) {
                    if let Some(value) = char::from_u32(value) {
                        output.push(value);
                    } else {
                        output.push_str("\\u");
                        output.push_str(&digits);
                    }
                } else {
                    output.push_str("\\u");
                    output.push_str(&digits);
                }
            }
            other => {
                // Preserve unknown Java escapes as written rather than losing
                // potentially meaningful mod-specific tooltip content.
                output.push('\\');
                output.push(other);
            }
        }
    }
    output
}

#[derive(Debug, Clone, Default)]
pub struct LegacyLanguageLoreIndex {
    descriptions: BTreeMap<String, Vec<String>>,
}

impl LegacyLanguageLoreIndex {
    /// Walk source roots once and index all English tooltip/description strings.
    pub fn load(source_roots: &[PathBuf], source_modid: &str) -> Self {
        let mut descriptions = BTreeMap::<String, Vec<String>>::new();
        let mut language_files = Vec::new();
        let mut java_files = Vec::new();

        for root in source_roots {
            if !root.exists() { continue; }
            for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
                if !entry.file_type().is_file() { continue; }
                let path = entry.into_path();
                let name = path.file_name().and_then(|value| value.to_str()).unwrap_or("");
                if path.extension().and_then(|value| value.to_str()).is_some_and(|value| value.eq_ignore_ascii_case("lang"))
                    && path.file_stem().and_then(|value| value.to_str()).is_some_and(|value| value.eq_ignore_ascii_case("en_us")) {
                    language_files.push(path);
                } else if name.eq_ignore_ascii_case("en_us.json") {
                    language_files.push(path);
                } else if path.extension().and_then(|value| value.to_str()).is_some_and(|value| value.eq_ignore_ascii_case("java")) {
                    java_files.push(path);
                }
            }
        }
        language_files.sort();
        java_files.sort();

        for path in language_files {
            let Ok(bytes) = fs::read(&path) else { continue };
            if path.extension().and_then(|value| value.to_str()).is_some_and(|value| value.eq_ignore_ascii_case("json")) {
                let Ok(Value::Object(values)) = serde_json::from_slice::<Value>(&bytes) else { continue };
                for (key, value) in values {
                    if let Some(value) = value.as_str() {
                        add_description(&mut descriptions, &key, value);
                    }
                }
            } else {
                let text = String::from_utf8_lossy(&bytes);
                for line in text.lines() {
                    let line = line.trim_start_matches('\u{feff}').trim();
                    if line.is_empty() || line.starts_with('#') { continue; }
                    let Some((key, value)) = line.split_once('=') else { continue };
                    add_description(&mut descriptions, key, &decode_java_string(value));
                }
            }
        }

        // Older Forge code often creates localization entries in Java instead
        // of packaging en_US.lang; recover addStringLocalization once per mod.
        let localize = crate::regex_cache::cached_regex(
            r#"(?is)\baddStringLocalization\s*\(\s*["']([^"']+)["']\s*,\s*["'](?:en_US|en_us)["']\s*,\s*["']((?:\\.|[^"'\\])*)["']\s*\)"#
        ).expect("static Java localization regex");
        for path in java_files {
            let Ok(bytes) = fs::read(path) else { continue };
            let source = crate::source::java::strip_java_comments(&String::from_utf8_lossy(&bytes));
            for capture in localize.captures_iter(&source) {
                let key = capture.get(1).map(|value| value.as_str()).unwrap_or("");
                let value = capture.get(2).map(|value| value.as_str()).unwrap_or("");
                add_description(&mut descriptions, key, &decode_java_string(value));
            }
        }

        let _ = source_modid;
        Self { descriptions }
    }

    /// Resolve pre-indexed descriptions for one registry entry without rescanning files.
    pub fn for_registry(&self, registry: &str) -> Vec<String> {
        let compact = compact_registry(registry);
        let mut variants = vec![compact.clone()];
        for suffix in ["ingot", "ore", "block", "item", "tool", "sword", "staff", "bow", "helmet", "chestplate", "leggings", "boots"] {
            if compact.ends_with(suffix) && compact.len() > suffix.len() {
                variants.push(compact[..compact.len() - suffix.len()].to_owned());
            }
        }
        let mut result = Vec::new();
        for variant in variants {
            if let Some(values) = self.descriptions.get(&variant) {
                for value in values {
                    if !result.contains(value) { result.push(value.clone()); }
                }
            }
        }
        result
    }
}

pub fn extract_language_descriptions(
    source_roots: &[PathBuf],
    registry: &str,
    source_modid: &str,
) -> Vec<String> {
    LegacyLanguageLoreIndex::load(source_roots, source_modid).for_registry(registry)
}

fn add_description(
    descriptions: &mut BTreeMap<String, Vec<String>>,
    translation_key: &str,
    value: &str,
) {
    if value.trim().is_empty() { return; }
    let lowered = translation_key.trim().to_ascii_lowercase();
    let tokens: Vec<&str> = lowered.split(['.', ':']).filter(|token| !token.is_empty()).collect();
    let is_description = tokens.iter().any(|token| {
        matches!(*token, "desc" | "description" | "tooltip" | "info")
    });
    if !is_description { return; }

    let mut candidates: Vec<&str> = tokens.clone();
    if candidates.last().is_some_and(|token| {
        matches!(*token, "name" | "desc" | "description" | "tooltip")
    }) {
        candidates.pop();
    }
    for candidate in candidates.into_iter()
        .filter(|token| !matches!(*token, "item" | "tile" | "block" | "entity" | "biome" | "dimension" | "tooltip"))
        .rev().take(2)
    {
        let key = compact_registry(candidate);
        if key.is_empty() { continue; }
        let values = descriptions.entry(key).or_default();
        let clean = value.trim().to_owned();
        if !values.contains(&clean) { values.push(clean); }
    }
}

fn compact_registry(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct LoreStyle {
    color: Option<&'static str>,
    bold: bool,
    italic: bool,
    underlined: bool,
    strikethrough: bool,
    obfuscated: bool,
}

pub fn lore_component_expressions(line: &str) -> Vec<String> {
    let mut output = Vec::new();
    let mut style = LoreStyle::default();
    let mut segment = String::new();
    let chars: Vec<char> = line.chars().collect();
    let mut index = 0usize;

    while index < chars.len() {
        let marker = chars[index];
        let ampersand_format_code = marker == '&' && chars.get(index + 1).is_some_and(|code| {
            color_name(code.to_ascii_lowercase()).is_some()
                || matches!(code.to_ascii_lowercase(), 'k' | 'l' | 'm' | 'n' | 'o' | 'r')
        });
        if (marker == '\u{00a7}' || ampersand_format_code) && index + 1 < chars.len() {
            flush_segment(&mut output, &mut segment, style);
            index += 1;
            let code = chars[index].to_ascii_lowercase();
            if let Some(color) = color_name(code) {
                style = LoreStyle { color: Some(color), ..LoreStyle::default() };
            } else {
                match code {
                    'k' => style.obfuscated = true,
                    'l' => style.bold = true,
                    'm' => style.strikethrough = true,
                    'n' => style.underlined = true,
                    'o' => style.italic = true,
                    'r' => style = LoreStyle::default(),
                    _ => {
                        segment.push('\u{00a7}');
                        segment.push(chars[index]);
                    }
                }
            }
        } else {
            segment.push(chars[index]);
        }
        index += 1;
    }
    flush_segment(&mut output, &mut segment, style);
    output
}

fn color_name(code: char) -> Option<&'static str> {
    Some(match code {
        '0' => "BLACK",
        '1' => "DARK_BLUE",
        '2' => "DARK_GREEN",
        '3' => "DARK_AQUA",
        '4' => "DARK_RED",
        '5' => "DARK_PURPLE",
        '6' => "GOLD",
        '7' => "GRAY",
        '8' => "DARK_GRAY",
        '9' => "BLUE",
        'a' => "GREEN",
        'b' => "AQUA",
        'c' => "RED",
        'd' => "LIGHT_PURPLE",
        'e' => "YELLOW",
        'f' => "WHITE",
        _ => return None,
    })
}

fn flush_segment(output: &mut Vec<String>, segment: &mut String, style: LoreStyle) {
    if segment.is_empty() { return; }
    let escaped = java_string_escape(segment);
    let mut expression = format!("Component.literal(\"{escaped}\")");
    let mut modifiers = Vec::new();
    if let Some(color) = style.color {
        modifiers.push(format!("withColor(ChatFormatting.{color})"));
    }
    if style.bold { modifiers.push("withBold(true)".to_owned()); }
    if style.italic { modifiers.push("withItalic(true)".to_owned()); }
    if style.underlined { modifiers.push("withUnderlined(true)".to_owned()); }
    if style.strikethrough { modifiers.push("withStrikethrough(true)".to_owned()); }
    if style.obfuscated { modifiers.push("withObfuscated(true)".to_owned()); }
    if !modifiers.is_empty() {
        expression.push_str(&format!(".withStyle(style -> style.{})", modifiers.join(".")));
    }
    output.push(expression);
    segment.clear();
}

fn java_string_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            ch if ch.is_control() => escaped.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => escaped.push(ch),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_legacy_tooltip_lines_and_all_vanilla_formatting_codes() {
        let source = r#"
            public void addInformation(List<String> tooltip) {
                tooltip.add(TextFormatting.GOLD + "Legendary " + EnumChatFormatting.BOLD + "Ruby");
                tooltip.add(ChatFormatting.ITALIC + "Ancient");
                tooltip.add(Formatting.DARK_PURPLE + "Magic" + Formatting.RESET + " power");
                tooltip.add(TextFormatting.STRIKETHROUGH + "Deprecated");
                list.add("Plain text");
                par1List.add(EnumChatFormatting.YELLOW + "Unique");
                tooltip.add(TextFormatting.GOLD + "Legendary " + EnumChatFormatting.BOLD + "Ruby");
            }
        "#;
        assert_eq!(
            extract_legacy_lore(source),
            vec![
                "§6Legendary §lRuby",
                "§oAncient",
                "§5Magic§r power",
                "§mDeprecated",
                "Plain text",
                "§eUnique",
            ]
        );
    }

    #[test]
    fn recognizes_standalone_and_prefixed_tooltip_collection_names() {
        let source = r#"
            public void addInformation(List<String> tooltip) {
                tooltip.add("Legacy tooltip");
            }
            public void appendHoverText(List<Component> tooltipComponents) {
                tooltipComponents.add(Component.literal("Modern tooltip")
                    .withStyle(ChatFormatting.GOLD));
            }
        "#;
        assert_eq!(
            extract_legacy_lore(source),
            vec!["Legacy tooltip", "§6Modern tooltip"]
        );
    }

    #[test]
    fn recovers_compiled_tooltip_strings_and_formatting_fields_in_bytecode_order() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 0,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("java/util/List".to_owned())),
                Some(ConstantPoolEntry::Class { name_index: 1 }),
                Some(ConstantPoolEntry::Utf8("add".to_owned())),
                Some(ConstantPoolEntry::Utf8("(Ljava/lang/Object;)Z".to_owned())),
                Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 }),
                Some(ConstantPoolEntry::InterfaceMethodref { class_index: 2, name_and_type_index: 5 }),
                Some(ConstantPoolEntry::Utf8("xol/lostinfinity/client/TextFmt".to_owned())),
                Some(ConstantPoolEntry::Class { name_index: 7 }),
                Some(ConstantPoolEntry::Utf8("Gold".to_owned())),
                Some(ConstantPoolEntry::Utf8("Ljava/lang/String;".to_owned())),
                Some(ConstantPoolEntry::NameAndType { name_index: 9, descriptor_index: 10 }),
                Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 11 }),
                Some(ConstantPoolEntry::Utf8("Filtration active".to_owned())),
                Some(ConstantPoolEntry::String { string_index: 13 }),
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0,
                name: "addInformation".to_owned(),
                descriptor: "(Ljava/util/List;)V".to_owned(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    code: vec![
                        0xb2, 0x00, 0x0c, // TextFormatting.RED
                        0x12, 0x0e,       // LDC "§cFiltration active"
                        0xb9, 0x00, 0x06, 0x01, 0x00, // List.add
                        0xb1,             // RETURN
                    ],
                    ..CodeAttribute::default()
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        assert_eq!(
            extract_compiled_legacy_lore_from_class(&class),
            vec!["§6Filtration active"]
        );
        class.methods.clear();
        assert!(extract_compiled_legacy_lore_from_class(&class).is_empty());
    }

    #[test]
    fn extracts_real_lost_infinity_formatted_item_lore_from_compiled_bytecode() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let class_path = fixture.join(
            "xol/lostinfinity/item/weapon/ItemAbyssalCurse.class"
        );
        let lore = extract_compiled_legacy_lore(&class_path);

        assert!(lore.iter().any(|line| {
            line.contains("Deals 100% Max Health Damage") && line.starts_with("§c")
        }), "the Red tooltip line should retain its legacy color: {lore:?}");
        assert!(lore.iter().any(|line| {
            line.contains("Applies Blood Toxin.") && line.starts_with("§2")
        }), "the Dark_Green tooltip line should retain its legacy color: {lore:?}");
        assert!(lore.iter().any(|line| {
            line.contains("If Blood Toxin is already applied")
                && line.starts_with("§6")
        }), "the Gold tooltip line should be retained: {lore:?}");
    }

    #[test]
    fn recovers_legacy_language_description_keys_and_java_localization_calls() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("source");
        let lang = root.join("assets/demo/lang/en_US.lang");
        std::fs::create_dir_all(lang.parent().unwrap()).unwrap();
        std::fs::write(&lang, "item.ruby_sword.desc=First translated line\nitem.ruby_sword.tooltip=Second translated line\nitem.ruby_sword.name=Ruby Sword\n").unwrap();
        let json_lang = root.join("assets/demo/lang/en_us.json");
        std::fs::write(&json_lang, r#"{"item.ruby_sword.description":"Third translated line","item.ruby_sword.name":"Ruby Sword"}"#).unwrap();
        std::fs::write(root.join("Localization.java"), r#"
            LanguageRegistry.instance().addStringLocalization("item.ruby_sword.info", "en_US", "Fourth translated line");
        "#).unwrap();

        let lore = extract_language_descriptions(&[root], "ruby_sword", "demo");
        assert_eq!(lore, vec![
            "First translated line",
            "Second translated line",
            "Third translated line",
            "Fourth translated line",
        ]);
    }

    #[test]
    fn turns_legacy_format_codes_into_native_component_styles() {
        let expressions = lore_component_expressions("§6Gold §lBold§r Plain §oItalic");
        assert_eq!(expressions.len(), 4);
        assert!(expressions[0].contains("ChatFormatting.GOLD"));
        assert!(expressions[1].contains("withBold(true)"));
        assert_eq!(expressions[2], "Component.literal(\" Plain \")");
        assert!(expressions[3].contains("withItalic(true)"));
        let ampersand = lore_component_expressions("&6Gold &lBold");
        assert_eq!(ampersand.len(), 2);
        assert!(ampersand[0].contains("ChatFormatting.GOLD"));
        assert!(ampersand[1].contains("withBold(true)"));
    }

    #[test]
    fn extracts_modern_component_literal_lore_with_styles_applied_after_the_text() {
        let source = r#"
            public void appendHoverText(List<Component> tooltip) {
                tooltipComponents.add(Component.literal("Legendary sword").withStyle(ChatFormatting.GOLD));
                tooltipComponents.add(Component.literal("Ancient").withStyle(style ->
                    style.withColor(ChatFormatting.DARK_PURPLE).withItalic(true)));
                tooltipComponents.add(Component.literal("Plain component"));
            }
        "#;
        assert_eq!(
            extract_legacy_lore(source),
            vec![
                "§6Legendary sword",
                "§5Ancient",
                "Plain component",
            ]
        );
    }

    #[test]
    fn preserves_escaped_java_strings_and_ignores_unrecognized_format_constants() {
        let source = r#"
            tooltip.add(TextFormatting.GOLD + "Line\nOne");
            tooltip.add(TextFormatting.NOT_A_REAL_CODE + "Fallback");
        "#;
        let lore = extract_legacy_lore(source);
        assert_eq!(lore[0], "§6Line\nOne");
        assert_eq!(lore[1], "Fallback");
    }

    #[test]
    fn extracts_shared_item_description_constructor_lore_by_registry() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/init/ItemInit.class");
        let class = crate::bytecode::ClassFile::parse(&std::fs::read(fixture).unwrap()).unwrap();
        let items = extract_compiled_item_instances_from_class(&class);

        let smoldering = items.iter().find(|item| item.registry_name == "smoldering_ghasttear")
            .expect("ItemInit must publish the shared description item instance");
        assert!(smoldering.lore.iter().any(|line| {
            line.contains("Use a Water Bucket") && line.starts_with("&c")
        }), "TextFmt.format constructor text should preserve its raw marker: {:?}", smoldering.lore);

        let supercharged = items.iter().find(|item| item.registry_name == "superchargedcell")
            .expect("ItemInit must publish the second shared description item instance");
        assert!(supercharged.lore.iter().any(|line| {
            line.contains("Use Mechanical Power Cells") && line.starts_with("§2")
        }), "TextFmt.Dark_Green constructor text should become a section code: {:?}", supercharged.lore);
    }

    #[test]
    fn parses_textfmt_constructor_expressions_from_source() {
        let lore = extract_legacy_constructor_lore(
            "ItemBasicDescription",
            &[
                r#"TextFmt.Green + "Use deviant milk on a fully enraged Slime Strider""#.to_owned(),
                r#"TextFmt.format("&cUse a Water Bucket on a Ghast")"#.to_owned(),
            ],
        );
        assert_eq!(lore, vec![
            "§aUse deviant milk on a fully enraged Slime Strider",
            "&cUse a Water Bucket on a Ghast",
        ]);
    }

}
