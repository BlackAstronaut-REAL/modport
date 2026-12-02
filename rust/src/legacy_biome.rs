//! Legacy biomes (`BiomeGenBase` / `Biome` subclasses) and structure templates.
//!
//! Biomes become `data/<mod>/worldgen/biome/<slug>.json` with the climate values that
//! are constants in the class; features/decoration are imperative in the legacy API and
//! are not translated. Pre-1.13 structure templates (`assets/<ns>/structures/**.nbt`) are
//! relocated to 1.21's `data/<ns>/structure/**.nbt`, where Minecraft's data fixer upgrades
//! the old block palette on load.

use anyhow::Result;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};
use crate::compiled_registry::CompiledRegistryIndex;

#[derive(Debug, Clone, PartialEq)]
pub struct LegacyBiome {
    pub slug: String,
    pub class_name: String,
    pub display_name: String,
    pub temperature: f32,
    pub rainfall: f32,
}

fn simple(name: &str) -> String { name.rsplit('/').next().unwrap_or(name).to_owned() }

fn slugify(value: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            if ch.is_ascii_uppercase() && prev_lower { out.push('_'); }
            out.push(ch.to_ascii_lowercase());
            prev_lower = ch.is_ascii_lowercase() || ch.is_ascii_digit();
        } else if !out.ends_with('_') && !out.is_empty() {
            out.push('_');
            prev_lower = false;
        }
    }
    out.trim_matches('_').to_owned()
}

fn is_biome_class(index: &CompiledRegistryIndex, class: &ClassFile) -> bool {
    let mut current = class.super_name().map(str::to_owned);
    for _ in 0..8 {
        let Some(name) = current else { return false };
        if name == "net/minecraft/world/biome/Biome" || name == "net/minecraft/world/biome/BiomeGenBase" { return true; }
        current = index.parsed_classes.values()
            .find(|c| c.this_name() == Some(name.as_str()))
            .and_then(|c| c.super_name().map(str::to_owned));
    }
    false
}

fn float_const(class: &ClassFile, opcode: u8, operands: &[u8]) -> Option<f32> {
    match opcode {
        0x0b => Some(0.0),
        0x0c => Some(1.0),
        0x0d => Some(2.0),
        0x12 | 0x13 => {
            let index = if opcode == 0x12 { *operands.first()? as u16 }
                else { u16::from_be_bytes([*operands.first()?, *operands.get(1)?]) };
            match class.constant(index)? { ConstantValue::Float(f) => Some(f), _ => None }
        }
        _ => None,
    }
}

/// First string literal and the last two float literals preceding the first
/// temperature/rainfall setter in the biome's constructor chain.
fn read_climate(class: &ClassFile) -> (Option<String>, Option<f32>, Option<f32>) {
    let (mut name, mut temperature, mut rainfall) = (None, None, None);
    for method in class.methods.iter().filter(|m| m.name == "<init>") {
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        let mut floats: Vec<f32> = Vec::new();
        for i in &instructions {
            if matches!(i.opcode, 0x12 | 0x13) {
                let idx = if i.opcode == 0x12 { i.operands.first().map(|b| *b as u16) }
                    else { i.operands.get(..2).map(|b| u16::from_be_bytes([b[0], b[1]])) };
                if let Some(ConstantValue::String(text)) = idx.and_then(|idx| class.constant(idx)) {
                    if name.is_none() && !text.trim().is_empty() { name = Some(text); }
                }
            }
            if let Some(f) = float_const(class, i.opcode, &i.operands) { floats.push(f); }
            if matches!(i.opcode, 0xb6 | 0xb7) && i.operands.len() >= 2 {
                let idx = u16::from_be_bytes([i.operands[0], i.operands[1]]);
                if let Some((_, method_name, _)) = class.member_reference(idx) {
                    match method_name.as_str() {
                        // setTemperatureRainfall(F,F) 1.7.10
                        "func_76732_a" | "setTemperatureRainfall" if floats.len() >= 2 => {
                            let n = floats.len();
                            temperature.get_or_insert(floats[n - 2]);
                            rainfall.get_or_insert(floats[n - 1]);
                        }
                        // BiomeProperties.setTemperature / setRainfall 1.12
                        "func_185410_a" | "setTemperature" if !floats.is_empty() => { temperature.get_or_insert(*floats.last().unwrap()); }
                        "func_185395_b" | "setRainfall" if !floats.is_empty() => { rainfall.get_or_insert(*floats.last().unwrap()); }
                        _ => {}
                    }
                }
            }
        }
    }
    (name, temperature, rainfall)
}

pub fn scan_legacy_biomes(index: &CompiledRegistryIndex) -> Vec<LegacyBiome> {
    let mut biomes = BTreeMap::<String, LegacyBiome>::new();
    for class in index.parsed_classes.values() {
        if !is_biome_class(index, class) { continue; }
        let Some(this_name) = class.this_name() else { continue };
        let class_name = simple(this_name);
        // Abstract shared bases (CustomBiome) have no constant name of their own.
        if class.access_flags & 0x0400 != 0 { continue; }
        let (name, temperature, rainfall) = read_climate(class);
        let display_name = name.unwrap_or_else(|| class_name.trim_start_matches("BiomeGen").trim_start_matches("Biome").to_owned());
        let mut slug = slugify(&display_name);
        if slug.is_empty() { slug = slugify(&class_name); }
        biomes.entry(slug.clone()).or_insert(LegacyBiome {
            slug, class_name, display_name,
            temperature: temperature.unwrap_or(0.8),
            rainfall: rainfall.unwrap_or(0.4),
        });
    }
    biomes.into_values().collect()
}

pub fn biome_json(biome: &LegacyBiome) -> Value {
    let features: Vec<Value> = (0..11).map(|_| json!([])).collect();
    json!({
        "has_precipitation": biome.rainfall > 0.0,
        "temperature": biome.temperature,
        "downfall": biome.rainfall,
        "effects": {
            "sky_color": 7907327,
            "fog_color": 12638463,
            "water_color": 4159204,
            "water_fog_color": 329011
        },
        "spawners": {},
        "spawn_costs": {},
        "carvers": { "air": [] },
        "features": features,
    })
}

pub fn write_legacy_biomes(resources_root: &Path, mod_id: &str, biomes: &[LegacyBiome]) -> Result<Vec<String>> {
    let mut written = Vec::new();
    for biome in biomes {
        let relative = format!("data/{mod_id}/worldgen/biome/{}.json", biome.slug);
        let path = resources_root.join(&relative);
        if path.exists() { continue; }
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        fs::write(&path, serde_json::to_string_pretty(&biome_json(biome))?)?;
        written.push(relative);
    }
    Ok(written)
}

/// Static biome holders (`DimensionInit.biomeShadowSea = new BiomeShadowSea(...)`),
/// keyed `"<OwnerSimpleName>.<field>"` -> biome slug.
pub fn biome_static_fields(index: &CompiledRegistryIndex, biomes: &[LegacyBiome]) -> BTreeMap<String, String> {
    let mut fields = BTreeMap::new();
    for class in index.parsed_classes.values() {
        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue };
            let Ok(instructions) = decode_instructions(&code.code) else { continue };
            let mut last_biome: Option<String> = None;
            for i in &instructions {
                if i.operands.len() < 2 { continue; }
                let idx = u16::from_be_bytes([i.operands[0], i.operands[1]]);
                match i.opcode {
                    0xbb => if let Some(name) = class.class_name(idx).map(simple) {
                        if let Some(b) = biomes.iter().find(|b| b.class_name == name) { last_biome = Some(b.slug.clone()); }
                    },
                    0xb3 => if let (Some(slug), Some((owner, name, _))) = (last_biome.take(), class.member_reference(idx)) {
                        fields.insert(format!("{}.{name}", simple(&owner)), slug);
                    },
                    _ => {}
                }
            }
        }
    }
    fields
}

/// Biome slug a `BiomeProvider` constructs (`new BiomeX(...)`) or reads from a
/// static holder (`DimensionInit.biomeX`).
pub fn biome_for_provider(index: &CompiledRegistryIndex, provider_simple_name: &str, biomes: &[LegacyBiome]) -> Option<String> {
    let static_fields = biome_static_fields(index, biomes);
    let provider = index.parsed_classes.values()
        .find(|c| c.this_name().map(simple).as_deref() == Some(provider_simple_name))?;
    for method in &provider.methods {
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        for i in &instructions {
            if matches!(i.opcode, 0xbb | 0xb2) && i.operands.len() >= 2 {
                let idx = u16::from_be_bytes([i.operands[0], i.operands[1]]);
                if i.opcode == 0xb2 {
                    if let Some(slug) = provider.member_reference(idx)
                        .and_then(|(owner, name, _)| static_fields.get(&format!("{}.{name}", simple(&owner))))
                    { return Some(slug.clone()); }
                }
                let class_name = if i.opcode == 0xbb { provider.class_name(idx).map(simple) }
                    else { provider.member_reference(idx).map(|(owner, _, _)| simple(&owner)) };
                if let Some(class_name) = class_name {
                    if let Some(b) = biomes.iter().find(|b| b.class_name == class_name) { return Some(b.slug.clone()); }
                }
            }
        }
    }
    None
}

/// Moves `assets/<ns>/structures/**.nbt` to `data/<ns>/structure/**.nbt` (lowercased ids).
pub fn relocate_structure_templates(resources_root: &Path) -> Result<Vec<String>> {
    let mut moved = Vec::new();
    let assets = resources_root.join("assets");
    let Ok(namespaces) = fs::read_dir(&assets) else { return Ok(moved) };
    for namespace in namespaces.flatten() {
        let source = namespace.path().join("structures");
        if !source.is_dir() { continue; }
        let ns = namespace.file_name().to_string_lossy().to_string();
        for entry in walkdir::WalkDir::new(&source).into_iter().flatten() {
            if !entry.file_type().is_file() || entry.path().extension().and_then(|e| e.to_str()) != Some("nbt") { continue; }
            let Ok(relative) = entry.path().strip_prefix(&source) else { continue };
            let cleaned: Vec<String> = relative.components().map(|c| {
                c.as_os_str().to_string_lossy().to_ascii_lowercase().chars()
                    .map(|ch| if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-') { ch } else { '_' }).collect()
            }).collect();
            let target_relative = format!("data/{ns}/structure/{}", cleaned.join("/"));
            let target = resources_root.join(&target_relative);
            if let Some(parent) = target.parent() { fs::create_dir_all(parent)?; }
            fs::rename(entry.path(), &target).or_else(|_| fs::copy(entry.path(), &target).map(|_| ()))?;
            moved.push(target_relative);
        }
        let _ = fs::remove_dir_all(&source);
    }
    Ok(moved)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    #[test]
    fn diagnostic_dump_shadow_sea_biome_worldgen_calls() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost_infinity_shadow_sea/compiled");
        let roots = vec![root];
        let index = crate::compiled_registry::scan_compiled_registrations(&roots).unwrap();
        let mut dump = Vec::<String>::new();
        for simple in ["BiomeShadowSea", "BiomeMoltenSea", "BiomeProviderShadowSea", "WorldProviderShadowSea"] {
            let Some(class) = index.parsed_classes.values().find(|c| c.this_name()
                .is_some_and(|name| name.rsplit('/').next() == Some(simple))) else { continue };
            dump.push(format!("CLASS {} extends {:?}", simple, class.super_name()));
            for method in class.methods.iter().filter(|m| m.code.is_some()) {
                let Some(code) = method.code.as_ref() else { continue };
                let Ok(instructions) = decode_instructions(&code.code) else { continue };
                let mut calls = Vec::new();
                for instruction in instructions {
                    if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9 | 0xbb) && instruction.operands.len() >= 2 {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if instruction.opcode == 0xbb {
                            if let Some(name) = class.class_name(index) { calls.push(format!("{} NEW {}", instruction.offset, name)); }
                        } else if let Some((owner, name, desc)) = class.member_reference(index) {
                            calls.push(format!("{} {}.{}{}", instruction.offset, owner, name, desc));
                        }
                    } else if matches!(instruction.opcode, 0x12 | 0x13 | 0x14) {
                        let index = if instruction.opcode == 0x12 {
                            instruction.operands.first().copied().map(u16::from)
                        } else { instruction.operands.get(..2).map(|b| u16::from_be_bytes([b[0],b[1]])) };
                        if let Some(value) = index.and_then(|idx| class.constant(idx)) {
                            if matches!(value, crate::bytecode::ConstantValue::String(_) | crate::bytecode::ConstantValue::Integer(_) | crate::bytecode::ConstantValue::Float(_)) {
                                calls.push(format!("{} CONST {:?}", instruction.offset, value));
                            }
                        }
                    }
                }
                if !calls.is_empty() { dump.push(format!("METHOD {}{}: {}", method.name, method.descriptor, calls.join(" | "))); }
            }
        }
        panic!("SHADOW_SEA_BYTECODE_DUMP\n{}", dump.join("\n"));
    }

    use super::*;

    #[test]
    fn relocates_pre_1_13_structure_templates_into_data_structure() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("assets/demo/structures/Forge_Mines");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("Room 1.nbt"), b"nbt").unwrap();
        let moved = relocate_structure_templates(dir.path()).unwrap();
        assert_eq!(moved, vec!["data/demo/structure/forge_mines/room_1.nbt".to_owned()]);
        assert!(dir.path().join(&moved[0]).is_file());
        assert!(!dir.path().join("assets/demo/structures").exists());
    }

    #[test]
    fn biome_json_has_required_1_21_fields() {
        let biome = LegacyBiome { slug: "utopia".into(), class_name: "BiomeUtopia".into(), display_name: "Utopia".into(), temperature: 0.7, rainfall: 0.3 };
        let value = biome_json(&biome);
        assert_eq!(value["features"].as_array().unwrap().len(), 11);
        assert!(value["carvers"].is_object());
        assert_eq!(value["carvers"]["air"], json!([]));
        assert!(value["effects"]["water_fog_color"].is_number());
    }
}
