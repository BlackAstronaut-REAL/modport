//! Legacy (1.7.10 – 1.12.2) dimensions recovered from compiled `WorldProvider`
//! subclasses and emitted as data-driven 1.21 `dimension` / `dimension_type` JSON.
//!
//! Source-backed void/grid generators are translated by `legacy_grid_worldgen`
//! into a native NeoForge chunk generator. Unknown imperative generators retain
//! the conservative vanilla fallback and an explicit warning rather than being
//! silently approximated as an unrelated terrain algorithm.

use anyhow::Result;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};
use crate::discovery::compiled_registry::CompiledRegistryIndex;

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
    /// Recovered biome (slug) the provider builds, so the dimension can use it.
    pub biome_slug: Option<String>,
    /// The provider's own chunk generator never writes blocks (void world; structures are placed later).
    pub void_terrain: bool,
    /// Structure templates the provider's generator drops at fixed coordinates.
    pub fixed_placements: Vec<crate::source::forge::common::worldgen::fixed_placements::FixedPlacement>,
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
            biome_slug: None,
            void_terrain: false,
            fixed_placements: Vec::new(),
        });
    }
    for dim in &mut dims {
        dim.void_terrain = dim.chunk_generator.as_deref().is_some_and(|name| {
            index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| simple(n) == name))
                .is_some_and(|class| {
                    class.methods.iter().any(|m| m.name == "func_185932_a" || m.name == "generateChunk")
                        && !class_places_blocks(class)
                })
        });
    }
    for dim in &mut dims {
        if dim.void_terrain {
            if let Some(generator) = dim.chunk_generator.as_deref() {
                dim.fixed_placements = crate::source::forge::common::worldgen::fixed_placements::recover_fixed_placements(index, generator);
            }
        }
    }
    dims.sort_by(|a, b| a.slug.cmp(&b.slug));
    dims
}

/// True when any method of a generator class writes blocks directly (chunk primer or world).
fn class_places_blocks(class: &ClassFile) -> bool {
    class.methods.iter().filter_map(|m| m.code.as_ref()).any(|code| {
        decode_instructions(&code.code).map(|instructions| instructions.iter().any(|i| {
            (0xb6..=0xb9).contains(&i.opcode) && i.operands.len() >= 2 && class
                .member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]]))
                .is_some_and(|(_, name, _)| matches!(name.as_str(), "setBlockState" | "func_177855_a" | "func_180501_a" | "func_175656_a"))
        })).unwrap_or(true)
    })
}

fn generator_for(dim: &LegacyDimension) -> (Value, &'static str) {
    generator_for_mod(dim, None)
}

fn generator_for_mod(dim: &LegacyDimension, mod_id: Option<&str>) -> (Value, &'static str) {
    let custom_biome = match (&dim.biome_slug, mod_id) {
        (Some(slug), Some(mod_id)) => Some(format!("{mod_id}:{slug}")),
        _ => None,
    };
    if dim.void_terrain && !dim.fixed_placements.is_empty() {
        let biome = custom_biome.clone().unwrap_or_else(|| "minecraft:the_void".to_owned());
        let placements: Vec<Value> = dim.fixed_placements.iter().map(|p| json!({
            "template": p.template, "x": p.x, "y": p.y, "z": p.z, "rotation": p.rotation
        })).collect();
        let effects = if dim.has_ceiling { "minecraft:the_nether" } else if !dim.has_skylight && !dim.natural { "minecraft:the_end" } else { "minecraft:overworld" };
        return (json!({
            "type": "legacy_grid", "biome_source": {"type": "minecraft:fixed", "biome": biome},
            "placements": placements,
        }), effects);
    }
    if dim.void_terrain {
        let biome = custom_biome.unwrap_or_else(|| "minecraft:the_void".to_owned());
        let effects = if dim.has_ceiling { "minecraft:the_nether" } else if !dim.has_skylight && !dim.natural { "minecraft:the_end" } else { "minecraft:overworld" };
        return (json!({"type": "minecraft:flat", "settings": {
            "biome": biome, "lakes": false, "features": false, "layers": [], "structure_overrides": []
        }}), effects);
    }
    let (mut generator, effects) = generator_base(dim);
    if let Some(biome) = custom_biome {
        generator["biome_source"]["biome"] = json!(biome);
    }
    (generator, effects)
}

fn generator_base(dim: &LegacyDimension) -> (Value, &'static str) {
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
    dimension_json_with_grid_plan(dim, mod_id, None)
}

/// Emits the source-derived empty/grid generator when the recovered chunk
/// generator matches this dimension. Unrecognized generators retain the
/// conservative legacy fallback and warning.
pub fn dimension_json_with_grid_plan(
    dim: &LegacyDimension,
    mod_id: &str,
    plan: Option<&crate::source::forge::common::worldgen::grid_source::LegacyGridPlan>,
) -> Value {
    dimension_json_with_generator_plans(dim, mod_id, plan, None)
}

/// Emits a recovered source-backed terrain generator alongside legacy grid generators.
pub fn dimension_json_with_generator_plans(
    dim: &LegacyDimension,
    mod_id: &str,
    grid_plan: Option<&crate::source::forge::common::worldgen::grid_source::LegacyGridPlan>,
    noise_plan: Option<&crate::source::forge::common::worldgen::noise::LegacyNoisePlan>,
) -> Value {
    dimension_json_with_worldgen_plans(dim, mod_id, grid_plan, noise_plan, None, None)
}

/// Selects the recovered grid, cartographer-room, fixed-template, or terrain codec.
pub fn dimension_json_with_worldgen_plans(
    dim: &LegacyDimension,
    mod_id: &str,
    grid_plan: Option<&crate::source::forge::common::worldgen::grid_source::LegacyGridPlan>,
    noise_plan: Option<&crate::source::forge::common::worldgen::noise::LegacyNoisePlan>,
    cartographer_plan: Option<&crate::source::forge::common::worldgen::grid_source::LegacyCartographerPlan>,
    random_template_plan: Option<&crate::source::forge::common::worldgen::grid_source::LegacyRandomTemplatePlan>,
) -> Value {
    let generator = if let Some(plan) = cartographer_plan {
        let namespace = |value: &str| {
            if value.contains(':') { value.to_owned() } else { format!("{mod_id}:{value}") }
        };
        let values = |items: &[String]| items.iter().map(|item| namespace(item)).collect::<Vec<_>>();
        let pairs = |items: &[crate::source::forge::common::worldgen::grid_source::LegacyCartographerRoomPair]| {
            items.iter().map(|pair| json!({
                "top": values(&pair.top),
                "bottom": values(&pair.bottom)
            })).collect::<Vec<_>>()
        };
        let fixed = plan.fixed_placements.iter().map(|placement| json!({
            "template": namespace(&placement.template),
            "x": placement.x,
            "y": placement.y,
            "z": placement.z,
            "rotation": placement.rotation
        })).collect::<Vec<_>>();
        let biome = dim.biome_slug.as_ref()
            .map(|slug| format!("{mod_id}:{slug}"))
            .unwrap_or_else(|| "minecraft:the_void".to_owned());
        json!({
            "type": format!("{mod_id}:legacy_grid"),
            "biome_source": { "type": "minecraft:fixed", "biome": biome },
            "cartographer": {
                "tele_rooms": values(&plan.tele_rooms),
                "gate_rooms": values(&plan.gate_rooms),
                "connector_rooms": values(&plan.connector_rooms),
                "cross_rooms": values(&plan.cross_rooms),
                "game_rooms": values(&plan.game_rooms),
                "portal_rooms": values(&plan.portal_rooms),
                "stairs": pairs(&plan.stairs),
                "two_level": pairs(&plan.two_level),
                "top_y": plan.top_y,
                "bottom_y": plan.bottom_y
            },
            "placements": fixed
        })
    } else if let Some(plan) = grid_plan {
        let mut pieces = serde_json::Map::new();
        for (piece_id, cell) in &plan.pieces {
            let alternatives = cell.alternatives.iter().map(|placements| {
                Value::Array(placements.iter().map(|placement| {
                    let templates = placement.templates.iter().map(|template| {
                        if template.contains(':') {
                            template.clone()
                        } else {
                            format!("{mod_id}:{template}")
                        }
                    }).collect::<Vec<_>>();
                    json!({
                        "templates": templates,
                        "y_offset": placement.y_offset,
                        "x_offset_max": placement.x_offset_max,
                        "z_offset_max": placement.z_offset_max,
                        "rotation": placement.rotation
                    })
                }).collect())
            }).collect::<Vec<_>>();
            pieces.insert(piece_id.clone(), json!({ "alternatives": alternatives }));
        }
        json!({
            "type": format!("{mod_id}:legacy_grid"),
            "biome_source": {
                "type": "minecraft:fixed",
                "biome": dim.biome_slug.as_ref()
                    .map(|slug| format!("{mod_id}:{slug}"))
                    .unwrap_or_else(|| "minecraft:the_void".to_owned())
            },
            "grid": plan.grid_resource,
            "row_offset": plan.row_offset,
            "column_offset": plan.column_offset,
            "base_y": plan.base_y,
            "chunk_center_offset": plan.chunk_center_offset,
            "pieces": pieces
        })
    } else if let Some(plan) = noise_plan {
        json!({
            "type": format!("{mod_id}:legacy_noise"),
            "west": {
                "biome": plan.west.biome_id,
                "terrain_block": plan.west.terrain_block,
                "top_block": plan.west.top_block,
                "filler_block": plan.west.filler_block
            },
            "east": {
                "biome": plan.east.biome_id,
                "terrain_block": plan.east.terrain_block,
                "top_block": plan.east.top_block,
                "filler_block": plan.east.filler_block
            },
            "biome_x_threshold": plan.threshold_block_x,
            "base_height": plan.base_height,
            "height_amplitude": plan.height_amplitude,
            "noise_scale": plan.noise_scale,
            "sea_level": plan.sea_level,
            "min_y": plan.min_y,
            "world_height": plan.world_height,
            "profile": {
                "coordinate_scale": plan.coordinate_scale,
                "main_noise_scale_x": plan.noise_scale as f64,
                "main_noise_scale_y": plan.main_noise_scale_y,
                "main_noise_scale_z": plan.main_noise_scale_z,
                "depth_noise_scale_x": plan.depth_noise_scale_x,
                "depth_noise_scale_z": plan.depth_noise_scale_z,
                "base_size": plan.base_size,
                "height_stretch": plan.height_amplitude,
                "lower_limit_scale": plan.lower_limit_scale,
                "upper_limit_scale": plan.upper_limit_scale,
                "biome_base_height": plan.biome_base_height,
                "biome_height_variation": plan.biome_height_variation
            }
        })
    } else {
        let mut generator = generator_for_mod(dim, Some(mod_id)).0;
        if generator["type"] == "legacy_grid" {
            generator["type"] = json!(format!("{mod_id}:legacy_grid"));
            if let Some(list) = generator["placements"].as_array_mut() {
                for entry in list {
                    if let Some(template) = entry["template"].as_str().map(str::to_owned) {
                        if !template.contains(':') { entry["template"] = json!(format!("{mod_id}:{template}")); }
                    }
                }
            }
        }
        generator
    };
    let mut generator = generator;
    if let Some(plan) = random_template_plan {
        let namespace = |value: &str| {
            if value.contains(':') { value.to_owned() } else { format!("{mod_id}:{value}") }
        };
        let mut maps = std::collections::BTreeMap::<(i32, i32), Vec<&crate::source::forge::common::worldgen::grid_source::LegacyRandomTemplatePlacement>>::new();
        for placement in &plan.placements {
            maps.entry((placement.chunk_x, placement.chunk_z)).or_default().push(placement);
        }
        generator["random_template_maps"] = Value::Array(maps.into_iter().map(|((chunk_x, chunk_z), placements)| {
            json!({
                "chunk_x": chunk_x,
                "chunk_z": chunk_z,
                "placements": placements.into_iter().map(|placement| json!({
                    "templates": placement.templates.iter().map(|template| namespace(template)).collect::<Vec<_>>(),
                    "x": placement.x,
                    "y": placement.y,
                    "z": placement.z,
                    "rotation": placement.rotation
                })).collect::<Vec<_>>()
            })
        }).collect());
    }
    json!({
        "type": format!("{mod_id}:{}", dim.slug),
        "generator": generator
    })
}

fn dimension_type_json_with_noise_plan(
    dim: &LegacyDimension,
    plan: Option<&crate::source::forge::common::worldgen::noise::LegacyNoisePlan>,
) -> Value {
    let mut value = dimension_type_json(dim);
    if let Some(plan) = plan {
        value["min_y"] = json!(plan.min_y);
        value["height"] = json!(plan.world_height);
        value["logical_height"] = json!(plan.world_height);
    }
    value
}

/// Writes native dimensions, selecting a recovered custom grid codec for a
/// dimension only when its original generator class was positively identified.
pub fn write_legacy_dimensions_with_grid_plans(
    resources_root: &Path,
    mod_id: &str,
    dims: &[LegacyDimension],
    plans: &[crate::source::forge::common::worldgen::grid_source::LegacyGridPlan],
) -> Result<Vec<String>> {
    write_legacy_dimensions_with_generator_plans(resources_root, mod_id, dims, plans, &[])
}

/// Writes recovered grid and source-backed terrain generators for each dimension.
pub fn write_legacy_dimensions_with_generator_plans(
    resources_root: &Path,
    mod_id: &str,
    dims: &[LegacyDimension],
    grid_plans: &[crate::source::forge::common::worldgen::grid_source::LegacyGridPlan],
    noise_plans: &[crate::source::forge::common::worldgen::noise::LegacyNoisePlan],
) -> Result<Vec<String>> {
    write_legacy_dimensions_with_worldgen_plans(resources_root, mod_id, dims, grid_plans, noise_plans, &[], &[])
}

/// Writes native dimensions including dynamically generated Cartographer Realm rooms.
pub fn write_legacy_dimensions_with_worldgen_plans(
    resources_root: &Path,
    mod_id: &str,
    dims: &[LegacyDimension],
    grid_plans: &[crate::source::forge::common::worldgen::grid_source::LegacyGridPlan],
    noise_plans: &[crate::source::forge::common::worldgen::noise::LegacyNoisePlan],
    cartographer_plans: &[crate::source::forge::common::worldgen::grid_source::LegacyCartographerPlan],
    random_template_plans: &[crate::source::forge::common::worldgen::grid_source::LegacyRandomTemplatePlan],
) -> Result<Vec<String>> {
    let mut written = Vec::new();
    for dim in dims {
        let grid_plan = grid_plans.iter().find(|plan| {
            dim.chunk_generator.as_deref().is_some_and(|class_name| {
                class_name.eq_ignore_ascii_case(&plan.generator_class)
            })
        });
        let noise_plan = if grid_plan.is_none() {
            noise_plans.iter().find(|plan| {
                dim.chunk_generator.as_deref().is_some_and(|class_name| {
                    class_name.eq_ignore_ascii_case(&plan.generator_class)
                })
            })
        } else {
            None
        };
        let cartographer_plan = if grid_plan.is_none() && noise_plan.is_none() {
            cartographer_plans.iter().find(|plan| {
                dim.chunk_generator.as_deref().is_some_and(|class_name| {
                    class_name.eq_ignore_ascii_case(&plan.generator_class)
                })
            })
        } else {
            None
        };
        let random_template_plan = random_template_plans.iter().find(|plan| {
            dim.chunk_generator.as_deref().is_some_and(|class_name| {
                class_name.eq_ignore_ascii_case(&plan.generator_class)
            })
        });
        for (folder, value) in [
            ("dimension_type", dimension_type_json_with_noise_plan(dim, noise_plan)),
            ("dimension", dimension_json_with_worldgen_plans(
                dim, mod_id, grid_plan, noise_plan, cartographer_plan, random_template_plan
            )),
        ] {
            let relative = format!("data/{mod_id}/{folder}/{}.json", dim.slug);
            let path = resources_root.join(&relative);
            if path.exists() { continue; }
            if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
            fs::write(&path, serde_json::to_string_pretty(&value)?)?;
            written.push(relative);
        }
    }
    Ok(written)
}

/// Backward-compatible entry point for dimensions without custom generator
/// translation.
pub fn write_legacy_dimensions(resources_root: &Path, mod_id: &str, dims: &[LegacyDimension]) -> Result<Vec<String>> {
    write_legacy_dimensions_with_grid_plans(resources_root, mod_id, dims, &[])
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
    fn emits_seeded_outpost_random_template_maps_with_namespaced_pools() {
        use crate::source::forge::common::worldgen::grid_source::{
            LegacyRandomTemplatePlacement, LegacyRandomTemplatePlan
        };
        let dim = LegacyDimension {
            slug: "grandmaster_outpost".into(),
            provider_class: "WorldProviderGrandmasterOutpost".into(),
            display_name: "Grandmaster Outpost".into(),
            has_skylight: false,
            has_ceiling: false,
            natural: false,
            fixed_time: None,
            chunk_generator: Some("ChunkGeneratorGrandmasterOutpost".into()),
            biome_provider: Some("BiomeProviderGrandmasterOutpost".into()),
            biome_slug: None,
            void_terrain: true,
            fixed_placements: vec![crate::source::forge::common::worldgen::fixed_placements::FixedPlacement {
                template: "contest/contest_welcome_p1".into(),
                x: -20, y: 30, z: 0, rotation: 0
            }],
        };
        let plan = LegacyRandomTemplatePlan {
            generator_class: "ChunkGeneratorGrandmasterOutpost".into(),
            placements: vec![
                LegacyRandomTemplatePlacement {
                    templates: vec!["contest/redlight_1".into(), "contest/redlight_2".into()],
                    chunk_x: 5, chunk_z: -5, x: 80, y: 24, z: -80, rotation: 0
                },
                LegacyRandomTemplatePlacement {
                    templates: vec!["contest/hunters_1".into(), "contest/hunters_2".into()],
                    chunk_x: 5, chunk_z: 10, x: 80, y: 22, z: 160, rotation: 2
                }
            ],
        };
        let value = dimension_json_with_worldgen_plans(&dim, "ported", None, None, None, Some(&plan));
        assert_eq!(value["generator"]["type"], "ported:legacy_grid");
        assert_eq!(value["generator"]["placements"][0]["template"], "ported:contest/contest_welcome_p1");
        assert_eq!(value["generator"]["random_template_maps"][0]["chunk_x"], 5);
        assert_eq!(value["generator"]["random_template_maps"][0]["chunk_z"], -5);
        assert_eq!(value["generator"]["random_template_maps"][0]["placements"][0]["templates"][1], "ported:contest/redlight_2");
        assert_eq!(value["generator"]["random_template_maps"][0]["placements"][0]["rotation"], 0);
        assert_eq!(value["generator"]["random_template_maps"][1]["placements"][0]["rotation"], 2);
        assert_eq!(value["generator"]["random_template_maps"][1]["chunk_z"], 10);
        assert_eq!(value["generator"]["random_template_maps"][1]["placements"][0]["templates"][1], "ported:contest/hunters_2");
    }

    #[test]
    fn emits_dynamic_cartographer_generator_with_source_derived_room_pools() {
        use crate::source::forge::common::worldgen::grid_source::{LegacyCartographerPlan, LegacyCartographerRoomPair};
        let dim = LegacyDimension {
            slug: "cartographer_top".into(),
            provider_class: "WorldProviderCartographerTop".into(),
            display_name: "Cartographer Realm Top".into(),
            has_skylight: false,
            has_ceiling: false,
            natural: false,
            fixed_time: None,
            chunk_generator: Some("ChunkGeneratorCartographerTop".into()),
            biome_provider: Some("BiomeProviderCartographerTop".into()),
            biome_slug: Some("cartographer_realm".into()),
            void_terrain: true,
            fixed_placements: Vec::new(),
        };
        let plan = LegacyCartographerPlan {
            generator_class: "ChunkGeneratorCartographerTop".into(),
            top_y: 20,
            bottom_y: 11,
            tele_rooms: vec!["labyrinth/labteleroom".into()],
            gate_rooms: vec!["labyrinth/labgateroom".into()],
            connector_rooms: vec!["labyrinth/labconnector1".into(), "labyrinth/labconnector2".into()],
            cross_rooms: vec!["labyrinth/labcross1".into()],
            game_rooms: vec!["labyrinth/labspeccross1".into()],
            portal_rooms: vec!["labyrinth/labportal".into()],
            stairs: vec![LegacyCartographerRoomPair {
                top: vec!["labyrinth/labelevatortop1".into(), "labyrinth/labelevatortop2".into()],
                bottom: vec!["labyrinth/labelevatorbase1".into(), "labyrinth/labelevatorbase2".into()],
            }],
            two_level: vec![LegacyCartographerRoomPair {
                top: vec!["labyrinth/labaspectroom".into()],
                bottom: vec!["labyrinth/labgameroom1".into(), "labyrinth/labgameroom2".into()],
            }],
            fixed_placements: vec![crate::source::forge::common::worldgen::fixed_placements::FixedPlacement {
                template: "labyrinth/puzzle".into(), x: 8, y: 30, z: 8, rotation: 0,
            }],
        };
        let value = dimension_json_with_worldgen_plans(&dim, "ported", None, None, Some(&plan), None);
        assert_eq!(value["generator"]["type"], "ported:legacy_grid");
        assert_eq!(value["generator"]["biome_source"]["biome"], "ported:cartographer_realm");
        assert_eq!(value["generator"]["cartographer"]["top_y"], 20);
        assert_eq!(value["generator"]["cartographer"]["bottom_y"], 11);
        assert_eq!(value["generator"]["cartographer"]["connector_rooms"][0], "ported:labyrinth/labconnector1");
        assert_eq!(value["generator"]["cartographer"]["stairs"][0]["top"][1], "ported:labyrinth/labelevatortop2");
        assert_eq!(value["generator"]["cartographer"]["two_level"][0]["bottom"][1], "ported:labyrinth/labgameroom2");
        assert_eq!(value["generator"]["placements"][0]["template"], "ported:labyrinth/puzzle");
    }

    #[test]
    fn emits_source_derived_void_grid_codec_and_namespaced_templates() {
        use crate::source::forge::common::worldgen::grid_source::{LegacyGridCell, LegacyGridPlacement, LegacyGridPlan};
        let dim = LegacyDimension {
            void_terrain: false,
            fixed_placements: Vec::new(),
            slug: "custom_void".into(), provider_class: "WorldProviderCustom".into(),
            display_name: "Custom Void".into(), has_skylight: false, has_ceiling: false,
            natural: false, fixed_time: None,
            chunk_generator: Some("GridChunkGenerator".into()), biome_provider: None,
            biome_slug: None,
        };
        let mut pieces = std::collections::BTreeMap::new();
        pieces.insert("0entry".to_owned(), LegacyGridCell {
            alternatives: vec![vec![LegacyGridPlacement {
                templates: vec!["rooms/entry".to_owned()], y_offset: 0,
                x_offset_max: 0, z_offset_max: 0, rotation: -99,
            }]],
        });
        let plan = LegacyGridPlan {
            generator_class: "GridChunkGenerator".into(),
            grid_resource: "data/ported/legacy_grid/predefined/layout.csv".into(),
            row_offset: -3, column_offset: 12, base_y: 64,
            chunk_center_offset: 8, pieces,
        };
        let value = dimension_json_with_grid_plan(&dim, "ported", Some(&plan));
        assert_eq!(value["generator"]["type"], "ported:legacy_grid");
        assert_eq!(value["generator"]["biome_source"]["biome"], "minecraft:the_void");
        assert_eq!(value["generator"]["grid"], "data/ported/legacy_grid/predefined/layout.csv");
        assert_eq!(value["generator"]["pieces"]["0entry"]["alternatives"][0][0]["templates"][0],
            "ported:rooms/entry");
        assert_eq!(value["generator"]["pieces"]["0entry"]["alternatives"][0][0]["rotation"], -99);
    }

    #[test]
    fn emits_source_backed_noise_generator_and_legacy_height_range() {
        let dim = LegacyDimension {
            slug: "shadow_sea".into(),
            provider_class: "WorldProviderShadowSea".into(),
            display_name: "Shadow Sea".into(),
            has_skylight: true,
            has_ceiling: false,
            natural: true,
            fixed_time: None,
            chunk_generator: Some("ChunkGeneratorShadowSea".into()),
            biome_provider: Some("BiomeProviderShadowSea".into()),
            biome_slug: Some("shadowsea".into()),
            void_terrain: false,
            fixed_placements: Vec::new(),
        };
        let band = |biome: &str, terrain: &str, top: &str, filler: &str| {
            crate::source::forge::common::worldgen::noise::LegacyNoiseBand {
                biome_slug: biome.into(),
                biome_id: format!("test:{biome}"),
                terrain_block: format!("test:{terrain}"),
                top_block: format!("test:{top}"),
                filler_block: format!("test:{filler}"),
            }
        };
        let plan = crate::source::forge::common::worldgen::noise::LegacyNoisePlan {
            generator_class: "ChunkGeneratorShadowSea".into(),
            west: band("shadowsea", "seastone", "seasand", "sandy_seastone"),
            east: band("moltensea", "igneous_seastone", "heatsand", "molten_seastone"),
            threshold_block_x: 1600,
            base_height: 68,
            height_amplitude: 30.0,
            noise_scale: 80,
            sea_level: 0,
            min_y: 0,
            world_height: 256,
            coordinate_scale: 684.412,
            main_noise_scale_y: 350.0,
            main_noise_scale_z: 30.0,
            depth_noise_scale_x: 200.0,
            depth_noise_scale_z: 200.0,
            base_size: 8.5,
            lower_limit_scale: 512.0,
            upper_limit_scale: 512.0,
            biome_base_height: 0.1,
            biome_height_variation: 0.2,
        };

        let dimension = dimension_json_with_generator_plans(&dim, "test", None, Some(&plan));
        assert_eq!(dimension["generator"]["type"], "test:legacy_noise");
        assert_eq!(dimension["generator"]["biome_x_threshold"], 1600);
        assert_eq!(dimension["generator"]["west"]["terrain_block"], "test:seastone");
        assert_eq!(dimension["generator"]["east"]["biome"], "test:moltensea");
        assert_eq!(dimension["generator"]["profile"]["coordinate_scale"], 684.412);
        assert_eq!(dimension["generator"]["profile"]["main_noise_scale_y"], 350.0);
        assert_eq!(dimension["generator"]["profile"]["base_size"], 8.5);
        assert!(dimension["generator"].get("biome_source").is_none(),
            "the native generator now owns a real split BiomeSource");

        let dimension_type = dimension_type_json_with_noise_plan(&dim, Some(&plan));
        assert_eq!(dimension_type["min_y"], 0);
        assert_eq!(dimension_type["height"], 256);
        assert_eq!(dimension_type["logical_height"], 256);
    }

    #[test]
    fn dimension_json_matches_sky_and_ceiling_flags() {
        let dim = LegacyDimension {
            slug: "void".into(), provider_class: "WorldProviderVoid".into(), display_name: "Void".into(),
            has_skylight: false, has_ceiling: false, natural: false, fixed_time: Some(18000),
            chunk_generator: None, biome_provider: None, biome_slug: None, void_terrain: false, fixed_placements: Vec::new(),
        };
        let ty = dimension_type_json(&dim);
        assert_eq!(ty["effects"], "minecraft:the_end");
        assert_eq!(ty["fixed_time"], 18000);
        let d = dimension_json(&dim, "mod");
        assert_eq!(d["type"], "mod:void");
        assert_eq!(d["generator"]["settings"], "minecraft:end");
    }

    #[test]
    fn void_dimension_with_fixed_placements_uses_the_namespaced_structure_generator() {
        let mut dim = LegacyDimension {
            slug: "arena".into(), provider_class: "WorldProviderArena".into(), display_name: "Arena".into(),
            has_skylight: true, has_ceiling: false, natural: true, fixed_time: None,
            chunk_generator: Some("ChunkGeneratorArena".into()), biome_provider: None, biome_slug: Some("arena".into()),
            void_terrain: true,
            fixed_placements: vec![crate::source::forge::common::worldgen::fixed_placements::FixedPlacement {
                template: "arena/hall".into(), x: 16, y: 30, z: -8, rotation: -1,
            }],
        };
        let json = dimension_json_with_grid_plan(&dim, "demo", None);
        let generator = &json["generator"];
        assert_eq!(generator["type"], "demo:legacy_grid");
        assert_eq!(generator["biome_source"]["biome"], "demo:arena");
        assert_eq!(generator["placements"][0]["template"], "demo:arena/hall");
        assert_eq!(generator["placements"][0]["rotation"], -1);
        dim.fixed_placements.clear();
        assert_eq!(dimension_json_with_grid_plan(&dim, "demo", None)["generator"]["type"], "minecraft:flat");
    }
}
