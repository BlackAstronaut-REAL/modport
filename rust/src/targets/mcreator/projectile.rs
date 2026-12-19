use anyhow::{Context, Result};
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::bytecode::{parse_method_descriptor, ClassFile, ConstantValue, Instruction, JvmType};
use crate::model::{Cube, ParsedModel, Part};

#[derive(Debug, Clone, Serialize)]
pub struct ProjectileSource {
    pub class_name: String,
    pub superclass: String,
    pub registry_name: String,
    pub source_path: String,
    #[serde(skip)]
    pub source_text: String,
}

#[derive(Debug, Clone)]
struct ProjectileRendererInfo {
    renderer_class: String,
    texture_resources: Vec<(String, String)>,
    scale: f64,
    alternating: bool,
    frame_time: u32,
}

#[derive(Debug, Clone)]
struct ProjectileModelExport {
    model_class: String,
    texture_name: String,
    scale: f64,
    files: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectileExportRecord {
    pub class_name: String,
    pub element_name: String,
    pub registry_name: String,
    pub bound_item: Option<String>,
    pub ranged_items_updated: usize,
    pub source_path: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectileWorkspaceExportReport {
    pub workspace_file: PathBuf,
    pub discovered: usize,
    pub exported: usize,
    pub skipped: usize,
    pub ranged_items_updated: usize,
    pub records: Vec<ProjectileExportRecord>,
    pub warnings: Vec<String>,
}

fn snake(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut output = String::new();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            let next_lower = chars.get(index + 1).is_some_and(|next| next.is_ascii_lowercase());
            if previous.is_ascii_lowercase() || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase() && next_lower) {
                output.push('_');
            }
        }
        if ch.is_ascii_alphanumeric() {
            output.push(ch.to_ascii_lowercase());
        } else if !output.is_empty() && !output.ends_with('_') {
            output.push('_');
        }
    }
    let output = output.trim_matches('_').to_owned();
    if output.is_empty() { "converted_projectile".to_owned() } else { output }
}

fn pascal(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut output = String::new();
    let mut upper = true;
    for ch in chars {
        if !ch.is_ascii_alphanumeric() {
            upper = true;
        } else if upper {
            output.push(ch.to_ascii_uppercase());
            upper = false;
        } else {
            output.push(ch);
        }
    }
    if output.is_empty() { output = "ConvertedProjectile".to_owned(); }
    if output.chars().next().is_some_and(|ch| ch.is_ascii_digit()) {
        output.insert_str(0, "Projectile");
    }
    output
}

fn compact(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn workspace_descriptor(root: &Path) -> Result<PathBuf> {
    let mut candidates = Vec::<(i64, usize, PathBuf)>::new();
    for entry in fs::read_dir(root).with_context(|| format!("Reading workspace {}", root.display()))? {
        let path = entry?.path();
        if path.extension().and_then(|value| value.to_str()) != Some("mcreator") { continue; }
        let Ok(bytes) = fs::read(&path) else { continue };
        let Ok(value) = serde_json::from_slice::<Value>(&bytes) else { continue };
        if !value.get("workspaceSettings").is_some_and(Value::is_object)
            || !value.get("mod_elements").is_some_and(Value::is_array) { continue; }
        candidates.push((
            value.get("mcreatorVersion").and_then(Value::as_i64).unwrap_or(0),
            value.get("mod_elements").and_then(Value::as_array).map(Vec::len).unwrap_or(0),
            path,
        ));
    }
    candidates.sort_by_key(|(version,count,path)|(*version,*count,path.to_string_lossy().to_ascii_lowercase()));
    candidates.pop().map(|(_,_,path)|path)
        .ok_or_else(||anyhow::anyhow!("No valid .mcreator workspace descriptor found in {}",root.display()))
}

fn template_for(root: &Path) -> Result<Value> {
    let elements = root.join("elements");
    if elements.is_dir() {
        let mut paths: Vec<PathBuf> = fs::read_dir(elements)?.filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("json"))
            .collect();
        paths.sort();
        for path in paths {
            let Ok(bytes) = fs::read(&path) else { continue };
            let Ok(value) = serde_json::from_slice::<Value>(&bytes) else { continue };
            if value.get("_type").and_then(Value::as_str) == Some("projectile")
                && value.get("definition").is_some_and(Value::is_object) {
                return Ok(value);
            }
        }
    }
    serde_json::from_str(include_str!("../../../assets/mcreator_templates/ProjectileSchema.mod.json"))
        .context("Parsing embedded MCreator projectile schema")
}

fn java_files(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for root in roots {
        if !root.is_dir() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|value| value.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("java")) {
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

fn simple_name(value: &str) -> String {
    value.rsplit(['.', '/', '$']).next().unwrap_or(value).to_owned()
}

fn class_headers(source: &str) -> Vec<(String, String, bool)> {
    let regex = crate::parsing::regex_cache::cached_regex(
        r"\b((?:(?:public|protected|private|static|final|abstract)\s+)*)class\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*(?:<[^>{}]*>)?\s+extends\s+([A-Za-z_$][A-Za-z0-9_$.]*)"
    ).unwrap();
    regex.captures_iter(source).filter_map(|capture| {
        let modifiers = capture.get(1).map(|value| value.as_str()).unwrap_or("");
        Some((
            capture.get(2)?.as_str().to_owned(),
            simple_name(capture.get(3)?.as_str()),
            modifiers.split_whitespace().any(|part| part == "abstract"),
        ))
    }).collect()
}

fn is_projectile_super(superclass: &str, parents: &BTreeMap<String,String>, depth: usize) -> bool {
    if depth > 12 { return false; }
    let lower = simple_name(superclass).to_ascii_lowercase();
    if [
        "entityarrow","entitythrowable","entityprojectile","abstractarrow",
        "entityfireball","entitylargefireball","largefireball","fireball",
        "throwableitemprojectile","abstracthurtingprojectile","projectile",
        "arrow","throwableprojectile",
    ].iter().any(|token| lower == *token || lower.contains(token)) {
        return true;
    }
    parents.get(&simple_name(superclass))
        .is_some_and(|next|is_projectile_super(next,parents,depth+1))
}

fn source_instantiations(text: &str) -> BTreeSet<String> {
    let regex = crate::parsing::regex_cache::cached_regex(r"\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*)\s*\(").unwrap();
    regex.captures_iter(text)
        .filter_map(|capture| capture.get(1).map(|value|simple_name(value.as_str())))
        .collect()
}

fn resource_location_pairs(source: &str) -> Vec<(String, String)> {
    let mut resources = Vec::new();
    let two_part = crate::parsing::regex_cache::cached_regex(
        r#"new\s+ResourceLocation\s*\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*\)"#
    ).unwrap();
    for capture in two_part.captures_iter(source) {
        if let (Some(namespace), Some(path)) = (capture.get(1), capture.get(2)) {
            let value = (namespace.as_str().to_owned(), path.as_str().trim_start_matches('/').to_owned());
            if !resources.contains(&value) { resources.push(value); }
        }
    }
    let one_part = crate::parsing::regex_cache::cached_regex(
        r#"new\s+ResourceLocation\s*\(\s*"([a-z0-9_.-]+):([^"]+)"\s*\)"#
    ).unwrap();
    for capture in one_part.captures_iter(source) {
        if let (Some(namespace), Some(path)) = (capture.get(1), capture.get(2)) {
            let value = (namespace.as_str().to_owned(), path.as_str().trim_start_matches('/').to_owned());
            if !resources.contains(&value) { resources.push(value); }
        }
    }
    resources
}

fn projectile_renderer_registry(source_roots: &[PathBuf]) -> BTreeMap<String, ProjectileRendererInfo> {
    let files = java_files(source_roots);
    let mut source_by_stem = BTreeMap::<String, String>::new();
    for path in &files {
        let Some(stem) = path.file_stem().and_then(|value| value.to_str()) else { continue };
        let Ok(bytes) = fs::read(path) else { continue };
        source_by_stem.entry(stem.to_owned())
            .or_insert_with(|| strip_comments(&String::from_utf8_lossy(&bytes)));
    }

    let registration = crate::parsing::regex_cache::cached_regex(
        r#"(?s)\bregisterRender\s*\(\s*([A-Za-z_$][A-Za-z0-9_$]*)\.class\s*,\s*(.*?)\)\s*;"#
    ).unwrap();
    let constructor_renderer = crate::parsing::regex_cache::cached_regex(
        r#"\bnew\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\("#
    ).unwrap();
    let reference_renderer = crate::parsing::regex_cache::cached_regex(
        r#"\b([A-Za-z_$][A-Za-z0-9_$]*)\s*::\s*new\b"#
    ).unwrap();
    let scale_regex = crate::parsing::regex_cache::cached_regex(
        r#"(?s)\bnew\s+[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*,\s*(-?\d+(?:\.\d+)?)[fFdD]?"#
    ).unwrap();
    let integer_regex = crate::parsing::regex_cache::cached_regex(r#"\b([2-9]|[1-9][0-9]+)\s*\)"#).unwrap();

    let mut output = BTreeMap::new();
    for registry_text in source_by_stem.values() {
        if !registry_text.contains("registerRender") { continue; }
        for capture in registration.captures_iter(registry_text) {
            let Some(entity) = capture.get(1).map(|value| value.as_str().to_owned()) else { continue };
            let body = capture.get(2).map(|value| value.as_str()).unwrap_or("");
            let renderer = constructor_renderer.captures(body)
                .and_then(|capture| capture.get(1))
                .or_else(|| reference_renderer.captures(body).and_then(|capture| capture.get(1)))
                .map(|value| value.as_str().to_owned())
                .unwrap_or_else(|| "UnknownRenderer".to_owned());
            let mut textures = resource_location_pairs(body);
            if textures.is_empty() {
                if let Some(renderer_source) = source_by_stem.get(&renderer) {
                    textures = resource_location_pairs(renderer_source);
                }
            }
            let scale = scale_regex.captures(body)
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f64>().ok())
                .filter(|value| value.is_finite() && *value > 0.0)
                .unwrap_or(1.0);
            let alternating = renderer.to_ascii_lowercase().contains("alternating");
            let frame_time = if alternating && textures.len() > 1 {
                integer_regex.captures_iter(body)
                    .filter_map(|capture| capture.get(1))
                    .filter_map(|value| value.as_str().parse::<u32>().ok())
                    .last().unwrap_or(5).clamp(1, 40)
            } else { 5 };
            output.insert(entity, ProjectileRendererInfo {
                renderer_class: renderer,
                texture_resources: textures,
                scale,
                alternating,
                frame_time,
            });
        }
    }
    output
}

/// Discover concrete Java projectile subclasses. Registry metadata wins; otherwise
/// the source class name is used only when another source class directly instantiates it.
pub fn discover_projectile_sources(source_roots: &[PathBuf]) -> Result<Vec<ProjectileSource>> {
    let renderer_registry = projectile_renderer_registry(source_roots);
    let files = java_files(source_roots);
    let mut class_texts = BTreeMap::<String,String>::new();
    let mut class_paths = BTreeMap::<String,PathBuf>::new();
    let mut parents = BTreeMap::<String,String>::new();
    let mut abstract_classes = HashSet::<String>::new();
    let mut combined = String::new();

    for path in &files {
        let Ok(bytes) = fs::read(path) else { continue };
        let text = strip_comments(&String::from_utf8_lossy(&bytes));
        combined.push_str(&text);
        combined.push('\n');
        for (class,parent,is_abstract) in class_headers(&text) {
            class_texts.entry(class.clone()).or_insert_with(||text.clone());
            class_paths.entry(class.clone()).or_insert_with(||path.clone());
            parents.insert(class.clone(),parent);
            if is_abstract { abstract_classes.insert(class); }
        }
    }

    let instantiated = source_instantiations(&combined);
    let compiled = crate::discovery::compiled_registry::scan_compiled_registrations(source_roots)?;
    for (class, info) in &compiled.classes {
        class_paths.entry(class.clone()).or_insert_with(|| info.path.clone());
        parents.entry(class.clone()).or_insert_with(|| info.superclass.clone());
        if info.access_flags & 0x0400 != 0 {
            abstract_classes.insert(class.clone());
        }
    }
    let mut registry_names = BTreeMap::<String,String>::new();
    if let Some(root) = source_roots.first() {
        if let Ok(graph) = crate::discovery::mod_graph::scan_mod_graph(root,source_roots) {
            registry_names = graph.registry_names;
        }
    }

    for (class, registries) in &compiled.registries {
        if let Some(registry) = registries.iter().next() {
            registry_names.entry(class.clone()).or_insert_with(|| registry.clone());
        }
    }

    let mut output = Vec::new();
    for (class,superclass) in &parents {
        if abstract_classes.contains(class) {
            continue;
        }
        let registered = registry_names.get(class).cloned().filter(|value|!value.trim().is_empty());
        let is_instantiated = instantiated.contains(class);
        let source_text = class_texts.get(class).cloned().unwrap_or_default();
        let Some(source_path) = class_paths.get(class) else {continue};
        let path_lower = source_path.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
        let is_in_projectile_source_directory = path_lower.contains("/projectile/");
        let has_projectile_renderer = renderer_registry.contains_key(class)
            && is_in_projectile_source_directory;
        let is_instantiated_projectile = is_in_projectile_source_directory && is_instantiated;
        if !is_projectile_super(superclass,&parents,0)
            && !has_projectile_renderer
            && !is_instantiated_projectile
        {
            continue;
        }
        if registered.is_none() && !is_instantiated {
            continue;
        }
        let registry_name = registered.unwrap_or_else(||snake(class));
        output.push(ProjectileSource {
            class_name:class.clone(),
            superclass:superclass.clone(),
            registry_name,
            source_path:source_path.to_string_lossy().replace('\\',"/"),
            source_text:source_text.clone(),
        });
    }
    output.sort_by(|a,b|a.registry_name.cmp(&b.registry_name).then(a.class_name.cmp(&b.class_name)));
    Ok(output)
}

#[derive(Debug, Clone, Default, PartialEq)]
struct ProjectileBehaviorProfile {
    power: Option<f64>,
    damage: Option<f64>,
    knockback: Option<i32>,
    ignite_fire: bool,
    disable_gravity: bool,
}

fn numeric_literal(value: &str) -> Option<f64> {
    let value = value.trim().trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'));
    let parsed = value.parse::<f64>().ok()?;
    (parsed.is_finite() && parsed >= 0.0 && parsed <= 65_536.0).then_some(parsed)
}

fn projectile_behavior_profile(source: &str) -> ProjectileBehaviorProfile {
    let source = strip_comments(source);
    let mut profile = ProjectileBehaviorProfile::default();

    let damage = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:setDamage|setProjectileDamage)\s*\(\s*([-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?)[fFdD]?\s*\)|\b(?:this\s*\.\s*)?(?:damage|damageAmount|projectileDamage)\s*=\s*([-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?)[fFdD]?"
    ).ok();
    if let Some(capture) = damage.as_ref().and_then(|regex| regex.captures(&source)) {
        profile.damage = capture.get(1).or_else(|| capture.get(2))
            .and_then(|value| numeric_literal(value.as_str()));
    }

    let knockback = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:setKnockbackStrength|setKnockback)\s*\(\s*(\d+)\s*\)|\b(?:knockbackStrength|knockback)\s*=\s*(\d+)"
    ).ok();
    if let Some(capture) = knockback.as_ref().and_then(|regex| regex.captures(&source)) {
        profile.knockback = capture.get(1).or_else(|| capture.get(2))
            .and_then(|value| value.as_str().parse::<i32>().ok())
            .filter(|value| (0..=255).contains(value));
    }

    // Legacy Throwable and Arrow APIs place launch velocity at argument 4
    // (zero-based 3), while the shooter overload places it at argument 5.
    let launch = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:setThrowableHeading|shoot)\s*\("
    ).ok();
    if let Some(regex) = launch {
        for call in regex.find_iter(&source) {
            let Some(open) = call.end().checked_sub(1) else { continue; };
            let Ok((args, _)) = crate::source::java::extract_balanced(&source, open, '(', ')') else { continue; };
            let args = crate::source::java::split_top_level(&args, ',');
            let velocity_index = match args.len() {
                5 => Some(3),
                6 => Some(4),
                _ => None,
            };
            if let Some(value) = velocity_index.and_then(|index| args.get(index))
                .and_then(|value| numeric_literal(value))
                .filter(|value| *value > 0.0 && *value <= 64.0)
            {
                profile.power = Some(value);
                break;
            }
        }
    }

    profile.ignite_fire = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:setSecondsOnFire|igniteForSeconds|setFire)\s*\(\s*(?:true|[1-9]\d*)"
    ).ok().is_some_and(|regex| regex.is_match(&source))
        || crate::parsing::regex_cache::cached_regex(r"(?is)\bignite\s*\(\s*\)").ok()
            .is_some_and(|regex| regex.is_match(&source));
    profile.disable_gravity = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:setNoGravity|setNoGravityFlag)\s*\(\s*true\s*\)|\bnoGravity\s*=\s*true"
    ).ok().is_some_and(|regex| regex.is_match(&source));
    profile
}

fn compiled_numeric_constant(class: &ClassFile, instruction: &Instruction) -> Option<f64> {
    match instruction.opcode {
        0x02..=0x08 => Some((instruction.opcode as i32 - 0x03) as f64),
        0x09 => Some(0.0),
        0x0a => Some(1.0),
        0x0b..=0x0d => Some((instruction.opcode - 0x0b) as f64),
        0x0e => Some(0.0),
        0x0f => Some(1.0),
        0x10 => instruction.operands.first().map(|value| *value as i8 as f64),
        0x11 if instruction.operands.len() >= 2 => Some(
            i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as f64
        ),
        0x12..=0x14 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
            };
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value as f64),
                ConstantValue::Float(value) => Some(value as f64),
                ConstantValue::Long(value) => Some(value as f64),
                ConstantValue::Double(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn pop_numeric(stack: &mut Vec<Option<f64>>) -> Option<f64> {
    stack.pop().flatten()
}

fn apply_compiled_projectile_call(
    profile: &mut ProjectileBehaviorProfile,
    name: &str,
    arguments: &[Option<f64>],
) {
    let lower = name.to_ascii_lowercase();
    let last = arguments.last().copied().flatten();
    if matches!(lower.as_str(), "shoot" | "setthrowableheading" | "func_70186_c") {
        let velocity_index = match arguments.len() {
            5 => Some(3),
            6 => Some(4),
            _ => None,
        };
        if let Some(power) = velocity_index.and_then(|index| arguments.get(index).copied().flatten())
            .filter(|value| *value > 0.0 && *value <= 64.0)
        {
            profile.power = Some(power);
        }
    }
    if matches!(lower.as_str(), "setdamage" | "setprojectiledamage" | "func_70239_a") {
        if let Some(damage) = last.filter(|value| *value >= 0.0 && *value <= 65_536.0) {
            profile.damage = Some(damage);
        }
    }
    if matches!(lower.as_str(), "setknockbackstrength" | "setknockback" | "func_70240_a") {
        if let Some(knockback) = last.filter(|value| *value >= 0.0 && *value <= 255.0) {
            profile.knockback = Some(knockback.round() as i32);
        }
    }
    if matches!(lower.as_str(), "setsecondsonfire" | "setfire" | "igniteforseconds" | "func_70015_d")
        && last.is_some_and(|value| value > 0.0)
    {
        profile.ignite_fire = true;
    }
    if matches!(lower.as_str(), "setnogravity" | "setnogravityflag" | "func_189654_d")
        && last.is_some_and(|value| value != 0.0)
    {
        profile.disable_gravity = true;
    }
}

fn compiled_projectile_behavior_profile_from_class(class: &ClassFile) -> ProjectileBehaviorProfile {
    let mut profile = ProjectileBehaviorProfile::default();
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue; };
        let mut stack = Vec::<Option<f64>>::new();

        for instruction in &instructions {
            if let Some(value) = compiled_numeric_constant(class, instruction) {
                stack.push(Some(value));
                continue;
            }
            match instruction.opcode {
                0x00 => {}
                0x01 => stack.push(None),
                0x15..=0x2d => stack.push(None),
                0x2e..=0x35 => {
                    pop_numeric(&mut stack);
                    pop_numeric(&mut stack);
                    stack.push(None);
                }
                0x36..=0x4e => { pop_numeric(&mut stack); }
                0x4f..=0x56 => {
                    pop_numeric(&mut stack);
                    pop_numeric(&mut stack);
                    pop_numeric(&mut stack);
                }
                0x57 => { pop_numeric(&mut stack); }
                0x58 => {
                    pop_numeric(&mut stack);
                    pop_numeric(&mut stack);
                }
                0x59 => {
                    if let Some(value) = stack.last().copied() {
                        stack.push(value);
                    }
                }
                0x5a => {
                    if stack.len() >= 2 {
                        let top = stack.pop().unwrap();
                        let below = stack.pop().unwrap();
                        stack.extend([top, below, top]);
                    } else {
                        stack.clear();
                    }
                }
                0x5b..=0x5f => stack.clear(),
                0x60..=0x73 => {
                    let right = pop_numeric(&mut stack);
                    let left = pop_numeric(&mut stack);
                    let operation = (instruction.opcode - 0x60) / 4;
                    let result = match (left, right) {
                        (Some(left), Some(right)) => match operation {
                            0 => Some(left + right),
                            1 => Some(left - right),
                            2 => Some(left * right),
                            3 if right != 0.0 => Some(left / right),
                            4 if right != 0.0 => Some(left % right),
                            _ => None,
                        },
                        _ => None,
                    };
                    stack.push(result);
                }
                0x74..=0x77 => {
                    let value = pop_numeric(&mut stack).map(|value| -value);
                    stack.push(value);
                }
                0x78..=0x83 => {
                    pop_numeric(&mut stack);
                    pop_numeric(&mut stack);
                    stack.push(None);
                }
                0x84 => {}
                0x85..=0x93 => {}
                0x94..=0x98 => {
                    pop_numeric(&mut stack);
                    pop_numeric(&mut stack);
                    stack.push(None);
                }
                0x99..=0xab | 0xc6 | 0xc7 => {
                    if matches!(instruction.opcode, 0x99..=0x9e | 0xc6 | 0xc7) {
                        pop_numeric(&mut stack);
                    } else if matches!(instruction.opcode, 0x9f..=0xa6) {
                        pop_numeric(&mut stack);
                        pop_numeric(&mut stack);
                    }
                    // A branch target can have a different operand stack. Reset
                    // rather than associate an unrelated constant with a call.
                    stack.clear();
                }
                0xb2 => stack.push(None),
                0xb3 => { pop_numeric(&mut stack); }
                0xb4 => {
                    pop_numeric(&mut stack);
                    stack.push(None);
                }
                0xb5 => {
                    let value = pop_numeric(&mut stack);
                    pop_numeric(&mut stack);
                    if instruction.operands.len() >= 2 {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let Some((_, field, _)) = class.member_reference(index) {
                            match field.to_ascii_lowercase().as_str() {
                                "damage" | "projectiledamage" | "field_70242_b" => {
                                    if let Some(damage) = value.filter(|value| *value >= 0.0 && *value <= 65_536.0) {
                                        profile.damage = Some(damage);
                                    }
                                }
                                "knockback" | "knockbackstrength" | "field_70256_ap" => {
                                    if let Some(knockback) = value.filter(|value| *value >= 0.0 && *value <= 255.0) {
                                        profile.knockback = Some(knockback.round() as i32);
                                    }
                                }
                                "nogravity" => {
                                    profile.disable_gravity = value.is_some_and(|value| value != 0.0);
                                }
                                _ => {}
                            }
                        }
                    }
                }
                0xb6..=0xb9 => {
                    if instruction.operands.len() < 2 { stack.clear(); continue; }
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let Some((_, name, descriptor)) = class.member_reference(index) else {
                        stack.clear();
                        continue;
                    };
                    let Ok(signature) = parse_method_descriptor(&descriptor) else {
                        stack.clear();
                        continue;
                    };
                    let mut arguments = vec![None; signature.parameters.len()];
                    for position in (0..arguments.len()).rev() {
                        arguments[position] = stack.pop().flatten();
                    }
                    if instruction.opcode != 0xb8 {
                        pop_numeric(&mut stack);
                    }
                    apply_compiled_projectile_call(&mut profile, &name, &arguments);
                    if !matches!(signature.return_type, JvmType::Void) {
                        stack.push(None);
                    }
                }
                0xba => {
                    if instruction.operands.len() >= 2 {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let Some((_, _, descriptor)) = class.invoke_dynamic(index) {
                            if let Ok(signature) = parse_method_descriptor(&descriptor) {
                                for _ in 0..signature.parameters.len() {
                                    pop_numeric(&mut stack);
                                }
                                if !matches!(signature.return_type, JvmType::Void) {
                                    stack.push(None);
                                }
                            } else {
                                stack.clear();
                            }
                        }
                    }
                }
                0xbb => stack.push(None),
                0xbc | 0xbd => {
                    pop_numeric(&mut stack);
                    stack.push(None);
                }
                0xbe => {
                    pop_numeric(&mut stack);
                    stack.push(None);
                }
                0xbf => { pop_numeric(&mut stack); }
                0xc0 => {}
                0xc1 => {
                    pop_numeric(&mut stack);
                    stack.push(None);
                }
                0xc2 | 0xc3 => { pop_numeric(&mut stack); }
                0xc4 => stack.clear(),
                _ => {}
            }
        }
    }
    profile
}

fn compiled_projectile_behavior_profile(path: &Path) -> ProjectileBehaviorProfile {
    let Ok(bytes) = fs::read(path) else { return ProjectileBehaviorProfile::default(); };
    let Ok(class) = ClassFile::parse(&bytes) else { return ProjectileBehaviorProfile::default(); };
    compiled_projectile_behavior_profile_from_class(&class)
}

fn merge_projectile_behavior_profiles(
    source: ProjectileBehaviorProfile,
    compiled: ProjectileBehaviorProfile,
) -> ProjectileBehaviorProfile {
    ProjectileBehaviorProfile {
        power: source.power.or(compiled.power),
        damage: source.damage.or(compiled.damage),
        knockback: source.knockback.or(compiled.knockback),
        ignite_fire: source.ignite_fire || compiled.ignite_fire,
        disable_gravity: source.disable_gravity || compiled.disable_gravity,
    }
}

fn projectile_sound(source: &str, template: &Value) -> String {
    let mappings = [
        ("SNOWBALL_THROW","entity.snowball.throw"),
        ("ENDER_PEARL_THROW","entity.ender_pearl.throw"),
        ("EGG_THROW","entity.egg.throw"),
        ("TRIDENT_THROW","item.trident.throw"),
        ("FIREWORK_ROCKET_LAUNCH","entity.firework_rocket.launch"),
        ("ARROW_SHOOT","entity.arrow.shoot"),
        ("BOW_SHOOT","entity.arrow.shoot"),
    ];
    for (constant,sound) in mappings {
        if source.contains(constant) {
            return sound.to_owned();
        }
    }
    template.get("definition").and_then(|value|value.get("actionSound"))
        .and_then(Value::as_str).unwrap_or("entity.arrow.shoot").to_owned()
}

fn projectile_display(registry: &str) -> String {
    registry.split(|ch:char|!ch.is_ascii_alphanumeric()).filter(|part|!part.is_empty())
        .map(|part|{
            let mut chars=part.chars();
            match chars.next(){
                Some(first)=>{
                    let mut value=first.to_ascii_uppercase().to_string();
                    value.extend(chars.map(|ch|ch.to_ascii_lowercase()));
                    value
                }
                None=>String::new()
            }
        }).collect::<Vec<_>>().join(" ")
}

fn unique_element_name(base: &str, used: &mut HashSet<String>) -> String {
    let mut name=base.to_owned();
    let mut suffix=2usize;
    while !used.insert(name.to_ascii_lowercase()){
        name=format!("{base}{suffix}");
        suffix+=1;
    }
    name
}

fn projectile_texture_file(source_roots: &[PathBuf], namespace: &str, resource_path: &str) -> Option<PathBuf> {
    let relative = Path::new(namespace).join(resource_path);
    source_roots.iter().find_map(|root| {
        [
            root.join("assets").join(&relative),
            root.join("src/main/resources/assets").join(&relative),
        ].into_iter().find(|path| path.is_file())
    })
}

fn decode_projectile_png(path: &Path) -> Result<(u32, u32, Vec<u8>)> {
    let file = fs::File::open(path).with_context(|| format!("Opening projectile texture {}", path.display()))?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().with_context(|| format!("Reading projectile texture {}", path.display()))?;
    let mut buffer = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buffer)
        .with_context(|| format!("Decoding projectile texture {}", path.display()))?;
    let bytes = &buffer[..info.buffer_size()];
    let channels = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Grayscale => 1,
        png::ColorType::Indexed => 0,
    };
    if channels == 0 { anyhow::bail!("Indexed projectile texture was not expanded: {}", path.display()); }
    let mut rgba = Vec::with_capacity((info.width * info.height * 4) as usize);
    for pixel in bytes.chunks_exact(channels) {
        match info.color_type {
            png::ColorType::Rgba => rgba.extend_from_slice(pixel),
            png::ColorType::Rgb => rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]),
            png::ColorType::GrayscaleAlpha => rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], pixel[1]]),
            png::ColorType::Grayscale => rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], 255]),
            png::ColorType::Indexed => unreachable!(),
        }
    }
    Ok((info.width, info.height, rgba))
}

fn resize_projectile_frame(width: u32, height: u32, pixels: &[u8], side: u32) -> Vec<u8> {
    let scale = side as f64 / width.max(height) as f64;
    let target_width = ((width as f64 * scale).round() as u32).max(1).min(side);
    let target_height = ((height as f64 * scale).round() as u32).max(1).min(side);
    let left = (side - target_width) / 2;
    let top = (side - target_height) / 2;
    let mut output = vec![0u8; (side * side * 4) as usize];
    for y in 0..target_height {
        for x in 0..target_width {
            let source_x = (x as u64 * width as u64 / target_width as u64).min(width.saturating_sub(1) as u64) as u32;
            let source_y = (y as u64 * height as u64 / target_height as u64).min(height.saturating_sub(1) as u64) as u32;
            let source = ((source_y * width + source_x) * 4) as usize;
            let target = (((top + y) * side + left + x) * 4) as usize;
            output[target..target + 4].copy_from_slice(&pixels[source..source + 4]);
        }
    }
    output
}

fn write_projectile_model_and_texture(
    workspace_root: &Path,
    source_roots: &[PathBuf],
    target_modid: &str,
    element_name: &str,
    target_generator: &str,
    renderer: &ProjectileRendererInfo,
) -> Result<Option<ProjectileModelExport>> {
    if renderer.texture_resources.is_empty() { return Ok(None); }
    let mut frames = Vec::<(u32, u32, Vec<u8>)>::new();
    for (namespace, resource_path) in &renderer.texture_resources {
        let Some(path) = projectile_texture_file(source_roots, namespace, resource_path) else { continue };
        if let Ok(frame) = decode_projectile_png(&path) { frames.push(frame); }
        if !renderer.alternating && !frames.is_empty() { break; }
    }
    if frames.is_empty() { return Ok(None); }

    let side = (16.0 * renderer.scale.clamp(0.5, 4.0)).round().clamp(16.0, 64.0) as u32;
    let frame_height = side + 2;
    let texture_width = side * 2 + 4;
    let frame_count = frames.len() as u32;
    let texture_height = frame_height * frame_count;
    let mut atlas = vec![0u8; (texture_width * texture_height * 4) as usize];
    for (frame_index, (width, height, pixels)) in frames.iter().enumerate() {
        let sprite = resize_projectile_frame(*width, *height, pixels, side);
        let frame_y = frame_index as u32 * frame_height + 1;
        for y in 0..side {
            for x in 0..side {
                let source = ((y * side + x) * 4) as usize;
                for frame_x in [1, side + 2] {
                    let target = (((frame_y + y) * texture_width + frame_x + x) * 4) as usize;
                    atlas[target..target + 4].copy_from_slice(&sprite[source..source + 4]);
                }
            }
        }
    }

    let mut model_class = format!("Model{}Projectile", element_name);
    model_class = model_class.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() || ch == '_' { ch } else { '_' })
        .collect();
    let model_dir = workspace_root.join("models/mojmap-1.21.x");
    let model_path = model_dir.join(format!("{model_class}.java"));
    if model_path.exists() {
        let existing = fs::read_to_string(&model_path).unwrap_or_default();
        if !existing.contains("Generated by MojModelBridge native Rust") {
            let base = model_class.clone();
            let mut suffix = 2usize;
            loop {
                let candidate = format!("{base}{suffix}");
                if !model_dir.join(format!("{candidate}.java")).exists() {
                    model_class = candidate;
                    break;
                }
                suffix += 1;
            }
        }
    }

    let cube = Cube {
        x: -(side as f64) / 2.0, y: -(side as f64) / 2.0, z: -0.5,
        dx: side as f64, dy: side as f64, dz: 1.0, uv_x: 0, uv_y: 0,
        mirror: false, inflate: 0.0, name: "projectile_sprite".to_owned(),
    };
    let make_part = |name: &str, rotation: [f64; 3], index: usize| Part {
        name: name.to_owned(), variable: name.to_owned(), parent_variable: "root".to_owned(),
        offset: [0.0; 3], rotation, cubes: vec![cube.clone()], parent: None, children: Vec::new(),
        source_index: index, source_name: name.to_owned(), render_instance_index: 0,
        render_instance_spec: Value::Null, origin: [0.0; 3], group_uuid: String::new(),
    };
    let model = ParsedModel::new(
        model_class.clone(), texture_width, texture_height,
        vec![
            make_part("projectile_front_back", [0.0, 0.0, 0.0], 0),
            make_part("projectile_cross_plane", [0.0, std::f64::consts::FRAC_PI_2, 0.0], 1),
        ], Vec::new()
    );
    let model_export = crate::targets::mcreator::models::export_parsed_model_sources(
        &model, Path::new("generated-projectile-renderer"), workspace_root,
        target_modid, Some(&model_class), target_generator, true
    )?;

    let texture_name = format!("projectiles/{}_model.png", snake(element_name));
    let texture_path = workspace_root.join("src/main/resources/assets")
        .join(target_modid).join("textures/entities").join(&texture_name);
    if let Some(parent) = texture_path.parent() { fs::create_dir_all(parent)?; }
    let file = fs::File::create(&texture_path)
        .with_context(|| format!("Creating projectile atlas {}", texture_path.display()))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), texture_width, texture_height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&atlas)?;

    let mut files = Vec::new();
    if let Ok(relative) = model_export.model_path.strip_prefix(workspace_root) {
        files.push(relative.to_string_lossy().replace('\\', "/"));
    }
    if let Ok(relative) = texture_path.strip_prefix(workspace_root) {
        files.push(relative.to_string_lossy().replace('\\', "/"));
    }
    if renderer.alternating && frame_count > 1 {
        let mcmeta = texture_path.with_extension("png.mcmeta");
        let contents = format!(
            "{{\n  \"animation\": {{ \"width\": {texture_width}, \"height\": {frame_height}, \"frametime\": {}, \"frames\": [{}] }}\n}}\n",
            renderer.frame_time,
            (0..frame_count).map(|index| index.to_string()).collect::<Vec<_>>().join(", ")
        );
        fs::write(&mcmeta, contents)?;
        if let Ok(relative) = mcmeta.strip_prefix(workspace_root) {
            files.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(Some(ProjectileModelExport { model_class, texture_name, scale: renderer.scale, files }))
}

fn apply_projectile_renderer_to_element(
    workspace_root: &Path,
    source_roots: &[PathBuf],
    target_modid: &str,
    target_generator: &str,
    element_name: &str,
    element: &mut Value,
    renderer: &ProjectileRendererInfo,
) -> Result<Option<ProjectileModelExport>> {
    let Some(model) = write_projectile_model_and_texture(
        workspace_root, source_roots, target_modid, element_name, target_generator, renderer
    )? else { return Ok(None); };
    let Some(definition) = element.get_mut("definition").and_then(Value::as_object_mut) else {
        return Ok(None);
    };
    definition.insert("entityModel".to_owned(), json!(model.model_class));
    definition.insert("customModelTexture".to_owned(), json!(model.texture_name));
    definition.insert("modelWidth".to_owned(), json!((0.5 * model.scale).clamp(0.1, 8.0)));
    definition.insert("modelHeight".to_owned(), json!((0.5 * model.scale).clamp(0.1, 8.0)));
    Ok(Some(model))
}

fn source_class_text<'a>(java: &'a [(String,String)], class_name: &str) -> Option<&'a str> {
    let simple = simple_name(class_name);
    let declaration = crate::parsing::regex_cache::cached_regex(&format!(r"\bclass\s+{}\b",regex::escape(&simple))).ok()?;
    java.iter()
        .find(|(file_name,text)|file_name.eq_ignore_ascii_case(&simple)||declaration.is_match(text))
        .map(|(_,text)|text.as_str())
}

fn source_method_body(source: &str, method_name: &str) -> Option<String> {
    let pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?s)\b{}\s*\([^;{{}}]*\)\s*\{{",
        regex::escape(method_name)
    )).ok()?;
    for matched in pattern.find_iter(source) {
        let open = matched.end().checked_sub(1)?;
        if let Ok((body, _)) = crate::source::java::extract_balanced(source, open, '{', '}') {
            return Some(body);
        }
    }
    None
}

/// Follow qualified source helper calls from a launcher to the method that
/// actually constructs its projectile. This catches factory-based guns whose
/// item class never spells out the projectile constructor itself.
fn source_reaches_projectile(
    source: &str,
    java: &[(String, String)],
    projectile_class: &str,
) -> bool {
    let constructor = crate::parsing::regex_cache::cached_regex(&format!(
        r"\bnew\s+{}\s*\(",
        regex::escape(projectile_class)
    )).unwrap();
    let qualified_call = crate::parsing::regex_cache::cached_regex(
        r"\b([A-Za-z_$][A-Za-z0-9_$.]*)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\("
    ).unwrap();
    let mut pending = vec![source.to_owned()];
    let mut visited = BTreeSet::<String>::new();

    for _ in 0..5 {
        let mut next = Vec::<String>::new();
        for current in pending {
            if constructor.is_match(&current) {
                return true;
            }
            for call in qualified_call.captures_iter(&current) {
                let Some(owner) = call.get(1).map(|value| simple_name(value.as_str())) else { continue; };
                let Some(method) = call.get(2).map(|value| value.as_str()) else { continue; };
                if !visited.insert(format!("{owner}.{method}")) {
                    continue;
                }
                let Some(helper_source) = source_class_text(java, &owner) else { continue; };
                if let Some(body) = source_method_body(helper_source, method) {
                    next.push(body);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        pending = next;
    }
    false
}

fn binding_items(
    workspace: &Value,
    source_roots: &[PathBuf],
    source_modid: &str,
    projectiles: &[ProjectileSource],
) -> BTreeMap<String,String> {
    let Some(elements)=workspace.get("mod_elements").and_then(Value::as_array) else {return BTreeMap::new()};
    let field_map=crate::targets::mcreator::recipes::source_field_registered_names(source_roots,source_modid);
    let mut item_by_registry=BTreeMap::<String,String>::new();
    let mut item_source_classes=Vec::<(String,String)>::new();
    for item in elements {
        let kind=item.get("type").and_then(Value::as_str).unwrap_or("");
        if kind!="item" && kind!="tool" {continue;}
        let registry=item.get("registry_name").and_then(Value::as_str).unwrap_or("");
        let name=item.get("name").and_then(Value::as_str).unwrap_or("");
        if !registry.is_empty()&&!name.is_empty(){
            item_by_registry.insert(compact(registry),name.to_owned());
        }
        let source_class=item.get("mojmodelbridge_source_class").and_then(Value::as_str).unwrap_or("");
        if !source_class.is_empty()&&!name.is_empty(){
            item_source_classes.push((simple_name(source_class),name.to_owned()));
        }
    }

    let all_java:Vec<(String,String)>=java_files(source_roots).into_iter().filter_map(|path|{
        let stem=path.file_stem()?.to_str()?.to_owned();
        let bytes=fs::read(path).ok()?;
        Some((stem,strip_comments(&String::from_utf8_lossy(&bytes))))
    }).collect();

    let mut result=BTreeMap::new();
    for projectile in projectiles {
        let mut candidates=Vec::<(i32,String)>::new();
        for (field,registries) in &field_map {
            if !crate::parsing::regex_cache::cached_regex(&format!(r"\b{}\b",regex::escape(field))).unwrap().is_match(&projectile.source_text) {
                continue;
            }
            for registry in registries {
                if let Some(item)=item_by_registry.get(&compact(registry)){
                    candidates.push((200,item.clone()));
                }
            }
        }

        let constructor=crate::parsing::regex_cache::cached_regex(&format!(r"\bnew\s+{}\s*\(",regex::escape(&projectile.class_name))).unwrap();
        for (source_class,item_name) in &item_source_classes {
            if let Some(text)=source_class_text(&all_java,source_class) {
                if constructor.is_match(text)
                    || source_reaches_projectile(text, &all_java, &projectile.class_name)
                {
                    candidates.push((100,item_name.clone()));
                }
            }
        }
        candidates.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase())));
        if let Some((_,item))=candidates.into_iter().next(){
            result.insert(projectile.class_name.clone(),item);
        }
    }
    result
}

fn compiled_item_reaches_projectile(
    compiled: &crate::discovery::compiled_registry::CompiledRegistryIndex,
    source_class: &str,
    projectile_class: &str,
) -> bool {
    let Some(info) = compiled.classes.get(&simple_name(source_class)) else { return false; };
    let Some(root_class) = compiled.parsed_class_paths.get(&info.path) else { return false; };
    let Some(root_owner) = root_class.this_name().map(str::to_owned) else { return false; };

    // Follow calls within the source JAR so projectiles created by factory or
    // helper methods remain bindable even when no decompiled Java is present.
    let mut pending = Vec::<(String, String, String)>::new();
    for method in &root_class.methods {
        pending.push((root_owner.clone(), method.name.clone(), method.descriptor.clone()));
    }
    let mut visited = BTreeSet::<String>::new();

    while let Some((owner, method_name, descriptor)) = pending.pop() {
        if !visited.insert(format!("{owner}#{method_name}{descriptor}")) || visited.len() > 512 {
            continue;
        }
        let Some(class) = compiled.parsed_classes.get(&owner) else { continue; };
        let Some(method) = class.methods.iter().find(|candidate| {
            candidate.name == method_name && candidate.descriptor == descriptor
        }) else { continue; };
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue; };

        for instruction in instructions {
            if instruction.opcode == 0xbb && instruction.operands.len() >= 2 {
                let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                if class.class_name(index).is_some_and(|name| simple_name(name) == projectile_class) {
                    return true;
                }
            } else if (0xb6..=0xb9).contains(&instruction.opcode) && instruction.operands.len() >= 2 {
                let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                if let Some((callee_owner, callee_name, callee_descriptor)) = class.member_reference(index) {
                    if compiled.parsed_classes.contains_key(&callee_owner) {
                        pending.push((callee_owner, callee_name, callee_descriptor));
                    }
                }
            }
        }
    }
    false
}

fn update_ranged_items(
    workspace_root: &Path,
    workspace: &Value,
    source_roots: &[PathBuf],
    projectiles: &[ProjectileSource],
    projectile_elements: &BTreeMap<String,String>,
) -> Result<usize> {
    let java:Vec<(String,String)>=java_files(source_roots).into_iter().filter_map(|path|{
        let stem=path.file_stem()?.to_str()?.to_owned();
        let bytes=fs::read(path).ok()?;
        Some((stem,strip_comments(&String::from_utf8_lossy(&bytes))))
    }).collect();
    let compiled = crate::discovery::compiled_registry::scan_compiled_registrations(source_roots)?;
    let Some(descriptors)=workspace.get("mod_elements").and_then(Value::as_array) else {return Ok(0)};
    let mut updated=0usize;

    for item in descriptors {
        let kind=item.get("type").and_then(Value::as_str).unwrap_or("");
        if kind!="item" && kind!="tool"{continue;}
        let element_name=item.get("name").and_then(Value::as_str).unwrap_or("");
        let source_class=item.get("mojmodelbridge_source_class").and_then(Value::as_str).unwrap_or("");
        if element_name.is_empty()||source_class.is_empty(){continue;}
        let path=workspace_root.join("elements").join(format!("{element_name}.mod.json"));
        let Ok(bytes)=fs::read(&path) else {continue};
        let Ok(mut element)=serde_json::from_slice::<Value>(&bytes) else {continue};
        let Some(definition)=element.get_mut("definition").and_then(Value::as_object_mut) else {continue};
        if definition.get("enableRanged").and_then(Value::as_bool)!=Some(true){continue;}
        let explicit_class = definition.get("mojmodelbridge_source_projectile_class")
            .and_then(Value::as_str).map(simple_name);
        let explicit_match = explicit_class.as_deref().and_then(|name| {
            projectiles.iter().find(|projectile| projectile.class_name == name)
        });
        let source_text = source_class_text(&java, source_class).unwrap_or("");
        let discovered_match = projectiles.iter().find(|projectile| {
            source_reaches_projectile(source_text, &java, &projectile.class_name)
        });
        let compiled_match = projectiles.iter().find(|projectile| {
            compiled_item_reaches_projectile(&compiled, source_class, &projectile.class_name)
        });
        if let Some(projectile) = explicit_match.or(discovered_match).or(compiled_match) {
            if let Some(projectile_element) = projectile_elements.get(&projectile.class_name) {
                definition.insert("projectile".to_owned(), json!(format!("CUSTOM:{projectile_element}")));
                fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&element)?))
                    .with_context(|| format!("Writing ranged item binding {}", path.display()))?;
                updated += 1;
            }
        }
    }
    Ok(updated)
}

/// Export custom projectile classes and connect their pickup items and ranged-item users.
pub fn export_projectiles_to_workspace(
    source_roots:&[PathBuf],
    workspace_root:&Path,
    source_modid:&str,
    imported_fv:i64,
)->Result<ProjectileWorkspaceExportReport>{
    let workspace_root=fs::canonicalize(workspace_root).unwrap_or_else(|_|workspace_root.to_path_buf());
    let workspace_file=workspace_descriptor(&workspace_root)?;
    let bytes=fs::read(&workspace_file).with_context(||format!("Reading {}",workspace_file.display()))?;
    let mut workspace:Value=serde_json::from_slice(&bytes).context("Parsing MCreator workspace descriptor")?;
    let import_modid=if !source_modid.trim().is_empty() {
        source_modid.trim().to_owned()
    } else {
        source_roots.first().and_then(|root|root.file_name()).and_then(|value|value.to_str())
            .unwrap_or("converted_mod").to_owned()
    };
    let target_modid=workspace.get("workspaceSettings").and_then(|v|v.get("modid")).and_then(Value::as_str)
        .filter(|v|!v.trim().is_empty()).unwrap_or("converted_mod").to_owned();
    let projectiles=discover_projectile_sources(source_roots)?;
    let field_registry_map = crate::targets::mcreator::recipes::source_field_registered_names(source_roots, &import_modid);
    let localization = crate::localization::LocalizationCatalog::load(source_roots, &field_registry_map);
    let template=template_for(&workspace_root)?;
    let bindings=binding_items(&workspace,source_roots,&import_modid,&projectiles);
    let renderers = projectile_renderer_registry(source_roots);
    let target_generator = workspace.get("workspaceSettings").and_then(|value| value.get("currentGenerator"))
        .and_then(Value::as_str).filter(|value| !value.trim().is_empty()).unwrap_or("neoforge-1.21.1").to_owned();
    let target_generator = target_generator.as_str();

    let mut report=ProjectileWorkspaceExportReport{
        workspace_file:workspace_file.clone(),discovered:projectiles.len(),exported:0,skipped:0,
        ranged_items_updated:0,records:Vec::new(),warnings:Vec::new()
    };
    let mut used=HashSet::<String>::new();
    let mut existing=BTreeSet::<String>::new();
    let mut class_to_element=BTreeMap::<String,String>::new();
    for item in workspace.get("mod_elements").and_then(Value::as_array).into_iter().flatten(){
        if item.get("type").and_then(Value::as_str)==Some("projectile"){
            existing.insert(item.get("registry_name").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase());
            if let (Some(source_class),Some(name))=(
                item.get("mojmodelbridge_source_class").and_then(Value::as_str),
                item.get("name").and_then(Value::as_str)
            ) {
                class_to_element.insert(simple_name(source_class),name.to_owned());
            }
        }
        if let Some(name)=item.get("name").and_then(Value::as_str){used.insert(name.to_ascii_lowercase());}
    }

    let output_elements=workspace_root.join("elements");
    fs::create_dir_all(&output_elements)?;
    for source in &projectiles {
        let registry=source.registry_name.to_ascii_lowercase();
        if existing.contains(&registry) {
            report.skipped += 1;
            if let (Some(element_name), Some(renderer)) =
                (class_to_element.get(&source.class_name), renderers.get(&source.class_name))
            {
                let element_path = output_elements.join(format!("{element_name}.mod.json"));
                if let Ok(bytes) = fs::read(&element_path) {
                    if let Ok(mut element) = serde_json::from_slice::<Value>(&bytes) {
                        if let Some(model) = apply_projectile_renderer_to_element(
                            &workspace_root, source_roots, &target_modid, target_generator,
                            element_name, &mut element, renderer
                        )? {
                            fs::write(&element_path, format!("{}\n", serde_json::to_string_pretty(&element)?))?;
                            if let Some(descriptors) = workspace.get_mut("mod_elements").and_then(Value::as_array_mut) {
                                if let Some(descriptor) = descriptors.iter_mut().find(|item| {
                                    item.get("name").and_then(Value::as_str) == Some(element_name.as_str())
                                }) {
                                    let descriptor_object = descriptor.as_object_mut().unwrap();
                                    let metadata = descriptor_object.entry("metadata".to_owned()).or_insert_with(|| json!({}));
                                    let metadata_object = metadata.as_object_mut().unwrap();
                                    let files = metadata_object.entry("files".to_owned()).or_insert_with(|| json!([]));
                                    let list = files.as_array_mut().unwrap();
                                    for file in model.files {
                                        let value = Value::String(file);
                                        if !list.contains(&value) { list.push(value); }
                                    }
                                }
                            }
                            report.warnings.push(format!(
                                "Updated existing projectile {element_name} with its recovered renderer model and texture."
                            ));
                        }
                    }
                }
            }
            continue;
        }
        let element_base=pascal(&source.class_name);
        let element_name=unique_element_name(&element_base,&mut used);
        let bound_item=bindings.get(&source.class_name).cloned();
        let mut definition=template.get("definition").and_then(Value::as_object).cloned().unwrap_or_default();
        definition.insert("projectileItem".to_owned(),json!(bound_item.as_ref().map(|name|format!("CUSTOM:{name}")).unwrap_or_default()));
        definition.insert("entityModel".to_owned(),json!("Default"));
        definition.insert("customModelTexture".to_owned(),json!(""));
        let mut metadata_files = Vec::<String>::new();
        let mut visual_model_linked = false;
        if let Some(renderer) = renderers.get(&source.class_name) {
            if let Some(model) = write_projectile_model_and_texture(
                &workspace_root, source_roots, &target_modid, &element_name, target_generator, renderer
            )? {
                definition.insert("entityModel".to_owned(), json!(model.model_class));
                definition.insert("customModelTexture".to_owned(), json!(model.texture_name));
                definition.insert("modelWidth".to_owned(), json!((0.5 * model.scale).clamp(0.1, 8.0)));
                definition.insert("modelHeight".to_owned(), json!((0.5 * model.scale).clamp(0.1, 8.0)));
                metadata_files = model.files;
                visual_model_linked = true;
            } else {
                report.warnings.push(format!(
                    "{} has renderer {} but no usable source texture was found; leaving the built-in projectile model.",
                    source.class_name, renderer.renderer_class
                ));
            }
            if !matches!(renderer.renderer_class.as_str(),
                "RenderInfinityThrowable" | "RenderAlternatingThrowable" | "RenderSpecialArrow"
                | "RenderAlternatingArrow" | "RenderProjectileBase")
            {
                report.warnings.push(format!(
                    "{} uses {}; its original special render behavior is approximated with a textured projectile model.",
                    source.class_name, renderer.renderer_class
                ));
            }
        } else {
            report.warnings.push(format!(
                "{} has no recovered client renderer registration; leaving the built-in projectile model.",
                source.class_name
            ));
        }
        definition.insert("actionSound".to_owned(),json!(projectile_sound(&source.source_text,&template)));
        let display = localization.translated_name(&registry, &projectile_display(&registry));
        if definition.contains_key("name") {
            definition.insert("name".to_owned(), json!(display));
        }
        let information = localization.item_information(&source.source_text, &registry);
        if !information.is_empty() && definition.contains_key("specialInformation") {
            definition.insert("specialInformation".to_owned(), json!({"fixedValue": information}));
        }
        let behavior = merge_projectile_behavior_profiles(
            projectile_behavior_profile(&source.source_text),
            compiled_projectile_behavior_profile(Path::new(&source.source_path)),
        );
        if let Some(power) = behavior.power {
            definition.insert("power".to_owned(), json!(power));
        }
        if let Some(damage) = behavior.damage {
            definition.insert("damage".to_owned(), json!(damage));
        }
        if let Some(knockback) = behavior.knockback {
            definition.insert("knockback".to_owned(), json!(knockback));
        }
        if behavior.ignite_fire {
            definition.insert("igniteFire".to_owned(), json!(true));
        }
        if behavior.disable_gravity {
            definition.insert("disableGravity".to_owned(), json!(true));
        }
        if source.source_text.contains("setNoDespawn")||source.source_text.contains("persistent"){
            definition.insert("disableDiscarding".to_owned(),json!(true));
        }
        let element=json!({"_fv":template.get("_fv").and_then(Value::as_i64).unwrap_or(imported_fv).clamp(0,89),"_type":"projectile","definition":definition});
        let path=output_elements.join(format!("{element_name}.mod.json"));
        fs::write(&path,format!("{}\n",serde_json::to_string_pretty(&element)?))
            .with_context(||format!("Writing projectile element {}",path.display()))?;
        workspace["mod_elements"].as_array_mut().expect("workspace has mod_elements").push(json!({
            "name":element_name,
            "type":"projectile",
            "compiles":true,
            "locked_code":false,
            "registry_name":registry,
            "metadata":{"files":metadata_files},
            "path":format!("~/{}/Projectiles",import_modid.replace('-',"_")),
            "mojmodelbridge_generated":true,
            "mojmodelbridge_source_modid":import_modid,
            "mojmodelbridge_source_class":source.class_name,
            "mojmodelbridge_source_path":source.source_path
        }));
        class_to_element.insert(source.class_name.clone(),element_name.clone());
        let mut warnings=Vec::new();
        if visual_model_linked {
            warnings.push("Recovered a textured cross-plane model from the source renderer texture.".to_owned());
        }
        if source.source_text.trim().is_empty() {
            warnings.push("Projectile class and registry ID were recovered from compiled bytecode only; custom hit logic, pickup behavior, and renderer details may require manual reconstruction.".to_owned());
        }
        if let Some(item)=bound_item.as_ref(){
            warnings.push(format!("Projectile pickup item was bound to '{item}' from source references; verify pickup behavior."));
        } else {
            warnings.push("No source item/tool binding could be recovered for this projectile.".to_owned());
            report.warnings.push(format!("{}: no source item/tool binding could be recovered.",source.class_name));
        }
        report.exported+=1;
        report.records.push(ProjectileExportRecord{
            class_name:source.class_name.clone(),element_name,registry_name:registry,
            bound_item,ranged_items_updated:0,source_path:source.source_path.clone(),warnings
        });
    }

    report.ranged_items_updated=update_ranged_items(&workspace_root,&workspace,source_roots,&projectiles,&class_to_element)?;
    if report.ranged_items_updated>0{
        report.warnings.push(format!("Bound {} ranged item(s) to the recovered custom projectile classes.",report.ranged_items_updated));
    }
    if !workspace.get("language_map").is_some_and(Value::is_object){workspace["language_map"]=json!({});}
    if !workspace["language_map"].get("en_us").is_some_and(Value::is_object){workspace["language_map"]["en_us"]=json!({});}
    let language=workspace["language_map"]["en_us"].as_object_mut().unwrap();
    for record in &report.records{
        let display = localization.translated_name(&record.registry_name, &projectile_display(&record.registry_name));
        language.insert(format!("projectile.{target_modid}.{}",record.registry_name),json!(display));
    }

    fs::write(&workspace_file,format!("{}\n",serde_json::to_string_pretty(&workspace)?))
        .with_context(||format!("Writing projectile workspace {}",workspace_file.display()))?;
    Ok(report)
}

#[cfg(test)]
mod tests{
    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    #[test]
    fn discovers_unregistered_custom_projectiles_from_projectile_package_for_ranged_items() {
        let temp = tempdir().unwrap();
        let root = temp.path().join("src/main/java/lostinfinity");
        let projectile_dir = root.join("projectile");
        let items_dir = root.join("items");
        fs::create_dir_all(&projectile_dir).unwrap();
        fs::create_dir_all(&items_dir).unwrap();
        let cases = [
            "LaserBeam", "InkBullet", "InkShot", "WormholeBolt", "AstralArrow",
            "PrimeElementiumProjectile", "SpacePulse", "LaserPulse",
            "IonicChakramProjectile", "KnifeBullet",
        ];
        for class_name in cases {
            fs::write(projectile_dir.join(format!("{class_name}.java")), format!(
                "public class {class_name} extends Entity {{ public {class_name}(World world) {{ }} }}"
            )).unwrap();
            fs::write(items_dir.join(format!("Item{class_name}.java")), format!(
                "public class Item{class_name} extends Item {{ void fire(World world) {{ Object p = new {class_name}(world); world.spawnEntity(p); }} }}"
            )).unwrap();
        }
        let found = discover_projectile_sources(&[root]).unwrap();
        for class_name in cases {
            assert!(
                found.iter().any(|projectile| projectile.class_name == class_name),
                "{class_name} should be discovered without an arrow superclass or renderer"
            );
        }
        assert_eq!(found.len(), cases.len());
    }

    #[test]
    fn recovers_projectile_damage_knockback_fire_gravity_and_launch_power() {
        let source = r#"
            public class TestProjectile extends EntityArrow {
                public TestProjectile(World world) {
                    this.damage = 7.5D;
                    this.knockbackStrength = 3;
                    this.setNoGravity(true);
                    this.setSecondsOnFire(5);
                    this.shoot(0.0D, 0.0D, 1.0D, 2.75F, 0.1F);
                }
            }
        "#;
        let profile = projectile_behavior_profile(source);
        assert_eq!(profile.damage, Some(7.5));
        assert_eq!(profile.knockback, Some(3));
        assert_eq!(profile.power, Some(2.75));
        assert!(profile.ignite_fire);
        assert!(profile.disable_gravity);
    }

    #[test]
    fn compiled_projectile_bytecode_recovers_launch_and_hit_properties() {
        use crate::bytecode::{
            ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo,
        };

        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 0,
            interfaces: vec![],
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("demo/LaserShot".to_owned())),
                Some(ConstantPoolEntry::Class { name_index: 1 }),
                Some(ConstantPoolEntry::Utf8("shoot".to_owned())),
                Some(ConstantPoolEntry::Utf8("(DDDFF)V".to_owned())),
                Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 }),
                Some(ConstantPoolEntry::Utf8("net/minecraft/world/entity/projectile/AbstractArrow".to_owned())),
                Some(ConstantPoolEntry::Class { name_index: 6 }),
                Some(ConstantPoolEntry::Methodref { class_index: 7, name_and_type_index: 5 }),
                Some(ConstantPoolEntry::Utf8("setDamage".to_owned())),
                Some(ConstantPoolEntry::Utf8("(D)V".to_owned())),
                Some(ConstantPoolEntry::NameAndType { name_index: 9, descriptor_index: 10 }),
                Some(ConstantPoolEntry::Utf8("net/minecraft/world/entity/projectile/AbstractArrow".to_owned())),
                Some(ConstantPoolEntry::Class { name_index: 12 }),
                Some(ConstantPoolEntry::Methodref { class_index: 13, name_and_type_index: 11 }),
                Some(ConstantPoolEntry::Utf8("setKnockbackStrength".to_owned())),
                Some(ConstantPoolEntry::Utf8("(I)V".to_owned())),
                Some(ConstantPoolEntry::NameAndType { name_index: 15, descriptor_index: 16 }),
                Some(ConstantPoolEntry::Methodref { class_index: 13, name_and_type_index: 17 }),
                Some(ConstantPoolEntry::Utf8("setSecondsOnFire".to_owned())),
                Some(ConstantPoolEntry::Utf8("(I)V".to_owned())),
                Some(ConstantPoolEntry::NameAndType { name_index: 19, descriptor_index: 20 }),
                Some(ConstantPoolEntry::Methodref { class_index: 13, name_and_type_index: 21 }),
                Some(ConstantPoolEntry::Utf8("setNoGravity".to_owned())),
                Some(ConstantPoolEntry::Utf8("(Z)V".to_owned())),
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 24 }),
                Some(ConstantPoolEntry::Methodref { class_index: 13, name_and_type_index: 25 }),
                Some(ConstantPoolEntry::Float(2.75)),
                Some(ConstantPoolEntry::Float(0.1)),
                Some(ConstantPoolEntry::Double(8.5)),
            ],
            fields: vec![],
            methods: vec![MemberInfo {
                name: "<init>".to_owned(),
                descriptor: "()V".to_owned(),
                code: Some(CodeAttribute {
                    code: vec![
                        0x2a, 0x0e, 0x0e, 0x0f, 0x12, 27, 0x12, 28, 0xb6, 0, 8,
                        0x2a, 0x14, 0, 29, 0xb6, 0, 14,
                        0x2a, 0x06, 0xb6, 0, 18,
                        0x2a, 0x08, 0xb6, 0, 22,
                        0x2a, 0x04, 0xb6, 0, 26,
                        0xb1,
                    ],
                    ..Default::default()
                }),
                ..Default::default()
            }],
            attributes: vec![],
            bootstrap_methods: vec![],
        };

        let profile = compiled_projectile_behavior_profile_from_class(&class);
        assert_eq!(profile.power, Some(2.75));
        assert_eq!(profile.damage, Some(8.5));
        assert_eq!(profile.knockback, Some(3));
        assert!(profile.ignite_fire);
        assert!(profile.disable_gravity);
    }

    #[test]
    fn compiled_item_bytecode_follows_factory_calls_to_projectile_constructors() {
        use crate::bytecode::{
            ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo,
        };
        use crate::discovery::compiled_registry::{CompiledClassInfo, CompiledRegistryIndex};
        use std::sync::Arc;

        let mut index = CompiledRegistryIndex::default();
        let item_path = PathBuf::from("ItemInkGun.class");
        let item_class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 0,
            interfaces: vec![],
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("demo/ItemInkGun".to_owned())),
                Some(ConstantPoolEntry::Class { name_index: 1 }),
                Some(ConstantPoolEntry::Utf8("launch".to_owned())),
                Some(ConstantPoolEntry::Utf8("()V".to_owned())),
                Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 }),
                Some(ConstantPoolEntry::Utf8("demo/WeaponFactory".to_owned())),
                Some(ConstantPoolEntry::Class { name_index: 6 }),
                Some(ConstantPoolEntry::Methodref { class_index: 7, name_and_type_index: 5 }),
            ],
            fields: vec![],
            methods: vec![MemberInfo {
                name: "use".to_owned(),
                descriptor: "()V".to_owned(),
                code: Some(CodeAttribute {
                    code: vec![0xb8, 0, 8, 0xb1],
                    ..Default::default()
                }),
                ..Default::default()
            }],
            attributes: vec![],
            bootstrap_methods: vec![],
        };
        let factory_class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 0,
            interfaces: vec![],
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("xol/lostinfinity/projectile/entity/EntityInkShot".to_owned())),
                Some(ConstantPoolEntry::Class { name_index: 1 }),
            ],
            fields: vec![],
            methods: vec![MemberInfo {
                name: "launch".to_owned(),
                descriptor: "()V".to_owned(),
                code: Some(CodeAttribute {
                    code: vec![0xbb, 0, 2, 0xb1],
                    ..Default::default()
                }),
                ..Default::default()
            }],
            attributes: vec![],
            bootstrap_methods: vec![],
        };
        let factory_path = PathBuf::from("WeaponFactory.class");
        index.classes.insert("ItemInkGun".to_owned(), CompiledClassInfo {
            class_name: "ItemInkGun".to_owned(),
            superclass: "ItemCooldown".to_owned(),
            access_flags: 0,
            path: item_path.clone(),
        });
        let item_class = Arc::new(item_class);
        index.parsed_class_paths.insert(item_path, Arc::clone(&item_class));
        index.parsed_classes.insert("demo/ItemInkGun".to_owned(), item_class);
        index.parsed_classes.insert("demo/WeaponFactory".to_owned(), Arc::new(factory_class));
        index.classes.insert("WeaponFactory".to_owned(), CompiledClassInfo {
            class_name: "WeaponFactory".to_owned(),
            superclass: "Object".to_owned(),
            access_flags: 0,
            path: factory_path,
        });

        assert!(compiled_item_reaches_projectile(&index, "demo.ItemInkGun", "EntityInkShot"));
        assert!(!compiled_item_reaches_projectile(&index, "demo.ItemInkGun", "EntityOtherShot"));
    }

    #[test]
    fn ranged_item_metadata_binds_projectile_factory_results() {
        let temp = tempdir().unwrap();
        let workspace = temp.path();
        fs::create_dir_all(workspace.join("elements")).unwrap();
        let descriptor = json!({
            "mcreatorVersion": 202600,
            "workspaceSettings": {"modid": "converted"},
            "mod_elements": [{
                "name": "ItemLaserGun",
                "type": "tool",
                "mojmodelbridge_source_class": "ItemLaserGun"
            }]
        });
        fs::write(workspace.join("test.mcreator"), serde_json::to_vec(&descriptor).unwrap()).unwrap();
        fs::write(workspace.join("elements/ItemLaserGun.mod.json"), serde_json::to_vec(&json!({
            "_fv": 89,
            "_type": "tool",
            "definition": {
                "enableRanged": true,
                "projectile": "Arrow"
            }
        })).unwrap()).unwrap();
        let source = tempdir().unwrap();
        fs::write(source.path().join("ItemLaserGun.java"), r#"
            public class ItemLaserGun extends Item {
                void fire(World world) { ProjectileFactory.launch(world); }
            }
        "#).unwrap();
        fs::write(source.path().join("ProjectileFactory.java"), r#"
            public class ProjectileFactory {
                static void launch(World world) { world.spawnEntity(new LaserBeam(world)); }
            }
        "#).unwrap();
        let projectile = ProjectileSource {
            class_name: "LaserBeam".to_owned(),
            superclass: "Entity".to_owned(),
            registry_name: "laser_beam".to_owned(),
            source_path: "projectile/LaserBeam.java".to_owned(),
            source_text: "class LaserBeam extends Entity {}".to_owned(),
        };
        let class_to_element = BTreeMap::from([("LaserBeam".to_owned(), "LaserBeam".to_owned())]);
        let updated = update_ranged_items(
            workspace, &descriptor, &[source.path().to_path_buf()],
            &[projectile], &class_to_element
        ).unwrap();
        assert_eq!(updated, 1);
        let tool: Value = serde_json::from_slice(
            &fs::read(workspace.join("elements/ItemLaserGun.mod.json")).unwrap()
        ).unwrap();
        assert_eq!(tool["definition"]["projectile"], "CUSTOM:LaserBeam");
    }

    #[test]
    fn discovers_instantiated_legacy_arrow_subclasses_without_entity_registry(){
        let temp=tempdir().unwrap();
        let root=temp.path();
        fs::write(root.join("RubyArrow.java"),r#"
            public class RubyArrow extends EntityArrow { }
        "#).unwrap();
        fs::write(root.join("ExampleBow.java"),r#"
            public class ExampleBow extends ItemBow {
                public void releaseUsing(){ new RubyArrow(); }
            }
        "#).unwrap();
        let found=discover_projectile_sources(&[root.to_path_buf()]).unwrap();
        assert_eq!(found.len(),1);
        assert_eq!(found[0].class_name,"RubyArrow");
        assert_eq!(found[0].registry_name,"ruby_arrow");
    }

    #[test]
    fn discovers_custom_entity_projectiles_from_renderer_registration() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        let projectile_dir = root.join("xol/projectile/entity");
        let client_dir = root.join("xol/client");
        fs::create_dir_all(&projectile_dir).unwrap();
        fs::create_dir_all(&client_dir).unwrap();
        fs::write(projectile_dir.join("LaserBeam.java"), "public class LaserBeam extends Entity { }").unwrap();
        fs::write(root.join("ItemLaserGun.java"), r#"
            public class ItemLaserGun extends ItemChanneling {
                public void chargeStart(World world, EntityPlayer player) {
                    LaserBeam beam = new LaserBeam(world);
                    world.spawnEntity(beam);
                }
            }
        "#).unwrap();
        fs::write(client_dir.join("ModelRegistry.java"), r#"
            public class ModelRegistry {
                void register() {
                    registerRender(LaserBeam.class, (manager) -> new RenderInfinityThrowable(
                        manager, 2.0F, new ResourceLocation("demo", "textures/projectiles/laser.png")));
                }
            }
        "#).unwrap();

        let renderer = projectile_renderer_registry(&[root.to_path_buf()]);
        assert_eq!(renderer["LaserBeam"].renderer_class, "RenderInfinityThrowable");
        assert_eq!(renderer["LaserBeam"].scale, 2.0);
        assert_eq!(renderer["LaserBeam"].texture_resources[0].1, "textures/projectiles/laser.png");
        let found = discover_projectile_sources(&[root.to_path_buf()]).unwrap();
        assert!(found.iter().any(|projectile| projectile.class_name == "LaserBeam"));
    }

    #[test]
    fn generates_custom_projectile_java_model_texture_and_animation_metadata() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let workspace = temp.path().join("workspace");
        let assets = source.join("assets/demo/textures/projectiles");
        fs::create_dir_all(&assets).unwrap();
        fs::create_dir_all(&workspace).unwrap();
        for (name, rgba) in [("beam_a.png", [255, 0, 0, 255]), ("beam_b.png", [0, 0, 255, 255])] {
            let file = fs::File::create(assets.join(name)).unwrap();
            let mut encoder = png::Encoder::new(file, 2, 2);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&rgba.repeat(4)).unwrap();
        }
        let renderer = ProjectileRendererInfo {
            renderer_class: "RenderAlternatingThrowable".to_owned(),
            texture_resources: vec![
                ("demo".to_owned(), "textures/projectiles/beam_a.png".to_owned()),
                ("demo".to_owned(), "textures/projectiles/beam_b.png".to_owned()),
            ],
            scale: 2.0,
            alternating: true,
            frame_time: 3,
        };
        let exported = write_projectile_model_and_texture(
            &workspace, &[source], "converted", "LaserBeam", "neoforge-1.21.1", &renderer
        ).unwrap().unwrap();
        assert_eq!(exported.model_class, "ModelLaserBeamProjectile");
        assert!(exported.files.iter().any(|file| file.ends_with("ModelLaserBeamProjectile.java")));
        assert!(exported.files.iter().any(|file| file.ends_with("laser_beam_model.png")));
        assert!(exported.files.iter().any(|file| file.ends_with("laser_beam_model.png.mcmeta")));
        let texture = workspace.join("src/main/resources/assets/converted/textures/entities")
            .join(&exported.texture_name);
        assert!(texture.is_file());
        let metadata: Value = serde_json::from_slice(
            &fs::read(texture.with_extension("png.mcmeta")).unwrap()
        ).unwrap();
        assert_eq!(metadata["animation"]["frametime"], 3);
        assert_eq!(metadata["animation"]["frames"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn binds_projectile_pickup_item_and_updates_ranged_item_projectile_field(){
        let temp=tempdir().unwrap();
        let source=temp.path().join("source");
        let workspace=temp.path().join("workspace");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(&workspace).unwrap();
        fs::write(source.join("ModItems.java"),r#"
            public class ModItems {
                public static Item RUBY_ARROW = new RubyArrowItem();
                public static void register(){ GameRegistry.registerItem(ModItems.RUBY_ARROW,"ruby_arrow"); }
            }
            class RubyArrow extends EntityArrow {
                public ItemStack getPickupItem(){ return new ItemStack(ModItems.RUBY_ARROW); }
            }
            class RubyArrowItem extends Item { }
            class ExampleBow extends ItemBow {
                public void releaseUsing(){ new RubyArrow(); }
            }
        "#).unwrap();
        let descriptor=json!({
            "mcreatorVersion":202600,
            "workspaceSettings":{"modid":"converted"},
            "mod_elements":[
                {"name":"RubyArrowItem","type":"item","registry_name":"ruby_arrow","mojmodelbridge_source_class":"RubyArrowItem","mojmodelbridge_source_modid":"demo"},
                {"name":"ExampleBow","type":"tool","registry_name":"example_bow","mojmodelbridge_source_class":"ExampleBow","mojmodelbridge_source_modid":"demo"}
            ]
        });
        fs::write(workspace.join("test.mcreator"),serde_json::to_vec(&descriptor).unwrap()).unwrap();
        fs::create_dir_all(workspace.join("elements")).unwrap();
        fs::write(workspace.join("elements/ExampleBow.mod.json"),serde_json::to_vec(&json!({
            "_fv":89,"_type":"tool","definition":{"enableRanged":true,"projectile":"Arrow"}
        })).unwrap()).unwrap();

        let report=export_projectiles_to_workspace(&[source],&workspace,"demo",89).unwrap();
        assert_eq!(report.exported,1);
        assert_eq!(report.records[0].bound_item.as_deref(),Some("RubyArrowItem"));
        assert_eq!(report.ranged_items_updated,1);
        let projectile:Value=serde_json::from_slice(&fs::read(workspace.join("elements/RubyArrow.mod.json")).unwrap()).unwrap();
        assert_eq!(projectile["definition"]["projectileItem"],"CUSTOM:RubyArrowItem");
        let bow:Value=serde_json::from_slice(&fs::read(workspace.join("elements/ExampleBow.mod.json")).unwrap()).unwrap();
        assert_eq!(bow["definition"]["projectile"],"CUSTOM:RubyArrow");
    }
}
