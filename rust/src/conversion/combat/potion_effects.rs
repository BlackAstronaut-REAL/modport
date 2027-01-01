//! Source and compiled discovery for legacy potion/effect definitions.

use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};
use crate::conversion::combat::plan::NativeLegacyPotionEffect;

/// Recover legacy custom potion/effect registry definitions from static fields.
/// The constructor shape is intentionally generic: name, negative flag, color, and
/// status-icon coordinates, rather than matching a particular mod or class name.
pub fn discover_legacy_potion_effects(
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeLegacyPotionEffect> {
    let declaration = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\bstatic\s+(?:final\s+)?[A-Za-z_$][A-Za-z0-9_$.<>]*\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*new\s+[A-Za-z_$][A-Za-z0-9_$.]*\s*\(\s*"([^"]+)"\s*,\s*(true|false)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*\)"#
    ).unwrap();
    let mut effects = BTreeMap::<String, NativeLegacyPotionEffect>::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            if !source.contains("Potion") && !source.contains("Effect") { continue; }
            let source = crate::source::java::strip_java_comments(&source);
            for capture in declaration.captures_iter(&source) {
                let Some(field_name) = capture.get(1).map(|value| value.as_str().to_owned()) else { continue; };
                let Some(raw_id) = capture.get(2).map(|value| value.as_str()) else { continue; };
                let registry_name = raw_id.rsplit(':').next().unwrap_or(raw_id).trim().to_ascii_lowercase();
                if registry_name.is_empty() { continue; }
                let Some(negative_lost_effect) = capture.get(3).map(|value| value.as_str().eq_ignore_ascii_case("true")) else { continue; };
                let Some(liquid_color) = capture.get(4).and_then(|value| value.as_str().parse::<i32>().ok()) else { continue; };
                let Some(icon_x) = capture.get(5).and_then(|value| value.as_str().parse::<i32>().ok()) else { continue; };
                let Some(icon_y) = capture.get(6).and_then(|value| value.as_str().parse::<i32>().ok()) else { continue; };
                effects.entry(registry_name.clone()).or_insert(NativeLegacyPotionEffect {
                    field_name, registry_name, negative_lost_effect, liquid_color, icon_x, icon_y,
                });
            }
        }
    }
    for effect in discover_compiled_legacy_potion_effects(class_files) {
        effects.entry(effect.registry_name.clone()).or_insert(effect);
    }
    effects.into_values().collect()
}

#[derive(Clone)]
enum PotionClassValue {
    Object(Option<NativeLegacyPotionEffect>),
    String(String),
    Integer(i32),
}

fn potion_class_integer(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some((instruction.opcode - 0x03) as i32),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 => Some(i16::from_be_bytes([
            instruction.operands[0], instruction.operands[1],
        ]) as i32),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Reconstruct static legacy Potion fields from their class initializer. The
/// scanner follows JVM stack operations around constructor calls rather than
/// depending on decompiled source text or a mod-specific class name.
fn discover_compiled_legacy_potion_effects(
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeLegacyPotionEffect> {
    let mut effects = BTreeMap::<String, NativeLegacyPotionEffect>::new();
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let Some(initializer) = class.methods.iter().find(|method| method.name == "<clinit>") else {
            continue;
        };
        let Some(code) = initializer.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        let mut stack = Vec::<PotionClassValue>::new();

        for instruction in &instructions {
            match instruction.opcode {
                // new / dup preserve the constructor receiver while its arguments
                // are evaluated, as in: new PotionBasic; dup; ldc name; ...
                0xbb if instruction.operands.len() >= 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let class_name = class.class_name(index).unwrap_or_default().to_owned();
                    stack.push(PotionClassValue::Object(None));
                    let _ = class_name;
                }
                0x59 => {
                    if let Some(value) = stack.last().cloned() {
                        stack.push(value);
                    }
                }
                0x12 | 0x13 => {
                    let index = if instruction.opcode == 0x12 {
                        *instruction.operands.first().unwrap_or(&0) as u16
                    } else if instruction.operands.len() >= 2 {
                        u16::from_be_bytes([instruction.operands[0], instruction.operands[1]])
                    } else { continue; };
                    if let Some(value) = class.string_constant(index) {
                        stack.push(PotionClassValue::String(value.to_owned()));
                    } else if let Some(ConstantValue::Integer(value)) = class.constant(index) {
                        stack.push(PotionClassValue::Integer(value));
                    } else {
                        stack.clear();
                    }
                }
                0x02..=0x08 | 0x10 | 0x11 => {
                    if let Some(value) = potion_class_integer(&class, instruction) {
                        stack.push(PotionClassValue::Integer(value));
                    }
                }
                0xb7 if instruction.operands.len() >= 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let Some((owner, name, descriptor)) = class.member_reference(index) else {
                        stack.clear();
                        continue;
                    };
                    if name != "<init>" || descriptor != "(Ljava/lang/String;ZIII)V" {
                        stack.clear();
                        continue;
                    }
                    let _constructor_owner = owner;
                    let Some(PotionClassValue::Integer(icon_y)) = stack.pop() else { stack.clear(); continue; };
                    let Some(PotionClassValue::Integer(icon_x)) = stack.pop() else { stack.clear(); continue; };
                    let Some(PotionClassValue::Integer(liquid_color)) = stack.pop() else { stack.clear(); continue; };
                    let Some(PotionClassValue::Integer(negative)) = stack.pop() else { stack.clear(); continue; };
                    let Some(PotionClassValue::String(registry_name)) = stack.pop() else { stack.clear(); continue; };
                    if !matches!(stack.pop(), Some(PotionClassValue::Object(_))) {
                        stack.clear();
                        continue;
                    }
                    let registry_name = registry_name.rsplit(':').next().unwrap_or(&registry_name)
                        .trim().to_ascii_lowercase();
                    if registry_name.is_empty() {
                        stack.clear();
                        continue;
                    }
                    let effect = NativeLegacyPotionEffect {
                        field_name: String::new(),
                        registry_name,
                        negative_lost_effect: negative != 0,
                        liquid_color,
                        icon_x,
                        icon_y,
                    };
                    if let Some(PotionClassValue::Object(slot)) = stack.last_mut() {
                        *slot = Some(effect);
                    } else {
                        stack.clear();
                    }
                }
                0xb3 if instruction.operands.len() >= 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let Some((_, field_name, field_descriptor)) = class.member_reference(index) else {
                        stack.clear();
                        continue;
                    };
                    if !field_descriptor.contains("Potion")
                        && !field_descriptor.contains("MobEffect")
                        && !field_descriptor.contains("Effect")
                    {
                        stack.clear();
                        continue;
                    }
                    if let Some(PotionClassValue::Object(Some(mut effect))) = stack.pop() {
                        effect.field_name = field_name;
                        effects.entry(effect.registry_name.clone()).or_insert(effect);
                    }
                }
                0x00 => {}
                // A class initializer with unrelated control flow is not a
                // reliable linear stack trace. Reset rather than cross-wire fields.
                _ => stack.clear(),
            }
        }
    }
    effects.into_values().collect()
}

pub fn discover_potion_field_registry_names(
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> BTreeMap<String, String> {
    let declaration = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\bstatic\s+(?:final\s+)?[A-Za-z_$][A-Za-z0-9_$.<>]*\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*new\s+[A-Za-z_$][A-Za-z0-9_$.]*\s*\(\s*"([^"]+)""#
    ).unwrap();
    let mut fields = BTreeMap::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            if !source.contains("Potion") && !source.contains("Effect") { continue; }
            for capture in declaration.captures_iter(&source) {
                if let (Some(field), Some(registry_name)) = (capture.get(1), capture.get(2)) {
                    fields.insert(field.as_str().to_owned(), registry_name.as_str().to_owned());
                }
            }
        }
    }
    for effect in discover_legacy_potion_effects(roots, class_files) {
        if !effect.field_name.is_empty() {
            fields.entry(effect.field_name).or_insert(effect.registry_name);
        }
    }
    fields
}
