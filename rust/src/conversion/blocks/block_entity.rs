//! Source-driven discovery of modern NeoForge block-entity registrations.
//!
//! This module deliberately only accepts registrations that can be tied back to
//! a generated block. Unmatched block-entity declarations remain warnings rather
//! than generating a type which can never be attached to a block.

use anyhow::Result;
use regex::Regex;
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize)]
pub struct BlockEntitySourceRecord {
    pub registry_name: String,
    pub source_class: String,
    pub source_path: String,
    pub associated_blocks: Vec<String>,
    pub state_fields: Vec<BlockEntityStateField>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct BlockEntityStateField {
    pub name: String,
    pub kind: String,
    pub default_value: String,
    pub nbt_key: String,
}

fn java_files(roots: &[PathBuf]) -> Vec<PathBuf> {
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

fn compact(value: &str) -> String {
    value.chars().filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase).collect()
}

fn snake(value: &str) -> String {
    let characters: Vec<char> = value.chars().collect();
    let mut result = String::new();
    for (index, character) in characters.iter().copied().enumerate() {
        if character.is_ascii_uppercase() && index > 0 {
            let previous = characters[index - 1];
            let next_lower = characters.get(index + 1).is_some_and(|next| next.is_ascii_lowercase());
            if previous.is_ascii_lowercase() || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase() && next_lower) {
                result.push('_');
            }
        }
        if character.is_ascii_alphanumeric() {
            result.push(character.to_ascii_lowercase());
        } else if !result.is_empty() && !result.ends_with('_') {
            result.push('_');
        }
    }
    result.trim_matches('_').to_owned()
}

fn normalize_registry(value: &str) -> String {
    let value = value.trim().trim_matches('"').trim_matches('\'');
    let value = value.rsplit(':').next().unwrap_or(value);
    let normalized = snake(value);
    if normalized.is_empty() { "converted_block_entity".to_owned() } else { normalized }
}

fn simple_class(value: &str) -> String {
    value.rsplit('.').next().unwrap_or(value).rsplit('$').next().unwrap_or(value).to_owned()
}

fn state_field_default(kind: &str, initializer: Option<&str>) -> String {
    let value = initializer.map(str::trim).unwrap_or("");
    match kind {
        "String" if value == "null" || (value.starts_with('"') && value.ends_with('"')) => value.to_owned(),
        "boolean" if matches!(value, "true" | "false") => value.to_owned(),
        "int" | "long" | "float" | "double" => {
            let number = crate::parsing::regex_cache::cached_regex(r"^-?\d+(?:\.\d+)?(?:[fFdDlL])?$")
                .expect("static block-entity state initializer regex");
            if number.is_match(value) { value.to_owned() } else {
                match kind { "long" => "0L", "float" => "0.0F", "double" => "0.0D", _ => "0" }.to_owned()
            }
        }
        "String" => "null".to_owned(),
        "boolean" => "false".to_owned(),
        "long" => "0L".to_owned(),
        "float" => "0.0F".to_owned(),
        "double" => "0.0D".to_owned(),
        _ => "0".to_owned(),
    }
}

fn nbt_accessors(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "boolean" => ("putBoolean", "getBoolean"),
        "long" => ("putLong", "getLong"),
        "float" => ("putFloat", "getFloat"),
        "double" => ("putDouble", "getDouble"),
        "String" => ("putString", "getString"),
        _ => ("putInt", "getInt"),
    }
}

fn recover_block_entity_state_fields(source: &str, class_name: &str) -> Vec<BlockEntityStateField> {
    let class_pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?s)\bclass\s+{}\b[^{{]*\{{",
        regex::escape(class_name)
    )).expect("static block-entity class regex");
    let Some(class_match) = class_pattern.find(source) else { return Vec::new() };
    let open = class_match.end().saturating_sub(1);
    let Ok((class_body, _)) = crate::source::java::extract_balanced(source, open, '{', '}') else {
        return Vec::new();
    };
    let declaration = crate::parsing::regex_cache::cached_regex(
        r#"^\s*(?P<modifiers>(?:(?:public|protected|private|static|final|transient|volatile)\s+)*)?(?P<type>byte|short|int|long|float|double|boolean|String)\s+(?P<name>[A-Za-z_$][A-Za-z0-9_$]*)(?:\s*=\s*(?P<value>[^;]+))?\s*;\s*$"#
    ).expect("static block-entity field regex");
    let mut depth = 0i32;
    let mut fields = Vec::new();
    let clean = crate::source::java::strip_java_comments(&class_body);
    for line in clean.lines() {
        if depth == 0 {
            if let Some(capture) = declaration.captures(line) {
                let modifiers = capture.name("modifiers").map(|value| value.as_str()).unwrap_or("");
                if !modifiers.split_whitespace().any(|modifier| matches!(modifier, "static" | "final")) {
                    let raw_type = capture.name("type").map(|value| value.as_str()).unwrap_or("int");
                    let kind = match raw_type {
                        "byte" | "short" | "int" => "int",
                        "long" => "long",
                        "float" => "float",
                        "double" => "double",
                        "boolean" => "boolean",
                        "String" => "String",
                        _ => continue,
                    };
                    let Some(name) = capture.name("name").map(|value| value.as_str().to_owned()) else { continue };
                    let default_value = state_field_default(kind, capture.name("value").map(|value| value.as_str()));
                    let (put, get) = nbt_accessors(kind);
                    let read_aliases = if kind == "int" { "getInt|getInteger" } else { get };
                    let write_aliases = if kind == "int" { "putInt|setInteger" } else { put };
                    let write = crate::parsing::regex_cache::cached_regex(&format!(
                        r#"\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:{})\s*\(\s*"([^"]+)"\s*,\s*(?:this\s*\.\s*)?{}\b"#,
                        write_aliases, regex::escape(&name)
                    )).expect("static block-entity NBT writer regex");
                    let read = crate::parsing::regex_cache::cached_regex(&format!(
                        r#"(?:this\s*\.\s*)?{}\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:{})\s*\(\s*"([^"]+)"\s*\)"#,
                        regex::escape(&name), read_aliases
                    )).expect("static block-entity NBT reader regex");
                    let nbt_key = write.captures(source).and_then(|value| value.get(1))
                        .or_else(|| read.captures(source).and_then(|value| value.get(1)))
                        .map(|value| value.as_str().to_owned())
                        .unwrap_or_else(|| name.clone());
                    fields.push(BlockEntityStateField { name, kind: kind.to_owned(), default_value, nbt_key });
                }
            }
        }
        for character in line.chars() {
            match character {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
        }
    }
    fields.sort_by(|left, right| left.name.cmp(&right.name));
    fields.dedup_by(|left, right| left.name == right.name);
    fields
}

fn mapped_block_ids(block_expression: &str, blocks: &[(String, String)]) -> Vec<String> {
    let field_pattern = crate::parsing::regex_cache::cached_regex(r"(?:ModBlocks\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)")
        .expect("static block field regex");
    let mut identifiers = BTreeSet::new();
    for capture in field_pattern.captures_iter(block_expression) {
        if let Some(field) = capture.get(1) {
            identifiers.insert(field.as_str().to_owned());
        }
    }

    let mut matched = BTreeSet::new();
    for field in &identifiers {
        for (registry_name, block_class) in blocks {
            let field_snake = snake(field);
            if field_snake.as_str() == registry_name.as_str()
                || compact(field) == compact(registry_name)
                || compact(field) == compact(block_class)
                || snake(field).ends_with(&format!("_{}", registry_name))
            {
                matched.insert(registry_name.clone());
            }
        }
    }
    matched.into_iter().collect()
}

/// Discover BlockEntityType.Builder registrations and associate them to generated
/// blocks via ModBlocks.FIELD references in the documented NeoForge pattern.
pub fn discover_block_entities(
    roots: &[PathBuf],
    blocks: &[(String, String)],
) -> Result<Vec<BlockEntitySourceRecord>> {
    let registration = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:BLOCK_ENTITY_TYPES|TILE_ENTITY_TYPES|BLOCKENTITIES)\s*\.\s*register\s*\(\s*"([^"]+)"[\s\S]{0,2200}?BlockEntityType(?:\s*\.\s*Builder)?\s*\.\s*of\s*\(\s*([A-Za-z_$][A-Za-z0-9_$.]*)\s*::\s*new\s*,\s*([^)]*)\)"#
    ).expect("static block-entity registration regex");
    let mut output = Vec::new();
    let mut seen = BTreeSet::new();
    let source_files = java_files(roots);

    for path in &source_files {
        let Ok(source) = fs::read_to_string(&path) else { continue };
        for capture in registration.captures_iter(&source) {
            let Some(raw_id) = capture.get(1).map(|value| value.as_str()) else { continue };
            let Some(raw_class) = capture.get(2).map(|value| value.as_str()) else { continue };
            let raw_blocks = capture.get(3).map(|value| value.as_str()).unwrap_or("");
            let registry_name = normalize_registry(raw_id);
            let source_class = simple_class(raw_class);
            let associated_blocks = mapped_block_ids(raw_blocks, blocks);
            let class_source = source_files.iter().find(|candidate| {
                candidate.file_stem().and_then(|value| value.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case(&source_class))
            }).and_then(|candidate| fs::read_to_string(candidate).ok()).unwrap_or_else(|| source.clone());
            let state_fields = recover_block_entity_state_fields(&class_source, &source_class);
            let key = (registry_name.clone(), source_class.clone());
            if !seen.insert(key) { continue; }

            let mut warnings = Vec::new();
            if associated_blocks.is_empty() {
                warnings.push(format!(
                    "Block entity '{}' was registered but its ModBlocks reference did not match a discovered block; it was inventoried but not emitted.",
                    source_class
                ));
            }
            warnings.push(format!(
                "Recovered {} primitive block-entity state field(s) for native NBT persistence; custom tick callbacks, capabilities and non-primitive state still require behavior adapters.",
                state_fields.len()
            ));
            output.push(BlockEntitySourceRecord {
                registry_name,
                source_class,
                source_path: path.to_string_lossy().to_string(),
                associated_blocks,
                state_fields,
                warnings,
            });
        }
    }

    // Legacy Forge registration: GameRegistry.registerTileEntity(Class.class, "id").
    // Associate only when the corresponding block source explicitly constructs
    // or returns the tile entity from its block-entity factory methods.
    let legacy_registration = crate::parsing::regex_cache::cached_regex(
        r#"(?i)GameRegistry\s*\.\s*registerTileEntity\s*\(\s*([A-Za-z_$][A-Za-z0-9_$.]*)\s*\.class\s*,\s*(?:"([^"]+)"|new\s+ResourceLocation\s*\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*\))"#
    ).expect("static legacy tile entity registration regex");
    for path in &source_files {
        let Ok(source) = fs::read_to_string(path) else { continue };
        for capture in legacy_registration.captures_iter(&source) {
            let Some(raw_class) = capture.get(1).map(|value| value.as_str()) else { continue };
            let raw_id = capture.get(2).map(|value| value.as_str())
                .or_else(|| capture.get(4).map(|value| value.as_str()));
            let Some(raw_id) = raw_id else { continue };
            let source_class = simple_class(raw_class);
            let resource_path = normalize_registry(raw_id);
            let registry_name = capture.get(3).map(|value| format!("{}:{}", value.as_str(), resource_path))
                .unwrap_or(resource_path);
            let class_source = source_files.iter().find(|candidate| {
                candidate.file_stem().and_then(|value| value.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case(&source_class))
            }).and_then(|candidate| fs::read_to_string(candidate).ok()).unwrap_or_else(|| source.clone());
            let state_fields = recover_block_entity_state_fields(&class_source, &source_class);
            let mut associated_blocks = BTreeSet::new();
            for (block_id, block_class) in blocks {
                let block_source = source_files.iter().find(|candidate| {
                    candidate.file_stem().and_then(|value| value.to_str())
                        .is_some_and(|name| name.eq_ignore_ascii_case(block_class))
                });
                let Some(block_source) = block_source else { continue };
                let Ok(block_text) = fs::read_to_string(block_source) else { continue };
                let references_tile = block_text.contains(&source_class)
                    && (block_text.contains("createNewTileEntity")
                        || block_text.contains("createTileEntity")
                        || block_text.contains("hasTileEntity"));
                if references_tile {
                    associated_blocks.insert(block_id.clone());
                }
            }
            let key = (registry_name.clone(), source_class.clone());
            if !seen.insert(key) { continue; }
            let mut warnings = Vec::new();
            if associated_blocks.is_empty() {
                warnings.push(format!(
                    "Legacy TileEntity '{}' was registered but no block factory reference could be matched; it was inventoried but not emitted.",
                    source_class
                ));
            }
            warnings.push(format!(
                "Recovered {} primitive legacy TileEntity state field(s) for native NBT persistence; custom ticking, callbacks, capabilities and non-primitive data remain unported.",
                state_fields.len()
            ));
            output.push(BlockEntitySourceRecord {
                registry_name,
                source_class,
                source_path: path.to_string_lossy().to_string(),
                associated_blocks: associated_blocks.into_iter().collect(),
                state_fields,
                warnings,
            });
        }
    }

    output.sort_by(|a, b| a.registry_name.cmp(&b.registry_name).then(a.source_class.cmp(&b.source_class)));
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn discovers_legacy_tile_entity_registration_and_block_factory_relationship() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/TileRegistry.java"), r#"
            public class TileRegistry {
                void register() {
                    GameRegistry.registerTileEntity(TileEntityRubyMachine.class, "ruby_machine");
                }
            }
        "#).unwrap();
        fs::write(root.join("src/TileEntityRubyMachine.java"), r#"
            public class TileEntityRubyMachine {
                private int energy = 250;
                private boolean active = true;
                private String mode = "default";
                public void writeToNBT(NBTTagCompound tag) {
                    tag.setInteger("StoredEnergy", this.energy);
                    tag.setBoolean("Active", this.active);
                    tag.setString("Mode", this.mode);
                }
                public void readFromNBT(NBTTagCompound tag) {
                    this.energy = tag.getInteger("StoredEnergy");
                    this.active = tag.getBoolean("Active");
                    this.mode = tag.getString("Mode");
                }
            }
        "#).unwrap();
        fs::write(root.join("src/BlockRubyMachine.java"), r#"
            public class BlockRubyMachine extends Block {
                @Override
                public TileEntity createNewTileEntity(World world, int metadata) {
                    return new TileEntityRubyMachine();
                }
            }
        "#).unwrap();

        let found = discover_block_entities(
            &[root.to_path_buf()],
            &[("ruby_machine".to_owned(), "BlockRubyMachine".to_owned())]
        ).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].registry_name, "ruby_machine");
        assert_eq!(found[0].source_class, "TileEntityRubyMachine");
        assert_eq!(found[0].associated_blocks, vec!["ruby_machine"]);
        assert_eq!(found[0].state_fields.len(), 3);
        let energy = found[0].state_fields.iter().find(|field| field.name == "energy").unwrap();
        assert_eq!(energy.kind, "int");
        assert_eq!(energy.default_value, "250");
        assert_eq!(energy.nbt_key, "StoredEnergy");
        let active = found[0].state_fields.iter().find(|field| field.name == "active").unwrap();
        assert_eq!(active.nbt_key, "Active");
        let mode = found[0].state_fields.iter().find(|field| field.name == "mode").unwrap();
        assert_eq!(mode.kind, "String");
        assert_eq!(mode.nbt_key, "Mode");
    }

    #[test]
    fn finds_block_entity_type_and_owning_block_from_neoforge_registration() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src/main/java/demo")).unwrap();
        fs::write(root.join("src/main/java/demo/ModBlockEntities.java"), r#"
            public class ModBlockEntities {
                public static final DeferredRegister<BlockEntityType<?>> BLOCK_ENTITY_TYPES =
                    DeferredRegister.create(Registries.BLOCK_ENTITY_TYPE, MOD_ID);
                public static final Supplier<BlockEntityType<RubyMachineBlockEntity>> RUBY_MACHINE =
                    BLOCK_ENTITY_TYPES.register("ruby_machine", () -> BlockEntityType.Builder.of(
                        RubyMachineBlockEntity::new, ModBlocks.RUBY_MACHINE.get()
                    ).build(null));
            }
        "#).unwrap();

        let found = discover_block_entities(
            &[root.to_path_buf()],
            &[("ruby_machine".to_owned(), "RubyMachineBlock".to_owned())]
        ).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].registry_name, "ruby_machine");
        assert_eq!(found[0].source_class, "RubyMachineBlockEntity");
        assert_eq!(found[0].associated_blocks, vec!["ruby_machine"]);
    }
}
