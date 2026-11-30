//! Legacy (1.7.10 – 1.12.2) dimensions recovered from compiled `WorldProvider`
//! subclasses, emitted as data-driven 1.21 `dimension` / `dimension_type` JSON.
//!
//! Terrain generators (`IChunkProvider` / `IChunkGenerator`) are imperative code
//! and are not translated; each dimension instead gets the vanilla noise
//! generator closest to its sky/ceiling flags, and the original generator class
//! is recorded so the report shows what still needs hand-porting.

use anyhow::Result;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};
use crate::compiled_registry::CompiledRegistryIndex;

#[derive(Debug, Clone, PartialEq)]
pub struct LegacyDimension {
    pub slug: String,
    pub provider_class: String,
    pub display_name: String,
    pub has_skylight: bool,
    pub has_ceiling: bool,
    pub natural: bool,
    /// Fixed time of day in ticks when the provider returns a constant celestial angle.
    pub fixed_time: Option<i64>,
    pub chunk_generator: Option<String>,
    pub biome_provider: Option<String>,
}

fn simple(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}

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

fn constant_at(class: &ClassFile, opcode: u8, operands: &[u8]) -> Option<ConstantValue> {
    let index = match opcode {
        0x12 => *operands.first()? as u16,
        0x13 | 0x14 => u16::from_be_bytes([*operands.first()?, *operands.get(1)?]),
        _ => return None,
    };
    class.constant(index)
}

/// First string literal returned by any of `names`.
fn first_string(class: &ClassFile, names: &[&str]) -> Option<String> {
    for method in class.methods.iter().filter(|m| names.contains(&m.name.as_str())) {
        let code = method.code.as_ref()?;
        let instructions = decode_instructions(&code.code).ok()?;
        for i in &instructions {
            if let Some(ConstantValue::String(text)) = constant_at(class, i.opcode, &i.operands) {
                if !text.trim().is_empty() { return Some(text); }
            }
        }
    }
    None
}

/// First `new X` in any of `names`.
fn first_new(class: &ClassFile, names: &[&str]) -> Option<String> {
    for method in class.methods.iter().filter(|m| names.contains(&m.name.as_str())) {
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        for i in &instructions {
            if i.opcode == 0xbb && i.operands.len() >= 2 {
                let index = u16::from_be_bytes([i.operands[0], i.operands[1]]);
                if let Some(name) = class.class_name(index) { return Some(simple(name).to_owned()); }
            }
        }
    }
    None
}

/// Value written by `this.<field> = <iconst>` inside the provider's init methods.
fn boolean_field_assignment(class: &ClassFile, fields: &[&str]) -> Option<bool> {
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        let mut last: Option<bool> = None;
        for i in &instructions {
            match i.opcode {
                0x03 => last = Some(false),
                0x04 => last = Some(true),
                0xb5 if i.operands.len() >= 2 => {
                    let index = u16::from_be_bytes([i.operands[0], i.operands[1]]);
                    if let Some((_, name, _)) = class.member_reference(index) {
                        if fields.contains(&name.as_str()) { return last; }
                    }
                    last = None;
                }
                _ => {}
            }
        }
    }
    None
}

/// Constant `return <bool>` of a no-arg boolean method.
fn boolean_method(class: &ClassFile, names: &[&str]) -> Option<bool> {
    let method = class.methods.iter().find(|m| names.contains(&m.name.as_str()))?;
    let instructions = decode_instructions(&method.code.as_ref()?.code).ok()?;
    match instructions.first()?.opcode {
        0x03 => Some(false),
        0x04 => Some(true),
        _ => None,
    }
}

/// `return <float const>` of `calculateCelestialAngle(long, float)`.
fn constant_float_return(class: &ClassFile, names: &[&str]) -> Option<f32> {
    let method = class.methods.iter().find(|m| names.contains(&m.name.as_str()))?;
    let instructions = decode_instructions(&method.code.as_ref()?.code).ok()?;
    let first = instructions.first()?;
    match first.opcode {
        0x0b => Some(0.0),
        0x0c => Some(1.0),
        0x0d => Some(2.0),
        0x12 | 0x13 => match constant_at(class, first.opcode, &first.operands)? {
            ConstantValue::Float(f) => Some(f),
            _ => None,
        },
        _ => None,
    }
}

pub fn scan_legacy_dimensions(index: &CompiledRegistryIndex) -> Vec<LegacyDimension> {
    let mut dims = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for class in index.parsed_classes.values() {
        if class.super_name() != Some("net/minecraft/world/WorldProvider") { continue; }
        let Some(this_name) = class.this_name() else { continue };
        let class_simple = simple(this_name).to_owned();
        let display = first_string(class, &["getSaveFolder", "func_80007_l", "getDimensionName"])
            .unwrap_or_else(|| class_simple.trim_start_matches("WorldProvider").to_owned());
        let display = display.trim_start_matches("Dimension-").trim_start_matches("Dimension_").to_owned();
        let mut slug = slugify(&display);
        if slug.is_empty() { slug = slugify(class_simple.trim_start_matches("WorldProvider")); }
        if slug.is_empty() || !seen.insert(slug.clone()) { continue; }
        let has_no_sky = boolean_field_assignment(class, &["field_76576_e", "hasNoSky", "hasSkyLight"]);
        let has_ceiling = boolean_field_assignment(class, &["field_191067_f", "nether", "isNether"])
            .or_else(|| boolean_method(class, &["func_177495_o", "doesWaterVaporize"]))
            .unwrap_or(false);
        let natural = boolean_method(class, &["func_76569_d", "isSurfaceWorld"]).unwrap_or(true);
        let fixed_time = constant_float_return(class, &["func_76563_a", "calculateCelestialAngle"])
            .map(|angle| ((angle as f64) * 24000.0).round() as i64 % 24000);
        dims.push(LegacyDimension {
            slug,
            provider_class: class_simple,
            display_name: display,
            has_skylight: !has_no_sky.unwrap_or(false),
            has_ceiling,
            natural,
            fixed_time,
            chunk_generator: first_new(class, &["func_186060_c", "func_76555_c", "createChunkGenerator", "createChunkGenerator"]),
            biome_provider: first_new(class, &["func_76572_b", "registerWorldChunkManager"]),
        });
    }
    dims.sort_by(|a, b| a.slug.cmp(&b.slug));
    dims
}

fn generator_for(dim: &LegacyDimension) -> (Value, &'static str) {
    if dim.has_ceiling {
        (json!({"type": "minecraft:noise", "settings": "minecraft:nether",
                "biome_source": {"type": "minecraft:fixed", "biome": "minecraft:nether_wastes"}}), "minecraft:the_nether")
    } else if !dim.has_skylight && !dim.natural {
        (json!({"type": "minecraft:noise", "settings": "minecraft:end",
                "biome_source": {"type": "minecraft:fixed", "biome": "minecraft:the_end"}}), "minecraft:the_end")
    } else {
        (json!({"type": "minecraft:noise", "settings": "minecraft:overworld",
                "biome_source": {"type": "minecraft:fixed", "biome": "minecraft:plains"}}), "minecraft:overworld")
    }
}

pub fn dimension_type_json(dim: &LegacyDimension) -> Value {
    let (_, effects) = generator_for(dim);
    let mut value = json!({
        "ultrawarm": false,
        "natural": dim.natural,
        "coordinate_scale": 1.0,
        "has_skylight": dim.has_skylight,
        "has_ceiling": dim.has_ceiling,
        "ambient_light": if dim.has_skylight { 0.0 } else { 0.1 },
        "monster_spawn_light_level": {"type": "minecraft:uniform", "min_inclusive": 0, "max_inclusive": 7},
        "monster_spawn_block_light_limit": 0,
        "piglin_safe": false,
        "bed_works": dim.natural,
        "respawn_anchor_works": !dim.natural,
        "has_raids": false,
        "logical_height": 384,
        "min_y": -64,
        "height": 384,
        "infiniburn": "#minecraft:infiniburn_overworld",
        "effects": effects,
    });
    if let Some(time) = dim.fixed_time {
        value["fixed_time"] = json!(time);
    }
    value
}

pub fn dimension_json(dim: &LegacyDimension, mod_id: &str) -> Value {
    let (generator, _) = generator_for(dim);
    json!({ "type": format!("{mod_id}:{}", dim.slug), "generator": generator })
}

/// Writes `data/<mod>/dimension{,_type}/<slug>.json`; returns resource-relative paths.
pub fn write_legacy_dimensions(resources_root: &Path, mod_id: &str, dims: &[LegacyDimension]) -> Result<Vec<String>> {
    let mut written = Vec::new();
    for dim in dims {
        for (folder, value) in [
            ("dimension_type", dimension_type_json(dim)),
            ("dimension", dimension_json(dim, mod_id)),
        ] {
            let relative = format!("data/{mod_id}/{folder}/{}.json", dim.slug);
            let path = resources_root.join(&relative);
            if path.exists() { continue; } // resource-authored dimensions win
            if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
            fs::write(&path, serde_json::to_string_pretty(&value)?)?;
            written.push(relative);
        }
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies_legacy_dimension_names() {
        assert_eq!(slugify("Dimension-VillageMania"), "dimension_village_mania");
        assert_eq!(slugify("CelestialVoid"), "celestial_void");
    }

    #[test]
    fn dimension_json_matches_sky_and_ceiling_flags() {
        let dim = LegacyDimension {
            slug: "void".into(), provider_class: "WorldProviderVoid".into(), display_name: "Void".into(),
            has_skylight: false, has_ceiling: false, natural: false, fixed_time: Some(18000),
            chunk_generator: None, biome_provider: None,
        };
        let ty = dimension_type_json(&dim);
        assert_eq!(ty["effects"], "minecraft:the_end");
        assert_eq!(ty["fixed_time"], 18000);
        let d = dimension_json(&dim, "mod");
        assert_eq!(d["type"], "mod:void");
        assert_eq!(d["generator"]["settings"], "minecraft:end");
    }
}
