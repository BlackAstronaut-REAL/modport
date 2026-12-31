//! Conversion from normalized recovery records to the public port-report plans.
//!
//! This stage records what was recovered and what remains partial; it does not
//! emit Java or alter the normalized source/target plans.

use super::*;

pub(super) struct PortPlanAssemblyContext<'a> {
    pub(super) roots: &'a [PathBuf],
    pub(super) source_version: &'a SourceVersionDetection,
    pub(super) item_records: &'a [ItemRecord],
    pub(super) tool_records: &'a [ToolRecord],
    pub(super) block_records: &'a [BlockRecord],
    pub(super) native_entities: &'a [EntityMetadata],
    pub(super) native_armors: &'a [ArmorSetRecord],
    pub(super) equipment: &'a [EquipmentSource],
    pub(super) projectile_sources: &'a [ProjectileSource],
    pub(super) native_projectile_records: &'a [crate::conversion::projectiles::ProjectileRecord],
    pub(super) native_fluids: &'a [NativeFluidSource],
    pub(super) warnings: &'a mut Vec<String>,
}

pub(super) struct PortPlanAssembly {
    pub(super) items: Vec<NativeItemPlan>,
    pub(super) blocks: Vec<NativeBlockPlan>,
    pub(super) entities: Vec<NativeEntityPlan>,
    pub(super) armor_sets: Vec<NativeArmorPlan>,
    pub(super) projectiles: Vec<String>,
    pub(super) native_projectiles: Vec<NativeProjectilePlan>,
    pub(super) detected_item_methods: Vec<ItemMethodMapping>,
    pub(super) detected_legacy_api_methods: Vec<LegacyApiMethodMapping>,
}

pub(super) fn assemble_port_plans(context: PortPlanAssemblyContext<'_>) -> PortPlanAssembly {
    let PortPlanAssemblyContext {
        roots, source_version, item_records, tool_records, block_records, native_entities,
        native_armors, equipment, projectile_sources, native_projectile_records,
        native_fluids, mut warnings,
    } = context;

let mut items: Vec<NativeItemPlan> = item_records.iter().map(|item| NativeItemPlan {
    registry_name: item.id.clone(),
    source_class: item.class_name.clone(),
    kind: item.kind.clone(),
    stack_size: item.stack_size,
    source_path: item.source_path.clone(),
    lore: item.lore.clone(),
    food: item.food.as_ref().map(|food| NativeFoodPlan {
        nutrition: food.nutrition,
        saturation: food.saturation,
        always_edible: food.always_edible,
        fast: food.fast,
        wolf_favorite_meat: food.wolf_favorite_meat,
        effects: food.effects.iter().map(|effect| NativeFoodEffectPlan {
            effect: effect.effect.clone(),
            duration_ticks: effect.duration_ticks,
            amplifier: effect.amplifier,
            probability: effect.probability,
        }).collect(),
    }),
    durability: item.durability,
    rarity: item.rarity.clone(),
    fire_resistant: item.fire_resistant,
    craft_remainder: item.craft_remainder.clone(),
    no_repair: item.no_repair,
    generated_as: match (
        item.lore.is_empty(), item.food.is_some(), item.durability.is_some(),
        item.rarity.is_some() || item.fire_resistant || item.craft_remainder.is_some() || item.no_repair
    ) {
        (false, true, _, _) => "native Item with FoodProperties and formatted legacy tooltip lore".to_owned(),
        (true, true, _, _) => "native Item with FoodProperties".to_owned(),
        (false, false, true, _) => "native durable Item subclass with formatted legacy tooltip lore".to_owned(),
        (false, false, false, _) => "native Item subclass with formatted legacy tooltip lore".to_owned(),
        (true, false, true, _) => "native durable Item".to_owned(),
        (true, false, false, true) => "native Item with recovered rarity/fire/remainder/no-repair properties".to_owned(),
        (true, false, false, false) => "vanilla Item registration".to_owned(),
    },
    warnings: item.warnings.clone(),
    method_mappings: map_legacy_item_methods(&item.source_text),
}).collect();
items.extend(tool_records.iter().map(|tool| NativeItemPlan {
    registry_name: tool.id.clone(),
    source_class: tool.class_name.clone(),
    kind: tool.kind.clone(),
    stack_size: 1,
    source_path: tool.source_path.clone(),
    lore: tool.lore.clone(),
    food: None,
    durability: None,
    rarity: None,
    fire_resistant: false,
    craft_remainder: None,
    no_repair: false,
    generated_as: if tool.lore.is_empty() { native_tool_generated_kind(&tool.kind).to_owned() } else { format!("{} with formatted legacy tooltip lore", native_tool_generated_kind(&tool.kind)) },
    warnings: tool.warnings.clone(),
    method_mappings: equipment.iter()
        .find(|source| source.class_name == tool.class_name)
        .map(|source| map_legacy_item_methods(&source.source_text))
        .unwrap_or_default(),
}));
items.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));

let blocks: Vec<NativeBlockPlan> = block_records.iter().map(|block| NativeBlockPlan {
    registry_name: block.id.clone(),
    source_class: block.class_name.clone(),
    source_path: block.source_path.clone(),
    hardness: block.properties.get("hardness").and_then(Value::as_f64).unwrap_or(1.0),
    resistance: block.properties.get("resistance").and_then(Value::as_f64).unwrap_or(1.0),
    light_level: block.properties.get("light_level").and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 15.0) as u32,
    shape: block.shape.clone(),
    harvest_level: block.properties.get("harvest_level").and_then(Value::as_u64).unwrap_or(0) as u32,
    destroy_tool: block.properties.get("destroy_tool").and_then(Value::as_str).map(str::to_owned),
    step_sound: block.properties.get("step_sound").and_then(Value::as_str).map(str::to_owned),
    requires_correct_tool: block.properties.get("requires_correct_tool").and_then(Value::as_bool).unwrap_or(false),
    random_ticks: block.properties.get("random_ticks").and_then(Value::as_bool).unwrap_or(false),
    plant_like: block.plant_like,
    waterloggable: block.properties.get("waterloggable").and_then(Value::as_bool).unwrap_or(false),
    has_gravity: block.properties.get("has_gravity").and_then(Value::as_bool).unwrap_or(false),
    recovered_properties: block.properties.clone(),
    generated_as: if block.class_name == "ResourceBlockstateFallback" {
        "native Block + BlockItem inferred from source blockstate; properties defaulted".to_owned()
    } else if block.properties.get("has_gravity").and_then(Value::as_bool).unwrap_or(false) {
        "native FallingBlock + BlockItem with vanilla falling physics".to_owned()
    } else {
        match block.shape.as_str() {
            "cross" => "native non-colliding Block + cross model".to_owned(),
            "crop" => "native CropBlock + AGE state and crop model variants".to_owned(),
            "fence" => "native FenceBlock + directional connection and waterlogged states".to_owned(),
            "wall" => "native WallBlock + wall height, post and waterlogged states".to_owned(),
            "pillar" => "native RotatedPillarBlock + axis state and rotated model variants".to_owned(),
            "slab" => "native SlabBlock + slab type and waterlogged states".to_owned(),
            "stairs" => "native StairBlock + facing, half and shape states".to_owned(),
            _ => "native Block + BlockItem with recovered properties and datapack loot/tags".to_owned(),
        }
    },
    warnings: block.warnings.clone(),
}).collect();

let entities: Vec<NativeEntityPlan> = native_entities.iter().map(|entity| NativeEntityPlan {
    registry_name: normalized_id(&entity.registry_name),
    source_class: entity.class_name.clone(),
    health: entity.health,
    width: entity.width,
    height: entity.height,
    ai_classes: entity.ai_classes.clone(),
    ai_tasks: entity.behavior.tasks.clone(),
    flying_mob: entity.flying_mob,
    water_mob: entity.water_mob,
    render_scale: entity.behavior.render_scale,
    spawn_rules: entity.behavior.spawn_rules.clone(),
    generated_as: if entity.behavior.tasks.is_empty() {
        if entity.flying_mob {
            "native flying PathfinderMob with flying navigation and conservative fallback goals".to_owned()
        } else if entity.water_mob {
            "native aquatic PathfinderMob with water navigation and conservative fallback goals".to_owned()
        } else {
            "native PathfinderMob subclass with recovered attributes and conservative fallback goals".to_owned()
        }
    } else if entity.flying_mob {
        "native flying PathfinderMob with inherited/source-ordered AI goals where supported".to_owned()
    } else if entity.water_mob {
        "native aquatic PathfinderMob with inherited/source-ordered AI goals where supported".to_owned()
    } else {
        "native PathfinderMob subclass with recovered attributes and source-ordered AI goals where supported".to_owned()
    },
    warnings: {
        let recovered = entity.behavior.tasks.len();
        let mapped = entity.behavior.tasks.iter()
            .filter(|task| map_ai_task(task).0.is_some()).count();
        if recovered == 0 {
            vec!["No ordered goal registrations were recovered; conservative fallback goals are emitted from the detected AI class evidence.".to_owned()]
        } else if mapped < recovered {
            vec![format!(
                "{mapped} of {recovered} recovered AI goal registration(s) were mapped to NeoForge; {} unsupported/custom goal(s) remain as TODO comments and in ai_tasks analysis.",
                recovered - mapped
            )]
        } else {
            vec![format!("All {recovered} recovered source AI goal registration(s) were emitted with their original selector and priority.")]
        }
    },
}).collect();

let armor_sets: Vec<NativeArmorPlan> = native_armors.iter().map(|armor| {
    let mut piece_classes: Vec<String> = armor.pieces.iter().map(|piece| piece.class_name.clone()).collect();
    piece_classes.sort();
    piece_classes.dedup();
    let mut registry_names: Vec<String> = armor.pieces.iter().map(|piece| piece.id.clone()).collect();
    registry_names.sort();
    registry_names.dedup();
    let mut custom_model_classes: Vec<String> = armor.pieces.iter()
        .filter_map(|piece| piece.generated_model_class.clone()).collect();
    custom_model_classes.sort();
    custom_model_classes.dedup();
    NativeArmorPlan {
        source_prefix: armor.source_prefix.clone(),
        material_id: armor.material_id.clone(),
        armor_texture: armor.texture_asset.clone(),
        piece_classes,
        registry_names,
        custom_model_classes,
        durability_multiplier: armor.durability_multiplier,
        enchantability: armor.enchantability,
        defense: armor.defense.clone(),
        piece_lore: armor.pieces.iter().filter(|piece| !piece.lore.is_empty())
            .map(|piece| (piece.id.clone(), piece.lore.clone())).collect(),
        method_mappings: armor.pieces.iter().map(|piece| {
            let mappings = equipment.iter()
                .find(|source| source.class_name == piece.class_name)
                .map(|source| map_legacy_item_methods(&source.source_text))
                .unwrap_or_default();
            (piece.id.clone(), mappings)
        }).collect(),
        generated_as: if armor.pieces.iter().any(|piece| piece.generated_model_class.is_some()) {
            "registered native ArmorMaterial and wearable ArmorItem pieces with reconstructed custom model geometry and slot-aware rendering".to_owned()
        } else {
            "registered native ArmorMaterial and wearable ArmorItem pieces".to_owned()
        },
        warnings: armor.warnings.clone(),
    }
}).collect();

let projectiles: Vec<String> = projectile_sources.iter().map(|source: &ProjectileSource| {
    format!("{} ({})", source.class_name, source.registry_name)
}).collect();
if !projectiles.is_empty() {
    warnings.push(format!(
        "{} projectile class(es) were discovered; {} arrow, throwable, and fireball projectile(s) now have native entity registrations, with linked launcher placeholders where a registered item was recovered.",
        projectiles.len(), native_projectile_records.len()
    ));
}

if !tool_records.is_empty() {
    warnings.push(format!("{} registered tool/weapon item(s) were emitted as native NeoForge tool classes; custom attack behavior, mining tags, repair ingredients, and special abilities may need further reconstruction.", tool_records.len()));
}
let mut method_catalog = BTreeMap::<String, ItemMethodMapping>::new();
for mapping in items.iter().flat_map(|item| item.method_mappings.iter()) {
    method_catalog.entry(mapping.source_method.clone()).or_insert_with(|| mapping.clone());
}
for mapping in armor_sets.iter().flat_map(|armor| armor.method_mappings.values()).flatten() {
    method_catalog.entry(mapping.source_method.clone()).or_insert_with(|| mapping.clone());
}
let detected_item_methods: Vec<ItemMethodMapping> = method_catalog.into_values().collect();
let legacy_api_version = source_version.api_release_filter();
let detected_legacy_api_methods = detect_legacy_api_methods(roots, legacy_api_version);
if !detected_legacy_api_methods.is_empty() {
    warnings.push(format!(
        "Recognized {} distinct versioned legacy Forge API method(s) across Java source declarations and typed call sites. The normalized behavior, candidate source versions, target APIs and adapter notes are included in port-analysis.json; this does not mean custom method bodies have been translated.",
        detected_legacy_api_methods.len()
    ));
}
if !detected_item_methods.is_empty() {
    warnings.push(format!(
        "Recognized {} distinct legacy item method(s) against the NeoForge 1.21.1 item API dictionary. Per-item mappings, conversion statuses, and adapter notes are included in port-analysis.json; recognition does not imply that a custom method body was translated.",
        detected_item_methods.len()
    ));
}
if items.is_empty() && blocks.is_empty() && native_fluids.is_empty() {
    warnings.push("No registered Java/bytecode item or block subclasses were recovered. The project contains copied resources and source analysis only.".to_owned());
}
if !entities.is_empty() {
    let recovered_tasks: usize = native_entities.iter()
        .map(|entity| entity.behavior.tasks.len()).sum();
    let mapped_tasks: usize = native_entities.iter()
        .flat_map(|entity| entity.behavior.tasks.iter())
        .filter(|task| map_ai_task(task).0.is_some()).count();
    warnings.push(format!(
        "{} entity class(es) were emitted as native PathfinderMob subclasses; {mapped_tasks}/{recovered_tasks} recovered ordered AI goal registration(s) have direct NeoForge mappings. Unmapped tasks and source evidence remain in port-analysis.json.",
        entities.len()
    ));
}
if !armor_sets.is_empty() {
    warnings.push(format!("{} armor set(s) were emitted as wearable native ArmorMaterial/ArmorItem registrations; source-specific repair recipes, special effects and armor attributes remain partial.", armor_sets.len()));
}

if block_records.iter().any(|block| block.plant_like) {
    warnings.push("Plant-like blocks use cross models and non-colliding properties where generated; crop growth, placement rules, age/state variants, drops, and specialized spreading remain pending.".to_owned());
}
if block_records.iter().any(|block| block.properties.get("waterloggable").and_then(Value::as_bool).unwrap_or(false)) {
    warnings.push("Waterloggable blocks were detected, but their WATERLOGGED state/property and SimpleWaterloggedBlock update behavior are not yet generated.".to_owned());
}
if block_records.iter().any(|block| block.properties.get("has_gravity").and_then(Value::as_bool).unwrap_or(false)) {
    warnings.push("Falling blocks use native FallingBlock physics; custom landing callbacks and specialized fall damage remain unported.".to_owned());
}
if block_records.iter().any(|block| block.properties.contains_key("custom_drop")) {
    warnings.push("Static block drop items and counts are emitted as native loot tables; dynamic or conditional getDrops expressions still require a block-specific adapter.".to_owned());
}

    let native_projectiles: Vec<NativeProjectilePlan> = native_projectile_records.iter().map(|projectile| {
        let mut warnings = Vec::new();
        if projectile.impact.is_none() {
            warnings.push("The source projectile is emitted as a generic ThrowableItemProjectile. Original impact effects, damage, explosions, pickup rules, custom gravity, and specialized physics are not ported.".to_owned());
        }
        if projectile.bound_item.is_none() {
            warnings.push("No registered source item was linked; the generated entity displays a snowball by default and can be summoned, but no launcher item is generated.".to_owned());
        }
        NativeProjectilePlan {
            registry_name: projectile.id.clone(),
            source_class: projectile.class_name.clone(),
            bound_item: projectile.bound_item.clone(),
            bound_items: projectile.bound_items.clone(),
            return_behavior_recovered: projectile.impact.as_ref()
                .is_some_and(|profile| profile.return_behavior.is_some()),
            impact_effects_recovered: projectile.impact.is_some(),
            impact_behavior: projectile.impact.as_ref().map(|profile| {
                if profile.area_radius.is_some() { "form-gated max-health area impact".to_owned() }
                else { "form-gated max-health entity impact".to_owned() }
            }).unwrap_or_else(|| "generic throwable impact".to_owned()),
            generated_as: if projectile.impact.is_some() {
                "native throwable with source-recovered form-specific impact damage".to_owned()
            } else {
                "native ThrowableItemProjectile with ThrownItemRenderer and source-configured launchers for linked registered items".to_owned()
            },
            warnings,
        }
    }).collect();

    PortPlanAssembly {
        items,
        blocks,
        entities,
        armor_sets,
        projectiles,
        native_projectiles,
        detected_item_methods,
        detected_legacy_api_methods,
    }
}
