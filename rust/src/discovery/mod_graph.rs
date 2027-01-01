use anyhow::{Context, Result};
use rayon::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use walkdir::WalkDir;

use crate::bytecode::classfile::ConstantValue;
use crate::bytecode::{decode_instructions, parse_method_descriptor, ClassFile, Instruction};
use crate::source::java::{extract_balanced, split_top_level, strip_java_comments, unquote_java_string};

const FILE_LIMIT: usize = 250_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RendererRegistration {
    pub entity_class: String,
    pub renderer_class: String,
    #[serde(default)]
    pub model_class: String,
    #[serde(default)]
    pub model_args: Vec<Value>,
    #[serde(default)]
    pub renderer_args: Vec<Value>,
    #[serde(default = "default_shadow")]
    pub shadow_size: f64,
    #[serde(default = "default_scale")]
    pub visual_scale: f64,
    #[serde(default)]
    pub texture_refs: Vec<String>,
    #[serde(default)]
    pub mutation_texture_refs: BTreeMap<u32, String>,
    #[serde(default)]
    pub source_class: String,
    #[serde(default)]
    pub source_offset: usize,
    /// The original renderer draws nothing (empty doRender, null texture): the entity is invisible.
    #[serde(default)]
    pub hidden: bool,
}
fn default_shadow() -> f64 { 0.5 }
fn default_scale() -> f64 { 1.0 }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EntityMetadata {
    pub class_name: String,
    pub display_name: String,
    pub registry_name: String,
    #[serde(default)]
    pub superclass: String,
    #[serde(default = "default_width")]
    pub width: f64,
    #[serde(default = "default_height")]
    pub height: f64,
    #[serde(default = "default_health")]
    pub health: f64,
    #[serde(default = "default_speed")]
    pub movement_speed: f64,
    #[serde(default = "default_attack")]
    pub attack_damage: f64,
    #[serde(default)]
    pub armor: f64,
    #[serde(default = "default_follow")]
    pub follow_range: f64,
    #[serde(default)]
    pub xp: i32,
    #[serde(default)]
    pub fire_immune: bool,
    #[serde(default)]
    pub water_mob: bool,
    #[serde(default)]
    pub flying_mob: bool,
    #[serde(default)]
    pub ai_classes: Vec<String>,
    #[serde(default)]
    pub warnings: Vec<String>,
    /// Recovered AI task registrations and sound getters.
    #[serde(default)]
    pub behavior: EntityBehavior,
}

/// One `tasks.addTask(priority, new EntityAIX(...))` / `targetTasks.addTask(...)` call.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AiTask {
    pub target: bool,
    pub priority: i32,
    pub class_name: String,
    /// Constructor arguments that were compile-time constants, as Java-ish tokens
    /// (numbers as written, classes as simple names, `this`/unknown as `?`).
    pub args: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SpawnBehavior {
    /// The class declares its own natural-spawn predicate, even if it contains unsupported expressions.
    #[serde(default)]
    pub has_spawn_predicate: bool,
    /// Legacy dimension ID from getCanSpawnHere/func_70601_bi, when it is a literal.
    #[serde(default)]
    pub dimension_id: Option<i32>,
    /// The legacy predicate explicitly rejects Peaceful difficulty.
    #[serde(default)]
    pub reject_peaceful: bool,
    /// A legacy nextInt(N) == 0 gate, represented as a one-in-N chance.
    #[serde(default)]
    pub random_chance_one_in: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SoundCue {
    pub sound: String,
    pub volume: f32,
    pub pitch: f32,
    /// Probability per trigger (per hit when `on_attack`, per tick otherwise).
    pub chance: f32,
    pub on_attack: bool,
    pub requires_passenger: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct EntityBehavior {
    pub tasks: Vec<AiTask>,
    /// Some ancestor was `EntityTameable` (becomes `TamableAnimal`).
    #[serde(default)]
    pub tameable: bool,
    /// Some ancestor was `EntityAnimal` (becomes `Animal`, enables breeding goals).
    #[serde(default)]
    pub breedable: bool,
    /// (`Items.field_*`/`Blocks.field_*` token, one-in-N chance) pairs that tame the mob on right-click.
    #[serde(default)]
    pub taming: Vec<(String, u32)>,
    /// Vanilla item IDs accepted by the original animal's breeding-item predicate.
    #[serde(default)]
    pub breeding_items: Vec<String>,
    /// Sounds the original played from inside its own logic (after attacks, or randomly while ticking).
    #[serde(default)]
    pub sound_cues: Vec<SoundCue>,
    pub living_sound: Option<String>,
    pub hurt_sound: Option<String>,
    pub death_sound: Option<String>,
    pub step_sound: Option<String>,
    /// Renderer-side model scale; does not change the entity collision dimensions.
    #[serde(default)]
    pub render_scale: Option<f64>,
    #[serde(default)]
    pub pathfinding_malus: BTreeMap<String, f64>,
    #[serde(default)]
    pub spawn_rules: SpawnBehavior,
    /// Entity texture named by the mod's own renderer class (`ns:path.png` or `path.png`).
    #[serde(default)]
    pub texture_hint: Option<String>,
    /// Every `.png` the entity class chain keeps as a texture constant (`getTexture()` picks one by type).
    #[serde(default)]
    pub texture_variants: Vec<String>,
    /// Vanilla 1.7.10 model class the renderer uses when the mod ships none (`ModelCow`, `ModelPig`, ...).
    #[serde(default)]
    pub vanilla_model: Option<String>,
    /// Highest ancestor outside the mod (the vanilla class a chain of mod subclasses finally extends).
    #[serde(default)]
    pub vanilla_ancestor: Option<String>,
    /// Entity has gravity disabled by its source class or an ancestor.
    #[serde(default)]
    pub no_gravity: bool,
    /// Entity bypasses block/entity physics (legacy noClip / modern noPhysics).
    #[serde(default)]
    pub no_clip: bool,
    /// Legacy fall callback is explicitly empty or returns no damage.
    #[serde(default)]
    pub disable_fall_damage: bool,
    /// Source canBeCollidedWith override always returns false.
    #[serde(default)]
    pub non_collidable: bool,
    /// Source isPushable override always returns false.
    #[serde(default)]
    pub non_pushable: bool,
}
fn default_width() -> f64 { 0.6 }
fn default_height() -> f64 { 1.8 }
fn default_health() -> f64 { 10.0 }
fn default_speed() -> f64 { 0.3 }
fn default_attack() -> f64 { 3.0 }
fn default_follow() -> f64 { 16.0 }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModGraph {
    pub root: PathBuf,
    #[serde(default)]
    pub source_roots: Vec<PathBuf>,
    #[serde(default)]
    pub class_files: BTreeMap<String, PathBuf>,
    #[serde(default)]
    pub java_files: BTreeMap<String, PathBuf>,
    #[serde(default)]
    pub registrations: Vec<RendererRegistration>,
    #[serde(default)]
    pub entities: BTreeMap<String, EntityMetadata>,
    #[serde(default)]
    pub registry_names: BTreeMap<String, String>,
    /// Static JVM field -> registry path recovered from compiled item/block registration.
    #[serde(default)]
    pub field_registry: BTreeMap<String, String>,
    /// Entity class (simple name) -> (primary, secondary) spawn egg colors from `registerModEntity`/`registerGlobalEntityID`
    /// or a helper taking `(Class, String, int, int)`.
    #[serde(default)]
    pub egg_colors: BTreeMap<String, (i32, i32)>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl ModGraph {
    pub fn model_constructor_args(&self) -> BTreeMap<String, Vec<Value>> {
        let mut result = BTreeMap::new();
        for registration in &self.registrations {
            if !registration.model_class.is_empty() && !registration.model_args.is_empty() {
                result.entry(registration.model_class.clone()).or_insert_with(|| registration.model_args.clone());
            }
        }
        result
    }

    pub fn registrations_by_model(&self) -> BTreeMap<String, Vec<RendererRegistration>> {
        let mut result = BTreeMap::new();
        for registration in &self.registrations {
            if !registration.model_class.is_empty() {
                result.entry(registration.model_class.clone()).or_insert_with(Vec::new).push(registration.clone());
            }
        }
        result
    }

    pub fn to_json(&self) -> Result<Value> { Ok(serde_json::to_value(self)?) }
}

fn simple_name(value: &str) -> &str {
    value.rsplit(['.', '/', '$']).next().unwrap_or(value)
}

fn canonical_path(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn split_camel_case(value: &str, separator: char) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut output = String::with_capacity(value.len() + 8);
    for (index, current) in chars.iter().copied().enumerate() {
        if index > 0 && current.is_ascii_uppercase() {
            let previous = chars[index - 1];
            let next_is_lower = chars.get(index + 1).map(|value| value.is_ascii_lowercase()).unwrap_or(false);
            let boundary = previous.is_ascii_lowercase()
                || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase() && next_is_lower);
            if boundary { output.push(separator); }
        }
        output.push(current);
    }
    output
}

fn class_display_name(class_name: &str) -> String {
    let name = class_name.strip_prefix("Entity").or_else(|| class_name.strip_prefix("Mob")).unwrap_or(class_name);
    let spaced = split_camel_case(name, ' ');
    let cleaned = cached_regex(r"[_$]+").expect("class display regex").replace_all(&spaced, " ");
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn registry_slug(value: &str) -> String {
    let name = value.strip_prefix("Entity").or_else(|| value.strip_prefix("Mob")).unwrap_or(value);
    let camel = split_camel_case(name, '_');
    let normalized = cached_regex(r"[^A-Za-z0-9]+").expect("registry slug regex").replace_all(&camel, "_");
    let value = normalized.trim_matches('_').to_ascii_lowercase();
    if value.is_empty() { "converted_entity".to_owned() } else { value }
}

fn java_scalar(value: &str) -> Value {
    let raw = value.trim();
    if raw == "true" { return Value::Bool(true); }
    if raw == "false" { return Value::Bool(false); }
    if raw.starts_with('"') && raw.ends_with('"') {
        return Value::String(unquote_java_string(raw));
    }
    let cleaned = raw.trim_end_matches(|ch: char| matches!(ch, 'f'|'F'|'d'|'D'|'l'|'L'));
    if let Ok(value) = cleaned.parse::<i64>() { return json_number(value as f64); }
    if let Ok(value) = cleaned.parse::<f64>() {
        if value.is_finite() { return json_number(value); }
    }
    Value::String(raw.to_owned())
}

fn json_number(value: f64) -> Value {
    if value.fract() == 0.0 && value >= i64::MIN as f64 && value <= i64::MAX as f64 {
        Value::from(value as i64)
    } else { Value::from(value) }
}

fn read_java(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("Reading Java source {}", path.display()))?;
    let text = String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_owned();
    Ok(strip_java_comments(&text))
}

fn cached_regex(pattern: &str) -> Result<Regex> {
    static CACHE: OnceLock<Mutex<HashMap<String, Regex>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(regex) = guard.get(pattern) {
            return Ok(regex.clone());
        }
    }
    let compiled = crate::parsing::regex_cache::cached_regex(pattern)?;
    let mut guard = cache.lock()
        .map_err(|_| anyhow::anyhow!("shared regex cache lock was poisoned"))?;
    Ok(guard.entry(pattern.to_owned()).or_insert(compiled).clone())
}



fn list_source_files(roots: &[PathBuf], extension: &str) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for root in roots {
        if !root.exists() { continue; }
        let paths = if root.is_file() {
            vec![root.clone()]
        } else {
            WalkDir::new(root).follow_links(false).into_iter()
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.file_type().is_file())
                .map(|entry| entry.path().to_path_buf())
                .collect()
        };
        for path in paths {
            if result.len() >= FILE_LIMIT { break; }
            if path.extension().and_then(|v| v.to_str()).map(|v| v.eq_ignore_ascii_case(extension)).unwrap_or(false) {
                let path = canonical_path(&path);
                let key = path.to_string_lossy().to_ascii_lowercase();
                if seen.insert(key) { result.push(path); }
            }
        }
    }
    result.sort_by_key(|path| path.to_string_lossy().to_ascii_lowercase());
    result
}

fn source_index(paths: &[PathBuf]) -> BTreeMap<String, Vec<PathBuf>> {
    let mut result = BTreeMap::<String, Vec<PathBuf>>::new();
    for path in paths {
        let key = simple_name(path.file_stem().and_then(|v| v.to_str()).unwrap_or("")).to_owned();
        result.entry(key).or_default().push(path.clone());
    }
    result
}

fn compiled_class_is_entity(
    class_name: &str,
    classes: &BTreeMap<String, crate::discovery::compiled_registry::CompiledClassInfo>,
) -> bool {
    const ENTITY_BASES: &[&str] = &[
        "Entity", "EntityLiving", "EntityLivingBase", "EntityCreature", "EntityAgeable",
        "EntityAnimal", "EntityMob", "EntityWaterMob", "EntityFlying",
        "LivingEntity", "Mob", "Monster", "PathfinderMob", "Animal", "TamableAnimal",
        "FlyingMob", "WaterAnimal", "AmbientCreature", "AgeableMob", "MobEntity",
    ];
    let mut current = class_name.to_owned();
    let mut visited = HashSet::new();
    for _ in 0..24 {
        if !visited.insert(current.clone()) { break; }
        let Some(info) = classes.get(simple_name(&current)) else { return false; };
        let parent = simple_name(&info.superclass);
        if ENTITY_BASES.iter().any(|base| parent.eq_ignore_ascii_case(base)) {
            return true;
        }
        if parent.is_empty() { return false; }
        current = info.superclass.clone();
    }
    false
}

fn registry_names(java_paths: &[PathBuf], java_texts: &HashMap<PathBuf, String>) -> BTreeMap<String, String> {
    let mut result = BTreeMap::new();
    let modern = crate::parsing::regex_cache::cached_regex(
        r#"(?s)RegistryObject\s*<\s*EntityType\s*<\s*([A-Za-z_$][A-Za-z0-9_$.]*)\s*>\s*>\s*[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*[^;]{0,1200}?\.register\s*\(\s*"([^"]+)""#
    ).unwrap();
    let old_class_first = crate::parsing::regex_cache::cached_regex(
        r#"(?i)\b[A-Za-z_$][A-Za-z0-9_$]*(?:Entry|Entity|Projectile|Mob|Eggless|Register)[A-Za-z0-9_$]*\s*\(\s*([A-Za-z_$][A-Za-z0-9_$.]*)\.class\s*,\s*"([^"]+)""#
    ).unwrap();
    let old_string_first = crate::parsing::regex_cache::cached_regex(
        r#"(?i)\b[A-Za-z_$][A-Za-z0-9_$]*(?:Entry|Entity|Projectile|Mob|Eggless|Register)[A-Za-z0-9_$]*\s*\(\s*"([^"]+)"\s*,\s*([A-Za-z_$][A-Za-z0-9_$.]*)\.class"#
    ).unwrap();
    for path in java_paths {
        let Some(text) = java_texts.get(path) else { continue; };
        for found in modern.captures_iter(text) {
            let entity = simple_name(&found[1]).to_owned();
            result.entry(entity).or_insert_with(|| found[2].to_owned());
        }
        // Some legacy mods wrap the EntityEntryBuilder/registerModEntity call in
        // a helper such as customEntityEntry(Class, String, ...). The caller
        // contains the concrete class literal and registry name, not the
        // underlying Forge API marker, so inspect entity-entry helper calls too.
        for found in old_class_first.captures_iter(&text) {
            if !found[2].to_ascii_lowercase().ends_with(".png") && !found[2].contains('/') {
                result.entry(simple_name(&found[1]).to_owned()).or_insert_with(|| found[2].to_owned());
            }
        }
        for found in old_string_first.captures_iter(&text) {
            if !found[1].to_ascii_lowercase().ends_with(".png") && !found[1].contains('/') {
                result.entry(simple_name(&found[2]).to_owned()).or_insert_with(|| found[1].to_owned());
            }
        }
    }
    result
}

fn renderer_sources(renderer: &str, index: &BTreeMap<String, Vec<PathBuf>>) -> Option<PathBuf> {
    let paths = index.get(renderer)?;
    paths.iter().min_by_key(|path| {
        let text = path.to_string_lossy().to_ascii_lowercase();
        (
            if text.contains("render") { 0usize } else { 1usize },
            path.components().count(),
            text,
        )
    }).cloned()
}

fn referenced_model(text: &str) -> Option<(String, Vec<Value>)> {
    let pattern = cached_regex(r"\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*(?:Model[A-Za-z0-9_$]*)|Model[A-Za-z0-9_$]+)\s*\(")
        .expect("referenced model regex");
    for found in pattern.find_iter(text) {
        let captures = pattern.captures(&text[found.start()..found.end()])?;
        let class_name = simple_name(&captures[1]).to_owned();
        let open = text[found.start()..found.end()].rfind('(')? + found.start();
        let (raw, _) = extract_balanced(text, open, '(', ')').ok()?;
        let args = if raw.trim().is_empty() { Vec::new() } else {
            split_top_level(&raw, ',').iter().map(|value| java_scalar(value)).collect()
        };
        return Some((class_name, args));
    }
    None
}

fn png_refs(text: &str) -> Vec<String> {
    let regex = cached_regex(r"(?i)[A-Za-z0-9_./\\-]{1,240}\.png")
        .expect("PNG texture reference regex");
    let mut refs: Vec<String> = regex.find_iter(text)
        .map(|found| found.as_str().replace('\\', "/"))
        .collect();
    refs.sort_by_key(|value| value.to_ascii_lowercase());
    refs.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    refs
}

fn texture_references_in_region(source: &str) -> Vec<String> {
    let mut references = png_refs(source);
    let two_args = cached_regex(
        r#"(?is)(?:new\s+ResourceLocation|ResourceLocation\s*\.\s*(?:fromNamespaceAndPath|tryParse))\s*\(\s*"([^"]+)"\s*,\s*"([^"]+)"#
    ).expect("two-argument resource location regex");
    for capture in two_args.captures_iter(source) {
        references.push(format!("{}:{}", &capture[1], &capture[2]));
    }
    let one_arg = cached_regex(
        r#"(?is)(?:new\s+ResourceLocation|ResourceLocation\s*\.\s*(?:parse|withDefaultNamespace))\s*\(\s*"([^"]+)"#
    ).expect("one-argument resource location regex");
    for capture in one_arg.captures_iter(source) {
        references.push(capture[1].replace('\\', "/"));
    }
    let texture_constants = cached_regex(
        r#"(?i)["']((?:[A-Za-z0-9_.-]+:)?(?:textures/)?(?:entity|entities|mob|mobs|models)/[A-Za-z0-9_./-]{1,200})["']"#
    ).expect("texture resource literal regex");
    for capture in texture_constants.captures_iter(source) {
        references.push(capture[1].replace('\\', "/"));
    }
    references
}

fn append_unique_texture_refs(target: &mut Vec<String>, values: Vec<String>) {
    for value in values {
        if !target.iter().any(|existing| existing.eq_ignore_ascii_case(&value)) {
            target.push(value);
        }
    }
}

fn source_mutation_texture_references(source: &str) -> BTreeMap<u32, String> {
    let mut output = BTreeMap::new();
    let accessor = cached_regex(
        r"(?s)\b(?:getEntityTexture|getEntityTextureLocation|getTextureLocation|getTextureResource|getTexture)\s*\([^)]*\)\s*\{"
    ).expect("mutation texture accessor regex");
    let cases = cached_regex(
        r"(?is)\bcase\s+(\d+)\s*:\s*return\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*;"
    ).expect("mutation texture switch case regex");
    let fields = cached_regex(
        r"(?is)\bResourceLocation\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*new\s+ResourceLocation\s*\(([^;]*?)\)\s*;"
    ).expect("renderer texture field regex");
    let mut field_paths = HashMap::<String, String>::new();
    for capture in fields.captures_iter(source) {
        let name = capture.get(1).map(|value| value.as_str()).unwrap_or("");
        let initializer = capture.get(2).map(|value| value.as_str()).unwrap_or("");
        if let Some(path) = texture_references_in_region(initializer).into_iter()
            .find(|value| value.to_ascii_lowercase().ends_with(".png")) {
            field_paths.insert(name.to_owned(), path);
        }
    }
    for method in accessor.find_iter(source) {
        let Some(open) = source[method.start()..method.end()].rfind('{')
            .map(|offset| method.start() + offset) else { continue; };
        let Ok((body, _)) = extract_balanced(source, open, '{', '}') else { continue; };
        if !body.contains("getMutation") { continue; }
        for capture in cases.captures_iter(&body) {
            let stage = capture.get(1).and_then(|value| value.as_str().parse::<u32>().ok());
            let field = capture.get(2).map(|value| value.as_str()).unwrap_or("");
            if let (Some(stage @ 1..=3), Some(path)) = (stage, field_paths.get(field)) {
                output.insert(stage, path.clone());
            }
        }
    }
    output
}

fn source_texture_references(source: &str) -> Vec<String> {
    let mut references = Vec::new();
    // A mob's own texture accessor is more authoritative than unrelated
    // renderer textures such as overlays, eyes, or auxiliary layers.
    let texture_method = cached_regex(
        r"(?s)\b(?:getEntityTexture|getEntityTextureLocation|getTextureLocation|getTextureResource|getTexture)\s*\([^)]*\)\s*\{"
    ).expect("entity texture accessor regex");
    for method in texture_method.find_iter(source) {
        let Some(open) = source[method.start()..method.end()].rfind('{')
            .map(|offset| method.start() + offset) else { continue; };
        if let Ok((body, _)) = extract_balanced(source, open, '{', '}') {
            append_unique_texture_refs(&mut references, texture_references_in_region(&body));
        }
    }
    append_unique_texture_refs(&mut references, texture_references_in_region(source));
    references
}

fn inside_conditional_block(text: &str, pos: usize) -> bool {
    let bytes = text.as_bytes();
    let mut stack: Vec<bool> = Vec::new();
    for (i, &b) in bytes[..pos.min(bytes.len())].iter().enumerate() {
        match b {
            b'{' => {
                let start = bytes[..i].iter().rposition(|c| matches!(c, b';' | b'{' | b'}')).map_or(0, |v| v + 1);
                let head = text.get(start..i).unwrap_or("").trim_start();
                stack.push(head.starts_with("if") || head.starts_with("else") || head.starts_with("while") || head.starts_with("for"));
            }
            b'}' => { stack.pop(); }
            _ => {}
        }
    }
    stack.iter().any(|flag| *flag)
}

fn renderer_info(renderer: &str, index: &BTreeMap<String, Vec<PathBuf>>, java_texts: &HashMap<PathBuf, String>) -> (String, Vec<Value>, f64, f64, Vec<String>, BTreeMap<u32, String>) {
    let Some(path) = renderer_sources(renderer, index) else { return (String::new(), Vec::new(), 0.5, 1.0, Vec::new(), BTreeMap::new()); };
    let Some(text) = java_texts.get(&path) else { return (String::new(), Vec::new(), 0.5, 1.0, Vec::new(), BTreeMap::new()); };
    let (model, args) = referenced_model(&text).unwrap_or_default();

    let mut shadow = 0.5;
    if !model.is_empty() {
        if let Some(found) = cached_regex(r",\s*([-+]?(?:\d+(?:\.\d*)?|\.\d+))[fFdD]?\s*\)")
            .expect("fixed renderer shadow regex").find(text)
        {
            let raw = found.as_str().trim_matches(|ch: char| ch == ',' || ch.is_whitespace() || ch == ')');
            shadow = raw.trim_end_matches(|ch: char| matches!(ch, 'f'|'F'|'d'|'D')).parse().unwrap_or(0.5);
        }
    }
    let scale_regex = cached_regex(r"(?:GlStateManager\.[A-Za-z0-9_$]+|glScalef|scale)\s*\(\s*([-+]?(?:\d+(?:\.\d*)?|\.\d+))[fFdD]?\s*,\s*([-+]?(?:\d+(?:\.\d*)?|\.\d+))[fFdD]?\s*,\s*([-+]?(?:\d+(?:\.\d*)?|\.\d+))[fFdD]?")
        .expect("fixed renderer scale regex");
    let visual_scale = scale_regex.captures_iter(&text).find(|captures| !inside_conditional_block(&text, captures.get(0).map_or(0, |m| m.start())))
        .and_then(|captures| captures.get(1))
        .and_then(|value| value.as_str().parse::<f64>().ok())
        .or_else(|| {
            let field_ref = cached_regex(r"(?is)(?:GlStateManager\.[A-Za-z0-9_$]+|glScalef|scale)\s*\(\s*this\.([A-Za-z_$][A-Za-z0-9_$]*)")
                .expect("renderer scale field reference regex");
            let field = field_ref.captures(&text).and_then(|capture| capture.get(1))?.as_str();
            let declaration = cached_regex(&format!(
                r"(?is)\b(?:private|protected|public)?\s*(?:static\s+)?(?:float|double)\s+{}\s*=\s*([-+]?(?:\d+(?:\.\d*)?|\.\d+))[fFdD]?",
                regex::escape(field)
            )).ok()?;
            declaration.captures(&text).and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f64>().ok())
        })
        .unwrap_or(1.0);
    (model, args, shadow, visual_scale, source_texture_references(&text), source_mutation_texture_references(&text))
}

fn registry_field_entities(java_paths: &[PathBuf], java_texts: &HashMap<PathBuf, String>) -> HashMap<String, String> {
    let patterns = [
        crate::parsing::regex_cache::cached_regex(r"(?s)RegistryObject\s*<\s*EntityType\s*<\s*([A-Za-z_$][A-Za-z0-9_$.]*)\s*>\s*>\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]{0,1200}?\.register\s*\(").unwrap(),
        crate::parsing::regex_cache::cached_regex(r"(?:static\s+final\s+)?EntityType\s*<\s*([A-Za-z_$][A-Za-z0-9_$.]*)\s*>\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*=").unwrap()
    ];
    let mut result = HashMap::new();
    for path in java_paths {
        let Some(text) = java_texts.get(path) else { continue; };
        for pattern in &patterns {
            for captures in pattern.captures_iter(&text) {
                result.insert(captures[2].to_owned(), simple_name(&captures[1]).to_owned());
            }
        }
    }
    result
}

fn parse_registration_call(
    name: &str,
    raw_args: &str,
    java_path: &Path,
    offset: usize,
    field_entities: &HashMap<String, String>,
    index: &BTreeMap<String, Vec<PathBuf>>,
    java_texts: &HashMap<PathBuf, String>,
) -> Option<RendererRegistration> {
    if !matches!(name, "registerEntityRenderingHandler" | "registerRender" | "registerRenderer" | "registerEntityRenderer") { return None; }
    let args = split_top_level(raw_args, ',');
    if args.len() < 2 { return None; }

    let first = args[0].trim();
    let entity = if let Some(class) = first.strip_suffix(".class") {
        simple_name(class).to_owned()
    } else if let Some(field) = first.strip_suffix(".get()") {
        field_entities.get(simple_name(field))?.clone()
    } else {
        return None;
    };

    let factory = args[1].trim();
    let factory_new = cached_regex(r"(?s)(?:->\s*new\s+|new\s+)([A-Za-z_$][A-Za-z0-9_$.]*)")
        .expect("fixed renderer factory regex");
    let method_reference = cached_regex(r"([A-Za-z_$][A-Za-z0-9_$.]*)\s*::\s*new")
        .expect("fixed renderer constructor regex");
    let renderer = factory_new.captures(factory)
        .map(|found| simple_name(&found[1]).to_owned())
        .or_else(|| method_reference.captures(factory).map(|found| simple_name(&found[1]).to_owned()))?;
    let (model_class, model_args, mut shadow, mut scale, mut textures, mut mutation_textures) = renderer_info(&renderer, index, java_texts);

    // If the renderer factory explicitly constructs a model, it is a stronger
    // signal than a potentially ambiguous same-name source file.
    let inline_model = referenced_model(factory);
    let (model_class, model_args) = inline_model.unwrap_or((model_class, model_args));

    let numeric = cached_regex(r"(?i)([-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:e[-+]?\d+)?)[fFdD]?")
        .expect("fixed registration numeric regex");
    let numeric_args: Vec<f64> = args.iter().flat_map(|arg| numeric.find_iter(arg))
        .filter_map(|found| found.as_str().trim_end_matches(|ch: char| matches!(ch, 'f'|'F'|'d'|'D')).parse().ok())
        .collect();
    if numeric_args.len() >= 2 {
        shadow = numeric_args[numeric_args.len()-2];
        scale = numeric_args[numeric_args.len()-1];
    }
    if numeric_args.len() >= 2 {
        let multiplied = renderer_sources(&renderer, index).and_then(|path| java_texts.get(&path))
            .map_or(false, |text| cached_regex(r"super\s*\([^;]*\bpar2\s*\*\s*par3\b").map_or(false, |re| re.is_match(text)));
        if multiplied { shadow *= scale; }
    }
    textures.extend(source_texture_references(raw_args));
    textures.sort_by_key(|value| value.to_ascii_lowercase());
    textures.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    mutation_textures.extend(source_mutation_texture_references(raw_args));

    let hidden = renderer_sources(&renderer, index).and_then(|path| java_texts.get(&path)).map_or(false, |text| renderer_draws_nothing(text));
    Some(RendererRegistration {
        entity_class: entity,
        renderer_class: renderer,
        model_class,
        model_args,
        renderer_args: args.iter().skip(1).map(|value| Value::String(value.trim().to_owned())).collect(),
        shadow_size: shadow,
        visual_scale: scale,
        texture_refs: textures,
        mutation_texture_refs: mutation_textures,
        source_class: java_path.file_name().and_then(|v| v.to_str()).unwrap_or("").to_owned(),
        source_offset: offset,
        hidden,
    })
}

fn renderer_draws_nothing(text: &str) -> bool {
    let Some(start) = text.find("func_76986_a(") else { return false };
    let _ = start;
    let draw = cached_regex(r"func_76986_a\([^)]*\)\s*\{([^{}]*)\}").expect("fixed doRender regex");
    let bodies: Vec<String> = draw.captures_iter(text).map(|found| found[1].trim().to_owned()).collect();
    !bodies.is_empty() && bodies.iter().all(|body| body.is_empty())
        && cached_regex(r"func_110775_a\([^)]*\)\s*\{\s*return\s+null\s*;").map_or(false, |re| re.is_match(text))
}

fn source_attribute_number(source: &str, attribute_names: &[&str]) -> Option<f64> {
    let names = attribute_names.iter()
        .map(|name| regex::escape(name))
        .collect::<Vec<_>>()
        .join("|");
    let number = r"([-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][-+]?\d+)?)[fFdD]?";

    // AttributeSupplier.Builder.add(Attributes.MAX_HEALTH, 80.0D)
    let builder = cached_regex(&format!(
        r"(?is)\b(?:add|put)\s*\(\s*(?:SharedMonsterAttributes|Attributes|Attribute)\s*\.\s*(?:{names})\b\s*,\s*{number}"
    )).ok()?;
    if let Some(value) = builder.captures(source).and_then(|capture| capture.get(1)) {
        if let Ok(value) = value.as_str().parse::<f64>() {
            return Some(value);
        }
    }

    // getEntityAttribute(SharedMonsterAttributes.maxHealth).setBaseValue(120.0D)
    let setter = cached_regex(&format!(
        r"(?is)(?:SharedMonsterAttributes|Attributes|Attribute)\s*\.\s*(?:{names})\b.{{0,240}}?(?:setBaseValue|setValue|set)\s*\(\s*{number}"
    )).ok()?;
    setter.captures(source).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f64>().ok())
}

fn source_numeric_value(source: &str, pattern: &str) -> Option<f64> {
    cached_regex(pattern).ok()?.captures(source)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().trim_end_matches(|ch: char| matches!(ch, 'f'|'F'|'d'|'D')).parse::<f64>().ok())
}

fn parse_entity_source_metadata(path: &Path, registry: Option<&str>) -> Result<EntityMetadata> {
    let text = read_java(path)?;
    parse_entity_source_metadata_from_text(&text, path, registry)
}


/// Recover the SoundEvent returned by the legacy/modern living-entity sound
/// accessors from decompiled Java. Source takes precedence over bytecode during
/// metadata discovery, so these getters must be scanned here as well.
fn source_entity_sound_slots(text: &str) -> [Option<String>; 3] {
    let source = strip_java_comments(text);
    let method_re = cached_regex(
        r"\b(func_70639_aQ|getLivingSound|func_184639_G|getAmbientSound|func_70621_aR|getHurtSound|func_184601_bQ|getHurtSound_|func_70673_aS|getDeathSound|func_184615_bR)\s*\([^)]*\)\s*\{"
    ).expect("fixed entity sound getter regex");
    let return_re = cached_regex(r"\breturn\s+([^;]+)\s*;")
        .expect("fixed entity sound return regex");
    let mut slots: [Option<String>; 3] = [None, None, None];

    for found in method_re.captures_iter(&source) {
        let Some(name) = found.get(1).map(|value| value.as_str()) else { continue };
        let slot = match name {
            "func_70639_aQ" | "getLivingSound" | "func_184639_G" | "getAmbientSound" => 0,
            "func_70621_aR" | "getHurtSound" | "func_184601_bQ" | "getHurtSound_" => 1,
            "func_70673_aS" | "getDeathSound" | "func_184615_bR" => 2,
            _ => continue,
        };
        if slots[slot].is_some() { continue; }
        let Some(open) = found.get(0).map(|value| value.end().saturating_sub(1)) else { continue };
        let Ok((body, _)) = extract_balanced(&source, open, '{', '}') else { continue };
        let Some(expression) = return_re.captures(&body).and_then(|value| value.get(1)) else { continue };
        slots[slot] = source_sound_return_value(expression.as_str());
    }
    slots
}

/// Normalize a Java getter return into either a legacy sound name or a
/// deferred field reference that can be resolved against SoundEvent fields.
fn source_sound_return_value(expression: &str) -> Option<String> {
    let mut value = expression.trim();
    while value.starts_with('(') && value.ends_with(')') && value.len() > 2 {
        value = value[1..value.len() - 1].trim();
    }
    if value.starts_with('"') && value.ends_with('"') {
        return Some(unquote_java_string(value));
    }
    // `random.nextInt(4) == 0 ? "mod:mob_living" : null` -- the literal is the sound, the condition is gating.
    if value.contains('?') {
        let literal = cached_regex(r#""([^"\\]+)""#).expect("fixed sound literal regex");
        if let Some(found) = literal.captures(value).and_then(|c| c.get(1)) {
            return Some(found.as_str().to_owned());
        }
    }
    value = value.strip_suffix(".get()").unwrap_or(value).trim();
    value = value.strip_suffix(".value()").unwrap_or(value).trim();
    let identifier_re = cached_regex(r"^[A-Za-z_$][A-Za-z0-9_$]*(?:\.[A-Za-z_$][A-Za-z0-9_$]*)*$")
        .expect("fixed sound field reference regex");
    if !identifier_re.is_match(value) { return None; }
    let parts: Vec<&str> = value.split('.').collect();
    if let Some(field) = parts.last() {
        if parts.len() >= 2 {
            let owner = simple_name(parts[parts.len() - 2]);
            return Some(format!("@{owner}.{field}"));
        }
        return Some(format!("@{field}"));
    }
    None
}

/// Source-only counterpart to the compiled <clinit> SoundEvent field scan.
/// Handles legacy SoundEvent fields and modern SoundEvent holders registered
/// with a literal resource path.
fn source_sound_event_fields(source_texts: &HashMap<PathBuf, String>) -> HashMap<String, String> {
    let field_re = cached_regex(
        r"(?m)\b(?:(?:public|protected|private)\s+)?(?:(?:static|final|volatile|transient)\s+)*([\w$.]+(?:\s*<[^;={}]+>)?)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*([^;]+);"
    ).expect("fixed SoundEvent source field regex");
    let literal_re = cached_regex(r#""(?:\\.|[^"\\])*""#)
        .expect("fixed Java string literal regex");
    let mut names = HashMap::new();

    for (path, text) in source_texts {
        let owner = simple_name(path.file_stem().and_then(|value| value.to_str()).unwrap_or(""));
        let source = strip_java_comments(text);
        for field in field_re.captures_iter(&source) {
            let Some(field_type) = field.get(1).map(|value| value.as_str()) else { continue };
            if !field_type.contains("SoundEvent") { continue; }
            let Some(field_name) = field.get(2).map(|value| value.as_str()) else { continue };
            let Some(initializer) = field.get(3).map(|value| value.as_str()) else { continue };
            // For ResourceLocation(namespace, path), the final literal is the
            // event path. For register("path", ...) it is the only literal.
            let literals: Vec<String> = literal_re.find_iter(initializer)
                .map(|value| unquote_java_string(value.as_str()))
                .collect();
            if let Some(sound_name) = literals.last() {
                names.entry(format!("{owner}.{field_name}"))
                    .or_insert_with(|| sound_name.clone());
            }
        }
    }
    names
}

/// Recover source-ordered goal registrations from legacy Forge and modern Mojmap entities.
/// The parser intentionally extracts constructor arguments as simple constant tokens; expressions
/// that cannot be represented safely are kept as "?" rather than guessed.
fn source_ai_argument(value: &str) -> String {
    let raw = value.trim();
    if raw == "this" || raw == "null" { return "?".to_owned(); }
    if raw.ends_with(".class") {
        return simple_name(raw.trim_end_matches(".class")).to_owned();
    }
    if let Some(capture) = cached_regex(r"^(Items|Blocks)\.([A-Za-z_$][A-Za-z0-9_$]*)$")
        .expect("static item argument regex").captures(raw) {
        return format!("{}.{}", &capture[1], &capture[2]);
    }
    if raw.starts_with('"') && raw.ends_with('"') {
        return unquote_java_string(raw);
    }
    if let Some(number) = java_scalar(raw).as_f64() {
        return if number.fract() == 0.0 { format!("{number:.1}") } else { number.to_string() };
    }
    if raw == "true" || raw == "false" { return raw.to_owned(); }
    if raw.starts_with("new ") {
        let constructor = cached_regex(r"^\s*new\s+([A-Za-z_$][A-Za-z0-9_$.]*)")
            .expect("AI constructor class regex");
        if let Some(class_name) = constructor.captures(raw).and_then(|capture| capture.get(1)) {
            return simple_name(class_name.as_str()).to_owned();
        }
    }
    "?".to_owned()
}

fn source_ai_priority(value: &str) -> Option<i32> {
    let raw = value.trim().strip_prefix("(int)").unwrap_or(value.trim()).trim();
    java_scalar(raw).as_f64().map(|number| number as i32)
}

fn source_ai_tasks(text: &str) -> Vec<AiTask> {
    let source = strip_java_comments(text);
    let calls = cached_regex(
        r"\b(?:this\s*\.\s*)?(tasks|targetTasks|goalSelector|targetSelector|field_70714_bg|field_70715_bh)\s*\.\s*(?:addTask|addGoal|func_75776_a)\s*\("
    ).expect("entity goal registration regex");
    let constructor = cached_regex(
        r"^\s*new\s+([A-Za-z_$][A-Za-z0-9_$.]*)(?:\s*<[^>]*>)?\s*\("
    ).expect("entity goal constructor regex");
    let mut tasks = Vec::new();

    for found in calls.captures_iter(&source) {
        let Some(full_call) = found.get(0) else { continue; };
        let Some(selector) = found.get(1).map(|value| value.as_str()) else { continue; };
        let Some(open) = full_call.as_str().rfind('(').map(|offset| full_call.start() + offset) else { continue; };
        let Ok((arguments, _)) = extract_balanced(&source, open, '(', ')') else { continue; };
        let arguments = split_top_level(&arguments, ',');
        if arguments.len() != 2 { continue; }

        let Some(priority) = source_ai_priority(&arguments[0]) else { continue; };
        let Some(goal_match) = constructor.captures(&arguments[1]) else { continue; };
        let Some(class_name) = goal_match.get(1).map(|value| simple_name(value.as_str()).to_owned()) else { continue; };
        let Some(constructor_open) = goal_match.get(0).and_then(|value| value.as_str().rfind('('))
            .map(|offset| goal_match.get(0).unwrap().start() + offset) else { continue; };
        let Ok((constructor_args, _)) = extract_balanced(&arguments[1], constructor_open, '(', ')') else { continue; };

        let args = if constructor_args.trim().is_empty() {
            Vec::new()
        } else {
            split_top_level(&constructor_args, ',').iter()
                .map(|argument| source_ai_argument(argument))
                .collect()
        };
        tasks.push(AiTask {
            target: selector == "targetTasks" || selector == "targetSelector" || selector == "field_70715_bh",
            priority,
            class_name,
            args,
        });
    }
    tasks
}

fn source_spawn_behavior(text: &str) -> SpawnBehavior {
    let source = strip_java_comments(text);
    let method = cached_regex(
        r"(?s)\b(?:public|protected)\s+(?:final\s+)?boolean\s+(?:func_70601_bi|getCanSpawnHere|checkSpawnRules)\s*\([^)]*\)\s*\{"
    ).expect("entity spawn predicate signature regex");
    let Some(found) = method.find(&source) else { return SpawnBehavior::default(); };
    let Some(open) = source[found.start()..found.end()].rfind('{').map(|offset| found.start() + offset) else {
        return SpawnBehavior::default();
    };
    let Ok((body, _)) = extract_balanced(&source, open, '{', '}') else { return SpawnBehavior::default(); };

    let reject_peaceful = cached_regex(
        r"(?is)(?:!=\s*(?:EnumDifficulty|Difficulty)\s*\.\s*PEACEFUL|(?:EnumDifficulty|Difficulty)\s*\.\s*PEACEFUL\s*!=)"
    ).expect("peaceful spawn restriction regex").is_match(&body);
    let dimension_id = cached_regex(
        r"(?is)(?:getDimension|dimensionId)\s*\(\s*\)\s*==\s*(-?\d+)"
    ).expect("legacy dimension spawn restriction regex").captures(&body)
        .and_then(|capture| capture.get(1)).and_then(|value| value.as_str().parse::<i32>().ok());
    let random_chance_one_in = cached_regex(
        r"(?is)nextInt\s*\(\s*(\d+)\s*\)\s*==\s*0"
    ).expect("legacy random spawn chance regex").captures(&body)
        .and_then(|capture| capture.get(1)).and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value > 0);

    SpawnBehavior { has_spawn_predicate: true, dimension_id, reject_peaceful, random_chance_one_in }
}

fn source_pathfinding_malus(text: &str) -> BTreeMap<String, f64> {
    let source = strip_java_comments(text);
    let pattern = cached_regex(
        r"(?is)(?:func_184644_a|setPathfindingMalus)\s*\(\s*(?:PathNodeType|PathType)\s*\.\s*([A-Za-z0-9_]+)\s*,\s*([-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][-+]?\d+)?)[fFdD]?\s*\)"
    ).expect("pathfinding malus assignment regex");
    pattern.captures_iter(&source).filter_map(|capture| {
        let name = capture.get(1)?.as_str().to_owned();
        let value = capture.get(2)?.as_str().parse::<f64>().ok()?;
        value.is_finite().then_some((name, value))
    }).collect()
}

fn source_entity_method_body<'a>(source: &'a str, names: &[&str]) -> Option<String> {
    for name in names {
        let pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b(?:public|protected)\s+(?:static\s+)?(?:boolean|void)\s+{}\s*\([^)]*\)\s*\{{",
            regex::escape(name)
        )).ok()?;
        for found in pattern.find_iter(source) {
            let open = found.end().checked_sub(1)?;
            let (body, _) = crate::source::java::extract_balanced(source, open, '{', '}').ok()?;
            return Some(body);
        }
    }
    None
}

fn source_entity_method_returns_false(source: &str, names: &[&str]) -> bool {
    source_entity_method_body(source, names).is_some_and(|body| {
        crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+false\s*;").is_ok_and(|pattern| pattern.is_match(&body))
    })
}

fn source_entity_method_is_empty(source: &str, names: &[&str]) -> bool {
    source_entity_method_body(source, names).is_some_and(|body| {
        crate::source::java::strip_java_comments(&body).trim().is_empty()
    })
}

fn recover_source_entity_physics(source: &str, behavior: &mut EntityBehavior) {
    let source = crate::source::java::strip_java_comments(source);
    behavior.no_gravity |= crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_189654_d|setNoGravity)\s*\(\s*true\s*\)"
    ).is_ok_and(|pattern| pattern.is_match(&source));
    behavior.no_clip |= crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:field_70145_X|noClip|noPhysics)\s*=\s*true"
    ).is_ok_and(|pattern| pattern.is_match(&source))
        || crate::parsing::regex_cache::cached_regex(r"(?is)setNoPhysics\s*\(\s*true\s*\)")
            .is_ok_and(|pattern| pattern.is_match(&source));
    behavior.disable_fall_damage |= source_entity_method_is_empty(
        &source, &["func_180430_e", "causeFallDamage"]
    );
    behavior.non_collidable |= source_entity_method_returns_false(
        &source, &["func_70067_L", "canBeCollidedWith"]
    );
    behavior.non_pushable |= source_entity_method_returns_false(
        &source, &["func_70104_M", "isPushable"]
    );
}

fn compiled_entity_previous_true_argument(instructions: &[Instruction], index: usize) -> bool {
    index > 0 && instructions[index - 1].opcode == 0x04
}

fn recover_compiled_entity_physics(class: &ClassFile, behavior: &mut EntityBehavior) {
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            if instruction.opcode == 0xb5 {
                if let Some((_, field, descriptor)) = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]))
                    .and_then(|index| class.member_reference(index)) {
                    if descriptor == "Z" && compiled_entity_previous_true_argument(&instructions, index) {
                        if matches!(field.as_str(), "field_70145_X" | "noClip" | "noPhysics") {
                            behavior.no_clip = true;
                        }
                    }
                }
            }
            if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) {
                if let Some((_, name, descriptor)) = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]))
                    .and_then(|index| class.member_reference(index)) {
                    if descriptor == "(Z)V"
                        && matches!(name.as_str(), "func_189654_d" | "setNoGravity")
                        && compiled_entity_previous_true_argument(&instructions, index) {
                        behavior.no_gravity = true;
                    }
                }
            }
        }
        if matches!(method.name.as_str(), "func_180430_e" | "causeFallDamage")
            && instructions.iter().all(|instruction| instruction.opcode == 0x00 || instruction.opcode == 0xb1) {
            behavior.disable_fall_damage = true;
        }
        if matches!(method.name.as_str(), "func_70067_L" | "canBeCollidedWith")
            && instructions.windows(2).any(|pair| pair[0].opcode == 0x03 && pair[1].opcode == 0xac) {
            behavior.non_collidable = true;
        }
        if matches!(method.name.as_str(), "func_70104_M" | "isPushable")
            && instructions.windows(2).any(|pair| pair[0].opcode == 0x03 && pair[1].opcode == 0xac) {
            behavior.non_pushable = true;
        }
    }
}

fn parse_entity_source_metadata_from_text(text: &str, path: &Path, registry: Option<&str>) -> Result<EntityMetadata> {
    let class_re = cached_regex(r"\bclass\s+([A-Za-z_$][\w$]*)(?:\s+extends\s+([A-Za-z_$][\w$.]*))?")
        .expect("fixed entity class regex");
    let capture = class_re.captures(&text);
    let class_name = capture.as_ref().map(|v| simple_name(&v[1]).to_owned())
        .unwrap_or_else(|| path.file_stem().and_then(|v| v.to_str()).unwrap_or("").to_owned());
    let superclass = capture.and_then(|v| v.get(2).map(|m| simple_name(m.as_str()).to_owned())).unwrap_or_default();

    let mut metadata = EntityMetadata {
        class_name: class_name.clone(),
        display_name: class_display_name(registry.unwrap_or(&class_name)),
        registry_name: registry.map(str::to_owned).unwrap_or_else(|| registry_slug(&class_name)),
        superclass: superclass.clone(),
        width: default_width(),
        height: default_height(),
        health: default_health(),
        movement_speed: default_speed(),
        attack_damage: default_attack(),
        armor: 0.0,
        follow_range: default_follow(),
        xp: 0,
        fire_immune: text.contains("fireImmune") || text.contains("fire_immune"),
        water_mob: ["watermob", "wateranimal", "watercreature", "squid", "fish"]
            .iter().any(|v| superclass.to_ascii_lowercase().contains(v)),
        flying_mob: ["flying", "floating", "hover", "ambient", "bat", "ghast", "dragon"]
            .iter().any(|v| superclass.to_ascii_lowercase().contains(v)),
        ai_classes: Vec::new(),
        warnings: Vec::new(),
     behavior: Default::default(), };
    recover_source_entity_physics(text, &mut metadata.behavior);
    metadata.behavior.taming = extract_taming_rules(text);
    metadata.behavior.breeding_items = source_breeding_items(text);
    metadata.behavior.sound_cues = extract_sound_cues(text);

    let numbers = [
        (r"\b(?:setSize|func_70105_a)\s*\(\s*([-+]?\d+(?:\.\d*)?[fFdD]?)\s*,\s*([-+]?\d+(?:\.\d*)?[fFdD]?)\s*\)", 0usize),
        (r"\b(?:maxHealth|setMaxHealth)\s*(?:=|\()\s*([-+]?\d+(?:\.\d*)?[fFdD]?)", 1usize),
        (r"\b(?:movementSpeed|setMovementSpeed)\s*(?:=|\()\s*([-+]?\d+(?:\.\d*)?[fFdD]?)", 2usize),
        (r"\b(?:attackDamage|setAttackDamage)\s*(?:=|\()\s*([-+]?\d+(?:\.\d*)?[fFdD]?)", 3usize),
        (r"\b(?:followRange|setFollowRange)\s*(?:=|\()\s*([-+]?\d+(?:\.\d*)?[fFdD]?)", 4usize),
        (r"\b(?:armor|setArmor)\s*(?:=|\()\s*([-+]?\d+(?:\.\d*)?[fFdD]?)", 5usize),
    ];
    for (pattern, field) in numbers {
        let regex = cached_regex(pattern).expect("fixed entity numeric regex");
        if let Some(found) = regex.captures(&text) {
            let values: Vec<f64> = found.iter().skip(1).flatten()
                .filter_map(|value| value.as_str().trim_end_matches(|ch: char| matches!(ch,'f'|'F'|'d'|'D')).parse().ok()).collect();
            match field {
                0 if values.len() == 2 => { metadata.width = values[0]; metadata.height = values[1]; }
                1 if !values.is_empty() => metadata.health = values[0],
                2 if !values.is_empty() => metadata.movement_speed = values[0],
                3 if !values.is_empty() => metadata.attack_damage = values[0],
                4 if !values.is_empty() => metadata.follow_range = values[0],
                5 if !values.is_empty() => metadata.armor = values[0],
                _ => {}
            }
        }
    }
    // Modern and legacy attribute builders use a common attribute token
    // followed by add()/setBaseValue(), rather than assigning the numeric
    // property directly. Preserve explicit values when these patterns exist.
    if let Some(value) = source_attribute_number(&text, &["MAX_HEALTH", "maxHealth", "MAX_HEALTH"]) {
        metadata.health = value;
    }
    if let Some(value) = source_attribute_number(&text, &["MOVEMENT_SPEED", "movementSpeed", "MOVEMENT_SPEED"]) {
        metadata.movement_speed = value;
    }
    if let Some(value) = source_attribute_number(&text, &["ATTACK_DAMAGE", "attackDamage", "ATTACK_DAMAGE"]) {
        metadata.attack_damage = value;
    }
    if let Some(value) = source_attribute_number(&text, &["FOLLOW_RANGE", "followRange", "FOLLOW_RANGE"]) {
        metadata.follow_range = value;
    }
    if let Some(value) = source_attribute_number(&text, &["ARMOR", "armor"]) {
        metadata.armor = value;
    }
    if let Some(value) = source_attribute_number(&text, &["ARMOR_TOUGHNESS", "armorToughness"]) {
        metadata.armor = metadata.armor.max(value);
    }
    if let Some(value) = source_numeric_value(
        &text,
        r"(?is)\b(?:experienceValue|xpValue|setExperiencePoints)\s*(?:=|\()\s*(-?\d+)",
    ) {
        metadata.xp = value.round() as i32;
    }
    let ai = cached_regex(r"new\s+(EntityAI[A-Za-z0-9_$]+|[A-Za-z0-9_$]*Goal)\s*\(")
        .expect("entity AI constructor regex");
    metadata.ai_classes = ai.captures_iter(&text).map(|v| v[1].to_owned()).collect::<HashSet<_>>().into_iter().collect();
    metadata.ai_classes.sort();
    metadata.behavior.tasks = source_ai_tasks(&text);
    let ai_traits = metadata.ai_classes.join(" ").to_ascii_lowercase();
    metadata.flying_mob |= ["randomfly", "flyinggoal", "floatmovehelper"].iter().any(|token| ai_traits.contains(token));
    metadata.water_mob |= ["randomswimming", "swimminggoal", "waterbound"].iter().any(|token| ai_traits.contains(token));
    metadata.behavior.spawn_rules = source_spawn_behavior(&text);
    metadata.behavior.pathfinding_malus = source_pathfinding_malus(&text);

    let sound_slots = source_entity_sound_slots(&text);
    metadata.behavior.living_sound = sound_slots[0].clone();
    metadata.behavior.hurt_sound = sound_slots[1].clone();
    metadata.behavior.death_sound = sound_slots[2].clone();
    Ok(metadata)
}

/// Scan mixed source/compiled roots and build the first native entity →
/// renderer → model graph. Source registrations cover legacy FML calls,
/// RegistryObject.get() lambdas and renderer constructor references.

#[derive(Debug, Clone)]
enum CompiledValue {
    Class(String),
    Number(f64),
    Text(String),
    Object(usize),
    Field(String),
    Null,
}

#[derive(Debug, Clone, Default)]
struct CompiledObject {
    class_name: String,
    arguments: Vec<CompiledValue>,
}

fn compiled_pop(stack: &mut Vec<CompiledValue>) -> CompiledValue {
    stack.pop().unwrap_or(CompiledValue::Null)
}

fn compiled_pop_n(stack: &mut Vec<CompiledValue>, count: usize) -> Vec<CompiledValue> {
    let missing = count.saturating_sub(stack.len());
    let mut values = vec![CompiledValue::Null; missing];
    let split = stack.len().saturating_sub(count);
    values.extend(stack.drain(split..));
    values
}

fn compiled_u16(bytes: &[u8], index: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*bytes.get(index)?, *bytes.get(index + 1)?]))
}

fn compiled_constant(class: &ClassFile, instruction: &Instruction) -> Option<CompiledValue> {
    let op = instruction.opcode;
    let number = match op {
        0x02 => Some(-1.0),
        0x03..=0x08 => Some((op - 0x03) as f64),
        0x09..=0x0a => Some((op - 0x09) as f64),
        0x0b..=0x0d => Some((op - 0x0b) as f64),
        0x0e..=0x0f => Some((op - 0x0e) as f64),
        0x10 => instruction.operands.first().map(|value| *value as i8 as f64),
        0x11 => instruction.operands.get(0..2).map(|bytes| i16::from_be_bytes([bytes[0], bytes[1]]) as f64),
        _ => None,
    };
    if let Some(value) = number { return Some(CompiledValue::Number(value)); }
    let index = match op {
        0x12 => *instruction.operands.first()? as u16,
        0x13 | 0x14 => instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]))?,
        _ => return None,
    };
    match class.constant(index)? {
        ConstantValue::Integer(value) => Some(CompiledValue::Number(value as f64)),
        ConstantValue::Float(value) => Some(CompiledValue::Number(value as f64)),
        ConstantValue::Long(value) => Some(CompiledValue::Number(value as f64)),
        ConstantValue::Double(value) => Some(CompiledValue::Number(value)),
        ConstantValue::String(value) => Some(CompiledValue::Text(value)),
        ConstantValue::Class(value) => Some(CompiledValue::Class(value)),
    }
}

fn compiled_entity_spawn_behavior(class: &ClassFile) -> SpawnBehavior {
    let mut result = SpawnBehavior::default();
    for method in &class.methods {
        if !matches!(method.name.as_str(), "func_70601_bi" | "getCanSpawnHere" | "checkSpawnRules") { continue; }
        result.has_spawn_predicate = true;
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            if instruction.opcode == 0xb2 && instruction.operands.len() >= 2 {
                let member_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                if let Some((owner, name, _)) = class.member_reference(member_index) {
                    if owner.ends_with("EnumDifficulty") && name == "PEACEFUL" {
                        result.reject_peaceful = true;
                    }
                }
            }
            if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) && instruction.operands.len() >= 2 {
                let member_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                let Some((_, name, _)) = class.member_reference(member_index) else { continue; };
                if name == "nextInt" {
                    let start = index.saturating_sub(5);
                    for previous in instructions[start..index].iter().rev() {
                        if let Some(CompiledValue::Number(number)) = compiled_constant(class, previous) {
                            let chance = number as u32;
                            if chance > 0 && (chance as f64 - number).abs() < f64::EPSILON {
                                result.random_chance_one_in = Some(chance);
                                break;
                            }
                        }
                    }
                } else if name == "getDimension" || name == "dimensionId" {
                    for following in instructions.iter().skip(index + 1).take(5) {
                        if let Some(CompiledValue::Number(number)) = compiled_constant(class, following) {
                            if (number as f64 - number).abs() < f64::EPSILON {
                                result.dimension_id = Some(number as i32);
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    result
}

/// Recover compiled legacy navigation malus assignments such as
/// func_184644_a(PathNodeType.WATER, -1.0F).
fn compiled_pathfinding_malus(class: &ClassFile) -> BTreeMap<String, f64> {
    let mut result = BTreeMap::new();
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            if !matches!(instruction.opcode, 0xb6..=0xb9) { continue; }
            let cp_index = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).unwrap_or(0);
            let Some((_, name, _)) = class.member_reference(cp_index) else { continue; };
            if !matches!(name.as_str(), "func_184644_a" | "setPathfindingMalus") { continue; }

            let start = index.saturating_sub(6);
            let window = &instructions[start..index];
            let node_type = window.iter().rev().find_map(|previous| {
                if previous.opcode != 0xb2 { return None; }
                let field_index = compiled_u16(&previous.operands, 0)?;
                let (owner, field, _) = class.member_reference(field_index)?;
                let owner = simple_name(&owner);
                matches!(owner, "PathNodeType" | "PathType").then(|| field)
            });
            let malus = window.iter().rev().find_map(|previous| {
                match compiled_constant(class, previous) {
                    Some(CompiledValue::Number(value)) if value.is_finite() => Some(value),
                    _ => None,
                }
            });
            if let (Some(node_type), Some(malus)) = (node_type, malus) {
                result.insert(node_type, malus);
            }
        }
    }
    result
}

fn compiled_local(instruction: &Instruction) -> Option<(usize, bool)> {
    let op = instruction.opcode;
    let load = match op {
        0x19 => instruction.operands.first().map(|value| *value as usize),
        0x2a..=0x2d => Some((op - 0x2a) as usize),
        _ => None,
    };
    if let Some(index) = load { return Some((index, true)); }
    let store = match op {
        0x3a => instruction.operands.first().map(|value| *value as usize),
        0x4b..=0x4e => Some((op - 0x4b) as usize),
        _ => None,
    };
    if let Some(index) = store { return Some((index, false)); }
    if op == 0xc4 && instruction.operands.len() >= 3 {
        let modified = instruction.operands[0];
        let index = compiled_u16(&instruction.operands, 1)? as usize;
        if modified == 0x19 { return Some((index, true)); }
        if modified == 0x3a { return Some((index, false)); }
    }
    None
}

fn compiled_value_json(value: &CompiledValue, objects: &[CompiledObject], depth: usize) -> Value {
    if depth > 8 { return Value::Null; }
    match value {
        CompiledValue::Class(name) => Value::String(simple_name(name).to_owned()),
        CompiledValue::Number(number) => json_number(*number),
        CompiledValue::Text(text) => Value::String(text.clone()),
        CompiledValue::Field(field) => Value::String(field.clone()),
        CompiledValue::Object(index) => {
            let Some(object) = objects.get(*index) else { return Value::Null; };
            serde_json::json!({
                "class_name": simple_name(&object.class_name),
                "args": object.arguments.iter()
                    .map(|argument| compiled_value_json(argument, objects, depth + 1))
                    .collect::<Vec<_>>()
            })
        }
        CompiledValue::Null => Value::Null,
    }
}

fn compiled_registration_from_call(
    method_name: &str,
    arguments: &[CompiledValue],
    objects: &[CompiledObject],
    source_class: &str,
    offset: usize,
    texture_refs: &[String],
) -> Option<RendererRegistration> {
    if !matches!(method_name,
        "registerEntityRenderingHandler" | "registerRender" |
        "registerRenderer" | "registerEntityRenderer"
    ) {
        return None;
    }
    let entity_class = match arguments.first()? {
        CompiledValue::Class(name) => simple_name(name).to_owned(),
        _ => return None,
    };
    let renderer_index = match arguments.get(1)? {
        CompiledValue::Object(index) => *index,
        _ => return None,
    };
    let renderer = objects.get(renderer_index)?;
    let model = renderer.arguments.iter().find_map(|argument| {
        let CompiledValue::Object(index) = argument else { return None; };
        let object = objects.get(*index)?;
        simple_name(&object.class_name).starts_with("Model").then_some((*index, object))
    });
    let (model_class, model_args) = if let Some((_index, model)) = model {
        (
            simple_name(&model.class_name).to_owned(),
            model.arguments.iter()
                .map(|argument| compiled_value_json(argument, objects, 0))
                .collect(),
        )
    } else {
        (String::new(), Vec::new())
    };
    let renderer_args: Vec<Value> = renderer.arguments.iter()
        .map(|argument| compiled_value_json(argument, objects, 0))
        .collect();
    let numeric: Vec<f64> = renderer.arguments.iter().filter_map(|argument| {
        if let CompiledValue::Number(value) = argument { Some(*value) } else { None }
    }).collect();
    let shadow_size = numeric.first().copied().unwrap_or(0.5);
    let visual_scale = if numeric.len() >= 2 { *numeric.last().unwrap() } else { 1.0 };

    Some(RendererRegistration {
        entity_class,
        renderer_class: simple_name(&renderer.class_name).to_owned(),
        model_class,
        model_args,
        renderer_args,
        shadow_size,
        visual_scale,
        texture_refs: texture_refs.to_vec(),
        mutation_texture_refs: BTreeMap::new(),
        source_class: source_class.to_owned(),
        source_offset: offset,
        hidden: false,
    })
}

/// Maps `@Owner.FIELD` sound references to the sound name each static
/// `SoundEvent` field is registered under (`ldc "name"; ...; putstatic FIELD`).
fn resolve_sound_event_fields(
    compiled: &crate::discovery::compiled_registry::CompiledRegistryIndex,
    source_texts: &HashMap<PathBuf, String>,
    entities: &mut BTreeMap<String, EntityMetadata>,
) {
    let mut names: HashMap<String, String> = HashMap::new();
    // Decompiled source can be the only available input, or can take metadata
    // precedence over the compiled class. Recover SoundEvent holder names from
    // source declarations too, then let compiled initializers fill any gaps.
    for (field, name) in source_sound_event_fields(source_texts) {
        names.entry(field).or_insert(name);
    }
    // class -> (superclass, [ambient, hurt, death]) for inheriting mod base classes.
    let mut hierarchy: HashMap<String, (String, [Option<String>; 3])> = HashMap::new();
    for class in compiled.parsed_class_paths.values() {
        let class = class.as_ref();
        let mut slots: [Option<String>; 3] = [None, None, None];
        for method in &class.methods {
            let slot = match method.name.as_str() {
                "func_70639_aQ" | "getLivingSound" | "func_184639_G" | "getAmbientSound" => 0,
                "func_70621_aR" | "getHurtSound" | "func_184601_bQ" => 1,
                "func_70673_aS" | "getDeathSound" | "func_184615_bR" => 2,
                _ => continue,
            };
            let Some(code) = method.code.as_ref() else { continue };
            let Ok(instructions) = decode_instructions(&code.code) else { continue };
            slots[slot] = instructions.iter().filter(|i| i.opcode == 0xb2).find_map(|i| {
                let (owner, field, descriptor) = compiled_u16(&i.operands, 0).and_then(|n| class.member_reference(n))?;
                (descriptor == "Lnet/minecraft/util/SoundEvent;").then(|| format!("{}.{}", simple_name(&owner), field))
            });
        }
        hierarchy.insert(
            simple_name(class.this_name().unwrap_or("")).to_owned(),
            (class.super_name().map(simple_name).unwrap_or("").to_owned(), slots),
        );
    }
    // Preserve inheritance when only decompiled .java files are available.
    // If bytecode already supplied a hierarchy entry, source only fills slots
    // that the compiled scan could not recover.
    let class_re = cached_regex(r"\bclass\s+([A-Za-z_$][\w$]*)(?:\s+extends\s+([A-Za-z_$][\w$.]*))?")
        .expect("fixed source class hierarchy regex");
    for text in source_texts.values() {
        let source = strip_java_comments(text);
        let Some(class_match) = class_re.captures(&source) else { continue };
        let Some(class_name) = class_match.get(1).map(|value| value.as_str()) else { continue };
        let parent = class_match.get(2).map(|value| simple_name(value.as_str()).to_owned()).unwrap_or_default();
        let source_slots = source_entity_sound_slots(&source);
        let entry = hierarchy.entry(simple_name(class_name).to_owned())
            .or_insert((parent, [None, None, None]));
        for (target, found) in entry.1.iter_mut().zip(source_slots) {
            if target.is_none() { *target = found; }
        }
    }
    for class in compiled.parsed_class_paths.values() {
        let class = class.as_ref();
        let Some(clinit) = class.methods.iter().find(|m| m.name == "<clinit>") else { continue };
        let Some(code) = clinit.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        let owner = simple_name(class.this_name().unwrap_or("")).to_owned();
        let mut last = None;
        for i in &instructions {
            if matches!(i.opcode, 0x12 | 0x13) {
                if let Some(CompiledValue::Text(t)) = compiled_constant(class, i) { last = Some(t); }
            } else if i.opcode == 0xb3 {
                if let Some((_, field, descriptor)) = compiled_u16(&i.operands, 0).and_then(|n| class.member_reference(n)) {
                    if descriptor == "Lnet/minecraft/util/SoundEvent;" {
                        if let Some(name) = last.take() { names.insert(format!("{owner}.{field}"), name); }
                    }
                }
            }
        }
    }
    for (class_name, entity) in entities.iter_mut() {
        let mut inherited: [Option<String>; 3] = [None, None, None];
        let mut current = hierarchy.get(simple_name(class_name)).map(|(parent, _)| parent.clone());
        for _ in 0..8 {
            let Some(name) = current.take() else { break };
            let Some((parent, slots)) = hierarchy.get(&name) else { break };
            for (target, found) in inherited.iter_mut().zip(slots) {
                if target.is_none() { *target = found.clone(); }
            }
            current = Some(parent.clone());
        }
        let slots = [&mut entity.behavior.living_sound, &mut entity.behavior.hurt_sound, &mut entity.behavior.death_sound];
        for (slot, inherit) in slots.into_iter().zip(inherited) {
            if slot.is_none() { *slot = inherit.map(|r| format!("@{r}")); }
            if let Some(reference) = slot.as_deref().and_then(|v| v.strip_prefix('@')) {
                let by_field = || {
                    let field = reference.rsplit('.').next().unwrap_or(reference);
                    let mut matches = names.iter()
                        .filter(|(key, _)| key.rsplit('.').next() == Some(field))
                        .map(|(_, value)| value.clone());
                    let first = matches.next()?;
                    matches.next().is_none().then_some(first)
                };
                *slot = names.get(reference).cloned().or_else(by_field).or_else(|| {
                    crate::source::forge::v1_12_2::audio::sound_events::vanilla_sound_constant(&format!("@{reference}"))
                        .map(|constant| format!("vanilla:{constant}"))
                });
            }
        }
    }
}

/// Renderer class created by an `IRenderFactory` lambda or constructor reference.
fn lambda_renderer_class(class: &ClassFile, bootstrap_index: u16) -> Option<String> {
    let bootstrap = class.bootstrap_methods.get(bootstrap_index as usize)?;
    for argument in &bootstrap.arguments {
        let Some(Some(crate::bytecode::ConstantPoolEntry::MethodHandle { reference_index, .. })) =
            class.constant_pool.get(*argument as usize) else { continue };
        let (owner, name, descriptor) = class.member_reference(*reference_index)?;
        if name == "<init>" { return Some(owner); }
        if owner != class.this_name().unwrap_or("") { continue; }
        let method = class.methods.iter().find(|m| m.name == name && m.descriptor == descriptor)?;
        let code = method.code.as_ref()?;
        let instructions = decode_instructions(&code.code).ok()?;
        return instructions.iter().find(|i| i.opcode == 0xbb)
            .and_then(|i| compiled_u16(&i.operands, 0))
            .and_then(|index| class.class_name(index))
            .map(str::to_owned);
    }
    None
}

/// First `.png` string constant of a renderer class: the entity texture it binds.
pub fn renderer_texture_hint(class: &ClassFile) -> Option<String> {
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        for instruction in &instructions {
            if !matches!(instruction.opcode, 0x12 | 0x13) { continue; }
            if let Some(CompiledValue::Text(text)) = compiled_constant(class, instruction) {
                if text.to_ascii_lowercase().ends_with(".png") { return Some(text); }
            }
        }
    }
    None
}


/// Texture a shared renderer picks for one entity: `getEntityTexture` often chains `instanceof` tests over several
/// `ResourceLocation` constants (one renderer drawing apple, golden and enchanted cows). `chain` is the entity's own
/// simple class name followed by its ancestors; the first matching test wins, else the unconditional return.
pub fn renderer_texture_for_entity(class: &ClassFile, chain: &[String]) -> Option<String> {
    // Which png each static ResourceLocation field is built from.
    let mut field_png: BTreeMap<String, String> = BTreeMap::new();
    if let Some(init) = class.methods.iter().find(|m| m.name == "<clinit>") {
        let instructions = decode_instructions(&init.code.as_ref()?.code).ok()?;
        let mut last_png: Option<String> = None;
        for instruction in &instructions {
            match instruction.opcode {
                0x12 | 0x13 => {
                    if let Some(CompiledValue::Text(text)) = compiled_constant(class, instruction) {
                        if text.to_ascii_lowercase().ends_with(".png") { last_png = Some(text); }
                    }
                }
                0xb3 if instruction.operands.len() >= 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    if let (Some((_, field, _)), Some(png)) = (class.member_reference(index), last_png.take()) {
                        field_png.insert(field, png);
                    }
                }
                _ => {}
            }
        }
    }
    if field_png.len() < 2 { return None; }
    let method = class.methods.iter().find(|m| m.name == "func_110775_a" && m.descriptor.starts_with("(Lnet/minecraft/entity/Entity;)"))?;
    let instructions = decode_instructions(&method.code.as_ref()?.code).ok()?;
    let mut pending: Option<String> = None;
    let mut tests: Vec<(String, String)> = Vec::new();
    let mut default: Option<String> = None;
    for instruction in &instructions {
        match instruction.opcode {
            0xc1 => {
                pending = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).and_then(|i| class.class_name(i)).map(|name| simple_name(name).to_owned());
            }
            0xb2 if instruction.operands.len() >= 2 => {
                let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                let Some((_, field, _)) = class.member_reference(index) else { continue };
                let Some(png) = field_png.get(&field) else { continue };
                match pending.take() {
                    Some(test) => tests.push((test, png.clone())),
                    None => default = Some(png.clone()),
                }
            }
            _ => {}
        }
    }
    for (test, png) in &tests {
        if chain.iter().any(|name| name == test) { return Some(png.clone()); }
    }
    default
}

/// Recover a renderer's explicit scale field from its constructor bytecode.
pub fn renderer_visual_scale(class: &ClassFile) -> Option<f64> {
    let init = class.methods.iter().find(|method| method.name == "<init>" && method.code.is_some())?;
    let instructions = decode_instructions(&init.code.as_ref()?.code).ok()?;
    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode != 0xb5 || instruction.operands.len() < 2 { continue; }
        let member_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let Some((_, field_name, _)) = class.member_reference(member_index) else { continue; };
        if !field_name.to_ascii_lowercase().contains("scale") { continue; }
        let start = index.saturating_sub(4);
        for value_instruction in instructions[start..index].iter().rev() {
            if let Some(CompiledValue::Number(value)) = compiled_constant(class, value_instruction) {
                if value.is_finite() && value > 0.0 && value <= 16.0 { return Some(value); }
            }
        }
    }
    None
}

/// Model class and shadow size a compiled renderer constructor builds.
pub fn renderer_model_info(class: &ClassFile) -> (Option<String>, Option<f64>) {
    let Some(init) = class.methods.iter().find(|m| m.name == "<init>" && m.code.is_some()) else { return (None, None) };
    let Ok(instructions) = decode_instructions(&init.code.as_ref().unwrap().code) else { return (None, None) };
    let mut model = None;
    let mut shadow = None;
    for instruction in &instructions {
        if instruction.opcode == 0xbb && model.is_none() {
            if let Some(name) = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).and_then(|i| class.class_name(i)) {
                if simple_name(name).starts_with("Model") { model = Some(simple_name(name).to_owned()); }
            }
        }
        if (0x0b..=0x0d).contains(&instruction.opcode) || matches!(instruction.opcode, 0x12 | 0x13) {
            if let Some(CompiledValue::Number(v)) = compiled_constant(class, instruction) {
                if model.is_some() && shadow.is_none() && v > 0.0 && v < 8.0 { shadow = Some(v); }
            }
        }
    }
    (model, shadow)
}

fn compiled_mutation_texture_references(class: &ClassFile) -> BTreeMap<u32, String> {
    let mut static_textures = HashMap::<String, String>::new();
    if let Some(initializer) = class.methods.iter().find(|method| method.name == "<clinit>") {
        if let Some(code) = initializer.code.as_ref() {
            if let Ok(instructions) = decode_instructions(&code.code) {
                for (index, instruction) in instructions.iter().enumerate() {
                    if instruction.opcode != 0xb3 || instruction.operands.len() < 2 { continue; }
                    let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let Some((_, field, _)) = class.member_reference(reference) else { continue; };
                    let Some(path) = instructions[..index].iter().rev().take(14).find_map(|candidate| {
                        if !matches!(candidate.opcode, 0x12 | 0x13) { return None; }
                        let constant_index = if candidate.opcode == 0x12 {
                            *candidate.operands.first()? as u16
                        } else {
                            u16::from_be_bytes([*candidate.operands.first()?, *candidate.operands.get(1)?])
                        };
                        class.string_constant(constant_index).map(str::to_owned)
                    }) else { continue; };
                    if path.to_ascii_lowercase().contains(".png") {
                        static_textures.insert(field, path);
                    }
                }
            }
        }
    }

    let stage_field = cached_regex(r"(?i)(?:SUPER[_A-Z]*MUTATION|MUTATION)[A-Z_$0-9]*_([1-3])$")
        .expect("compiled mutation texture field regex");
    let mut output = BTreeMap::new();
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        let reads_mutation = instructions.iter().any(|instruction| {
            matches!(instruction.opcode, 0xb6..=0xb9)
                && instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]))
                    .and_then(|index| class.member_reference(index))
                    .is_some_and(|(_, name, _)| name == "getMutation")
        });
        if !reads_mutation { continue; }
        for instruction in &instructions {
            if instruction.opcode != 0xb2 || instruction.operands.len() < 2 { continue; }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let Some((_, field, _)) = class.member_reference(reference) else { continue; };
            let Some(stage) = stage_field.captures(&field).and_then(|capture| {
                capture.get(1)?.as_str().parse::<u32>().ok()
            }) else { continue; };
            if let Some(path) = static_textures.get(&field) {
                output.insert(stage, path.clone());
            }
        }
    }
    output
}

fn class_texture_references(class: &ClassFile) -> Vec<String> {
    let pattern = cached_regex(r"(?i)[A-Za-z0-9_./\\-]{1,240}\.png")
        .expect("class PNG texture reference regex");
    let resource_path = cached_regex(
        r"(?i)(?:textures/)?(?:entity|entities|mob|mobs|models)/[A-Za-z0-9_./-]{1,200}"
    ).expect("class texture resource regex");
    let mut references = HashSet::new();
    for entry in &class.constant_pool {
        let text = match entry.as_ref() {
            Some(crate::bytecode::ConstantPoolEntry::Utf8(value)) => Some(value.as_str()),
            _ => None,
        };
        if let Some(text) = text {
            for found in pattern.find_iter(text) {
                references.insert(found.as_str().replace('\\', "/"));
            }
            for found in resource_path.find_iter(text) {
                references.insert(found.as_str().replace('\\', "/"));
            }
        }
    }
    let mut output: Vec<String> = references.into_iter().collect();
    output.sort_by_key(|value| value.to_ascii_lowercase());
    output
}


fn parse_compiled_registration_class(path: &Path) -> Result<Vec<RendererRegistration>> {
    let bytes = fs::read(path).with_context(|| format!("Reading compiled registry {}", path.display()))?;
    let class = ClassFile::parse(&bytes)?;
    parse_compiled_registration_class_file(&class, path)
}

fn parse_compiled_registration_class_file(class: &ClassFile, path: &Path) -> Result<Vec<RendererRegistration>> {
    let class_name = class.this_name()
        .map(|name| simple_name(name).to_owned())
        .unwrap_or_else(|| path.file_stem().and_then(|value| value.to_str()).unwrap_or("Unknown").to_owned());
    let textures = class_texture_references(class);
    let mut registrations = Vec::new();

    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let instructions = match decode_instructions(&code.code) {
            Ok(instructions) => instructions,
            Err(_) => continue,
        };
        if !instructions.iter().any(|instruction| {
            matches!(instruction.opcode, 0xb6..=0xb9)
                && instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]))
                    .and_then(|index| class.member_reference(index))
                    .map(|(_, name, _)| matches!(name.as_str(),
                        "registerEntityRenderingHandler" | "registerRender" |
                        "registerRenderer" | "registerEntityRenderer"
                    ))
                    .unwrap_or(false)
        }) {
            continue;
        }

        let descriptor = match parse_method_descriptor(&method.descriptor) {
            Ok(descriptor) => descriptor,
            Err(_) => continue,
        };
        let is_static = method.access_flags & 0x0008 != 0;
        let mut locals = HashMap::<usize, CompiledValue>::new();
        if !is_static { locals.insert(0, CompiledValue::Null); }
        let mut slot = if is_static { 0 } else { 1 };
        for parameter in &descriptor.parameters {
            locals.insert(slot, CompiledValue::Null);
            slot += parameter.slots();
        }
        let mut stack = Vec::<CompiledValue>::new();
        let mut objects = Vec::<CompiledObject>::new();

        for instruction in &instructions {
            let op = instruction.opcode;
            if op == 0x00 { continue; }

            if let Some((index, load)) = compiled_local(instruction) {
                if load {
                    stack.push(locals.get(&index).cloned().unwrap_or(CompiledValue::Null));
                } else {
                    locals.insert(index, compiled_pop(&mut stack));
                }
                continue;
            }

            if (0x02..=0x14).contains(&op) {
                if let Some(value) = compiled_constant(class, instruction) {
                    stack.push(value);
                }
                continue;
            }

            match op {
                0x01 => stack.push(CompiledValue::Null),
                0xbb => {
                    let index = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).unwrap_or(0);
                    let name = class.class_name(index).unwrap_or("java/lang/Object").to_owned();
                    let object_index = objects.len();
                    objects.push(CompiledObject { class_name: name, arguments: Vec::new() });
                    stack.push(CompiledValue::Object(object_index));
                }
                0x57 => { let _ = compiled_pop(&mut stack); }
                0x58 => { let _ = compiled_pop(&mut stack); let _ = compiled_pop(&mut stack); }
                0x59 => {
                    if let Some(value) = stack.last().cloned() { stack.push(value); }
                }
                0x5a => {
                    if stack.len() >= 2 {
                        let first = compiled_pop(&mut stack);
                        let second = compiled_pop(&mut stack);
                        stack.push(first.clone());
                        stack.push(second);
                        stack.push(first);
                    }
                }
                0x5c => {
                    if stack.len() >= 2 {
                        let first = stack[stack.len() - 2].clone();
                        let second = stack[stack.len() - 1].clone();
                        stack.push(first);
                        stack.push(second);
                    } else if let Some(value) = stack.last().cloned() {
                        stack.push(value);
                    }
                }
                0x5f => {
                    if stack.len() >= 2 {
                        let len = stack.len();
                        stack.swap(len - 1, len - 2);
                    }
                }
                0xb2 => {
                    let index = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).unwrap_or(0);
                    let field = class.member_reference(index)
                        .map(|(owner, name, _)| format!("{}.{}", simple_name(&owner), name))
                        .unwrap_or_default();
                    stack.push(CompiledValue::Field(field));
                }
                0xb4 => {
                    let _ = compiled_pop(&mut stack);
                    stack.push(CompiledValue::Null);
                }
                0xb3 => { let _ = compiled_pop(&mut stack); }
                0xb5 => { let _ = compiled_pop(&mut stack); let _ = compiled_pop(&mut stack); }
                0xb6..=0xb9 => {
                    let cp_index = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).unwrap_or(0);
                    let Some((owner, name, descriptor)) = class.member_reference(cp_index) else { continue; };
                    let parsed = match parse_method_descriptor(&descriptor) {
                        Ok(parsed) => parsed,
                        Err(_) => continue,
                    };
                    let arguments = compiled_pop_n(&mut stack, parsed.parameters.len());
                    let receiver = if op == 0xb8 { CompiledValue::Null } else { compiled_pop(&mut stack) };

                    if name == "<init>" {
                        if let CompiledValue::Object(index) = receiver {
                            if let Some(object) = objects.get_mut(index) {
                                object.class_name = owner;
                                object.arguments = arguments;
                            }
                        }
                    } else if let Some(registration) = compiled_registration_from_call(
                        &name,
                        &arguments,
                        &objects,
                        &format!("{class_name}.class"),
                        instruction.offset,
                        &textures,
                    ) {
                        registrations.push(registration);
                    } else if !matches!(parsed.return_type, crate::bytecode::JvmType::Void) {
                        stack.push(CompiledValue::Null);
                    }
                }
                0xba => {
                    let cp_index = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).unwrap_or(0);
                    let argument_count = class.invoke_dynamic(cp_index)
                        .and_then(|(_, _, descriptor)| parse_method_descriptor(&descriptor).ok())
                        .map(|descriptor| descriptor.parameters.len())
                        .unwrap_or(0);
                    let _ = compiled_pop_n(&mut stack, argument_count);
                    // 1.12 renderer factories are lambdas / `RenderX::new` handles.
                    let renderer = class.invoke_dynamic(cp_index)
                        .and_then(|(bootstrap, _, _)| lambda_renderer_class(class, bootstrap));
                    match renderer {
                        Some(name) => {
                            let object_index = objects.len();
                            objects.push(CompiledObject { class_name: name, arguments: Vec::new() });
                            stack.push(CompiledValue::Object(object_index));
                        }
                        None => stack.push(CompiledValue::Null),
                    }
                }
                0xc0 | 0xc1 => {}
                0xac..=0xb1 | 0xbf => break,
                _ => {}
            }
        }
    }
    Ok(registrations)
}



fn compiled_registry_names(compiled: &crate::discovery::compiled_registry::CompiledRegistryIndex) -> BTreeMap<String, String> {
    let mut result = BTreeMap::new();
    let markers = ["registerModEntity", "registerGlobalEntityID", "EntityEntryBuilder"];
    for info in compiled.classes.values() {
        let Some(class) = compiled.parsed_class_paths.get(&info.path) else { continue };
        let class = class.as_ref();
        let has_marker = class.constant_pool.iter().flatten().any(|entry| {
            matches!(entry, crate::bytecode::ConstantPoolEntry::Utf8(value)
                if markers.iter().any(|marker| value.as_str() == *marker)
                    || value.ends_with("/EntityEntryBuilder"))
        });
        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            let mut recent_class = String::new();
            let mut recent_string = String::new();
            for instruction in &instructions {
                if (0x12..=0x14).contains(&instruction.opcode) {
                    match compiled_constant(class, instruction) {
                        Some(CompiledValue::Class(value)) => recent_class = simple_name(&value).to_owned(),
                        Some(CompiledValue::Text(value)) => recent_string = value,
                        _ => {}
                    }
                }
                if !matches!(instruction.opcode, 0xb6..=0xb9) { continue; }
                let Some(index) = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])) else { continue; };
                let Some((_, name, descriptor)) = class.member_reference(index) else { continue; };
                // 1.12 mods usually wrap EntityEntryBuilder in a helper such as
                // customEntityEntry(Class, String, int, int): any call shaped
                // (Class, String, ...) next to the builder registers a mob.
                let helper_shape = descriptor.starts_with("(Ljava/lang/Class;Ljava/lang/String;")
                    && ["entity", "entry", "projectile", "mob", "register"].iter()
                        .any(|token| name.to_ascii_lowercase().contains(token));
                if (has_marker && matches!(name.as_str(), "registerModEntity" | "registerGlobalEntityID") || helper_shape)
                    && !recent_class.is_empty()
                    && !recent_string.is_empty()
                {
                    result.entry(recent_class.clone()).or_insert_with(|| recent_string.clone());
                }
            }
        }
    }
    result
}


/// Spawn egg colors passed to a legacy entity registration. Registration helpers that skip the egg (names containing
/// "eggless") are ignored.
fn compiled_egg_colors(compiled: &crate::discovery::compiled_registry::CompiledRegistryIndex) -> BTreeMap<String, (i32, i32)> {
    let mut result = BTreeMap::new();
    for info in compiled.classes.values() {
        let Some(class) = compiled.parsed_class_paths.get(&info.path) else { continue };
        let class = class.as_ref();
        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue };
            let Ok(instructions) = decode_instructions(&code.code) else { continue };
            let mut recent_class = String::new();
            let mut ints: Vec<i32> = Vec::new();
            for instruction in &instructions {
                if instruction.opcode == 0x12 || instruction.opcode == 0x13 || (0x02..=0x11).contains(&instruction.opcode) {
                    match compiled_constant(class, instruction) {
                        Some(CompiledValue::Class(value)) => { recent_class = simple_name(&value).to_owned(); ints.clear(); }
                        Some(CompiledValue::Number(value)) if value.fract() == 0.0 => ints.push(value as i32),
                        Some(CompiledValue::Text(_)) => ints.clear(),
                        _ => {}
                    }
                }
                if !matches!(instruction.opcode, 0xb6..=0xb9) { continue; }
                let Some(index) = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])) else { continue };
                let Some((_, name, descriptor)) = class.member_reference(index) else { continue };
                let lower = name.to_ascii_lowercase();
                let registers = descriptor.starts_with("(Ljava/lang/Class;Ljava/lang/String;")
                    && ["entity", "entry", "mob", "register"].iter().any(|token| lower.contains(token))
                    && !lower.contains("eggless") && !lower.contains("projectile");
                if registers && !recent_class.is_empty() && ints.len() >= 2 {
                    let (primary, secondary) = (ints[ints.len() - 2], ints[ints.len() - 1]);
                    if descriptor.contains("II") { result.entry(recent_class.clone()).or_insert((primary, secondary)); }
                }
                ints.clear();
            }
        }
    }
    result
}

fn entity_attribute_name(field: &str) -> Option<&'static str> {
    match field {
        "field_111267_a" | "maxHealth" | "MAX_HEALTH" | "GENERIC_MAX_HEALTH" => Some("health"),
        "field_111263_d" | "movementSpeed" | "MOVEMENT_SPEED" | "GENERIC_MOVEMENT_SPEED" => Some("movement_speed"),
        "field_111264_e" | "attackDamage" | "ATTACK_DAMAGE" | "GENERIC_ATTACK_DAMAGE" => Some("attack_damage"),
        "field_111265_b" | "followRange" | "FOLLOW_RANGE" | "GENERIC_FOLLOW_RANGE" => Some("follow_range"),
        "armor" | "ARMOR" | "ARMOR_VALUE" => Some("armor"),
        _ => None,
    }
}

fn default_entity_metadata(class_name: &str, registry: Option<&str>) -> EntityMetadata {
    EntityMetadata {
        class_name: class_name.to_owned(),
        display_name: class_display_name(registry.unwrap_or(class_name)),
        registry_name: registry.map(str::to_owned).unwrap_or_else(|| registry_slug(class_name)),
        superclass: String::new(),
        width: default_width(),
        height: default_height(),
        health: default_health(),
        movement_speed: default_speed(),
        attack_damage: default_attack(),
        armor: 0.0,
        follow_range: default_follow(),
        xp: 0,
        fire_immune: false,
        water_mob: false,
        flying_mob: false,
        ai_classes: Vec::new(),
        warnings: Vec::new(),
        behavior: Default::default(),
    }
}

fn inherit_entity_behaviors(
    entities: &mut BTreeMap<String, EntityMetadata>,
    java_files: &BTreeMap<String, PathBuf>,
    java_texts: &HashMap<PathBuf, String>,
    class_files: &BTreeMap<String, PathBuf>,
) {
    for entity in entities.values_mut() {
        let mut parent_name = entity.superclass.clone();
        let mut seen = HashSet::new();
        let mut inherited_tasks = Vec::new();
        let mut inherited_breeding_items = Vec::new();
        let mut inherited_taming = Vec::new();
        let mut inherited_ai = Vec::new();
        let mut inherited_pathfinding = BTreeMap::new();
        let mut inherited_flying = false;
        let mut inherited_water = false;
        let mut inherited_tameable = false;
        let mut inherited_animal = false;
        let mut inherited_spawn = SpawnBehavior::default();
        let mut inherited_no_gravity = false;
        let mut inherited_no_clip = false;
        let mut inherited_disable_fall_damage = false;
        let mut inherited_non_collidable = false;
        let mut inherited_non_pushable = false;
        let child_declares_spawn = entity.behavior.spawn_rules.has_spawn_predicate;

        for _ in 0..10 {
            let simple_parent = simple_name(&parent_name).to_owned();
            if simple_parent.is_empty() || !seen.insert(simple_parent.clone()) { break; }
            if simple_parent == "EntityTameable" || simple_parent == "TamableAnimal" { inherited_tameable = true; inherited_animal = true; }
            if simple_parent == "EntityAnimal" || simple_parent == "Animal" { inherited_animal = true; }
            let source_path = java_files.get(&simple_parent)
                .or_else(|| java_files.iter().find(|(name, _)| compact_name(name) == compact_name(&simple_parent)).map(|(_, path)| path));
            let bytecode_path = class_files.get(&simple_parent)
                .or_else(|| class_files.iter().find(|(name, _)| compact_name(name) == compact_name(&simple_parent)).map(|(_, path)| path));
            let parent_metadata = if let Some(path) = source_path {
                java_texts.get(path).and_then(|text| {
                    parse_entity_source_metadata_from_text(text, path, None).ok()
                })
            } else if let Some(path) = bytecode_path {
                Some(parse_entity_class_metadata(path, &simple_parent, None))
            } else {
                None
            };
            let Some(parent) = parent_metadata else { break; };

            inherited_flying |= parent.flying_mob;
            inherited_water |= parent.water_mob;
            inherited_ai.extend(parent.ai_classes.iter().cloned());
            inherited_tasks.extend(parent.behavior.tasks.iter().cloned());
            inherited_breeding_items.extend(parent.behavior.breeding_items.iter().cloned());
            inherited_taming.extend(parent.behavior.taming.iter().cloned());
            inherited_no_gravity |= parent.behavior.no_gravity;
            inherited_no_clip |= parent.behavior.no_clip;
            inherited_disable_fall_damage |= parent.behavior.disable_fall_damage;
            inherited_non_collidable |= parent.behavior.non_collidable;
            inherited_non_pushable |= parent.behavior.non_pushable;
            for (kind, malus) in &parent.behavior.pathfinding_malus {
                inherited_pathfinding.entry(kind.clone()).or_insert(*malus);
            }
            if !child_declares_spawn {
                inherited_spawn.has_spawn_predicate |= parent.behavior.spawn_rules.has_spawn_predicate;
                inherited_spawn.reject_peaceful |= parent.behavior.spawn_rules.reject_peaceful;
                if inherited_spawn.dimension_id.is_none() {
                    inherited_spawn.dimension_id = parent.behavior.spawn_rules.dimension_id;
                }
                if inherited_spawn.random_chance_one_in.is_none() {
                    inherited_spawn.random_chance_one_in = parent.behavior.spawn_rules.random_chance_one_in;
                }
            }
            parent_name = parent.superclass;
        }

        let local_tasks = std::mem::take(&mut entity.behavior.tasks);
        inherited_tasks.extend(local_tasks);
        let mut task_seen = HashSet::new();
        inherited_tasks.retain(|task| task_seen.insert((
            task.target, task.priority, task.class_name.clone(), task.args.clone()
        )));
        entity.behavior.tasks = inherited_tasks;
        inherited_breeding_items.extend(std::mem::take(&mut entity.behavior.breeding_items));
        let mut breeding_item_seen = HashSet::new();
        inherited_breeding_items.retain(|item| breeding_item_seen.insert(item.clone()));
        entity.behavior.breeding_items = inherited_breeding_items;
        inherited_taming.extend(std::mem::take(&mut entity.behavior.taming));
        let mut taming_seen = HashSet::new();
        inherited_taming.retain(|rule| taming_seen.insert(rule.clone()));
        entity.behavior.taming = inherited_taming;
        entity.ai_classes.extend(inherited_ai);
        entity.ai_classes.sort();
        entity.ai_classes.dedup();
        entity.flying_mob |= inherited_flying;
        entity.water_mob |= inherited_water;
        entity.behavior.tameable |= inherited_tameable;
        entity.behavior.breedable |= inherited_animal;
        entity.behavior.no_gravity |= inherited_no_gravity;
        entity.behavior.no_clip |= inherited_no_clip;
        entity.behavior.disable_fall_damage |= inherited_disable_fall_damage;
        entity.behavior.non_collidable |= inherited_non_collidable;
        entity.behavior.non_pushable |= inherited_non_pushable;
        for (kind, malus) in inherited_pathfinding {
            entity.behavior.pathfinding_malus.entry(kind).or_insert(malus);
        }
        if !child_declares_spawn && inherited_spawn.has_spawn_predicate {
            entity.behavior.spawn_rules = inherited_spawn;
        }
    }
}

fn compact_name(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn parse_entity_class_metadata(path: &Path, class_name: &str, registry: Option<&str>) -> EntityMetadata {
    let parsed = fs::read(path).ok().and_then(|bytes| ClassFile::parse(&bytes).ok());
    let Some(class) = parsed else {
        let mut metadata = default_entity_metadata(class_name, registry);
        metadata.warnings.push(
            "Compiled entity class could not be parsed; numeric attributes and superclass traits remain defaults.".to_owned()
        );
        return metadata;
    };
    parse_entity_class_metadata_from_class(&class, class_name, registry)
}

fn parse_entity_class_metadata_from_class(class: &ClassFile, class_name: &str, registry: Option<&str>) -> EntityMetadata {
    let mut metadata = default_entity_metadata(class_name, registry);
    metadata.superclass = class.super_name().map(simple_name).unwrap_or("").to_owned();
    let superclass = metadata.superclass.to_ascii_lowercase();
    metadata.water_mob = ["watermob", "wateranimal", "watercreature", "squid", "fish"]
        .iter().any(|token| superclass.contains(token));
    metadata.flying_mob = ["flying", "floating", "hover", "ambient", "bat", "ghast", "dragon"]
        .iter().any(|token| superclass.contains(token));
    metadata.behavior.spawn_rules = compiled_entity_spawn_behavior(class);
    metadata.behavior.taming = compiled_taming_rules(class);
    metadata.behavior.pathfinding_malus = compiled_pathfinding_malus(class);
    recover_compiled_entity_physics(class, &mut metadata.behavior);
    metadata.behavior.breeding_items = compiled_breeding_items(class);
    metadata.fire_immune = class.constant_pool.iter().filter_map(|entry| match entry.as_ref() {
        Some(crate::bytecode::ConstantPoolEntry::Utf8(value)) => Some(value.as_str()),
        _ => None,
    }).any(|value| value.contains("fireImmune") || value.contains("field_70178_ae"));

    for method in &class.methods {
        let slot = match method.name.as_str() {
            "func_70639_aQ" | "getLivingSound" | "func_184639_G" | "getAmbientSound" => 0,
            "func_70621_aR" | "getHurtSound" | "func_184601_bQ" | "getHurtSound_" => 1,
            "func_70673_aS" | "getDeathSound" | "func_184615_bR" => 2,
            _ => continue,
        };
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        let text = instructions.iter().filter(|i| matches!(i.opcode, 0x12..=0x14))
            .find_map(|i| match compiled_constant(class, i) {
                Some(CompiledValue::Text(t)) if !t.trim().is_empty() => Some(t),
                _ => None,
            })
            .or_else(|| {
                // 1.12: `return SoundInit.FIELD;` -- resolved after all classes are parsed.
                instructions.iter().filter(|i| i.opcode == 0xb2).find_map(|i| {
                    let (owner, field, descriptor) = compiled_u16(&i.operands, 0).and_then(|n| class.member_reference(n))?;
                    (descriptor == "Lnet/minecraft/util/SoundEvent;")
                        .then(|| format!("@{}.{}", simple_name(&owner), field))
                })
            });
        if let Some(text) = text {
            match slot {
                0 => metadata.behavior.living_sound = Some(text),
                1 => metadata.behavior.hurt_sound = Some(text),
                _ => metadata.behavior.death_sound = Some(text),
            }
        }
    }

    let mut found_attributes = HashSet::<&'static str>::new();
    let mut size_values = Vec::<(f64, f64)>::new();
    let mut conditional_size_values = Vec::<(f64, f64)>::new();
    let mut saw_branch = false;
    let mut ai_classes = HashSet::<String>::new();

    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        let mut stack = Vec::<CompiledValue>::new();
        let mut objects = Vec::<CompiledObject>::new();
        let mut current_attribute: Option<&'static str> = None;
        let mut recent_numeric: Option<f64> = None;

        for instruction in &instructions {
            let op = instruction.opcode;
            if matches!(op, 0x99..=0xa6 | 0xc6 | 0xc7) { saw_branch = true; }
            if op == 0x00 { continue; }

            if let Some((index, load)) = compiled_local(instruction) {
                if load {
                    stack.push(CompiledValue::Null);
                } else {
                    let _ = compiled_pop(&mut stack);
                }
                let _ = index;
                continue;
            }
            if matches!(op, 0x15..=0x18 | 0x1a..=0x29) {
                stack.push(CompiledValue::Null);
                continue;
            }
            if matches!(op, 0x36..=0x39 | 0x3b..=0x4a) {
                let _ = compiled_pop(&mut stack);
                continue;
            }

            if (0x02..=0x14).contains(&op) {
                if let Some(value) = compiled_constant(class, instruction) {
                    if let CompiledValue::Number(number) = value {
                        recent_numeric = Some(number);
                        stack.push(CompiledValue::Number(number));
                    } else {
                        stack.push(value);
                    }
                }
                continue;
            }

            match op {
                0x01 => stack.push(CompiledValue::Null),
                0xbb => {
                    let index = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).unwrap_or(0);
                    let name = class.class_name(index).unwrap_or("java/lang/Object").to_owned();
                    let simple = simple_name(&name);
                    if simple.starts_with("EntityAI") || simple.ends_with("Goal") {
                        ai_classes.insert(simple.to_owned());
                    }
                    let object_index = objects.len();
                    objects.push(CompiledObject { class_name: name, arguments: Vec::new() });
                    stack.push(CompiledValue::Object(object_index));
                }
                0x57 => { let _ = compiled_pop(&mut stack); }
                0x58 => { let _ = compiled_pop(&mut stack); let _ = compiled_pop(&mut stack); }
                0x59 => {
                    if let Some(value) = stack.last().cloned() { stack.push(value); }
                }
                0x5a => {
                    if stack.len() >= 2 {
                        let first = compiled_pop(&mut stack);
                        let second = compiled_pop(&mut stack);
                        stack.push(first.clone());
                        stack.push(second);
                        stack.push(first);
                    }
                }
                0x5c => {
                    if stack.len() >= 2 {
                        let first = stack[stack.len() - 2].clone();
                        let second = stack[stack.len() - 1].clone();
                        stack.push(first);
                        stack.push(second);
                    } else if let Some(value) = stack.last().cloned() {
                        stack.push(value);
                    }
                }
                0xb2 => {
                    let index = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).unwrap_or(0);
                    if let Some((owner, name, _)) = class.member_reference(index) {
                        current_attribute = entity_attribute_name(&name).or(current_attribute);
                        stack.push(CompiledValue::Field(format!("{}.{}", simple_name(&owner), name)));
                    } else {
                        stack.push(CompiledValue::Null);
                    }
                }
                0xb4 => {
                    let _ = compiled_pop(&mut stack);
                    let field = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]))
                        .and_then(|index| class.member_reference(index))
                        .map(|(_, name, _)| name)
                        .filter(|name| matches!(name.as_str(), "field_70714_bg" | "field_70715_bh" | "tasks" | "targetTasks" | "goalSelector" | "targetSelector"));
                    stack.push(field.map(CompiledValue::Field).unwrap_or(CompiledValue::Null));
                }
                0xb3 => { let _ = compiled_pop(&mut stack); }
                0xb5 => {
                    let value = compiled_pop(&mut stack);
                    let _owner = compiled_pop(&mut stack);
                    if let Some((_, field, _)) = class.member_reference(instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).unwrap_or(0)) {
                        if matches!(field.as_str(), "field_70728_aV" | "xpReward" | "experienceReward") {
                            if let CompiledValue::Number(number) = value {
                                metadata.xp = number as i32;
                                recent_numeric = Some(number);
                            } else if let Some(number) = recent_numeric {
                                metadata.xp = number as i32;
                            }
                        }
                    }
                }
                0xb6..=0xb9 => {
                    let index = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).unwrap_or(0);
                    let Some((owner, name, descriptor)) = class.member_reference(index) else { continue; };
                    let Ok(parsed) = parse_method_descriptor(&descriptor) else { continue; };
                    let arguments = compiled_pop_n(&mut stack, parsed.parameters.len());
                    let receiver = if op == 0xb8 { CompiledValue::Null } else { compiled_pop(&mut stack) };

                    if name == "<init>" {
                        if let CompiledValue::Object(object_index) = receiver {
                            if let Some(object) = objects.get_mut(object_index) {
                                object.class_name = owner;
                                object.arguments = arguments;
                            }
                        }
                    } else if matches!(name.as_str(), "addTask" | "addGoal" | "func_75776_a") && arguments.len() == 2 {
                        if let (CompiledValue::Number(priority), CompiledValue::Object(object_index)) = (&arguments[0], &arguments[1]) {
                            let target = matches!(&receiver, CompiledValue::Field(f) if f == "field_70715_bh" || f == "targetTasks" || f == "targetSelector");
                            if let Some(object) = objects.get(*object_index) {
                                metadata.behavior.tasks.push(AiTask {
                                    target,
                                    priority: *priority as i32,
                                    class_name: simple_name(&object.class_name).to_owned(),
                                    args: object.arguments.iter().map(|argument| match argument {
                                        CompiledValue::Number(n) => format!("{n}"),
                                        CompiledValue::Class(c) => simple_name(c).to_owned(),
                                        CompiledValue::Field(c) => c.clone(),
                                        CompiledValue::Text(t) => format!("{t:?}"),
                                        _ => "?".to_owned(),
                                    }).collect(),
                                });
                            }
                        }
                    } else if matches!(name.as_str(), "setSize" | "func_70105_a") && arguments.len() >= 2 {
                        let numbers: Vec<f64> = arguments.iter().filter_map(|value| {
                            if let CompiledValue::Number(number) = value { Some(*number) } else { None }
                        }).collect();
                        if numbers.len() >= 2 {
                            let pair = (numbers[numbers.len() - 2], numbers[numbers.len() - 1]);
                            if saw_branch { conditional_size_values.push(pair); } else { size_values.push(pair); }
                        }
                    } else if matches!(name.as_str(), "setBaseValue" | "func_111128_a" | "add")
                        && current_attribute.is_some()
                    {
                        let value = arguments.last().and_then(|argument| {
                            if let CompiledValue::Number(number) = argument { Some(*number) } else { None }
                        });
                        if let (Some(attribute), Some(number)) = (current_attribute, value) {
                            match attribute {
                                "health" => metadata.health = number,
                                "movement_speed" => metadata.movement_speed = number,
                                "attack_damage" => metadata.attack_damage = number,
                                "follow_range" => metadata.follow_range = number,
                                "armor" => metadata.armor = number,
                                _ => {}
                            }
                            found_attributes.insert(attribute);
                        }
                        current_attribute = None;
                    } else if !matches!(parsed.return_type, crate::bytecode::JvmType::Void) {
                        stack.push(CompiledValue::Null);
                    }
                }
                0xba => {
                    let index = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).unwrap_or(0);
                    let count = class.invoke_dynamic(index)
                        .and_then(|(_, _, descriptor)| parse_method_descriptor(&descriptor).ok())
                        .map(|descriptor| descriptor.parameters.len())
                        .unwrap_or(0);
                    let _ = compiled_pop_n(&mut stack, count);
                    stack.push(CompiledValue::Null);
                }
                0xc0 | 0xc1 => {}
                0xac..=0xb1 | 0xbf => break,
                _ => {}
            }
        }
    }

    // Sizes set only under a condition (Girlfriend's Valentine's-day giant) lose to unconditional ones.
    if size_values.is_empty() { size_values = conditional_size_values; }
    let has_size_assignment = !size_values.is_empty();
    if let Some((width, height)) = size_values.iter().copied()
        .max_by(|a, b| (a.0 * a.1).total_cmp(&(b.0 * b.1)))
    {
        metadata.width = width;
        metadata.height = height;
    }
    metadata.ai_classes = ai_classes.into_iter().collect();
    metadata.ai_classes.sort();

    for (attribute, label) in [
        ("health", "maximum health"),
        ("attack_damage", "attack damage"),
        ("movement_speed", "movement speed"),
    ] {
        if !found_attributes.contains(attribute) {
            metadata.warnings.push(format!(
                "{} was not assigned directly in this compiled entity class; the MCreator value is a safe fallback and may come from a superclass or custom stats helper.",
                label[..1].to_ascii_uppercase() + &label[1..]
            ));
        }
    }
    if !has_size_assignment {
        metadata.warnings.push("Entity dimensions were not assigned directly in the compiled class; default dimensions remain in use.".to_owned());
    }
    metadata.warnings.push(
        "Entity source was unavailable; compiled constructor and attribute bytecode were used. Unrecognized fields remain at defaults.".to_owned()
    );
    metadata
}

static GRAPH_CACHE: std::sync::OnceLock<std::sync::Mutex<HashMap<String, (u64, ModGraph)>>> = std::sync::OnceLock::new();

/// Cached front-end for [`scan_mod_graph_uncached`]. A port run asks for the same
/// graph from several stages (the port itself and projectile discovery); each
/// scan decodes every class and Java file, so identical requests are served from
/// a cache keyed by the canonical roots and invalidated by any change to a
/// scanned file's path, size or modification time.
pub fn scan_mod_graph(root: &Path, source_roots: &[PathBuf]) -> Result<ModGraph> {
    use std::hash::{Hash, Hasher};
    let canonical_root = canonical_path(root);
    let mut roots = vec![canonical_root];
    for candidate in source_roots {
        let path = canonical_path(candidate);
        if !roots.contains(&path) { roots.push(path); }
    }
    let key = roots.iter().map(|path| path.to_string_lossy().into_owned()).collect::<Vec<_>>().join("|");
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut hasher);
    for root in &roots {
        if root.is_file() {
            hash_file_state(root, &mut hasher);
            continue;
        }
        let mut files: Vec<PathBuf> = WalkDir::new(root).follow_links(false).into_iter()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_type().is_file())
            .map(|entry| entry.into_path())
            .collect();
        files.sort();
        for file in &files { hash_file_state(file, &mut hasher); }
    }
    let fingerprint = hasher.finish();
    let cache = GRAPH_CACHE.get_or_init(|| std::sync::Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some((cached, graph)) = guard.get(&key) {
            if *cached == fingerprint { return Ok(graph.clone()); }
        }
    }
    let graph = scan_mod_graph_uncached(root, source_roots)?;
    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, (fingerprint, graph.clone()));
    }
    Ok(graph)
}

fn hash_file_state<H: std::hash::Hasher>(path: &Path, hasher: &mut H) {
    use std::hash::Hash;
    path.hash(hasher);
    if let Ok(metadata) = fs::metadata(path) {
        metadata.len().hash(hasher);
        if let Ok(modified) = metadata.modified() {
            if let Ok(elapsed) = modified.duration_since(std::time::UNIX_EPOCH) {
                elapsed.as_nanos().hash(hasher);
            }
        }
    }
}

fn scan_mod_graph_uncached(root: &Path, source_roots: &[PathBuf]) -> Result<ModGraph> {
    let root = canonical_path(root);
    let roots = {
        let mut result = vec![root.clone()];
        for candidate in source_roots {
            let path = canonical_path(candidate);
            if !result.contains(&path) { result.push(path); }
        }
        result
    };
    let mut class_paths = list_source_files(&roots, "class");
    let java_paths = list_source_files(&roots, "java");
    let loaded_java: Vec<(PathBuf, String)> = java_paths.par_iter()
        .filter_map(|path| read_java(path).ok().map(|text| (path.clone(), text)))
        .collect();
    let java_texts: HashMap<PathBuf, String> = loaded_java.into_iter().collect();
    let compiled_content = crate::discovery::compiled_registry::scan_compiled_registrations(&roots)?;
    for info in compiled_content.classes.values() {
        if !class_paths.contains(&info.path) {
            class_paths.push(info.path.clone());
        }
    }
    class_paths.sort();
    class_paths.dedup();
    let mut class_files = BTreeMap::<String, PathBuf>::new();
    for path in &class_paths {
        let class_name = simple_name(path.file_stem().and_then(|v| v.to_str()).unwrap_or("")).to_owned();
        let replace = class_files.get(&class_name).map(|old| {
            old.file_stem().map(|v| v.to_string_lossy().contains('$')).unwrap_or(false)
                && !path.file_stem().map(|v| v.to_string_lossy().contains('$')).unwrap_or(false)
        }).unwrap_or(true);
        if replace { class_files.insert(class_name, path.clone()); }
    }
    let mut java_files = BTreeMap::<String, PathBuf>::new();
    for path in &java_paths {
        let class_name = simple_name(path.file_stem().and_then(|v| v.to_str()).unwrap_or("")).to_owned();
        java_files.entry(class_name).or_insert_with(|| path.clone());
    }

    let index = source_index(&java_paths);
    // Entity registry IDs are separate from the broader item/block registry map.
    let mut entity_registry = compiled_registry_names(&compiled_content);
    for (entity, name) in registry_names(&java_paths, &java_texts) {
        entity_registry.insert(entity, name);
    }
    // The compiled generic registry scanner also sees modern RegistryObject
    // registrations. Keep only classes whose bytecode hierarchy is entity-like.
    for (class, names) in &compiled_content.registries {
        if !compiled_class_is_entity(class, &compiled_content.classes) { continue; }
        if let Some(name) = names.iter().next() {
            entity_registry.entry(class.clone()).or_insert_with(|| name.clone());
        }
    }
    let mut registry = entity_registry.clone();
    for (class, names) in &compiled_content.registries {
        if let Some(name) = names.iter().next() {
            registry.entry(class.clone()).or_insert_with(|| name.clone());
        }
    }
    for (entity, name) in &entity_registry {
        registry.insert(entity.clone(), name.clone());
    }
    let field_entities = registry_field_entities(&java_paths, &java_texts);
    let mut registrations = Vec::new();
    let mut warnings = compiled_content.warnings.clone();
    let call_pattern = crate::parsing::regex_cache::cached_regex(r"\b(registerEntityRenderingHandler|registerRender|registerRenderer|registerEntityRenderer)\s*\(").unwrap();
    let source_registrations: Vec<(PathBuf, Vec<RendererRegistration>)> = java_paths.par_iter()
        .map(|path| {
            let mut found_registrations = Vec::new();
            let Some(text) = java_texts.get(path) else { return (path.clone(), found_registrations); };
            for found in call_pattern.find_iter(text) {
                let open = text[found.start()..found.end()].rfind('(').unwrap() + found.start();
                let Ok((raw_args, _end)) = extract_balanced(text, open, '(', ')') else { continue; };
                let name = call_pattern.captures(&text[found.start()..found.end()])
                    .map(|value| value[1].to_owned()).unwrap_or_default();
                if let Some(registration) = parse_registration_call(
                    &name, &raw_args, path, found.start(), &field_entities, &index, &java_texts
                ) {
                    found_registrations.push(registration);
                }
            }
            (path.clone(), found_registrations)
        })
        .collect();
    let mut source_registrations = source_registrations;
    source_registrations.sort_by_key(|(path, _)| path.to_string_lossy().to_ascii_lowercase());
    for (_, mut found) in source_registrations {
        registrations.append(&mut found);
    }

    // Decompiled source is not always available. Recover legacy class-literal
    // registrations directly from JVM Code attributes when the class constant
    // pool advertises one of the known renderer-registration methods.
    let registration_markers = [
        b"registerEntityRenderingHandler".as_slice(),
        b"registerRender".as_slice(),
        b"registerRenderer".as_slice(),
        b"registerEntityRenderer".as_slice(),
    ];
    let compiled_registrations: Vec<(PathBuf, Result<Vec<RendererRegistration>, String>)> =
        class_paths.par_iter().filter_map(|path| {
            let class = compiled_content.parsed_class_paths.get(path)?;
            let has_marker = class.constant_pool.iter().flatten().any(|entry| {
                matches!(entry, crate::bytecode::ConstantPoolEntry::Utf8(value)
                    if registration_markers.iter().any(|marker| value.as_bytes() == *marker))
            });
            if !has_marker { return None; }
            Some((path.clone(), parse_compiled_registration_class_file(class.as_ref(), path)
                .map_err(|error| format!("{error:#}"))))
        }).collect();
    let mut compiled_registrations = compiled_registrations;
    compiled_registrations.sort_by_key(|(path, _)| path.to_string_lossy().to_ascii_lowercase());
    for (path, parsed) in compiled_registrations {
        match parsed {
            Ok(found) => registrations.extend(found),
            Err(error) => warnings.push(format!(
                "Could not recover compiled renderer registrations from {}: {error}",
                path.display()
            )),
        }
    }

    // Add texture constants from the renderer class itself as well as references
    // that may live in the registration/bootstrap class.
    for registration in &mut registrations {
        if let Some(path) = class_files.get(&registration.renderer_class) {
            if let Some(class) = compiled_content.parsed_class_paths.get(path) {
                registration.texture_refs.extend(class_texture_references(class.as_ref()));
                registration.texture_refs.sort_by_key(|value| value.to_ascii_lowercase());
                registration.texture_refs.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
                registration.mutation_texture_refs.extend(compiled_mutation_texture_references(class.as_ref()));
            }
        }
    }

    // Merge bytecode/source duplicates without collapsing genuine constructor
    // variants that use different model arguments, shadow sizes or visual scales.
    let mut seen = HashSet::new();
    registrations.retain(|reg| seen.insert((
        reg.entity_class.clone(),
        reg.renderer_class.clone(),
        reg.model_class.clone(),
        format!("{:?}", reg.model_args),
        reg.shadow_size.to_bits(),
        reg.visual_scale.to_bits(),
    )));
    registrations.sort_by_key(|reg| (
        reg.entity_class.to_ascii_lowercase(),
        reg.renderer_class.to_ascii_lowercase(),
        reg.source_offset
    ));

    let mut entity_names: Vec<String> = entity_registry.keys().cloned().collect();
    entity_names.extend(registrations.iter().map(|registration| registration.entity_class.clone()));
    entity_names.sort_by_key(|name| (name.to_ascii_lowercase(), name.clone()));
    entity_names.dedup();

    let entity_results: Vec<(String, EntityMetadata)> = entity_names.par_iter()
        .map(|entity_name| {
            let entity_registry_name = entity_registry.get(entity_name).or_else(|| registry.get(entity_name));
            let source = java_files.get(entity_name).or_else(|| java_files.get(simple_name(entity_name)));
            let compiled = class_files.get(entity_name).or_else(|| class_files.get(simple_name(entity_name)));
            let metadata = if let (Some(path), true) = (source, compiled.is_none()) {
                java_texts.get(path)
                    .map(|text| parse_entity_source_metadata_from_text(text, path, entity_registry_name.map(String::as_str)))
                    .unwrap_or_else(|| parse_entity_source_metadata(path, entity_registry_name.map(String::as_str)))
                    .unwrap_or_else(|_| {
                        let mut fallback = default_entity_metadata(entity_name, entity_registry_name.map(String::as_str));
                        fallback.warnings.push("Entity source metadata was not fully parsed; defaults remain in use.".to_owned());
                        fallback
                    })
            } else if let Some(path) = compiled {
                if let Some(class) = compiled_content.parsed_class_paths.get(path) {
                    parse_entity_class_metadata_from_class(
                        class.as_ref(), entity_name, entity_registry_name.map(String::as_str)
                    )
                } else {
                    parse_entity_class_metadata(path, entity_name, entity_registry_name.map(String::as_str))
                }
            } else {
                let mut fallback = default_entity_metadata(entity_name, entity_registry_name.map(String::as_str));
                fallback.warnings.push("Entity class source and compiled class were not found; metadata defaults remain in use.".to_owned());
                fallback
            };
            let mut metadata = metadata;
            if let Some((path, text)) = source.and_then(|path| java_texts.get(path).map(|text| (path, text))) {
                if let Ok(source_metadata) = parse_entity_source_metadata_from_text(
                    text, path, entity_registry_name.map(String::as_str)
                ) {
                    // Source goal constructors retain more useful argument names than the
                    // compiled stack approximation. Prefer the source-ordered list when it
                    // is present, while keeping compiled evidence as a fallback.
                    if !source_metadata.behavior.tasks.is_empty() {
                        metadata.behavior.tasks = source_metadata.behavior.tasks;
                    }
                    if !source_metadata.behavior.breeding_items.is_empty() {
                        metadata.behavior.breeding_items = source_metadata.behavior.breeding_items;
                    }
                    metadata.ai_classes.extend(source_metadata.ai_classes);
                    metadata.ai_classes.sort();
                    metadata.ai_classes.dedup();
                    metadata.flying_mob |= source_metadata.flying_mob;
                    metadata.water_mob |= source_metadata.water_mob;
                    if source_metadata.behavior.spawn_rules.has_spawn_predicate {
                        metadata.behavior.spawn_rules = source_metadata.behavior.spawn_rules;
                    }
                    for (kind, malus) in source_metadata.behavior.pathfinding_malus {
                        metadata.behavior.pathfinding_malus.insert(kind, malus);
                    }
                }
                if metadata.behavior.taming.is_empty() { metadata.behavior.taming = extract_taming_rules(text); }
                if metadata.behavior.sound_cues.is_empty() { metadata.behavior.sound_cues = extract_sound_cues(text); }
            }
            (entity_name.clone(), metadata)
        })
        .collect();
    let mut entities: BTreeMap<String, EntityMetadata> = entity_results.into_iter().collect();
    resolve_sound_event_fields(&compiled_content, &java_texts, &mut entities);
    inherit_entity_behaviors(&mut entities, &java_files, &java_texts, &class_files);
    // Registered "entities" that are not mobs: tile entities, fishing hooks and the LaserBall-style projectiles
    // (their renderer draws an item sprite). They would otherwise become zombie-skinned PathfinderMobs.
    let non_mobs: Vec<String> = entities.keys().filter(|name| {
        let mut current = class_files.get(name.as_str()).or_else(|| class_files.get(simple_name(name))).cloned();
        for _ in 0..10 {
            let Some(path) = current.take() else { return false };
            let Some(class) = compiled_content.parsed_class_paths.get(&path) else { return false };
            let Some(sup) = class.super_name() else { return false };
            if matches!(simple_name(sup), "TileEntity" | "EntityFishHook" | "LaserBall") { return true; }
            current = class_files.get(simple_name(sup)).cloned();
        }
        false
    }).cloned().collect();
    for name in non_mobs { entities.remove(&name); }
    for registration in &mut registrations {
        let Some(path) = class_files.get(&registration.renderer_class) else { continue };
        let Some(class) = compiled_content.parsed_class_paths.get(path) else { continue };
        if let Some(scale) = renderer_visual_scale(class.as_ref()) {
            if scale.is_finite() && scale > 0.0 && scale <= 16.0 {
                registration.visual_scale = scale;
            }
        }
        {
            let header = format!("class {} ", registration.renderer_class);
            let multiplied = java_texts.values().any(|text| text.contains(&header)
                && cached_regex(r"super\s*\([^;]*\bpar2\s*\*\s*par3\b").map_or(false, |re| re.is_match(text)));
            if multiplied {
                let numbers: Vec<f64> = registration.renderer_args.iter().filter_map(|value| value.as_f64()).collect();
                if numbers.len() >= 2 {
                    let (base, scale) = (numbers[numbers.len() - 2], numbers[numbers.len() - 1]);
                    registration.shadow_size = base * scale;
                    if (registration.visual_scale - 1.0).abs() < 1e-9 { registration.visual_scale = scale; }
                } else {
                    registration.shadow_size *= registration.visual_scale;
                }
            }
        }
        if let (Some(model), Some(entity)) = (Some(registration.model_class.clone()).filter(|m| !m.is_empty()).or_else(|| renderer_model_info(class.as_ref()).0), entities.get_mut(&registration.entity_class)) {
            if !class_files.contains_key(&model) && !class_files.contains_key(simple_name(&model)) {
                entity.behavior.vanilla_model.get_or_insert(model);
            }
        }
        {
            let mut chain = vec![simple_name(&registration.entity_class).to_owned()];
            let mut current = class_files.get(&registration.entity_class).or_else(|| class_files.get(simple_name(&registration.entity_class))).cloned();
            for _ in 0..10 {
                let Some(path) = current.take() else { break };
                let Some(entity_class) = compiled_content.parsed_class_paths.get(&path) else { break };
                let Some(sup) = entity_class.super_name() else { break };
                chain.push(simple_name(sup).to_owned());
                current = class_files.get(simple_name(sup)).cloned();
            }
            let hint = renderer_texture_for_entity(class.as_ref(), &chain).or_else(|| renderer_texture_hint(class.as_ref()));
            if let (Some(hint), Some(entity)) = (hint, entities.get_mut(&registration.entity_class)) {
                entity.behavior.texture_hint.get_or_insert(hint);
            }
            if entities.get(&registration.entity_class).is_some_and(|e| e.width == default_width() && e.height == default_height()) {
                let inherited = chain.iter().find_map(|c| entities.get(c).filter(|p| p.width != default_width() || p.height != default_height()).map(|p| (p.width, p.height)))
                    .or_else(|| chain.last().filter(|last| !class_files.contains_key(*last)).and_then(|last| vanilla_entity_size(last)));
                if let (Some((w, h)), Some(entity)) = (inherited, entities.get_mut(&registration.entity_class)) { entity.width = w; entity.height = h; }
            }
            if let (Some(last), Some(entity)) = (chain.last(), entities.get_mut(&registration.entity_class)) {
                if !class_files.contains_key(last) { entity.behavior.vanilla_ancestor.get_or_insert(last.clone()); }
            }
        }
    }
    // Entities that choose their skin in `getTexture()` keep the candidates as static ResourceLocations
    // on the entity class chain (EntityButterfly.texture5..8, Cockateil.texture1..6, ...).
    for (name, entity) in entities.iter_mut() {
        let mut variants: Vec<String> = Vec::new();
        let mut current = class_files.get(name).or_else(|| class_files.get(simple_name(name))).cloned();
        for _ in 0..8 {
            let Some(path) = current.take() else { break };
            let Some(class) = compiled_content.parsed_class_paths.get(&path) else { break };
            if let Some(init) = class.methods.iter().find(|m| m.name == "<clinit>") {
                if let Some(code) = init.code.as_ref() {
                    if let Ok(ins) = decode_instructions(&code.code) {
                        for instruction in &ins {
                            if !matches!(instruction.opcode, 0x12 | 0x13) { continue; }
                            if let Some(CompiledValue::Text(text)) = compiled_constant(class.as_ref(), instruction) {
                                if text.to_ascii_lowercase().ends_with(".png") && !variants.contains(&text) { variants.push(text); }
                            }
                        }
                    }
                }
            }
            current = class.super_name().and_then(|sup| class_files.get(simple_name(sup))).cloned();
        }
        entity.behavior.texture_variants = variants;
    }
    for registration in &registrations {
        if let Some(entity) = entities.get_mut(&registration.entity_class) {
            if registration.visual_scale.is_finite() && registration.visual_scale > 0.0
                && (registration.visual_scale - 1.0).abs() > 1e-6 {
                entity.behavior.render_scale.get_or_insert(registration.visual_scale);
            }
        }
    }

    if registrations.is_empty() {
        warnings.push("No supported source or compiled renderer registrations were found in the supplied roots.".to_owned());
    }

    Ok(ModGraph {
        root,
        source_roots: roots,
        class_files,
        java_files,
        registrations,
        entities,
        registry_names: registry,
        egg_colors: compiled_egg_colors(&compiled_content),
        field_registry: compiled_content.field_registry,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn recovers_mob_sound_getters_and_registered_sound_ids_from_source() {
        let temp = tempdir().unwrap();
        let base_path = temp.path().join("BaseLegacyMob.java");
        let mob_path = temp.path().join("EntityCryonus.java");
        let sounds_path = temp.path().join("SoundInit.java");
        let base_source = r#"
            public class BaseLegacyMob extends EntityMob {
                protected SoundEvent func_184639_G() { return SoundInit.CRYONUS_AMBIENT; }
                protected SoundEvent func_184601_bQ(DamageSource source) { return SoundInit.CRYONUS_HURT; }
            }
        "#;
        let mob_source = r#"
            public class EntityCryonus extends BaseLegacyMob {
                protected SoundEvent func_184615_bR() { return SoundInit.CRYONUS_DEATH; }
            }
        "#;
        let sounds_source = r#"
            public class SoundInit {
                public static final SoundEvent CRYONUS_AMBIENT = registerCustomSound("cryonus_ambient");
                public static final SoundEvent CRYONUS_HURT = registerCustomSound("cryonus_hurt");
                public static final SoundEvent CRYONUS_DEATH = registerCustomSound("cryonus_death");
            }
        "#;
        let source_texts = HashMap::from([
            (base_path, base_source.to_owned()),
            (mob_path.clone(), mob_source.to_owned()),
            (sounds_path, sounds_source.to_owned()),
        ]);
        let metadata = parse_entity_source_metadata_from_text(
            mob_source, &mob_path, Some("cryonus")
        ).unwrap();
        assert_eq!(metadata.behavior.death_sound.as_deref(), Some("@SoundInit.CRYONUS_DEATH"));

        let mut entities = BTreeMap::from([("EntityCryonus".to_owned(), metadata)]);
        resolve_sound_event_fields(
            &crate::discovery::compiled_registry::CompiledRegistryIndex::default(),
            &source_texts,
            &mut entities,
        );
        let behavior = &entities["EntityCryonus"].behavior;
        assert_eq!(behavior.living_sound.as_deref(), Some("cryonus_ambient"));
        assert_eq!(behavior.hurt_sound.as_deref(), Some("cryonus_hurt"));
        assert_eq!(behavior.death_sound.as_deref(), Some("cryonus_death"));
    }

    #[test]
    fn resolves_vanilla_sound_event_fields_from_source_getters() {
        let path = PathBuf::from("EntityPiglin.java");
        let source = r#"
            public class EntityPiglin extends EntityMob {
                protected SoundEvent func_184639_G() { return SoundEvents.field_187935_hi; }
                protected SoundEvent func_184601_bQ(DamageSource source) { return SoundEvents.field_187938_hl; }
                protected SoundEvent func_184615_bR() { return SoundEvents.field_187937_hk; }
            }
        "#;
        let metadata = parse_entity_source_metadata_from_text(source, &path, Some("deviant_piglin")).unwrap();
        let mut entities = BTreeMap::from([("EntityPiglin".to_owned(), metadata)]);
        resolve_sound_event_fields(
            &crate::discovery::compiled_registry::CompiledRegistryIndex::default(),
            &HashMap::from([(path, source.to_owned())]),
            &mut entities,
        );
        let behavior = &entities["EntityPiglin"].behavior;
        assert_eq!(behavior.living_sound.as_deref(), Some("vanilla:ENTITY_ZOMBIFIED_PIGLIN_AMBIENT"));
        assert_eq!(behavior.hurt_sound.as_deref(), Some("vanilla:ENTITY_ZOMBIFIED_PIGLIN_HURT"));
        assert_eq!(behavior.death_sound.as_deref(), Some("vanilla:ENTITY_ZOMBIFIED_PIGLIN_DEATH"));
    }

    #[test]
    fn recovers_compiled_legacy_registry_name_from_class_and_string_constants() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::write(
            root.join("LegacyEntityRegistry.class"),
            include_bytes!("../../tests/fixtures/LegacyEntityRegistry.class")
        ).unwrap();

        let graph = scan_mod_graph(root, &[]).unwrap();
        assert_eq!(graph.registry_names.get("EntityRedAnt").map(String::as_str), Some("red_ant"));
    }

    #[test]
    fn discovers_renderer_registration_from_a_compiled_only_mod_jar() {
        let temp = tempdir().unwrap();
        let archive_path = temp.path().join("compiled-only.jar");
        {
            let file = fs::File::create(&archive_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            writer.start_file(
                "example/LegacyRenderRegistry.class",
                zip::write::FileOptions::default(),
            ).unwrap();
            writer.write_all(include_bytes!("../../tests/fixtures/LegacyRenderRegistry.class")).unwrap();
            writer.finish().unwrap();
        }

        let graph = scan_mod_graph(&archive_path, &[]).unwrap();
        assert_eq!(graph.registrations.len(), 1);
        assert_eq!(graph.registrations[0].entity_class, "EntityPig");
        assert_eq!(graph.registrations[0].renderer_class, "RenderPig");
        assert_eq!(graph.registrations[0].model_class, "ModelPig");
        assert!(graph.class_files.contains_key("LegacyRenderRegistry"));
        assert!(graph.class_files["LegacyRenderRegistry"].is_file());
    }

    #[test]
    fn connects_compiled_entity_class_literal_to_renderer_and_model_constructors() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::write(
            root.join("LegacyRenderRegistry.class"),
            include_bytes!("../../tests/fixtures/LegacyRenderRegistry.class")
        ).unwrap();

        let graph = scan_mod_graph(root, &[]).unwrap();
        assert_eq!(graph.registrations.len(), 1);
        let registration = &graph.registrations[0];
        assert_eq!(registration.entity_class, "EntityPig");
        assert_eq!(registration.renderer_class, "RenderPig");
        assert_eq!(registration.model_class, "ModelPig");
        assert_eq!(registration.model_args, vec![json_number(0.25)]);
        assert!((registration.shadow_size - 0.4).abs() < 1e-6);
        assert_eq!(registration.visual_scale, 1.0);
        assert_eq!(graph.entities["EntityPig"].class_name, "EntityPig");
    }

    #[test]
    fn recovers_compiled_entity_dimensions_attributes_xp_and_ai() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("EntityStatFixture.class");
        let fixture = include_bytes!("../../tests/fixtures/EntityStatFixture.class");
        assert_eq!(&fixture[..4], &[0xca, 0xfe, 0xba, 0xbe], "fixture must be a valid JVM class file");
        let parsed_class = ClassFile::parse(fixture).expect("compiled entity fixture should parse");
        assert!(parsed_class.methods.iter().any(|method| method.name == "init" && method.code.is_some()),
            "fixture should expose the init method Code attribute");
        fs::write(&path, fixture).unwrap();

        let metadata = parse_entity_class_metadata(&path, "EntityStatFixture", None);
        assert!((metadata.width - 1.2).abs() < 1e-5, "metadata recovered: {metadata:#?}");
        assert!((metadata.height - 1.4).abs() < 1e-5);
        assert!((metadata.health - 42.0).abs() < 1e-8);
        assert!((metadata.movement_speed - 0.28).abs() < 1e-8);
        assert!((metadata.attack_damage - 7.0).abs() < 1e-8);
        assert!((metadata.follow_range - 24.0).abs() < 1e-8);
        assert_eq!(metadata.xp, 12);
        assert!(metadata.fire_immune);
        assert!(metadata.flying_mob);
        assert!(metadata.ai_classes.contains(&"EntityAIAttackMelee".to_owned()));
    }

    #[test]
    fn recovers_ordered_legacy_and_modern_ai_goal_registrations_from_source() {
        let source = r#"
            public class MixedMob extends EntityMob {
                protected void initEntityAI() {
                    tasks.addTask(3, new EntityAIWander(this, 1.25D));
                    targetTasks.addTask(1, new EntityAIHurtByTarget(this));
                    this.goalSelector.addGoal(4, new WaterAvoidingRandomStrollGoal(this, 0.8D));
                    this.targetSelector.addGoal(2, new HurtByTargetGoal(this));
                }
            }
        "#;
        let metadata = parse_entity_source_metadata_from_text(
            source, Path::new("MixedMob.java"), Some("mixed_mob")
        ).unwrap();

        assert_eq!(metadata.behavior.tasks.len(), 4);
        assert_eq!(metadata.behavior.tasks[0].class_name, "EntityAIWander");
        assert_eq!(metadata.behavior.tasks[0].priority, 3);
        assert!(!metadata.behavior.tasks[0].target);
        assert_eq!(metadata.behavior.tasks[0].args, vec!["?", "1.25"]);
        assert_eq!(metadata.behavior.tasks[1].class_name, "EntityAIHurtByTarget");
        assert_eq!(metadata.behavior.tasks[1].priority, 1);
        assert!(metadata.behavior.tasks[1].target);
        assert_eq!(metadata.behavior.tasks[2].class_name, "WaterAvoidingRandomStrollGoal");
        assert_eq!(metadata.behavior.tasks[2].priority, 4);
        assert_eq!(metadata.behavior.tasks[2].args, vec!["?", "0.8"]);
        assert_eq!(metadata.behavior.tasks[3].class_name, "HurtByTargetGoal");
        assert!(metadata.behavior.tasks[3].target);
    }

    #[test]
    fn prioritizes_the_entity_texture_accessor_over_renderer_overlays() {
        let source = r#"
            static ResourceLocation SHADOW = new ResourceLocation("examplemod", "textures/entity/shadow.png");
            public ResourceLocation getEntityTexture(Entity entity) {
                return new ResourceLocation("examplemod", "textures/entity/storm_drake");
            }
        "#;
        let references = source_texture_references(source);
        assert_eq!(references.first().map(String::as_str),
            Some("examplemod:textures/entity/storm_drake"));
        assert!(references.iter().any(|value| value == "examplemod:textures/entity/shadow.png"));
    }

    #[test]
    fn recovers_mob_texture_resource_locations_without_png_suffixes() {
        let references = source_texture_references(r#"
            public ResourceLocation getEntityTexture(Entity entity) {
                return new ResourceLocation("examplemod", "textures/entity/storm_drake");
            }
        "#);
        assert!(references.iter().any(|value| value == "examplemod:textures/entity/storm_drake"));

        let references = source_texture_references(r#"
            public ResourceLocation getTextureLocation(Entity entity) {
                return ResourceLocation.fromNamespaceAndPath("examplemod", "entity/stone_golem");
            }
        "#);
        assert!(references.iter().any(|value| value == "examplemod:entity/stone_golem"));
    }

    #[test]
    fn parses_modern_and_legacy_entity_attribute_builder_values() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("EntityAttributeFixture.java");
        fs::write(&path, r#"
            public class EntityAttributeFixture extends EntityMob {
                public void applyAttributes() {
                    getEntityAttribute(SharedMonsterAttributes.maxHealth).setBaseValue(120.0D);
                    getEntityAttribute(SharedMonsterAttributes.movementSpeed).setBaseValue(0.34D);
                    getEntityAttribute(SharedMonsterAttributes.attackDamage).setBaseValue(16.0D);
                    getEntityAttribute(SharedMonsterAttributes.followRange).setBaseValue(48.0D);
                    getEntityAttribute(SharedMonsterAttributes.armor).setBaseValue(10.0D);
                    this.experienceValue = 32;
                }
            }
        "#).unwrap();
        let metadata = parse_entity_source_metadata(&path, Some("attribute_fixture")).unwrap();
        assert_eq!(metadata.health, 120.0);
        assert_eq!(metadata.movement_speed, 0.34);
        assert_eq!(metadata.attack_damage, 16.0);
        assert_eq!(metadata.follow_range, 48.0);
        assert_eq!(metadata.armor, 10.0);
        assert_eq!(metadata.xp, 32);
    }

    #[test]
    fn parses_mojang_attribute_builder_values() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("EntityModernAttributes.java");
        fs::write(&path, r#"
            public class EntityModernAttributes extends Monster {
                AttributeSupplier.Builder createAttributes() {
                    return Mob.createMobAttributes()
                        .add(Attributes.MAX_HEALTH, 80.0D)
                        .add(Attributes.MOVEMENT_SPEED, 0.28D)
                        .add(Attributes.ATTACK_DAMAGE, 12.0D)
                        .add(Attributes.FOLLOW_RANGE, 32.0D)
                        .add(Attributes.ARMOR, 6.0D);
                }
            }
        "#).unwrap();
        let metadata = parse_entity_source_metadata(&path, Some("modern_attributes")).unwrap();
        assert_eq!(metadata.health, 80.0);
        assert_eq!(metadata.movement_speed, 0.28);
        assert_eq!(metadata.attack_damage, 12.0);
        assert_eq!(metadata.follow_range, 32.0);
        assert_eq!(metadata.armor, 6.0);
    }

    #[test]
    fn recognizes_compiled_entity_subclasses_but_not_item_subclasses() {
        use crate::discovery::compiled_registry::CompiledClassInfo;
        let classes = BTreeMap::from([
            ("CustomMobBase".to_owned(), CompiledClassInfo {
                class_name: "CustomMobBase".to_owned(),
                superclass: "net/minecraft/world/entity/monster/Monster".to_owned(),
                access_flags: 0,
                path: PathBuf::new(),
            }),
            ("FrostBeast".to_owned(), CompiledClassInfo {
                class_name: "FrostBeast".to_owned(),
                superclass: "demo/CustomMobBase".to_owned(),
                access_flags: 0,
                path: PathBuf::new(),
            }),
            ("AncientSword".to_owned(), CompiledClassInfo {
                class_name: "AncientSword".to_owned(),
                superclass: "net/minecraft/world/item/SwordItem".to_owned(),
                access_flags: 0,
                path: PathBuf::new(),
            }),
        ]);
        assert!(compiled_class_is_entity("FrostBeast", &classes));
        assert!(!compiled_class_is_entity("AncientSword", &classes));
    }

    #[test]
    fn discovers_registered_entity_without_renderer_registration() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src/main/java/demo/entity")).unwrap();
        fs::write(root.join("src/main/java/demo/entity/EntityNoRenderer.java"), r#"
            public class EntityNoRenderer extends EntityMob {
                public void applyAttributes() {
                    getEntityAttribute(SharedMonsterAttributes.maxHealth).setBaseValue(36.0D);
                }
            }
        "#).unwrap();
        fs::write(root.join("src/main/java/demo/entity/EntityRegistry.java"), r#"
            public class EntityRegistry {
                RegistryObject<EntityType<EntityNoRenderer>> NO_RENDERER =
                    ENTITY_TYPES.register("no_renderer", () -> EntityType.Builder.of(EntityNoRenderer::new, MobCategory.MONSTER).build("no_renderer"));
            }
        "#).unwrap();
        let graph = scan_mod_graph(root, &[]).unwrap();
        let entity = graph.entities.get("EntityNoRenderer")
            .expect("registered mob must be discovered without a renderer registration");
        assert_eq!(entity.registry_name, "no_renderer");
        assert_eq!(entity.health, 36.0);
        assert!(graph.registrations.is_empty());
    }

    #[test]
    fn connects_registry_entity_renderer_and_model_constructor() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src/main/java/demo/entity")).unwrap();
        fs::create_dir_all(root.join("src/main/java/demo/client")).unwrap();
        fs::write(root.join("src/main/java/demo/entity/EntityFireBeetle.java"), r#"
            package demo.entity;
            public class EntityFireBeetle extends EntityMob {
                public EntityFireBeetle() {
                    setSize(1.2F, 1.4F);
                    maxHealth = 42.0D;
                    movementSpeed = 0.28D;
                    attackDamage = 7.0D;
                    tasks.addTask(1, new EntityAIAttackMelee(this, 1.0D, true));
                }
            }
        "#).unwrap();
        fs::write(root.join("src/main/java/demo/entity/EntityRegistry.java"), r#"
            public class EntityRegistry {
                RegistryObject<EntityType<EntityFireBeetle>> FIRE_BEETLE =
                    ENTITY_TYPES.register("fire_beetle", () -> EntityType.Builder.of(EntityFireBeetle::new, MobCategory.MONSTER).build("fire_beetle"));
            }
        "#).unwrap();
        fs::write(root.join("src/main/java/demo/client/ModelFireBeetle.java"), "public class ModelFireBeetle {}").unwrap();
        fs::write(root.join("src/main/java/demo/client/RenderFireBeetle.java"), r#"
            public class RenderFireBeetle extends MobRenderer {
                public RenderFireBeetle(Context ctx) {
                    super(ctx, new ModelFireBeetle(0.25F), 0.4F);
                }
            }
        "#).unwrap();
        fs::write(root.join("src/main/java/demo/client/ClientRegistration.java"), r#"
            public class ClientRegistration {
                void register() {
                    event.registerEntityRenderer(EntityRegistry.FIRE_BEETLE.get(), RenderFireBeetle::new);
                }
            }
        "#).unwrap();

        let graph = scan_mod_graph(root, &[]).unwrap();
        assert_eq!(graph.registrations.len(), 1);
        let registration = &graph.registrations[0];
        assert_eq!(registration.entity_class, "EntityFireBeetle");
        assert_eq!(registration.renderer_class, "RenderFireBeetle");
        assert_eq!(registration.model_class, "ModelFireBeetle");
        assert_eq!(registration.model_args, vec![json_number(0.25)]);
        assert!((registration.shadow_size - 0.4).abs() < 1e-8);
        let metadata = &graph.entities["EntityFireBeetle"];
        assert_eq!(metadata.registry_name, "fire_beetle");
        assert_eq!((metadata.width, metadata.height), (1.2, 1.4));
        assert_eq!(metadata.health, 42.0);
        assert!(metadata.ai_classes.contains(&"EntityAIAttackMelee".to_owned()));
    }

    #[test]
    fn recovers_compiled_pathfinding_malus() {
        use crate::bytecode::{CodeAttribute, MemberInfo};
        use crate::bytecode::classfile::ConstantPoolEntry as Cp;

        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(Cp::Utf8("demo/EntityWaterAvoider".into())), // 1
                Some(Cp::Class { name_index: 1 }), // 2
                Some(Cp::Utf8("net/minecraft/entity/EntityMob".into())), // 3
                Some(Cp::Class { name_index: 3 }), // 4
                Some(Cp::Utf8("net/minecraft/pathfinding/PathNodeType".into())), // 5
                Some(Cp::Class { name_index: 5 }), // 6
                Some(Cp::Utf8("WATER".into())), // 7
                Some(Cp::Utf8("Lnet/minecraft/pathfinding/PathNodeType;".into())), // 8
                Some(Cp::NameAndType { name_index: 7, descriptor_index: 8 }), // 9
                Some(Cp::Fieldref { class_index: 6, name_and_type_index: 9 }), // 10
                Some(Cp::Utf8("demo/EntityWaterAvoider".into())), // 11
                Some(Cp::Class { name_index: 11 }), // 12
                Some(Cp::Utf8("func_184644_a".into())), // 13
                Some(Cp::Utf8("(Lnet/minecraft/pathfinding/PathNodeType;F)V".into())), // 14
                Some(Cp::NameAndType { name_index: 13, descriptor_index: 14 }), // 15
                Some(Cp::Methodref { class_index: 12, name_and_type_index: 15 }), // 16
                Some(Cp::Utf8("applyPathing".into())), // 17
                Some(Cp::Utf8("()V".into())), // 18
                Some(Cp::Float(-1.0)), // 19
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0,
                name: "applyPathing".into(),
                descriptor: "()V".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 3,
                    max_locals: 1,
                    code: vec![
                        0xb2, 0x00, 0x0a, // GETSTATIC PathNodeType.WATER
                        0x12, 0x13,       // LDC -1.0F
                        0xb6, 0x00, 0x10, // func_184644_a(WATER, -1.0F)
                        0xb1,
                    ],
                    ..Default::default()
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };

        assert_eq!(
            compiled_pathfinding_malus(&class).get("WATER"),
            Some(&-1.0)
        );
    }

    #[test]
    fn recovers_compiled_taming_item_and_one_in_n_chance() {
        use crate::bytecode::{CodeAttribute, MemberInfo};
        use crate::bytecode::classfile::ConstantPoolEntry as Cp;

        let constant_pool = vec![
            None,
            Some(Cp::Utf8("demo/EntityCompiledTameable".into())), // 1
            Some(Cp::Class { name_index: 1 }), // 2
            Some(Cp::Utf8("net/minecraft/entity/EntityLivingBase".into())), // 3
            Some(Cp::Class { name_index: 3 }), // 4
            Some(Cp::Utf8("net/minecraft/init/Items".into())), // 5
            Some(Cp::Class { name_index: 5 }), // 6
            Some(Cp::Utf8("wheat".into())), // 7
            Some(Cp::Utf8("Lnet/minecraft/item/Item;".into())), // 8
            Some(Cp::NameAndType { name_index: 7, descriptor_index: 8 }), // 9
            Some(Cp::Fieldref { class_index: 6, name_and_type_index: 9 }), // 10
            Some(Cp::Utf8("java/util/Random".into())), // 11
            Some(Cp::Class { name_index: 11 }), // 12
            Some(Cp::Utf8("nextInt".into())), // 13
            Some(Cp::Utf8("(I)I".into())), // 14
            Some(Cp::NameAndType { name_index: 13, descriptor_index: 14 }), // 15
            Some(Cp::Methodref { class_index: 12, name_and_type_index: 15 }), // 16
            Some(Cp::Utf8("net/minecraft/entity/passive/EntityTameable".into())), // 17
            Some(Cp::Class { name_index: 17 }), // 18
            Some(Cp::Utf8("func_70903_f".into())), // 19
            Some(Cp::Utf8("(Z)V".into())), // 20
            Some(Cp::NameAndType { name_index: 19, descriptor_index: 20 }), // 21
            Some(Cp::Methodref { class_index: 18, name_and_type_index: 21 }), // 22
            Some(Cp::Utf8("interact".into())), // 23
            Some(Cp::Utf8("()V".into())), // 24
            Some(Cp::Utf8("isBreedingItem".into())), // 25
            Some(Cp::Utf8("(Lnet/minecraft/item/ItemStack;)Z".into())), // 26
        ];
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool,
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0,
                name: "interact".into(),
                descriptor: "()V".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 2,
                    max_locals: 2,
                    code: vec![
                        0xb2, 0x00, 0x0a, // GETSTATIC Items.wheat
                        0x10, 0x03,       // BIPUSH 3
                        0xb6, 0x00, 0x10, // Random.nextInt(3)
                        0x04,             // ICONST_1 (setTamed true)
                        0xb6, 0x00, 0x16, // EntityTameable.setTamed(true)
                        0xb1,
                    ],
                    ..Default::default()
                }),
            },
            MemberInfo {
                    access_flags: 0,
                    name: "isBreedingItem".into(),
                    descriptor: "(Lnet/minecraft/item/ItemStack;)Z".into(),
                    attributes: Vec::new(),
                    code: Some(CodeAttribute {
                        max_stack: 1,
                        max_locals: 2,
                        code: vec![
                            0xb2, 0x00, 0x0a, // GETSTATIC Items.wheat
                            0x04,             // ICONST_1
                            0xac,             // IRETURN
                        ],
                        ..Default::default()
                    }),
                },
            ],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };

        assert_eq!(
            compiled_taming_rules(&class),
            vec![("Items.wheat".to_owned(), 3)]
        );
        assert_eq!(compiled_breeding_items(&class), vec!["minecraft:wheat"]);
        let metadata = parse_entity_class_metadata_from_class(&class, "EntityCompiledTameable", Some("compiled_tameable"));
        assert_eq!(metadata.behavior.taming, vec![("Items.wheat".to_owned(), 3)]);
        assert_eq!(metadata.behavior.breeding_items, vec!["minecraft:wheat"]);
    }

    #[test]
    fn recovers_source_taming_food_and_random_success_chance() {
        let source = r#"
            public class EntityTameableBeast extends EntityTameable {
                public boolean interact(Player player) {
                    ItemStack held = player.getHeldItem();
                    if (held.getItem() == Items.wheat && this.rand.nextInt(3) == 0) {
                        this.setTamed(true);
                    }
                    return true;
                }
            }
        "#;
        let metadata = parse_entity_source_metadata_from_text(
            source, Path::new("EntityTameableBeast.java"), Some("tameable_beast")
        ).unwrap();
        assert_eq!(metadata.behavior.taming, vec![("Items.wheat".to_owned(), 3)]);
    }

    #[test]
    fn recovers_breeding_food_and_tempt_goal_items_from_source() {
        let source = r#"
            public class EntityWheatBeast extends EntityAnimal {
                protected void initEntityAI() {
                    tasks.addTask(3, new EntityAITempt(this, 1.25D, Items.wheat, false));
                }
                public boolean isBreedingItem(ItemStack stack) {
                    return stack.getItem() == Items.wheat
                        || stack.getItem() == Items.carrot;
                }
            }
        "#;
        let metadata = parse_entity_source_metadata_from_text(
            source, Path::new("EntityWheatBeast.java"), Some("wheat_beast")
        ).unwrap();
        assert_eq!(metadata.behavior.tasks.len(), 1);
        assert_eq!(metadata.behavior.tasks[0].args, vec!["?", "1.25", "Items.wheat", "false"]);
        assert!(metadata.behavior.breeding_items.contains(&"minecraft:wheat".to_owned()));
        assert!(metadata.behavior.breeding_items.contains(&"minecraft:carrot".to_owned()));
    }

    #[test]
    fn recovers_floating_skyworm_traits_renderer_scale_and_spawn_restrictions() {
        let source = r#"
            public class EntityDeviantSkyworm extends EntityFloatingDeviant {
                public EntityDeviantSkyworm(World world) {
                    this.func_70105_a(2.5F, 2.8F);
                    this.func_184644_a(PathNodeType.WATER, -1.0F);
                }
                public boolean func_70601_bi() {
                    return this.rand.nextInt(5) == 0
                        && this.world.getDifficulty() != EnumDifficulty.PEACEFUL
                        && this.world.provider.getDimension() == 0;
                }
            }
        "#;
        let entity = parse_entity_source_metadata_from_text(
            source, Path::new("EntityDeviantSkyworm.java"), Some("deviant_skyworm")
        ).unwrap();
        assert!(entity.flying_mob, "floating legacy bases should be treated as flying entities");
        assert_eq!((entity.width, entity.height), (2.5, 2.8));
        assert!(entity.behavior.spawn_rules.has_spawn_predicate);
        assert_eq!(entity.behavior.spawn_rules.dimension_id, Some(0));
        assert!(entity.behavior.spawn_rules.reject_peaceful);
        assert_eq!(entity.behavior.spawn_rules.random_chance_one_in, Some(5));
        assert_eq!(entity.behavior.pathfinding_malus.get("WATER"), Some(&-1.0));
    }

    #[test]
    fn inherits_base_mob_ai_goals_and_recovers_renderer_scale() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src/main/java/demo/mob")).unwrap();
        fs::create_dir_all(root.join("src/main/java/demo/client")).unwrap();
        fs::write(root.join("src/main/java/demo/mob/EntityDeviantSkyworm.java"), r#"
            public class EntityDeviantSkyworm extends EntityFloatingDeviant {
                public EntityDeviantSkyworm(World world) { super(world); }
            }
        "#).unwrap();
        fs::write(root.join("src/main/java/demo/mob/EntityFloatingDeviant.java"), r#"
            public class EntityFloatingDeviant extends EntityFlyingDeviant {
                protected void func_184651_r() {
                    this.field_70714_bg.func_75776_a(5, new EntityAIRandomFly(this));
                    this.field_70714_bg.func_75776_a(7, new EntityAILookAround(this));
                    this.field_70715_bh.func_75776_a(1, new EntityAINearestAttackableTarget(this, EntityPlayer.class, false));
                }
            }
        "#).unwrap();
        fs::write(root.join("src/main/java/demo/client/RenderDeviantSkyworm.java"), r#"
            public class RenderDeviantSkyworm {
                private float scale = 3.0F;
                public RenderDeviantSkyworm(Object manager) { new ModelDeviantSkyworm(); }
                public void preRender() { GlStateManager.func_179152_a(this.scale, this.scale, this.scale); }
            }
        "#).unwrap();
        fs::write(root.join("src/main/java/demo/client/ModelDeviantSkyworm.java"), "public class ModelDeviantSkyworm {}").unwrap();
        fs::write(root.join("src/main/java/demo/client/RenderRegistry.java"), r#"
            public class RenderRegistry {
                void register() {
                    RenderingRegistry.registerEntityRenderingHandler(EntityDeviantSkyworm.class, new RenderDeviantSkyworm(null));
                }
            }
        "#).unwrap();

        let graph = scan_mod_graph(root, &[]).unwrap();
        let entity = graph.entities.get("EntityDeviantSkyworm").unwrap();
        assert!(entity.flying_mob);
        assert!(entity.behavior.tasks.iter().any(|task| task.class_name == "EntityAIRandomFly"));
        assert!(entity.behavior.tasks.iter().any(|task| task.class_name == "EntityAINearestAttackableTarget" && task.target));
        assert_eq!(entity.behavior.render_scale, Some(3.0));
        assert_eq!(graph.registrations[0].visual_scale, 3.0);
    }

    #[test]
    fn connects_legacy_class_literal_registration_and_registry_names() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/EntityRedAnt.java"), "public class EntityRedAnt extends EntityMob {}").unwrap();
        fs::write(root.join("src/RenderRedAnt.java"), "public class RenderRedAnt { ModelRedAnt model = new ModelRedAnt(0.1F); }").unwrap();
        fs::write(root.join("src/ModelRedAnt.java"), "public class ModelRedAnt {}").unwrap();
        fs::write(root.join("src/RenderRegistry.java"), r#"
            public class RenderRegistry {
                void register() {
                    RenderingRegistry.registerEntityRenderingHandler(EntityRedAnt.class, new RenderRedAnt());
                }
            }
        "#).unwrap();
        let graph = scan_mod_graph(root, &[]).unwrap();
        assert_eq!(graph.registrations.len(), 1);
        assert_eq!(graph.registrations[0].entity_class, "EntityRedAnt");
        assert_eq!(graph.registrations[0].renderer_class, "RenderRedAnt");
        assert_eq!(graph.registrations[0].model_class, "ModelRedAnt");
    }

    #[test]
    fn discovers_entities_registered_through_custom_entity_entry_helpers() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src/main/java/demo/entity")).unwrap();
        fs::create_dir_all(root.join("src/main/java/demo/client")).unwrap();
        fs::write(root.join("src/main/java/demo/entity/EntityInfinityStone.java"), r#"
            public class EntityInfinityStone extends EntityImmaterial {
                public byte getStoneNum() { return this.stoneNum; }
                public void setStoneNum(byte value) { this.stoneNum = value; }
                public ItemStack getStoneItem() { return ItemInit.dualityCube; }
            }
        "#).unwrap();
        fs::write(root.join("src/main/java/demo/entity/EntityInit.java"), r#"
            public class EntityInit {
                static void register() {
                    customEntityEntry(EntityInfinityStone.class, "infinitystone", 0, 0);
                }
            }
        "#).unwrap();
        fs::write(root.join("src/main/java/demo/client/ModelInfinityCube.java"),
            "public class ModelInfinityCube { public ModelInfinityCube(float scale) {} }"
        ).unwrap();
        fs::write(root.join("src/main/java/demo/client/RenderInfinityStone.java"), r#"
            public class RenderInfinityStone {
                private float scale = 0.25F;
                public RenderInfinityStone(Object manager) { new ModelInfinityCube(0.0F); }
                public void render(Object entity) { GlStateManager.scale(this.scale, this.scale, this.scale); }
                public ResourceLocation getEntityTexture(Entity entity) {
                    switch (((EntityInfinityStone) entity).getStoneNum()) {
                        case 0: return new ResourceLocation("lostinfinity", "textures/stone/cube_duality.png");
                        case 1: return new ResourceLocation("lostinfinity", "textures/stone/cube_aspiration.png");
                        default: return new ResourceLocation("lostinfinity", "textures/stone/cube_duality.png");
                    }
                }
            }
        "#).unwrap();
        fs::write(root.join("src/main/java/demo/client/ModelRegistry.java"), r#"
            public class ModelRegistry {
                static void register() {
                    registerRender(EntityInfinityStone.class, manager -> new RenderInfinityStone(manager));
                }
            }
        "#).unwrap();

        let graph = scan_mod_graph(root, &[]).unwrap();
        let entity = graph.entities.get("EntityInfinityStone")
            .expect("helper-registered raw cube entity should be discovered");
        assert_eq!(entity.registry_name, "infinitystone");
        assert!(graph.registrations.iter().any(|registration| {
            registration.entity_class == "EntityInfinityStone"
                && registration.model_class == "ModelInfinityCube"
                && registration.texture_refs.iter().any(|path| path.ends_with("cube_aspiration.png"))
                && (registration.visual_scale - 0.25).abs() < 1e-6
        }), "cube model, per-stone textures, and renderer scale should be recovered");
    }

    #[test]
    fn recovers_all_three_mutation_stage_texture_switches() {
        let source = r#"
            public static final ResourceLocation TEXTURES_NORMAL =
                new ResourceLocation("lostinfinity:textures/entity/deviant/piglin.png");
            public static final ResourceLocation TEXTURES_SUPER_MUTATION_1 =
                new ResourceLocation("lostinfinity:textures/entity/deviant/super_piglin_1.png");
            public static final ResourceLocation TEXTURES_SUPER_MUTATION_2 =
                new ResourceLocation("lostinfinity:textures/entity/deviant/super_piglin_2.png");
            public static final ResourceLocation TEXTURES_SUPER_MUTATION_3 =
                new ResourceLocation("lostinfinity:textures/entity/deviant/super_piglin_3.png");
            protected ResourceLocation getEntityTexture(EntityDeviantPiglin entity) {
                switch (entity.getMutation()) {
                    case 1: return TEXTURES_SUPER_MUTATION_1;
                    case 2: return TEXTURES_SUPER_MUTATION_2;
                    case 3: return TEXTURES_SUPER_MUTATION_3;
                    default: return TEXTURES_NORMAL;
                }
            }
        "#;
        let textures = source_mutation_texture_references(source);
        assert_eq!(textures.len(), 3);
        assert!(textures[&1].ends_with("super_piglin_1.png"));
        assert!(textures[&2].ends_with("super_piglin_2.png"));
        assert!(textures[&3].ends_with("super_piglin_3.png"));
    }


    #[test]
    fn inherits_immaterial_and_minion_physics_for_abyssal_crabulon() {
        let temp = tempdir().unwrap();
        let immaterial_path = temp.path().join("EntityImmaterial.java");
        let minion_path = temp.path().join("EntityMinion.java");
        let crabulon_path = temp.path().join("EntityAbyssalCrabulon.java");
        let immaterial = r#"
            public class EntityImmaterial extends EntityLiving {
                public EntityImmaterial(World world) {
                    super(world);
                    this.func_189654_d(true);
                }
                public boolean func_70067_L() { return false; }
                public boolean func_70104_M() { return false; }
            }
        "#;
        let minion = r#"
            public class EntityMinion extends EntityImmaterial {
                public EntityMinion(World world) {
                    super(world);
                    this.field_70145_X = true;
                }
                public void func_180430_e(float distance, float multiplier) { }
            }
        "#;
        let crabulon = r#"
            public class EntityAbyssalCrabulon extends EntityMinion {
                public EntityAbyssalCrabulon(World world) { super(world); }
            }
        "#;
        fs::write(&immaterial_path, immaterial).unwrap();
        fs::write(&minion_path, minion).unwrap();
        fs::write(&crabulon_path, crabulon).unwrap();
        let java_files = BTreeMap::from([
            ("EntityImmaterial".to_owned(), immaterial_path.clone()),
            ("EntityMinion".to_owned(), minion_path.clone()),
            ("EntityAbyssalCrabulon".to_owned(), crabulon_path.clone()),
        ]);
        let java_texts = HashMap::from([
            (immaterial_path, immaterial.to_owned()),
            (minion_path, minion.to_owned()),
            (crabulon_path.clone(), crabulon.to_owned()),
        ]);
        let mut entities = BTreeMap::new();
        entities.insert(
            "abyssal_crabulon".to_owned(),
            parse_entity_source_metadata_from_text(
                crabulon, &crabulon_path, Some("abyssal_crabulon")
            ).unwrap()
        );
        inherit_entity_behaviors(
            &mut entities, &java_files, &java_texts, &BTreeMap::new()
        );
        let behavior = &entities["abyssal_crabulon"].behavior;
        assert!(behavior.no_gravity);
        assert!(behavior.no_clip);
        assert!(behavior.disable_fall_damage);
        assert!(behavior.non_collidable);
        assert!(behavior.non_pushable);
    }

}


/// Read the original animal feeding predicate without guessing a default food.
/// Legacy 1.12 uses isBreedingItem/func_70877_b; newer source uses isFood.
/// Compiled-only taming recognizer. It accepts only a literal true argument to
/// setTamed and a nearby static vanilla item/block field; random chances are kept
/// only when the nextInt bound is a recoverable JVM constant.
fn compiled_taming_rules(class: &ClassFile) -> Vec<(String, u32)> {
    let mut rules = Vec::new();
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            if !matches!(instruction.opcode, 0xb6..=0xb9) { continue; }
            let cp_index = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).unwrap_or(0);
            let Some((_, method_name, descriptor)) = class.member_reference(cp_index) else { continue; };
            if !matches!(method_name.as_str(), "func_70903_f" | "setTamed")
                || descriptor != "(Z)V" {
                continue;
            }
            // setTamed(true) must be literal. A dynamic boolean is not enough evidence.
            let true_argument = instructions[index.saturating_sub(3)..index].iter().rev()
                .take(3).any(|previous| {
                    matches!(compiled_constant(class, previous), Some(CompiledValue::Number(value)) if value == 1.0)
                });
            if !true_argument { continue; }

            let start = index.saturating_sub(48);
            let item_field = (start..index).rev().find_map(|candidate| {
                let previous = &instructions[candidate];
                if previous.opcode != 0xb2 { return None; }
                let field_index = compiled_u16(&previous.operands, 0)?;
                let (owner, field, _) = class.member_reference(field_index)?;
                let owner = simple_name(&owner);
                matches!(owner, "Items" | "Blocks").then(|| format!("{owner}.{field}"))
            });
            let Some(item_field) = item_field else { continue; };

            let mut chance = Some(1u32);
            if let Some(random_call) = (start..index).rev().find(|candidate| {
                let call = &instructions[*candidate];
                if !matches!(call.opcode, 0xb6..=0xb9) { return false; }
                let cp_index = compiled_u16(&call.operands, 0).unwrap_or(0);
                class.member_reference(cp_index).is_some_and(|(_, name, descriptor)| {
                    name == "nextInt" && descriptor == "(I)I"
                })
            }) {
                let bound = (random_call.saturating_sub(5)..random_call).rev()
                    .find_map(|candidate| match compiled_constant(class, &instructions[candidate]) {
                        Some(CompiledValue::Number(value)) if value.is_finite() && value > 0.0 => {
                            Some(value as u32)
                        }
                        _ => None,
                    });
                chance = bound.filter(|value| *value > 0);
            }
            let Some(chance) = chance else { continue; };
            if !rules.iter().any(|(existing, _)| existing == &item_field) {
                rules.push((item_field, chance));
            }
        }
    }
    rules
}

/// Recover vanilla foods accepted by the animal's breeding predicate.
fn source_breeding_items(text: &str) -> Vec<String> {
    let source = strip_java_comments(text);
    let method = cached_regex(
        r"(?s)\b(?:isBreedingItem|func_70877_b|isFood)\s*\([^)]*\)\s*\{"
    ).expect("breeding-item method regex");
    let field = cached_regex(r"\b(Items|Blocks)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)")
        .expect("breeding item field regex");
    let mut items = Vec::new();
    for found in method.find_iter(&source) {
        let Some(open) = source[found.start()..found.end()].rfind('{')
            .map(|offset| found.start() + offset) else { continue };
        let Ok((body, _)) = extract_balanced(&source, open, '{', '}') else { continue };
        for capture in field.captures_iter(&body) {
            let Some(owner) = capture.get(1).map(|value| value.as_str()) else { continue };
            let Some(name) = capture.get(2).map(|value| value.as_str()) else { continue };
            if let Some(id) = crate::source::forge::v1_7_10::recipes::vanilla_item_for_field(&format!("{owner}.{name}")) {
                if !items.contains(&id) { items.push(id); }
            }
        }
    }
    items
}

/// Compiled-only counterpart to source_breeding_items. Restrict the scan to the
/// actual food predicate and accept only vanilla Items/Blocks static references.
fn compiled_breeding_items(class: &ClassFile) -> Vec<String> {
    let mut items = Vec::new();
    for method in &class.methods {
        if !matches!(method.name.as_str(), "isBreedingItem" | "func_70877_b" | "isFood") {
            continue;
        }
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        for instruction in &instructions {
            if instruction.opcode != 0xb2 { continue; }
            let index = instruction.operands.get(0..2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])).unwrap_or(0);
            let Some((owner, field, _)) = class.member_reference(index) else { continue };
            let owner = simple_name(&owner);
            if !matches!(owner, "Items" | "Blocks") { continue; }
            if let Some(id) = crate::source::forge::v1_7_10::recipes::vanilla_item_for_field(&format!("{owner}.{field}")) {
                if !items.contains(&id) { items.push(id); }
            }
        }
    }
    items
}

/// Recover `item == X ... nextInt(N) ... setTamed(true)` right-click taming rules from decompiled source.
fn extract_taming_rules(text: &str) -> Vec<(String, u32)> {
    let item_re = cached_regex(r"\b(Items|Blocks)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)")
        .expect("taming item reference regex");
    let tame_re = cached_regex(r"\b(?:func_70903_f|setTamed)\s*\(\s*true\s*\)")
        .expect("taming call regex");
    let chance_re = cached_regex(r"nextInt\s*\(\s*(\d+)\s*\)\s*==\s*\d+")
        .expect("taming chance regex");
    let mut rules: Vec<(String, u32)> = Vec::new();
    for found in tame_re.find_iter(text) {
        let mut start = found.start().saturating_sub(900);
        while !text.is_char_boundary(start) { start += 1; }
        let window = &text[start..found.start()];
        let Some(item) = item_re.captures_iter(window).last() else { continue };
        let Some(owner) = item.get(1).map(|value| value.as_str()) else { continue };
        let Some(field) = item.get(2).map(|value| value.as_str()) else { continue };
        let item_token = format!("{owner}.{field}");
        let item_end = item.get(0).map(|value| value.end()).unwrap_or(0);
        let chance = chance_re.captures_iter(&window[item_end..]).last()
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .unwrap_or(1).max(1);
        let token = item_token;
        if !rules.iter().any(|(existing, _)| *existing == token) {
            rules.push((token, chance));
        }
    }
    rules
}

/// Recover `playSoundAtEntity`/`playSound` calls made from inside mob logic: attack stings (after `attackEntityAsMob`)
/// and random ambient sounds. Calls without a recoverable `nextInt` gate are skipped rather than guessed.
fn extract_sound_cues(text: &str) -> Vec<SoundCue> {
    let call_re = cached_regex(r#"func_(?:72956_a\(\s*[\w.$]+\s*,|85030_a\()\s*"([^"]+)"\s*,\s*([\d.]+)F\s*,\s*([^;]+?)\)\s*;"#).expect("sound cue regex");
    let gate_re = cached_regex(r"nextInt\((\d+)\)\s*(==|!=)\s*\d+").expect("sound gate regex");
    let mut cues: Vec<SoundCue> = Vec::new();
    for caps in call_re.captures_iter(text) {
        let whole = caps.get(0).unwrap();
        let mut start = whole.start().saturating_sub(450);
        while !text.is_char_boundary(start) { start += 1; }
        let window = &text[start..whole.start()];
        let attack_marker = ["func_70652_k(", "attackTargetEntityWithCurrentItem("].into_iter()
            .filter_map(|m| window.rfind(m).map(|i| (i, m))).max_by_key(|(i, _)| *i).map(|(_, m)| m);
        let on_attack = attack_marker.is_some();
        let after_attack = match attack_marker { Some(m) => &window[window.rfind(m).unwrap_or(0)..], None => window };
        let ticker = window.contains("sound_ticker");
        let Some(gate) = gate_re.captures_iter(if on_attack { after_attack } else { &window[window.len().saturating_sub(220).min(window.len())..] }).last() else {
            if on_attack {
                cues.push(SoundCue {
                    sound: caps[1].to_owned(), volume: caps[2].parse().unwrap_or(1.0), pitch: cue_pitch(&caps[3]),
                    chance: if ticker { 0.34 } else { 1.0 }, on_attack: true, requires_passenger: false,
                });
            }
            continue;
        };
        let n: f32 = gate[1].parse::<f32>().unwrap_or(1.0).max(1.0);
        let gate_end = gate.get(0).map(|m| m.end()).unwrap_or(0);
        let tail = {
            let base = if on_attack { window.len() - after_attack.len() } else { window.len().saturating_sub(220).min(window.len()) };
            &window[base + gate_end..]
        };
        let mut chance = if &gate[2] == "==" { 1.0 / n } else { (n - 1.0) / n };
        if tail.contains("} else {") { chance = 1.0 - chance; }
        cues.push(SoundCue {
            sound: caps[1].to_owned(), volume: caps[2].parse().unwrap_or(1.0), pitch: cue_pitch(&caps[3]),
            chance, on_attack, requires_passenger: window.contains("field_70153_n != null"),
        });
    }
    for cue in &mut cues {
        if cue.sound == "splash" { cue.sound = "random.splash".to_owned(); }
    }
    cues.retain(|cue| {
        crate::source::forge::v1_12_2::audio::sound_events::vanilla_sound_constant(&cue.sound).is_some() || cue.sound.starts_with("orespawn:") || !cue.sound.contains('.')
    });
    cues
}

fn cue_pitch(expr: &str) -> f32 {
    expr.trim().trim_end_matches(['F', 'f']).parse::<f32>().unwrap_or(1.0)
}

/// 1.7.10 default collision size of the vanilla mobs a mod entity may extend without calling `setSize` itself.
fn vanilla_entity_size(class: &str) -> Option<(f64, f64)> {
    Some(match class {
        "EntityCow" | "EntityMooshroom" | "EntitySheep" => (0.9, 1.3),
        "EntityPig" => (0.9, 0.9),
        "EntityChicken" => (0.3, 0.7),
        "EntitySpider" => (1.4, 0.9),
        "EntityCaveSpider" => (0.7, 0.5),
        "EntityHorse" => (1.4, 1.6),
        "EntityWolf" | "EntityOcelot" => (0.6, 0.8),
        "EntityBat" => (0.5, 0.9),
        "EntitySquid" => (0.95, 0.95),
        "EntityCreeper" => (0.6, 1.8),
        "EntitySlime" | "EntityMagmaCube" => (0.6, 0.6),
        "EntityGhast" => (4.0, 4.0),
        "EntityBlaze" => (0.6, 1.8),
        "EntityEnderman" => (0.6, 2.9),
        "EntityWitch" | "EntityVillager" => (0.6, 1.8),
        "EntitySilverfish" => (0.3, 0.7),
        _ => return None,
    })

}
