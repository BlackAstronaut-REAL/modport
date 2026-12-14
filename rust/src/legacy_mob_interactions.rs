//! Source-driven recovery of legacy mob-item interactions.
//!
//! This module recognizes behavior contracts instead of matching a mod id:
//! deviator item hooks, analyzer items that scan nearby entity groups, and
//! living entities that accept a specific input item at a mutation threshold.

use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};
use walkdir::WalkDir;

use crate::mcreator_block::BlockSource;
use crate::mcreator_equipment::EquipmentSource;
use crate::mod_graph::EntityMetadata;

type RegistryFields = BTreeMap<String, BTreeSet<String>>;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LegacyEntityTransform {
    pub source_entity_class: String,
    pub replacement_entity_class: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LegacyDeviatorItemAction {
    pub registry_name: String,
    pub item_class: String,
    pub source_path: String,
    pub deviates: bool,
    pub supermutates: bool,
    pub supported_deviants: Vec<String>,
    pub prime_deviants: Vec<String>,
    pub transforms: Vec<LegacyEntityTransform>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyMobAnalyzerAction {
    pub registry_name: String,
    pub item_class: String,
    pub source_path: String,
    pub charged_item: String,
    pub scan_radius: f32,
    pub required_entity_classes: Vec<String>,
    pub requires_max_mutation: bool,
    pub consumes_required_entities: bool,
    pub replace_each_required_entity_with: Option<String>,
    pub spawn_entity: Option<String>,
    pub spawn_y_offset: f32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LegacyDeviantRelocatorItem {
    pub registry_name: String,
    pub item_class: String,
    pub source_path: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyMutationAttackBehavior {
    pub entity_class: String,
    pub divisor_base: f64,
    pub divisor_per_mutation: f64,
    pub deals_true_damage: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacySupermutationAiBehavior {
    pub entity_class: String,
    pub movement_speed_base: Option<f64>,
    pub movement_speed_per_mutation: Option<f64>,
    pub ranged_attack_delay_base: Option<f64>,
    pub ranged_attack_delay_per_mutation: Option<f64>,
    #[serde(default)]
    pub ranged_attack_delay_default: Option<f64>,
    #[serde(default)]
    pub ranged_projectile_class: Option<String>,
    #[serde(default)]
    pub ranged_projectile_explosion_power: Option<i32>,
    #[serde(default)]
    pub ranged_projectile_damage_divisor: Option<i32>,
    /// Exact Java argument expressions captured from the source projectile factory.
    #[serde(default)]
    pub ranged_projectile_factory_arguments: Vec<String>,
    /// SoundEvents/SoundInit expression played when the ranged goal fires.
    #[serde(default)]
    pub ranged_attack_sound: Option<String>,
    /// Optional pre-shot warning cue from EntityAIFloatAttack.
    #[serde(default)]
    pub ranged_before_shoot_sound: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LegacySpecialHarvest {
    pub registry_name: String,
    pub block_class: String,
    pub source_path: String,
    pub required_item: Option<String>,
    /// Whether the original harvest predicate specifically reads the offhand tool.
    #[serde(default)]
    pub required_item_offhand: bool,
    pub output_item: Option<String>,
    /// Inclusive count range returned by the original harvest quantity method.
    #[serde(default = "legacy_harvest_default_count")]
    pub output_min_count: u32,
    #[serde(default = "legacy_harvest_default_count")]
    pub output_max_count: u32,
    pub replacement_block: Option<String>,
    pub always_harvestable: bool,
    /// The legacy metadata value required by isHarvestable, when detected.
    pub required_metadata: Option<i32>,
    /// Native block-state property corresponding to a recovered legacy metadata gate.
    #[serde(default)]
    pub required_state_property: Option<String>,
    #[serde(default)]
    pub required_state_value: Option<bool>,
    /// Chance applied to the recovered worldHarvestEffect replacement.
    #[serde(default = "legacy_harvest_default_denominator")]
    pub replacement_chance_denominator: u32,
    #[serde(default = "legacy_harvest_default_numerator")]
    pub replacement_chance_numerator: u32,
    /// True only when all source hooks can be represented by the generated event adapter.
    pub runtime_supported: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyMaxAttackEntityHooks {
    pub entity_class: String,
    pub hit_effect_multiplier: Option<f32>,
    pub knockback_resistance: Option<f32>,
    /// Some(true): only the owner can damage this entity.
    /// Some(false): the owner is specifically protected from damaging it.
    #[serde(default)]
    pub conditional_damage_owner_only: Option<bool>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LegacyBlockInteractionReward {
    pub item: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LegacySpecificBlockInteraction {
    pub registry_name: String,
    pub block_class: String,
    pub source_path: String,
    pub required_item: Option<String>,
    /// Backward-compatible first reward. New scans populate all output_items.
    pub output_item: Option<String>,
    #[serde(default = "legacy_block_interaction_default_output_count")]
    pub output_count: u32,
    /// Every independent item stack produced by the activation callback.
    #[serde(default)]
    pub output_items: Vec<LegacyBlockInteractionReward>,
    pub replacement_block: Option<String>,
    pub removes_block: bool,
    pub consumes_item: bool,
    pub requires_not_sneaking: bool,
}

fn legacy_block_interaction_default_output_count() -> u32 { 1 }

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LegacyProjectileBlockDrop {
    pub projectile_class: String,
    pub projectile_registry_name: String,
    pub required_block_registry_name: String,
    pub drop_item_registry_name: String,
    /// Constant stack count recovered from the ItemStack constructor.
    #[serde(default = "legacy_projectile_drop_default_count")]
    pub drop_count: u32,
    pub removes_block: bool,
}

fn legacy_projectile_drop_default_count() -> u32 { 1 }

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LegacyDeviantEntityInput {
    pub entity_class: String,
    pub input_item: String,
    pub output_item: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct LegacyMobInteractionReport {
    pub deviator_items: Vec<LegacyDeviatorItemAction>,
    pub deviant_relocator_items: Vec<LegacyDeviantRelocatorItem>,
    pub analyzers: Vec<LegacyMobAnalyzerAction>,
    pub deviant_entity_inputs: Vec<LegacyDeviantEntityInput>,
    pub block_interactions: Vec<LegacySpecificBlockInteraction>,
    pub special_harvests: Vec<LegacySpecialHarvest>,
    #[serde(default)]
    pub projectile_block_drops: Vec<LegacyProjectileBlockDrop>,
    /// Generated entities that IMaxAttack must reject (EntityImmaterial or a
    /// source-backed IConditionalDamage implementation that always denies hits).
    pub imax_attack_immune_entity_classes: Vec<String>,
    pub conditional_damage_immune_entity_classes: Vec<String>,
    pub max_attack_entity_hooks: Vec<LegacyMaxAttackEntityHooks>,
    pub deviant_entity_classes: Vec<String>,
    pub prime_entity_classes: Vec<String>,
    pub supermutation_ai: Vec<LegacySupermutationAiBehavior>,
    pub mutation_attacks: Vec<LegacyMutationAttackBehavior>,
    pub warnings: Vec<String>,
}

impl LegacyMobInteractionReport {
    pub fn is_empty(&self) -> bool {
        self.deviator_items.is_empty()
            && self.deviant_relocator_items.is_empty()
            && self.analyzers.is_empty()
            && self.deviant_entity_inputs.is_empty()
            && self.block_interactions.is_empty()
            && self.special_harvests.is_empty()
            && self.projectile_block_drops.is_empty()
            && self.imax_attack_immune_entity_classes.is_empty()
            && self.conditional_damage_immune_entity_classes.is_empty()
            && self.max_attack_entity_hooks.is_empty()
            && self.supermutation_ai.is_empty()
            && self.mutation_attacks.is_empty()
    }

    pub fn needs_mob_event_handlers(&self) -> bool {
        !self.deviator_items.is_empty()
            || !self.deviant_relocator_items.is_empty()
            || !self.analyzers.is_empty()
    }

    pub fn needs_event_handlers(&self) -> bool {
        self.needs_mob_event_handlers()
            || !self.block_interactions.is_empty()
            || !self.projectile_block_drops.is_empty()
            || self.special_harvests.iter().any(|harvest| harvest.runtime_supported)
    }
}

#[derive(Debug, Clone)]
struct JavaClassSource {
    path: String,
    source: String,
}

fn java_classes(roots: &[PathBuf]) -> (BTreeMap<String, JavaClassSource>, BTreeMap<String, String>) {
    let declaration = Regex::new(
        r"\b(?:class|interface|enum|record)\s+([A-Za-z_$][A-Za-z0-9_$]*)(?:\s+extends\s+([A-Za-z_$][A-Za-z0-9_$.]*))?"
    ).expect("class declaration regex");
    let mut files = Vec::new();
    for root in roots {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|value| value.to_str())
                    .is_some_and(|value| value.eq_ignore_ascii_case("java"))
            {
                files.push(entry.into_path());
            }
        }
    }
    files.sort();

    let mut classes = BTreeMap::new();
    let mut parents = BTreeMap::new();
    for path in files {
        let Ok(bytes) = fs::read(&path) else { continue };
        let source = crate::source::java::strip_java_comments(&String::from_utf8_lossy(&bytes));
        let relative = path.to_string_lossy().to_string();
        for capture in declaration.captures_iter(&source) {
            let Some(class_name) = capture.get(1).map(|value| value.as_str().to_owned()) else { continue };
            let parent = capture.get(2).map(|value| {
                value.as_str().rsplit('.').next().unwrap_or(value.as_str()).to_owned()
            });
            if let Some(parent) = parent {
                parents.insert(class_name.clone(), parent);
            }
            classes.entry(class_name).or_insert_with(|| JavaClassSource {
                path: relative.clone(),
                source: source.clone(),
            });
        }
    }
    (classes, parents)
}

fn method_bodies(source: &str, name: &str) -> Vec<String> {
    let expression = Regex::new(&format!(
        r"\b{}\s*\([^;{{}}]*\)\s*\{{",
        regex::escape(name)
    )).expect("method signature regex");
    expression.find_iter(source).filter_map(|matched| {
        let open = matched.end().saturating_sub(1);
        crate::source::java::extract_balanced(source, open, '{', '}')
            .ok()
            .map(|(body, _)| body)
    }).collect()
}

fn first_method_body(source: &str, names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| method_bodies(source, name).into_iter().next())
}

fn returned_item_field(source: &str, method_names: &[&str]) -> Option<String> {
    let expression = Regex::new(r"\breturn\s+ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)\s*;")
        .expect("ItemInit return regex");
    first_method_body(source, method_names).and_then(|body| {
        expression
            .captures(&body)
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().to_owned())
    })
}

fn registry_id(fields: &RegistryFields, field: &str) -> Option<String> {
    let values = fields.get(field)?;
    (values.len() == 1).then(|| values.iter().next().cloned()).flatten()
}

fn class_is_a(class_name: &str, ancestor: &str, parents: &BTreeMap<String, String>) -> bool {
    let mut cursor = class_name;
    let mut visited = BTreeSet::new();
    while let Some(parent) = parents.get(cursor) {
        if parent == ancestor {
            return true;
        }
        if !visited.insert(parent.clone()) {
            return false;
        }
        cursor = parent;
    }
    false
}

fn resolve_deviator_transforms(classes: &BTreeMap<String, JavaClassSource>) -> Vec<LegacyEntityTransform> {
    let Some(source) = classes.values().find(|class| {
        class.source.contains("deviateCreature")
            && class.source.contains("getDeviant")
            && class.source.contains("superMutateCreature")
    }) else {
        return Vec::new();
    };
    let Some(body) = first_method_body(&source.source, &["getDeviant"]) else {
        return Vec::new();
    };
    let expression = Regex::new(
        r"instanceof\s+([A-Za-z_$][A-Za-z0-9_$.]*)[\s\S]{0,260}?\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*)\s*\("
    ).expect("deviant transform regex");
    let mut transforms = Vec::new();
    for capture in expression.captures_iter(&body) {
        let Some(from) = capture.get(1).map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str())) else { continue };
        let Some(to) = capture.get(2).map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str())) else { continue };
        if from == "Entity" || to == "Entity" || !from.starts_with("Entity") || !to.starts_with("Entity") {
            continue;
        }
        transforms.push(LegacyEntityTransform {
            source_entity_class: from.to_owned(),
            replacement_entity_class: to.to_owned(),
        });
    }
    transforms.sort_by(|a, b| a.source_entity_class.cmp(&b.source_entity_class));
    transforms.dedup_by(|a, b| {
        a.source_entity_class == b.source_entity_class
            && a.replacement_entity_class == b.replacement_entity_class
    });
    transforms
}

fn parse_linear_mutation_expression(expression: &str) -> Option<(f64, f64)> {
    let linear = Regex::new(
        r"(?is)^\s*(-?(?:\d+(?:\.\d+)?|\.\d+))[fFdD]?\s*([+-])\s*((?:\d+(?:\.\d+)?|\.\d+))?[fFdD]?\s*\*?\s*(?:\(\s*(?:double|int|float)\s*\)\s*)?(?:this\s*\.\s*)?getMutation\s*\(\s*\)\s*$"
    ).ok()?;
    let capture = linear.captures(expression.trim())?;
    let base = capture.get(1)?.as_str().parse::<f64>().ok()?;
    let scale = capture.get(3).and_then(|value| value.as_str().parse::<f64>().ok()).unwrap_or(1.0);
    let scale = if capture.get(2)?.as_str() == "-" { -scale } else { scale };
    (base.is_finite() && scale.is_finite()).then_some((base, scale))
}

#[derive(Debug, Clone)]
struct LegacyRangedProjectileFactory {
    class_name: String,
    explosion_power: Option<i32>,
    damage_divisor: Option<i32>,
    arguments: Vec<String>,
}

fn legacy_float_attack_factory(source: &str) -> Option<LegacyRangedProjectileFactory> {
    let constructor = Regex::new(
        r"(?is)\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*)\s*\("
    ).ok()?;
    for body in method_bodies(source, "createShootAI") {
        for capture in constructor.captures_iter(&body) {
            let class_name = capture.get(1)?.as_str().rsplit('.').next()?.to_owned();
            if class_name == "EntityAIFloatAttack" {
                continue;
            }
            let call = capture.get(0)?;
            let open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',')
                .into_iter().map(|argument| argument.trim().to_owned()).collect::<Vec<_>>();
            let numeric_tail = arguments.iter().skip(5).filter_map(|argument| {
                let value = argument.trim()
                    .trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'));
                value.parse::<f64>().ok()
                    .filter(|value| value.is_finite() && (0.0..=1024.0).contains(value))
                    .map(|value| value.round() as i32)
            }).collect::<Vec<_>>();
            let damage_divisor = (numeric_tail.len() >= 2)
                .then(|| numeric_tail[numeric_tail.len() - 2])
                .filter(|value| *value > 0);
            let explosion_power = numeric_tail.last().copied()
                .filter(|value| (0..=16).contains(value));
            return Some(LegacyRangedProjectileFactory {
                class_name, explosion_power, damage_divisor, arguments,
            });
        }
    }
    None
}

fn legacy_float_attack_sound_profile(source: &str) -> (Option<String>, Option<String>) {
    let constructor = Regex::new(
        r"(?is)\bnew\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?EntityAIFloatAttack\s*\("
    ).ok();
    let Some(constructor) = constructor else { return (None, None); };
    for body in method_bodies(source, "createShootAI") {
        let Some(call) = constructor.find(&body) else { continue; };
        let Some(open) = call.end().checked_sub(1) else { continue; };
        let Ok((arguments, _)) = crate::source::java::extract_balanced(&body, open, '(', ')') else { continue; };
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        let sound = |index: usize| -> Option<String> {
            let value = arguments.get(index)?.trim();
            (value.contains("SoundEvents.") || value.contains("SoundInit."))
                .then(|| value.to_owned())
        };
        // The six-argument overload is (mob, factory, delay, distance, pre-shot, shot).
        // The common four-argument overload is (mob, factory, shot, delay).
        return match arguments.len() {
            6.. => (sound(4), sound(5)),
            5 => (None, sound(4)),
            4 | 3 => (None, sound(2)),
            2 => (
                Some("SoundEvents.field_187559_bL".to_owned()),
                Some("SoundEvents.field_187557_bK".to_owned())
            ),
            _ => (None, None),
        };
    }
    (None, None)
}
fn legacy_float_attack_delay_default(source: &str) -> Option<f64> {
    let constructor = Regex::new(
        r"(?is)\bnew\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?EntityAIFloatAttack\s*\("
    ).ok()?;
    for body in method_bodies(source, "createShootAI") {
        let Some(call) = constructor.find(&body) else { continue };
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        let delay = match arguments.len() {
            0..=3 => "20",
            4 => arguments.get(3)?.trim(),
            _ => arguments.get(2)?.trim(),
        };
        let value = delay.trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
            .trim().parse::<f64>().ok()?;
        if value.is_finite() && (1.0..=1200.0).contains(&value) {
            return Some(value);
        }
    }
    None
}

fn supermutation_ai_behavior(
    entity_class: &str,
    source: &str,
) -> Option<LegacySupermutationAiBehavior> {
    let body = first_method_body(source, &["updateSupermutationAI"])?;
    let speed_setter = Regex::new(
        r"(?is)(?:field_111263_d|MOVEMENT_SPEED)[^;{}]*?(?:func_111128_a|setBaseValue)\s*\(\s*([^;]+?)\s*\)\s*;"
    ).ok()?;
    let movement_speed = speed_setter.captures(&body)
        .and_then(|capture| capture.get(1))
        .and_then(|expression| parse_linear_mutation_expression(expression.as_str()));
    let attack_delay = Regex::new(r"(?is)\bupdateDelay\s*\(\s*([^;]+?)\s*\)\s*;").ok()?
        .captures(&body)
        .and_then(|capture| capture.get(1))
        .and_then(|expression| parse_linear_mutation_expression(expression.as_str()));
    if movement_speed.is_none() && attack_delay.is_none() {
        return None;
    }
    let ranged_projectile_factory = legacy_float_attack_factory(source);
    let (ranged_before_shoot_sound, ranged_attack_sound) =
        legacy_float_attack_sound_profile(source);
    Some(LegacySupermutationAiBehavior {
        entity_class: entity_class.to_owned(),
        movement_speed_base: movement_speed.map(|value| value.0),
        movement_speed_per_mutation: movement_speed.map(|value| value.1),
        ranged_attack_delay_base: attack_delay.map(|value| value.0),
        ranged_attack_delay_per_mutation: attack_delay.map(|value| value.1),
        ranged_attack_delay_default: attack_delay.and_then(|_| legacy_float_attack_delay_default(source)),
        ranged_projectile_class: ranged_projectile_factory.as_ref().map(|factory| factory.class_name.clone()),
        ranged_projectile_explosion_power: ranged_projectile_factory.as_ref().and_then(|factory| factory.explosion_power),
        ranged_projectile_damage_divisor: ranged_projectile_factory.as_ref().and_then(|factory| factory.damage_divisor),
        ranged_projectile_factory_arguments: ranged_projectile_factory.map(|factory| factory.arguments).unwrap_or_default(),
        ranged_attack_sound,
        ranged_before_shoot_sound,
    })
}

fn parse_target_max_health_fraction(expression: &str) -> Option<(f64, f64)> {
    let fraction = Regex::new(
        r"(?is)\b(?:getMaxHealth|func_110138_aP)\s*\(\s*\)\s*\*\s*\((.*)\)\s*$"
    ).ok()?;
    let inner = fraction.captures(expression)?.get(1)?.as_str();
    parse_linear_mutation_expression(inner)
}

fn source_mutation_attack_behavior(entity_class: &str, source: &str) -> Option<LegacyMutationAttackBehavior> {
    let max_health_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let true_damage_call = Regex::new(r"(?is)\bdealTrueDamage\s*\(").ok()?;
    for name in ["func_70652_k", "attackEntityAsMob", "doHurtTarget", "hitEntity", "hit"] {
        for body in method_bodies(source, name) {
            let mut calls = max_health_call.find_iter(&body)
                .map(|matched| (matched.start(), matched.end(), false))
                .chain(true_damage_call.find_iter(&body)
                    .map(|matched| (matched.start(), matched.end(), true)))
                .collect::<Vec<_>>();
            calls.sort_by_key(|call| call.0);
            for (_, end, deals_true_damage) in calls {
                let open = end.checked_sub(1)?;
                let (arguments, _) = crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
                let arguments = crate::source::java::split_top_level(&arguments, ',');
                let expression = arguments.get(2)?.trim();
                let parsed = if deals_true_damage {
                    parse_target_max_health_fraction(expression)
                } else {
                    parse_linear_mutation_expression(expression).or_else(|| {
                        expression.trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
                            .trim().parse::<f64>().ok().map(|base| (base, 0.0))
                    })
                };
                let Some((base, per_mutation)) = parsed else { continue; };
                return Some(LegacyMutationAttackBehavior {
                    entity_class: entity_class.to_owned(),
                    divisor_base: base,
                    divisor_per_mutation: per_mutation,
                    deals_true_damage,
                });
            }
        }
    }
    None
}

fn compiled_numeric_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<f64> {
    match instruction.opcode {
        0x02..=0x08 => Some((instruction.opcode as i32 - 0x03) as f64),
        0x0b..=0x0d => Some((instruction.opcode as i32 - 0x0b) as f64),
        0x10 => instruction.operands.first().map(|value| *value as i8 as f64),
        0x11 => Some(i16::from_be_bytes([
            *instruction.operands.first()?, *instruction.operands.get(1)?
        ]) as f64),
        0x12 | 0x13 | 0x14 => {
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

fn compiled_integer_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<i32> {
    match instruction.opcode {
        0x02..=0x08 => Some(instruction.opcode as i32 - 0x03),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 => Some(i16::from_be_bytes([
            *instruction.operands.first()?, *instruction.operands.get(1)?
        ]) as i32),
        0x12 | 0x13 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
            };
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_mutation_attack_behavior(
    entity_class: &str,
    class: &ClassFile,
) -> Option<LegacyMutationAttackBehavior> {
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };

        let true_damage_index = instructions.iter().enumerate().find_map(|(index, instruction)| {
            if !matches!(instruction.opcode, 0xb6..=0xb9) { return None; }
            let reference = u16::from_be_bytes([
                *instruction.operands.first()?, *instruction.operands.get(1)?
            ]);
            class.member_reference(reference)
                .is_some_and(|(_, name, _)| name == "dealTrueDamage")
                .then_some(index)
        });
        if let Some(damage_index) = true_damage_index {
            let reads_max_health = instructions[..damage_index].iter().any(|instruction| {
                if !matches!(instruction.opcode, 0xb6..=0xb9) { return false; }
                let Some(bytes) = instruction.operands.get(0..2) else { return false; };
                class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
                    .is_some_and(|(_, name, _)| name == "getMaxHealth" || name == "func_110138_aP")
            });
            if reads_max_health {
                if let Some((base, per_mutation)) =
                    compiled_linear_mutation_expression(class, &instructions, damage_index)
                {
                    return Some(LegacyMutationAttackBehavior {
                        entity_class: entity_class.to_owned(),
                        divisor_base: base,
                        divisor_per_mutation: per_mutation,
                        deals_true_damage: true,
                    });
                }
            }
        }

        let mutation_index = instructions.iter().position(|instruction| {
            matches!(instruction.opcode, 0xb6..=0xb9)
                && u16::from_be_bytes([
                    *instruction.operands.first().unwrap_or(&0),
                    *instruction.operands.get(1).unwrap_or(&0)
                ])
                .checked_sub(0)
                .and_then(|index| class.member_reference(index))
                .is_some_and(|(_, name, _)| name == "getMutation")
        });
        let Some(mutation_index) = mutation_index else { continue; };
        let Some(damage_index) = instructions.iter().enumerate().skip(mutation_index + 1)
            .find_map(|(index, instruction)| {
                if !matches!(instruction.opcode, 0xb6..=0xb9) { return None; }
                let reference = u16::from_be_bytes([
                    *instruction.operands.first()?, *instruction.operands.get(1)?
                ]);
                class.member_reference(reference)
                    .is_some_and(|(_, name, _)| name == "dealMaxHealth")
                    .then_some(index)
            }) else { continue; };
        let Some(base) = instructions[..mutation_index].iter().rev().take(8)
            .find_map(|instruction| compiled_integer_constant(class, instruction)) else { continue; };
        let operator = instructions[mutation_index + 1..damage_index].iter()
            .find(|instruction| matches!(instruction.opcode, 0x60 | 0x64))
            .map(|instruction| instruction.opcode);
        let per_mutation = match operator {
            Some(0x64) => -1.0,
            Some(0x60) => 1.0,
            _ => continue,
        };
        return Some(LegacyMutationAttackBehavior {
            entity_class: entity_class.to_owned(),
            divisor_base: base as f64,
            divisor_per_mutation: per_mutation,
            deals_true_damage: false,
        });
    }
    None
}

fn simple_class_name(name: &str) -> &str {
    name.rsplit(['/', '.', '$']).next().unwrap_or(name)
}

fn compiled_class_is_a(
    class_name: &str,
    ancestor: &str,
    compiled: &HashMap<String, ClassFile>,
) -> bool {
    let mut cursor = simple_class_name(class_name).to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..32 {
        if !visited.insert(cursor.clone()) { return false; }
        let Some(class) = compiled.get(&cursor) else { return false; };
        let Some(parent) = class.super_name().map(simple_class_name) else { return false; };
        if parent == ancestor { return true; }
        cursor = parent.to_owned();
    }
    false
}

fn compiled_class_calls(class: &ClassFile, wanted: &str) -> bool {
    class.methods.iter().filter_map(|method| method.code.as_ref())
        .filter_map(|code| decode_instructions(&code.code).ok())
        .flatten()
        .any(|instruction| {
            matches!(instruction.opcode, 0xb6..=0xb9)
                && u16::from_be_bytes([
                    *instruction.operands.first().unwrap_or(&0),
                    *instruction.operands.get(1).unwrap_or(&0)
                ])
                .checked_sub(0)
                .and_then(|index| class.member_reference(index))
                .is_some_and(|(_, name, _)| name == wanted)
        })
}

fn compiled_linear_mutation_expression(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    call_index: usize,
) -> Option<(f64, f64)> {
    let mutation_index = instructions[..call_index].iter().rposition(|instruction| {
        matches!(instruction.opcode, 0xb6..=0xb9)
            && instruction.operands.get(0..2).and_then(|bytes| {
                class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
            }).is_some_and(|(_, name, _)| name == "getMutation")
    })?;

    let operator_index = (mutation_index + 1..call_index).rev().find(|index| {
        matches!(instructions[*index].opcode, 0x60 | 0x62 | 0x63 | 0x64 | 0x66 | 0x67)
    })?;
    let operator = instructions[operator_index].opcode;
    let multiplier_index = (mutation_index + 1..operator_index).rev().find(|index| {
        matches!(instructions[*index].opcode, 0x68 | 0x6a | 0x6b)
    });

    let base = if let Some(multiplier_index) = multiplier_index {
        let after_product = instructions[multiplier_index + 1..operator_index].iter().rev()
            .find_map(|instruction| compiled_numeric_constant(class, instruction));
        after_product.or_else(|| {
            let before_mutation = instructions[..mutation_index].iter()
                .rev().take(14)
                .filter_map(|instruction| compiled_numeric_constant(class, instruction))
                .collect::<Vec<_>>();
            (before_mutation.len() >= 2).then(|| before_mutation[1])
        })?
    } else {
        instructions[..mutation_index].iter().rev().take(14)
            .find_map(|instruction| compiled_numeric_constant(class, instruction))?
    };

    let magnitude = if let Some(multiplier_index) = multiplier_index {
        instructions[..multiplier_index].iter().rev().take(14)
            .find_map(|instruction| compiled_numeric_constant(class, instruction))?
    } else {
        1.0
    };
    let sign = if matches!(operator, 0x64 | 0x66 | 0x67) { -1.0 } else { 1.0 };
    (base.is_finite() && magnitude.is_finite()).then_some((base, sign * magnitude))
}

fn compiled_string_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<String> {
    let index = match instruction.opcode {
        0x12 => *instruction.operands.first()? as u16,
        0x13 => u16::from_be_bytes([
            *instruction.operands.first()?, *instruction.operands.get(1)?
        ]),
        _ => return None,
    };
    class.string_constant(index).map(str::to_owned)
}

fn compiled_sound_field_names(compiled: &HashMap<String, ClassFile>) -> HashMap<String, String> {
    let mut names = HashMap::new();
    for class in compiled.values() {
        for method in class.methods.iter().filter(|method| method.name == "<clinit>") {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            for (index, instruction) in instructions.iter().enumerate() {
                if instruction.opcode != 0xb3 { continue; }
                let Some(bytes) = instruction.operands.get(0..2) else { continue; };
                let Some((owner, field, descriptor)) =
                    class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
                else { continue; };
                if !descriptor.contains("SoundEvent") { continue; }
                let Some(sound_name) = instructions[..index].iter().rev().take(16)
                    .find_map(|candidate| compiled_string_constant(class, candidate))
                else { continue; };
                if sound_name.trim().is_empty() || sound_name.len() > 160 { continue; }
                names.insert(format!("{}.{}", simple_class_name(&owner), field), sound_name);
            }
        }
    }
    names
}

fn source_sound_field_names(classes: &BTreeMap<String, JavaClassSource>) -> HashMap<String, String> {
    let pattern = Regex::new(
        r#"(?is)\b(?:SoundEvent|var)\s+([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(?:registerCustomSound|registerSound)\s*\(\s*"([^"]+)"\s*\)"#
    ).unwrap();
    let mut names = HashMap::new();
    for class in classes.values() {
        for capture in pattern.captures_iter(&class.source) {
            if let (Some(field), Some(sound)) = (capture.get(1), capture.get(2)) {
                names.insert(format!("SoundInit.{}", field.as_str()), sound.as_str().to_owned());
            }
        }
    }
    names
}

fn normalize_recovered_sound(
    value: Option<String>,
    custom_sound_names: &HashMap<String, String>,
) -> Option<String> {
    let value = value?;
    let field = value.trim().trim_start_matches('@');
    if let Some(name) = custom_sound_names.get(field) {
        return Some(name.clone());
    }
    if field.starts_with("SoundInit.") {
        return None;
    }
    Some(value)
}

fn descriptor_parameter_count(descriptor: &str) -> Option<usize> {
    let bytes = descriptor.as_bytes();
    if bytes.first() != Some(&b'(') { return None; }
    let mut index = 1;
    let mut count = 0;
    while index < bytes.len() && bytes[index] != b')' {
        while bytes.get(index) == Some(&b'[') { index += 1; }
        match *bytes.get(index)? {
            b'L' => {
                index = bytes[index..].iter().position(|byte| *byte == b';')? + index + 1;
            }
            b'B' | b'C' | b'D' | b'F' | b'I' | b'J' | b'S' | b'Z' => index += 1,
            _ => return None,
        }
        count += 1;
    }
    (bytes.get(index) == Some(&b')')).then_some(count)
}

fn compiled_float_attack_sounds(
    class: &ClassFile,
    custom_sound_names: &HashMap<String, String>,
) -> (Option<String>, Option<String>) {
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            if instruction.opcode != 0xb7 { continue; }
            let Some(bytes) = instruction.operands.get(0..2) else { continue; };
            let Some((owner, name, descriptor)) =
                class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
            else { continue; };
            if simple_class_name(&owner) != "EntityAIFloatAttack" || name != "<init>" {
                continue;
            }
            let count = descriptor_parameter_count(&descriptor).unwrap_or(0);
            let mut fields = instructions[..index].iter().rev().take(24).filter_map(|candidate| {
                if candidate.opcode != 0xb2 { return None; }
                let bytes = candidate.operands.get(0..2)?;
                let (owner, field, descriptor) =
                    class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))?;
                descriptor.contains("SoundEvent").then_some(format!("{}.{}", simple_class_name(&owner), field))
            }).collect::<Vec<_>>();
            fields.reverse();
            let sound = |field: Option<&String>| -> Option<String> {
                let field = field?;
                if field.starts_with("SoundEvents.") {
                    Some(field.clone())
                } else {
                    custom_sound_names.get(field).cloned()
                }
            };
            return match count {
                6.. => (
                    sound(fields.get(fields.len().saturating_sub(2))),
                    sound(fields.last()),
                ),
                5 => (None, sound(fields.last())),
                4 | 3 => (None, sound(fields.last())),
                2 => (
                    Some("SoundEvents.field_187559_bL".to_owned()),
                    Some("SoundEvents.field_187557_bK".to_owned()),
                ),
                _ => (None, None),
            };
        }
    }
    (None, None)
}

fn compiled_float_attack_delay_default(class: &ClassFile) -> Option<f64> {
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            if instruction.opcode != 0xb7 { continue; }
            let Some(bytes) = instruction.operands.get(0..2) else { continue; };
            let Some((owner, name, descriptor)) =
                class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
            else { continue; };
            if simple_class_name(&owner) != "EntityAIFloatAttack" || name != "<init>" {
                continue;
            }
            let Some(parameter_count) = descriptor_parameter_count(&descriptor) else { continue; };
            let delay = match parameter_count {
                0..=3 => Some(20.0),
                4 => instructions[..index].iter().rev().take(24)
                    .find_map(|candidate| compiled_numeric_constant(class, candidate)),
                _ => {
                    let mut constants = instructions[..index].iter().rev().take(24)
                        .filter_map(|candidate| compiled_numeric_constant(class, candidate))
                        .collect::<Vec<_>>();
                    constants.reverse();
                    constants.get(constants.len().checked_sub(2)?).copied()
                }
            };
            if let Some(delay) = delay.filter(|value| value.is_finite() && (1.0..=1200.0).contains(value)) {
                return Some(delay);
            }
        }
    }
    None
}

fn compiled_supermutation_ai_behavior(
    entity_class: &str,
    class: &ClassFile,
    compiled: &HashMap<String, ClassFile>,
    custom_sound_names: &HashMap<String, String>,
) -> Option<LegacySupermutationAiBehavior> {
    let mut lineage = Vec::<&ClassFile>::new();
    let mut current = class;
    for _ in 0..16 {
        lineage.push(current);
        let Some(parent) = current.super_name().map(simple_class_name) else { break; };
        let Some(parent_class) = compiled.get(parent) else { break; };
        current = parent_class;
    }
    let (update_class, method) = lineage.iter().find_map(|candidate| {
        candidate.methods.iter().find(|method| method.name == "updateSupermutationAI")
            .map(|method| (*candidate, method))
    })?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let mut movement_speed = None;
    let mut attack_delay = None;
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xb6..=0xb9) { continue; }
        let Some(reference) = instruction.operands.get(0..2) else { continue; };
        let reference = u16::from_be_bytes([reference[0], reference[1]]);
        let Some((_, name, _)) = update_class.member_reference(reference) else { continue; };
        if name != "setBaseValue" && name != "func_111128_a" && name != "updateDelay" { continue; }
        let Some(expression) = compiled_linear_mutation_expression(update_class, &instructions, index) else { continue; };
        if name == "updateDelay" {
            attack_delay = Some(expression);
        } else {
            movement_speed = Some(expression);
        }
    }
    if movement_speed.is_none() && attack_delay.is_none() { return None; }
    let (ranged_before_shoot_sound, ranged_attack_sound) = lineage.iter()
        .find_map(|candidate| {
            let sounds = compiled_float_attack_sounds(candidate, custom_sound_names);
            (sounds.0.is_some() || sounds.1.is_some()).then_some(sounds)
        }).unwrap_or((None, None));
    Some(LegacySupermutationAiBehavior {
        entity_class: entity_class.to_owned(),
        movement_speed_base: movement_speed.map(|value| value.0),
        movement_speed_per_mutation: movement_speed.map(|value| value.1),
        ranged_attack_delay_base: attack_delay.map(|value| value.0),
        ranged_attack_delay_per_mutation: attack_delay.map(|value| value.1),
        ranged_attack_delay_default: lineage.iter()
            .find_map(|candidate| compiled_float_attack_delay_default(candidate)),
        ranged_projectile_class: None,
        ranged_projectile_explosion_power: None,
        ranged_projectile_damage_divisor: None,
        ranged_projectile_factory_arguments: Vec::new(),
        ranged_attack_sound,
        ranged_before_shoot_sound,
    })
}

fn entity_metadata_map(entities: &[EntityMetadata]) -> BTreeMap<String, EntityMetadata> {
    entities.iter().map(|entity| (entity.class_name.clone(), entity.clone())).collect()
}

fn scan_analyzer(
    item: &EquipmentSource,
    source: &str,
    fields: &RegistryFields,
) -> Option<LegacyMobAnalyzerAction> {
    let body = first_method_body(source, &[
        "func_77659_a", "onItemRightClick", "use", "useItem",
    ])?;
    if !body.contains("ItemStack") || !(body.contains("getEntities") || body.contains("func_72872_a")) {
        return None;
    }
    let charged_field = Regex::new(
        r"new\s+ItemStack\s*\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ).expect("analyzer output item regex")
        .captures(&body)?
        .get(1)?.as_str().to_owned();
    let charged_item = registry_id(fields, &charged_field)?;

    let radius = Regex::new(
        r"(?:func_72314_b\s*\(\s*\(double\)|inflate\s*\()\s*([0-9]+(?:\.[0-9]+)?)"
    ).expect("analyzer radius regex")
        .captures(&body)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .unwrap_or(8.0)
        .clamp(1.0, 64.0);

    let entity_test = Regex::new(r"\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$]*)")
        .expect("analyzer entity requirement regex");
    let mut required = BTreeSet::new();
    for capture in entity_test.captures_iter(&body) {
        let class_name = capture.get(1)?.as_str();
        if class_name.starts_with("Entity")
            && !matches!(class_name, "Entity" | "EntityLiving" | "EntityLivingBase" | "EntityDeviantMob")
        {
            required.insert(class_name.to_owned());
        }
    }
    if required.is_empty() {
        return None;
    }

    let entity_constructor = Regex::new(r"\bnew\s+(Entity[A-Za-z0-9_$]+)\s*\(")
        .expect("analyzer spawned entity regex");
    let mut spawned = entity_constructor.captures_iter(&body)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    spawned.sort();
    spawned.dedup();

    let position_var = Regex::new(r"(?:func_70107_b\s*\(\s*(?:\(double\)\s*)?[A-Za-z_$][A-Za-z0-9_$]*\.field_70165_t|setPos\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.getX\s*\()")
        .expect("analyzer replacement position regex");
    let replaces_each = position_var.is_match(&body);
    let replace_each_entity = replaces_each.then(|| spawned.first().cloned()).flatten();
    let spawn_entity = if replaces_each { None } else { spawned.first().cloned() };
    let spawn_y_offset = if Regex::new(r"field_70163_u\s*\+\s*\(double\)\s*([0-9]+(?:\.[0-9]+)?)")
        .expect("legacy analyzer y offset regex")
        .captures(&body)
        .and_then(|capture| capture.get(1))
        .is_some()
    {
        Regex::new(r"field_70163_u\s*\+\s*\(double\)\s*([0-9]+(?:\.[0-9]+)?)")
            .expect("legacy analyzer y offset regex")
            .captures(&body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .unwrap_or(0.0)
    } else {
        0.0
    };

    Some(LegacyMobAnalyzerAction {
        registry_name: item.registry_name.clone(),
        item_class: item.class_name.clone(),
        source_path: item.source_path.clone(),
        charged_item,
        scan_radius: radius,
        required_entity_classes: required.into_iter().collect(),
        requires_max_mutation: body.contains("atMaxMutation"),
        consumes_required_entities: body.contains("func_70106_y") || body.contains(".discard()"),
        replace_each_required_entity_with: replace_each_entity,
        spawn_entity,
        spawn_y_offset,
    })
}


fn first_resolved_registry_field(
    source: &str,
    expression: &Regex,
    fields: &RegistryFields,
) -> Option<String> {
    let mut resolved = BTreeSet::new();
    for capture in expression.captures_iter(source) {
        let Some(field) = capture.get(1).map(|value| value.as_str()) else { continue };
        if let Some(registry) = registry_id(fields, field) {
            resolved.insert(registry);
        }
    }
    (resolved.len() == 1).then(|| resolved.into_iter().next()).flatten()
}

fn scan_specific_block_interaction(
    block: &BlockSource,
    source: &str,
    fields: &RegistryFields,
) -> Option<LegacySpecificBlockInteraction> {
    let body = first_method_body(source, &[
        "func_180639_a", "onBlockActivated", "use",
    ])?;

    // These handlers depend on non-local puzzle/arena state. A simple item
    // trigger must not be emitted in place of those conditions.
    let requires_custom_world_predicate = [
        "func_180495_p", "getBlockState", "getCorePositions",
        "getArenaAABB", "func_72872_a", "getEntitiesOfClass",
    ].iter().any(|marker| body.contains(marker));
    let required_item_expr = Regex::new(
        r"(?:(?:func_77973_b|getItem)\s*\(\s*\)\s*(?:\.\s*equals\s*\(\s*|==\s*)|==\s*)ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ).expect("block required item regex");
    let required_item = first_resolved_registry_field(&body, &required_item_expr, fields);

    let output_expr = Regex::new(
        r"new\s+ItemStack\s*\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)\s*(?:,\s*(\d+)\s*)?"
    ).expect("block reward item regex");
    let output_items = output_expr.captures_iter(&body)
        .filter_map(|capture| {
            let field = capture.get(1)?.as_str();
            let item = registry_id(fields, field)?;
            let count = capture.get(2)
                .and_then(|value| value.as_str().parse::<u32>().ok())
                .filter(|value| (1..=127).contains(value))
                .unwrap_or(1);
            Some(LegacyBlockInteractionReward { item, count })
        })
        .collect::<Vec<_>>();
    let output_item = output_items.first().map(|reward| reward.item.clone());
    let output_count = output_items.first().map(|reward| reward.count).unwrap_or(1);

    let replacement_expr = Regex::new(
        r"(?:func_175656_a|setBlockState|setBlock)\s*\([^;]{0,700}?BlockInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ).expect("block replacement regex");
    let replacement_block = first_resolved_registry_field(&body, &replacement_expr, fields);
    let removes_block = body.contains("func_175698_g(")
        || body.contains("removeBlock(")
        || body.contains("setBlockToAir(");
    let consumes_item = body.contains("func_190918_g(")
        || body.contains(".shrink(")
        || body.contains("shrinkStack(");

    if requires_custom_world_predicate {
        if required_item.is_some() || !output_items.is_empty() || replacement_block.is_some() || removes_block {
            return None;
        }
    }
    if output_items.is_empty() && replacement_block.is_none() && !removes_block {
        return None;
    }

    Some(LegacySpecificBlockInteraction {
        registry_name: block.registry_name.clone(),
        block_class: block.class_name.clone(),
        source_path: block.source_path.clone(),
        required_item,
        output_item,
        output_count,
        output_items,
        replacement_block,
        removes_block,
        consumes_item,
        requires_not_sneaking: body.contains("!playerIn.func_70093_af()") || body.contains("!player.isCrouching()"),
    })
}

/// Recover simple block item interactions such as collectible blocks and
/// item-driven block replacements; skip handlers gated by puzzle/world scans.
pub fn scan_legacy_specific_block_interactions(
    blocks: &[BlockSource],
    source_fields: &RegistryFields,
) -> (Vec<LegacySpecificBlockInteraction>, Vec<String>) {
    let mut interactions = Vec::new();
    let mut warnings = Vec::new();
    for block in blocks {
        let source = crate::source::java::strip_java_comments(&block.source_text);
        let interaction_method_present = [
            "func_180639_a", "onBlockActivated", "use",
        ].iter().any(|method| !method_bodies(&source, method).is_empty());
        if !interaction_method_present {
            continue;
        }
        if let Some(interaction) = scan_specific_block_interaction(block, &source, source_fields) {
            interactions.push(interaction);
        } else if source.contains("func_175656_a")
            || source.contains("setBlockState")
            || source.contains("new ItemStack")
            || source.contains("func_175698_g")
        {
            warnings.push(format!(
                "{} has item/block interaction logic with a custom world-state condition that was retained for analysis instead of being reduced to an unconditional trigger.",
                block.registry_name
            ));
        }
    }
    interactions.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));
    interactions.dedup_by(|a, b| a.registry_name == b.registry_name);
    warnings.sort();
    warnings.dedup();
    (interactions, warnings)
}


fn legacy_harvest_default_denominator() -> u32 { 1 }
fn legacy_harvest_default_numerator() -> u32 { 1 }
fn legacy_harvest_default_count() -> u32 { 1 }

fn legacy_harvest_output_count(source: &str) -> Option<(u32, u32)> {
    let methods = [
        "getHarvestCount", "getHarvestAmount", "getHarvestQuantity",
        "quantityDropped", "quantityDroppedWithBonus", "func_149745_a",
    ];
    let constant = Regex::new(r"(?is)^\s*return\s+(\d+)\s*;\s*$").unwrap();
    let range = Regex::new(
        r"(?is)^\s*return\s*(\d+)\s*\+\s*[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*(?:nextInt|func_76136_a)\s*\(\s*(\d+)\s*\)\s*;\s*$"
    ).unwrap();
    let reverse_range = Regex::new(
        r"(?is)^\s*return\s*[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*(?:nextInt|func_76136_a)\s*\(\s*(\d+)\s*\)\s*\+\s*(\d+)\s*;\s*$"
    ).unwrap();
    for method in methods {
        let Some(body) = first_method_body(source, &[method]) else { continue; };
        if let Some(value) = constant.captures(&body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| (1..=127).contains(value))
        {
            return Some((value, value));
        }
        if let Some(capture) = range.captures(&body) {
            let min = capture.get(1).and_then(|value| value.as_str().parse::<u32>().ok());
            let span = capture.get(2).and_then(|value| value.as_str().parse::<u32>().ok());
            if let (Some(min), Some(span)) = (min, span) {
                let max = min.saturating_add(span.saturating_sub(1));
                if (1..=127).contains(&min) && max <= 127 && max >= min {
                    return Some((min, max));
                }
            }
        }
        if let Some(capture) = reverse_range.captures(&body) {
            let span = capture.get(1).and_then(|value| value.as_str().parse::<u32>().ok());
            let min = capture.get(2).and_then(|value| value.as_str().parse::<u32>().ok());
            if let (Some(span), Some(min)) = (span, min) {
                let max = min.saturating_add(span.saturating_sub(1));
                if (1..=127).contains(&min) && max <= 127 && max >= min {
                    return Some((min, max));
                }
            }
        }
    }
    None
}

/// Recover the ISpecialHarvest contract used by tool-gated legacy blocks.
/// Only unconditional harvest predicates and empty/simple replacement hooks are
/// emitted as executable behavior; metadata predicates and opaque side effects
/// remain visible in the report rather than being silently widened.
pub fn scan_legacy_special_harvests(
    blocks: &[BlockSource],
    source_fields: &RegistryFields,
) -> (Vec<LegacySpecialHarvest>, Vec<String>) {
    let implements_contract = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bISpecialHarvest\b"
    ).unwrap();
    let returns_field = |source: &str, method: &str, registry: &str| -> Option<String> {
        let body = first_method_body(source, &[method])?;
        let pattern = Regex::new(&format!(
            r"(?is)\breturn\s+{}\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*;",
            regex::escape(registry)
        )).ok()?;
        let field = pattern.captures(&body)?.get(1)?.as_str();
        registry_id(source_fields, field)
    };
    let metadata_pattern = Regex::new(
        r"(?is)(?:func_176201_c|getMetaFromState)\s*\((?:[^()]|\([^()]*\))*\)\s*==\s*(\d+)"
    ).unwrap();
    let replacement_call = Regex::new(
        r"(?is)(?:world|worldIn)\s*\.\s*(?:func_175656_a|setBlockState)\s*\(\s*pos\s*,\s*BlockInit\s*\.\s*([A-Za-z_][A-Za-z0-9_]*)(?:\s*\.\s*(?:func_176223_P|defaultBlockState)\s*\(\s*\))?\s*\)\s*;"
    ).unwrap();
    let random_chance = Regex::new(
        r"(?is)(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*(?:nextInt|func_76136_a)\s*\(\s*(\d+)\s*\)\s*(==|<)\s*(\d+)"
    ).unwrap();
    let random_float_chance = Regex::new(
        r"(?is)(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*(?:nextFloat|nextDouble)\s*\(\s*\)\s*<\s*((?:0?\.\d+|1(?:\.0+)?))[fFdD]?"
    ).unwrap();
    let empty_if = Regex::new(r"(?is)\bif\s*\(\s*\)\s*\{\s*\}").unwrap();
    let mut results = Vec::new();
    let mut warnings = Vec::new();
    for block in blocks {
        let source = crate::source::java::strip_java_comments(&block.source_text);
        if !implements_contract.is_match(&source) { continue; }

        let required_item = returns_field(&source, "getToolNeeded", "ItemInit");
        let output_item = returns_field(&source, "getHarvestResult", "ItemInit");
        let harvest_body = first_method_body(&source, &["isHarvestable"]).unwrap_or_default();
        let required_item_offhand = harvest_body.contains("getHeldItemOffhand")
            || harvest_body.contains("getOffhandItem")
            || harvest_body.contains("func_184592_cb");
        let harvest_count_methods = [
            "getHarvestCount", "getHarvestAmount", "getHarvestQuantity",
            "quantityDropped", "quantityDroppedWithBonus", "func_149745_a",
        ];
        let has_harvest_count_method = harvest_count_methods.iter()
            .any(|method| !method_bodies(&source, method).is_empty());
        let recovered_output_count = legacy_harvest_output_count(&source);
        let output_count_supported = !has_harvest_count_method || recovered_output_count.is_some();
        let (output_min_count, output_max_count) = recovered_output_count.unwrap_or((1, 1));
        let always_harvestable = Regex::new(r"(?is)^\s*return\s+true\s*;\s*$")
            .unwrap().is_match(&harvest_body);
        let required_metadata = metadata_pattern.captures(&harvest_body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<i32>().ok());

        let success_body = first_method_body(&source, &["worldHarvestEffect"]).unwrap_or_default();
        let failure_body = first_method_body(&source, &["failedHarvest"]).unwrap_or_default();
        let mut replacement_block = None;
        let mut replacement_chance_denominator = 1;
        let mut replacement_chance_numerator = 1;
        let mut success_effect_supported = success_body.trim().is_empty();
        if let Some(capture) = replacement_call.captures(&success_body) {
            if let Some(field) = capture.get(1) {
                let mut remaining = replacement_call.replace(&success_body, "").to_string();
                if remaining.trim().is_empty() {
                    replacement_block = registry_id(source_fields, field.as_str());
                    success_effect_supported = replacement_block.is_some();
                } else if let Some(chance) = random_chance.captures(&remaining) {
                    replacement_chance_denominator = chance.get(1)
                        .and_then(|value| value.as_str().parse::<u32>().ok())
                        .filter(|value| (1..=1_000_000).contains(value)).unwrap_or(0);
                    let comparator = chance.get(2).map(|value| value.as_str()).unwrap_or("");
                    let threshold = chance.get(3)
                        .and_then(|value| value.as_str().parse::<u32>().ok()).unwrap_or(0);
                    replacement_chance_numerator = match (comparator, threshold) {
                        ("==", 0) => 1,
                        ("<", value) if value <= replacement_chance_denominator => value,
                        _ => 0,
                    };
                    remaining = random_chance.replace(&remaining, "").to_string();
                    remaining = empty_if.replace_all(&remaining, "").to_string();
                    if remaining.trim().is_empty() && replacement_chance_denominator > 0
                        && replacement_chance_numerator > 0 {
                        replacement_block = registry_id(source_fields, field.as_str());
                        success_effect_supported = replacement_block.is_some();
                    }
                } else if let Some(chance) = random_float_chance.captures(&remaining) {
                    let probability = chance.get(1)
                        .and_then(|value| value.as_str().parse::<f64>().ok())
                        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1.0);
                    if let Some(probability) = probability {
                        replacement_chance_denominator = 10_000;
                        replacement_chance_numerator = (probability * 10_000.0).round() as u32;
                        remaining = random_float_chance.replace(&remaining, "").to_string();
                        remaining = empty_if.replace_all(&remaining, "").to_string();
                        if remaining.trim().is_empty() && replacement_chance_numerator > 0 {
                            replacement_block = registry_id(source_fields, field.as_str());
                            success_effect_supported = replacement_block.is_some();
                        }
                    }
                }
            }
        }
        let boolean_state_metadata = block.superclass.rsplit('.').next()
            .is_some_and(|name| name == "BlockBasicBoolState");
        let (required_state_property, required_state_value) =
            if boolean_state_metadata {
                match required_metadata {
                    Some(0) => (Some("active".to_owned()), Some(false)),
                    Some(1) => (Some("active".to_owned()), Some(true)),
                    _ => (None, None),
                }
            } else { (None, None) };
        let harvest_predicate_supported = always_harvestable || required_state_property.is_some();
        let failure_effect_supported = failure_body.trim().is_empty();
        let runtime_supported = required_item.is_some()
            && output_item.is_some()
            && harvest_predicate_supported
            && output_count_supported
            && success_effect_supported
            && failure_effect_supported;

        if !runtime_supported {
            let mut gaps = Vec::new();
            if required_item.is_none() { gaps.push("required tool"); }
            if output_item.is_none() { gaps.push("harvest result"); }
            if !output_count_supported { gaps.push("unsupported harvest-result quantity"); }
            if !harvest_predicate_supported {
                gaps.push(if required_metadata.is_some() { "unsupported metadata-gated harvest predicate" } else { "harvest predicate" });
            }
            if !success_effect_supported { gaps.push("successful-harvest callback"); }
            if !failure_effect_supported { gaps.push("failed-harvest callback"); }
            warnings.push(format!(
                "{} implements ISpecialHarvest, but {} could not yet be translated into the native harvest event.",
                block.registry_name, gaps.join(", ")
            ));
        }
        results.push(LegacySpecialHarvest {
            registry_name: block.registry_name.clone(),
            block_class: block.class_name.clone(),
            source_path: block.source_path.clone(),
            required_item,
            required_item_offhand,
            output_item,
            output_min_count,
            output_max_count,
            replacement_block,
            always_harvestable,
            required_metadata,
            required_state_property,
            required_state_value,
            replacement_chance_denominator,
            replacement_chance_numerator,
            runtime_supported,
        });
    }
    results.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));
    results.dedup_by(|a, b| a.registry_name == b.registry_name);
    warnings.sort();
    warnings.dedup();
    (results, warnings)
}

/// Recover deviator rods, multi-mob analyzers, and input/output trades on
/// mutation-capable entities from the Java source tree.
pub fn scan_legacy_mob_interactions(
    roots: &[PathBuf],
    equipment: &[EquipmentSource],
    source_fields: &RegistryFields,
    entities: &[EntityMetadata],
) -> LegacyMobInteractionReport {
    scan_legacy_mob_interactions_with_compiled(roots, equipment, source_fields, entities, &BTreeMap::new())
}


fn compiled_implements_interface(
    class_name: &str,
    interface_name: &str,
    compiled: &HashMap<String, ClassFile>,
) -> bool {
    let simple = simple_class_name(class_name);
    let Some(class) = compiled.get(simple) else { return false; };
    if class.interfaces.iter().filter_map(|index| class.class_name(*index))
        .any(|name| simple_class_name(name) == interface_name)
    {
        return true;
    }
    class.super_name().is_some_and(|parent| {
        compiled_implements_interface(parent, interface_name, compiled)
    })
}

fn compiled_boolean_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<bool> {
    match instruction.opcode {
        0x03 => Some(false),
        0x04 => Some(true),
        0x10 => instruction.operands.first().map(|value| *value as i8 != 0),
        0x11 if instruction.operands.len() >= 2 => Some(
            i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) != 0
        ),
        0x12 | 0x13 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
            };
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value != 0),
                _ => None,
            }
        }
        _ => None,
    }
}

struct JavaCombatScalarExpressionParser<'a> {
    chars: Vec<char>,
    position: usize,
    variable: Option<&'a str>,
}

impl<'a> JavaCombatScalarExpressionParser<'a> {
    fn new(expression: &str, variable: Option<&'a str>) -> Self {
        Self { chars: expression.chars().collect(), position: 0, variable }
    }

    fn skip_whitespace(&mut self) {
        while self.chars.get(self.position).is_some_and(|character| character.is_whitespace()) {
            self.position += 1;
        }
    }

    fn parse_expression(&mut self) -> Option<(f64, f64)> {
        let mut value = self.parse_term()?;
        loop {
            self.skip_whitespace();
            let Some(operator) = self.chars.get(self.position).copied() else { break; };
            if operator != '+' && operator != '-' { break; }
            self.position += 1;
            let right = self.parse_term()?;
            if operator == '+' {
                value.0 += right.0;
                value.1 += right.1;
            } else {
                value.0 -= right.0;
                value.1 -= right.1;
            }
        }
        Some(value)
    }

    fn parse_term(&mut self) -> Option<(f64, f64)> {
        let mut value = self.parse_unary()?;
        loop {
            self.skip_whitespace();
            let Some(operator) = self.chars.get(self.position).copied() else { break; };
            if operator != '*' && operator != '/' { break; }
            self.position += 1;
            let right = self.parse_unary()?;
            if operator == '*' {
                if value.0.abs() > f64::EPSILON && right.0.abs() > f64::EPSILON {
                    return None;
                }
                value = (
                    value.0 * right.1 + right.0 * value.1,
                    value.1 * right.1,
                );
            } else {
                if right.0.abs() > f64::EPSILON || right.1.abs() <= f64::EPSILON {
                    return None;
                }
                value = (value.0 / right.1, value.1 / right.1);
            }
        }
        Some(value)
    }

    fn parse_unary(&mut self) -> Option<(f64, f64)> {
        self.skip_whitespace();
        match self.chars.get(self.position).copied() {
            Some('+') => {
                self.position += 1;
                self.parse_unary()
            }
            Some('-') => {
                self.position += 1;
                let value = self.parse_unary()?;
                Some((-value.0, -value.1))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Option<(f64, f64)> {
        self.skip_whitespace();
        match self.chars.get(self.position).copied()? {
            '(' => {
                self.position += 1;
                let value = self.parse_expression()?;
                self.skip_whitespace();
                if self.chars.get(self.position) != Some(&')') { return None; }
                self.position += 1;
                Some(value)
            }
            character if character.is_ascii_alphabetic() || character == '_' || character == '
    let method = class.methods.iter().find(|method| method.name == "canBeDamaged")?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let owner_field_loaded = instructions.iter().enumerate().any(|(index, instruction)| {
        instruction.opcode == 0xb4 && instruction.operands.get(0..2).is_some_and(|bytes| {
            class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
                .is_some_and(|(_, field, _)| field == "owner")
        }) && instructions.iter().skip(index + 1).take(6).any(|candidate| {
            matches!(candidate.opcode, 0xa5 | 0xa6)
        })
    });
    if !owner_field_loaded { return None; }
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xa5 | 0xa6) || instruction.operands.len() < 2 {
            continue;
        }
        let branch = i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i32;
        let target = (instruction.offset as i32).checked_add(branch)?;
        let equality_offset = if instruction.opcode == 0xa5 {
            target
        } else {
            (instruction.offset + 3) as i32
        };
        let start = instructions.iter().position(|candidate| candidate.offset as i32 == equality_offset)?;
        for return_index in start..instructions.len().min(start + 10) {
            if instructions[return_index].opcode == 0xac {
                if return_index == 0 { return None; }
                return compiled_boolean_constant(class, &instructions[return_index - 1]);
            }
            if matches!(instructions[return_index].opcode, 0xa7 | 0xaa | 0xab) { break; }
        }
        if index + 1 >= instructions.len() { break; }
    }
    None
}

fn compiled_combat_numeric_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<f32> {
    match instruction.opcode {
        0x02..=0x08 => Some((instruction.opcode as i32 - 0x03) as f32),
        0x09 => Some(0.0),
        0x0a => Some(1.0),
        0x0b => Some(0.0),
        0x0c => Some(1.0),
        0x0d => Some(2.0),
        0x0e => Some(0.0),
        0x0f => Some(1.0),
        0x10 => Some(*instruction.operands.first()? as i8 as f32),
        0x11 if instruction.operands.len() >= 2 =>
            Some(i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as f32),
        0x12 => match class.constant(*instruction.operands.first()? as u16)? {
            ConstantValue::Float(value) => Some(value),
            ConstantValue::Double(value) => Some(value as f32),
            ConstantValue::Integer(value) => Some(value as f32),
            _ => None,
        },
        0x13 if instruction.operands.len() >= 2 => match class.constant(
            u16::from_be_bytes([instruction.operands[0], instruction.operands[1]])
        )? {
            ConstantValue::Float(value) => Some(value),
            ConstantValue::Double(value) => Some(value as f32),
            ConstantValue::Integer(value) => Some(value as f32),
            _ => None,
        },
        _ => None,
    }
}

fn compiled_constant_expression(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
) -> Option<f32> {
    let mut stack = Vec::<f64>::new();
    for instruction in instructions {
        if let Some(value) = compiled_combat_numeric_constant(class, instruction) {
            stack.push(value as f64);
            continue;
        }
        match instruction.opcode {
            // Unary integer, float, and double negation.
            0x74..=0x77 => {
                let value = stack.last_mut()?;
                *value = -*value;
            }
            // Integer/long/float/double arithmetic. Long values are represented
            // as f64 here because these combat callbacks return scalar values.
            0x60..=0x63 | 0x64..=0x67 | 0x68..=0x6b | 0x6c..=0x6f
            | 0x70..=0x73 => {
                let right = stack.pop()?;
                let left = stack.pop()?;
                let value = match instruction.opcode {
                    0x60..=0x63 => left + right,
                    0x64..=0x67 => left - right,
                    0x68..=0x6b => left * right,
                    0x6c..=0x6f if right.abs() > f64::EPSILON => left / right,
                    0x70..=0x73 if right.abs() > f64::EPSILON => left % right,
                    _ => return None,
                };
                if !value.is_finite() { return None; }
                stack.push(value);
            }
            // Numeric primitive conversions do not change the recovered scalar.
            0x85..=0x90 => {}
            _ => return None,
        }
    }
    if stack.len() != 1 { return None; }
    let value = stack[0];
    (value.is_finite() && value.abs() <= f32::MAX as f64).then_some(value as f32)
}

fn compiled_constant_suffix(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    end: usize,
) -> Option<f32> {
    let earliest = end.saturating_sub(10);
    for start in (earliest..end).rev() {
        if let Some(value) = compiled_constant_expression(class, &instructions[start..end]) {
            return Some(value);
        }
    }
    None
}

fn compiled_scalar_return(class: &ClassFile, method_name: &str) -> Option<f32> {
    let method = class.methods.iter().find(|method| method.name == method_name)?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xae | 0xaf) { continue; }
        if let Some(value) = compiled_constant_suffix(class, &instructions, index) {
            return Some(value);
        }
    }
    None
}


fn compiled_hit_effect_multiplier(class: &ClassFile) -> Option<f32> {
    let method = class.methods.iter().find(|method| method.name == "hitEffect")?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0x6a | 0x6b | 0x6e | 0x6f) {
            continue;
        }

        // Only accept a multiplication/division where one operand is the
        // incoming damage parameter and the other is a constant-only expression.
        // Searching a short suffix allows javac's FCONST/FDIV/FLOAD/FMUL form
        // without treating unrelated method constants as damage multipliers.
        let mut recovered = None;
        let start = index.saturating_sub(10);
        for load_index in (start..index).rev() {
            let load = instructions[load_index].opcode;
            let is_float_or_double_load = matches!(load, 0x17 | 0x18 | 0x22..=0x29);
            if !is_float_or_double_load { continue; }
            let left = compiled_constant_suffix(class, &instructions, load_index);
            let right = compiled_constant_expression(
                class,
                &instructions[load_index + 1..index],
            );
            match (left, right) {
                (Some(value), None) if instruction.opcode == 0x6a || instruction.opcode == 0x6b => {
                    recovered = Some(value);
                    break;
                }
                (None, Some(value)) => {
                    recovered = match instruction.opcode {
                        0x6a | 0x6b => Some(value),
                        0x6e | 0x6f if value.abs() > f32::EPSILON => Some(1.0 / value),
                        _ => None,
                    };
                    break;
                }
                _ => {}
            }
        }
        if let Some(value) = recovered.filter(|value| value.is_finite()) {
            return Some(value);
        }
    }
    None
}


fn discover_projectile_block_drops(
    entity: &EntityMetadata,
    classes: &BTreeMap<String, JavaClassSource>,
    source_fields: &RegistryFields,
) -> Vec<LegacyProjectileBlockDrop> {
    let Some(source) = classes.get(simple_class_name(&entity.class_name)).map(|class| class.source.as_str()) else {
        return Vec::new();
    };
    let Some(body) = first_method_body(source, &["onImpact", "func_70184_a"]) else {
        return Vec::new();
    };
    if !body.contains("Type.BLOCK") && !body.contains("field_72313_a") {
        return Vec::new();
    }

    let if_pattern = Regex::new(r"(?is)\bif\s*\(").unwrap();
    let block_reference = Regex::new(
        r"(?is)\b(Blocks|BlockInit)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)"
    ).unwrap();
    let stack_reference = Regex::new(
        r"(?is)new\s+ItemStack\s*\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)\s*(?:,\s*(\d+)\s*)?"
    ).unwrap();
    let removes_block_pattern = Regex::new(
        r"(?is)(?:func_175698_g|setBlockToAir|removeBlock)\s*\("
    ).unwrap();
    let spawns_drop_pattern = Regex::new(
        r"(?is)(?:func_72838_d|spawnEntity|addFreshEntity)\s*\("
    ).unwrap();
    let vanilla_fields = include_str!("mcp_1710_item_block_fields.csv");
    let namespace = entity.registry_name.split_once(':')
        .map(|(namespace, _)| namespace).unwrap_or("mod");
    let mut rules = Vec::new();

    // Preserve each independently guarded impact branch. A single projectile can
    // legitimately mine several different blocks, with different drops.
    for condition_match in if_pattern.find_iter(&body) {
        let Some(relative_open) = body[condition_match.start()..condition_match.end()].find('(') else {
            continue;
        };
        let condition_open = condition_match.start() + relative_open;
        let Ok((condition, condition_end)) =
            crate::source::java::extract_balanced(&body, condition_open, '(', ')')
        else {
            continue;
        };
        let block_references = block_reference.captures_iter(&condition)
            .filter_map(|capture| Some((
                capture.get(1)?.as_str().to_owned(),
                capture.get(2)?.as_str().to_owned(),
            )))
            .collect::<Vec<_>>();
        if block_references.is_empty() {
            continue;
        }
        let Some(relative_brace) = body[condition_end..].find('{') else {
            continue;
        };
        let branch_open = condition_end + relative_brace;
        if body[condition_end..branch_open].contains(';') {
            continue;
        }
        let Ok((branch, _)) =
            crate::source::java::extract_balanced(&body, branch_open, '{', '}')
        else {
            continue;
        };
        if !branch.contains("EntityItem") || !spawns_drop_pattern.is_match(&branch) {
            continue;
        }

        let removes_block = removes_block_pattern.is_match(&branch)
            || Regex::new(r"(?is)\b(?:setBlock|func_180501_a)\s*\([^;]*?(?:Blocks\.air|Blocks\.field_150350_a)")
                .unwrap().is_match(&branch);
        let drop_stacks = stack_reference.captures_iter(&branch)
            .filter_map(|stack| {
                let drop_field = stack.get(1)?.as_str();
                let drop_item_registry_name = registry_id(source_fields, drop_field)?;
                let drop_count = stack.get(2)
                    .and_then(|value| value.as_str().parse::<u32>().ok())
                    .filter(|value| (1..=127).contains(value))
                    .unwrap_or(1);
                Some((drop_item_registry_name, drop_count))
            })
            .collect::<Vec<_>>();
        for (block_owner, block_field) in block_references {
            let required_block_registry_name = if block_owner == "Blocks" {
                let Some(path) = vanilla_fields.lines().find_map(|line| {
                    let (field, path) = line.split_once(',')?;
                    (field == block_field).then_some(path)
                }) else {
                    continue;
                };
                format!("minecraft:{path}")
            } else {
                let Some(path) = registry_id(source_fields, &block_field) else {
                    continue;
                };
                format!("{namespace}:{path}")
            };
            for (drop_item_registry_name, drop_count) in &drop_stacks {
                rules.push(LegacyProjectileBlockDrop {
                    projectile_class: simple_class_name(&entity.class_name).to_owned(),
                    projectile_registry_name: entity.registry_name.rsplit(':').next()
                        .unwrap_or(&entity.registry_name).to_ascii_lowercase(),
                    required_block_registry_name: required_block_registry_name.clone(),
                    drop_item_registry_name: drop_item_registry_name.clone(),
                    drop_count: *drop_count,
                    removes_block,
                });
            }
        }
    }

    rules.sort_by(|left, right| {
        (
            &left.required_block_registry_name,
            &left.drop_item_registry_name,
            left.drop_count,
            left.removes_block,
        ).cmp(&(
            &right.required_block_registry_name,
            &right.drop_item_registry_name,
            right.drop_count,
            right.removes_block,
        ))
    });
    rules.dedup_by(|left, right| {
        left.required_block_registry_name == right.required_block_registry_name
            && left.drop_item_registry_name == right.drop_item_registry_name
            && left.drop_count == right.drop_count
            && left.removes_block == right.removes_block
    });
    rules
}

fn compiled_projectile_integer_constant(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some(instruction.opcode as i32 - 0x03),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 =>
            Some(i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i32),
        0x12 => match class.constant(*instruction.operands.first()? as u16)? {
            ConstantValue::Integer(value) => Some(value),
            _ => None,
        },
        0x13 if instruction.operands.len() >= 2 => match class.constant(
            u16::from_be_bytes([instruction.operands[0], instruction.operands[1]])
        )? {
            ConstantValue::Integer(value) => Some(value),
            _ => None,
        },
        _ => None,
    }
}

/// Compiled-only fallback for a projectile with a single unambiguous block/drop
/// pair in its impact handler. Multi-block impact handlers are left to the
/// source branch scanner so unrelated item and block references are never paired.
fn discover_compiled_projectile_block_drops(
    entity: &EntityMetadata,
    class: &ClassFile,
    source_fields: &RegistryFields,
) -> Vec<LegacyProjectileBlockDrop> {
    let Some(method) = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "onImpact" | "func_70184_a")
    }) else {
        return Vec::new();
    };
    let Some(code) = method.code.as_ref() else { return Vec::new() };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new() };
    let namespace = entity.registry_name.split_once(':')
        .map(|(namespace, _)| namespace).unwrap_or("mod");
    let vanilla_fields = include_str!("mcp_1710_item_block_fields.csv");

    let resolve_block_field = |instruction: &crate::bytecode::Instruction| -> Option<String> {
        if instruction.opcode != 0xb2 { return None; }
        let bytes = instruction.operands.get(0..2)?;
        let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
        let (owner, field, descriptor) = class.member_reference(constant)?;
        let owner_name = simple_class_name(&owner);
        if owner_name == "BlockInit" && descriptor.contains("/block/Block;") {
            return registry_id(source_fields, &field)
                .map(|path| format!("{namespace}:{path}"));
        }
        if owner_name == "Blocks" {
            return vanilla_fields.lines().find_map(|line| {
                let (known_field, path) = line.split_once(',')?;
                (known_field == field).then(|| format!("minecraft:{path}"))
            });
        }
        None
    };

    // javac commonly emits IF_ACMPNE to skip the reward logic when the block
    // comparison fails. Recover each guarded fall-through region independently
    // so multiple block targets never become a guessed block/drop cross-product.
    let mut branch_drops = Vec::<LegacyProjectileBlockDrop>::new();
    for (branch_index, branch) in instructions.iter().enumerate() {
        if !matches!(branch.opcode, 0xa5 | 0xa6) || branch.operands.len() < 2 {
            continue;
        }
        let displacement = i16::from_be_bytes([branch.operands[0], branch.operands[1]]) as i32;
        let Some(target_offset) = (branch.offset as i32).checked_add(displacement) else { continue; };
        let Some(target_index) = instructions.iter()
            .position(|candidate| candidate.offset as i32 == target_offset)
        else { continue; };
        if target_index <= branch_index + 1 { continue; }

        // IF_ACMPNE executes the matching case in the fall-through region.
        // IF_ACMPEQ is accepted only when its taken region ends at a forward GOTO,
        // so its matching body can be isolated without consuming the following case.
        let (region_start, region_end) = if branch.opcode == 0xa6 {
            (branch_index + 1, target_index)
        } else {
            let Some(skip_goto) = instructions.get(branch_index + 1)
                .filter(|candidate| candidate.opcode == 0xa7 && candidate.operands.len() >= 2)
            else { continue; };
            let skip_offset = i16::from_be_bytes([
                skip_goto.operands[0], skip_goto.operands[1]
            ]) as i32;
            let Some(skip_destination) = (skip_goto.offset as i32).checked_add(skip_offset) else {
                continue;
            };
            if !instructions.iter().any(|candidate| candidate.offset as i32 == skip_destination) {
                continue;
            }
            let Some((goto_index, exit_destination)) = instructions.iter().enumerate()
                .skip(target_index)
                .find_map(|(index, candidate)| {
                    if candidate.opcode != 0xa7 || candidate.operands.len() < 2 {
                        return None;
                    }
                    let offset = i16::from_be_bytes([
                        candidate.operands[0], candidate.operands[1]
                    ]) as i32;
                    let destination = (candidate.offset as i32).checked_add(offset)?;
                    (destination > candidate.offset as i32
                        && instructions.iter().any(|next| next.offset as i32 == destination))
                        .then_some((index, destination))
                })
            else { continue; };
            // Accept only the ordinary if/else layout where both paths rejoin
            // at the same instruction. Nested or more complex control flow stays
            // unsupported instead of broadening the inferred reward region.
            if exit_destination != skip_destination { continue; }
            (target_index, goto_index)
        };
        if region_end <= region_start { continue; }

        // The compared block field should be immediately adjacent to the branch.
        // Taking the nearest candidate avoids capturing an earlier branch's field
        // when two independent checks are back-to-back.
        let Some(block_id) = instructions[..branch_index].iter().rev().take(8)
            .find_map(|candidate| resolve_block_field(candidate))
        else { continue; };

        let region = &instructions[region_start..region_end];
        // Keep this fallback limited to a straight-line reward body. Any nested
        // conditional or switch needs its own branch-to-target association.
        if region.iter().any(|candidate| {
            matches!(candidate.opcode, 0x99..=0xa6 | 0xaa | 0xab | 0xc6 | 0xc7)
        }) {
            continue;
        }
        let mut inside_item_stack = false;
        let mut pending_drop_item = None::<String>;
        let mut has_entity_item = false;
        let mut spawns_entity = false;
        let mut removes_block = false;
        let mut drop_stacks = Vec::<(String, u32)>::new();

        for (region_index, instruction) in region.iter().enumerate() {
            if instruction.opcode == 0xbb {
                if let Some(bytes) = instruction.operands.get(0..2) {
                    let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
                    if class.class_name(constant)
                        .is_some_and(|name| simple_class_name(name) == "EntityItem")
                    {
                        has_entity_item = true;
                    }
                    if class.class_name(constant)
                        .is_some_and(|name| simple_class_name(name) == "ItemStack")
                    {
                        inside_item_stack = true;
                        pending_drop_item = None;
                    }
                }
            }

            if instruction.opcode == 0xb2 && inside_item_stack {
                let Some(bytes) = instruction.operands.get(0..2) else { continue };
                let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
                let Some((owner, field, descriptor)) = class.member_reference(constant) else { continue };
                if simple_class_name(&owner) == "ItemInit" && descriptor.contains("/item/Item;") {
                    pending_drop_item = registry_id(source_fields, &field);
                }
            } else if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) {
                let Some(bytes) = instruction.operands.get(0..2) else { continue };
                let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
                let Some((owner, name, descriptor)) = class.member_reference(constant) else { continue };
                let owner_name = simple_class_name(&owner);
                if owner_name == "ItemStack" && name == "<init>" && inside_item_stack {
                    if let Some(item) = pending_drop_item.take() {
                        let absolute_index = region_start + region_index;
                        let count = if descriptor.ends_with("/item/Item;I)V") {
                            absolute_index.checked_sub(1)
                                .and_then(|amount_index| instructions.get(amount_index))
                                .and_then(|amount| compiled_projectile_integer_constant(class, amount))
                                .and_then(|value| u32::try_from(value).ok())
                                .filter(|value| (1..=127).contains(value))
                        } else if descriptor.ends_with("/item/Item;II)V") {
                            absolute_index.checked_sub(2)
                                .and_then(|amount_index| instructions.get(amount_index))
                                .and_then(|amount| compiled_projectile_integer_constant(class, amount))
                                .and_then(|value| u32::try_from(value).ok())
                                .filter(|value| (1..=127).contains(value))
                        } else if descriptor.ends_with("/item/Item;)V") {
                            Some(1)
                        } else {
                            None
                        };
                        if let Some(count) = count {
                            drop_stacks.push((item, count));
                        }
                    }
                    inside_item_stack = false;
                }
                if matches!(owner_name, "World" | "WorldServer" | "ServerLevel")
                    && matches!(name.as_str(), "func_72838_d" | "spawnEntity" | "addFreshEntity") {
                    spawns_entity = true;
                }
                if matches!(name.as_str(), "func_175698_g" | "setBlockToAir" | "removeBlock") {
                    removes_block = true;
                }
            }
        }

        drop_stacks.sort();
        drop_stacks.dedup();
        if !has_entity_item || !spawns_entity || drop_stacks.is_empty() { continue; }
        for (drop_item_registry_name, drop_count) in drop_stacks {
            branch_drops.push(LegacyProjectileBlockDrop {
                projectile_class: simple_class_name(&entity.class_name).to_owned(),
                projectile_registry_name: entity.registry_name.rsplit(':').next()
                    .unwrap_or(&entity.registry_name).to_ascii_lowercase(),
                required_block_registry_name: block_id.clone(),
                drop_item_registry_name,
                drop_count,
                removes_block,
            });
        }
    }

    branch_drops.sort_by(|left, right| (
        &left.required_block_registry_name,
        &left.drop_item_registry_name,
        left.drop_count,
        left.removes_block,
    ).cmp(&(
        &right.required_block_registry_name,
        &right.drop_item_registry_name,
        right.drop_count,
        right.removes_block,
    )));
    branch_drops.dedup_by(|left, right| {
        left.required_block_registry_name == right.required_block_registry_name
            && left.drop_item_registry_name == right.drop_item_registry_name
            && left.drop_count == right.drop_count
            && left.removes_block == right.removes_block
    });
    if !branch_drops.is_empty() {
        return branch_drops;
    }

    // Conservative compatibility fallback for straight-line compiled methods
    // with exactly one distinct block target and no branch structure.
    let mut block_ids = BTreeSet::new();
    let mut drop_stacks = Vec::<(String, u32)>::new();
    let mut inside_item_stack = false;
    let mut pending_drop_item = None::<String>;
    let mut has_entity_item = false;
    let mut spawns_entity = false;
    let mut removes_block = false;

    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode == 0xbb {
            if let Some(bytes) = instruction.operands.get(0..2) {
                let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
                if class.class_name(constant)
                    .is_some_and(|name| simple_class_name(name) == "EntityItem")
                {
                    has_entity_item = true;
                }
                if class.class_name(constant)
                    .is_some_and(|name| simple_class_name(name) == "ItemStack")
                {
                    inside_item_stack = true;
                    pending_drop_item = None;
                }
            }
        }

        if instruction.opcode == 0xb2 {
            if let Some(block_id) = resolve_block_field(instruction) {
                block_ids.insert(block_id);
            }
            let Some(bytes) = instruction.operands.get(0..2) else { continue };
            let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
            let Some((owner, field, descriptor)) = class.member_reference(constant) else { continue };
            if inside_item_stack && simple_class_name(&owner) == "ItemInit"
                && descriptor.contains("/item/Item;")
            {
                pending_drop_item = registry_id(source_fields, &field);
            }
        } else if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) {
            let Some(bytes) = instruction.operands.get(0..2) else { continue };
            let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
            let Some((owner, name, descriptor)) = class.member_reference(constant) else { continue };
            let owner_name = simple_class_name(&owner);
            if owner_name == "ItemStack" && name == "<init>" && inside_item_stack {
                if let Some(item) = pending_drop_item.take() {
                    let count = if descriptor.ends_with("/item/Item;I)V") {
                        index.checked_sub(1)
                            .and_then(|amount_index| instructions.get(amount_index))
                            .and_then(|amount| compiled_projectile_integer_constant(class, amount))
                            .and_then(|value| u32::try_from(value).ok())
                            .filter(|value| (1..=127).contains(value))
                    } else if descriptor.ends_with("/item/Item;II)V") {
                        index.checked_sub(2)
                            .and_then(|amount_index| instructions.get(amount_index))
                            .and_then(|amount| compiled_projectile_integer_constant(class, amount))
                            .and_then(|value| u32::try_from(value).ok())
                            .filter(|value| (1..=127).contains(value))
                    } else if descriptor.ends_with("/item/Item;)V") {
                        Some(1)
                    } else {
                        None
                    };
                    if let Some(count) = count { drop_stacks.push((item, count)); }
                }
                inside_item_stack = false;
            }
            if matches!(owner_name, "World" | "WorldServer" | "ServerLevel")
                && matches!(name.as_str(), "func_72838_d" | "spawnEntity" | "addFreshEntity") {
                spawns_entity = true;
            }
            if matches!(name.as_str(), "func_175698_g" | "setBlockToAir" | "removeBlock") {
                removes_block = true;
            }
        }
    }

    drop_stacks.sort();
    drop_stacks.dedup();
    if !has_entity_item || !spawns_entity || block_ids.len() != 1 || drop_stacks.is_empty() {
        return Vec::new();
    }
    let required_block_registry_name = block_ids.into_iter().next().unwrap_or_default();
    drop_stacks.into_iter().map(|(drop_item_registry_name, drop_count)| {
        LegacyProjectileBlockDrop {
            projectile_class: simple_class_name(&entity.class_name).to_owned(),
            projectile_registry_name: entity.registry_name.rsplit(':').next()
                .unwrap_or(&entity.registry_name).to_ascii_lowercase(),
            required_block_registry_name: required_block_registry_name.clone(),
            drop_item_registry_name,
            drop_count,
            removes_block,
        }
    }).collect()
}

pub fn scan_legacy_mob_interactions_with_compiled(
    roots: &[PathBuf],
    equipment: &[EquipmentSource],
    source_fields: &RegistryFields,
    entities: &[EntityMetadata],
    class_paths: &BTreeMap<String, PathBuf>,
) -> LegacyMobInteractionReport {
    let (classes, parents) = java_classes(roots);
    let compiled: HashMap<String, ClassFile> = class_paths.values().filter_map(|path| {
        let bytes = fs::read(path).ok()?;
        let class = ClassFile::parse(&bytes).ok()?;
        let name = class.this_name().map(simple_class_name)?.to_owned();
        Some((name, class))
    }).collect();
    let entity_map = entity_metadata_map(entities);
    let custom_sound_names = source_sound_field_names(&classes)
        .into_iter().chain(compiled_sound_field_names(&compiled))
        .collect::<HashMap<_, _>>();
    let mut report = LegacyMobInteractionReport::default();

    for entity in entities {
        let mut projectile_drops = discover_projectile_block_drops(entity, &classes, source_fields);
        if projectile_drops.is_empty() {
            if let Some(class) = compiled.get(simple_class_name(&entity.class_name)) {
                projectile_drops.extend(
                    discover_compiled_projectile_block_drops(entity, class, source_fields)
                );
            }
        }
        report.projectile_block_drops.extend(projectile_drops);
        if class_is_a(&entity.class_name, "EntityDeviantMob", &parents)
            || compiled_class_is_a(&entity.class_name, "EntityDeviantMob", &compiled)
            || entity.superclass == "EntityDeviantMob"
            || entity.superclass.ends_with("/EntityDeviantMob")
        {
            report.deviant_entity_classes.push(entity.class_name.clone());
        }
        if class_is_a(&entity.class_name, "EntityDeviantPrime", &parents)
            || compiled_class_is_a(&entity.class_name, "EntityDeviantPrime", &compiled)
            || entity.superclass == "EntityDeviantPrime"
            || entity.superclass.ends_with("/EntityDeviantPrime")
        {
            report.prime_entity_classes.push(entity.class_name.clone());
        }
    }
    report.deviant_entity_classes.sort();
    report.prime_entity_classes.sort();
    report.projectile_block_drops.sort_by(|left, right| {
        (
            &left.projectile_registry_name,
            &left.required_block_registry_name,
            &left.drop_item_registry_name,
            left.drop_count,
            left.removes_block,
        ).cmp(&(
            &right.projectile_registry_name,
            &right.required_block_registry_name,
            &right.drop_item_registry_name,
            right.drop_count,
            right.removes_block,
        ))
    });
    report.projectile_block_drops.dedup_by(|left, right| {
        left.projectile_registry_name == right.projectile_registry_name
            && left.required_block_registry_name == right.required_block_registry_name
            && left.drop_item_registry_name == right.drop_item_registry_name
            && left.drop_count == right.drop_count
            && left.removes_block == right.removes_block
    });

    let conditional_damage_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIConditionalDamage\b"
    ).unwrap();
    let entity_reactive_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIEntityReactive\b"
    ).unwrap();
    let knockback_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIKnockbackImmunity\b"
    ).unwrap();
    let owner_reactive_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIOwnerReactive\b"
    ).unwrap();
    let unconditional_deny = Regex::new(r"(?is)^\s*return\s+false\s*;\s*$").unwrap();
    let unconditional_allow = Regex::new(r"(?is)^\s*return\s+true\s*;\s*$").unwrap();
    let owner_conditional = Regex::new(
        r"(?is)^\s*return\s+[A-Za-z_$][A-Za-z0-9_$]*\s*([!=]=)\s*(?:this\s*\.\s*)?owner\s*;\s*$"
    ).unwrap();
    let owner_conditional_reversed = Regex::new(
        r"(?is)^\s*return\s*(?:this\s*\.\s*)?owner\s*([!=]=)\s*[A-Za-z_$][A-Za-z0-9_$]*\s*;\s*$"
    ).unwrap();
    let hit_effect_parameter = Regex::new(
        r"(?is)\bhitEffect\s*\(\s*[^,]+,\s*(?:float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).unwrap();
    for entity in entities {
        let immaterial = class_is_a(&entity.class_name, "EntityImmaterial", &parents)
            || compiled_class_is_a(&entity.class_name, "EntityImmaterial", &compiled)
            || entity.superclass == "EntityImmaterial"
            || entity.superclass.ends_with("/EntityImmaterial");
        let source = classes.get(simple_class_name(&entity.class_name)).map(|class| class.source.as_str());
        let compiled_class = compiled.get(simple_class_name(&entity.class_name));
        let conditional_implements = source.is_some_and(|source| conditional_damage_interface.is_match(source))
            || compiled_implements_interface(&entity.class_name, "IConditionalDamage", &compiled);
        let conditional_body = source.and_then(|source| first_method_body(source, &["canBeDamaged"]));
        let source_owner_only = conditional_body.as_ref().and_then(|body| {
            owner_conditional.captures(body)
                .or_else(|| owner_conditional_reversed.captures(body))
                .and_then(|capture| {
                    capture.get(1).map(|operator| operator.as_str() == "==")
                })
        });
        let compiled_owner_only = compiled_class.and_then(compiled_owner_predicate);
        let conditional_damage_owner_only = source_owner_only.or(compiled_owner_only);
        let conditionally_immune = conditional_implements && (
            conditional_body.as_ref().is_some_and(|body| unconditional_deny.is_match(body))
                || compiled_owner_only == Some(false)
        );
        if immaterial {
            report.imax_attack_immune_entity_classes.push(entity.class_name.clone());
        }
        if conditionally_immune {
            report.conditional_damage_immune_entity_classes.push(entity.class_name.clone());
        } else if conditional_implements && conditional_damage_owner_only.is_none()
            && !conditional_body.as_ref().is_some_and(|body| unconditional_allow.is_match(body))
            && compiled_owner_only.is_none()
        {
            report.warnings.push(format!(
                "{} implements IConditionalDamage, but its canBeDamaged predicate is not a recovered constant or owner comparison.",
                entity.class_name
            ));
        }

        let entity_reactive_implements = source.is_some_and(|source| entity_reactive_interface.is_match(source))
            || compiled_implements_interface(&entity.class_name, "IEntityReactive", &compiled);
        let mut hit_effect_multiplier = None;
        if entity_reactive_implements {
            if let Some(source) = source.filter(|source| entity_reactive_interface.is_match(source)) {
                if let Some(body) = first_method_body(source, &["hitEffect"]) {
                    if let Some(parameter) = hit_effect_parameter.captures(source)
                        .and_then(|capture| capture.get(1))
                        .map(|value| value.as_str())
                    {
                        if let Some((scale, offset)) =
                            source_java_return_expression(&body, Some(parameter))
                        {
                            if offset.abs() <= f64::EPSILON
                                && scale.is_finite()
                                && scale.abs() <= f32::MAX as f64
                            {
                                hit_effect_multiplier = Some(scale as f32);
                            }
                        }
                    }
                }
            }
            if hit_effect_multiplier.is_none() {
                hit_effect_multiplier = compiled_class.and_then(compiled_hit_effect_multiplier);
            }
            if hit_effect_multiplier.is_none() {
                report.warnings.push(format!(
                    "{} implements IEntityReactive; its hitEffect callback was not recovered as a scalar damage transform.",
                    entity.class_name
                ));
            }
        }

        let knockback_implements = source.is_some_and(|source| knockback_interface.is_match(source))
            || compiled_implements_interface(&entity.class_name, "IKnockbackImmunity", &compiled);
        let mut knockback_resistance = None;
        if knockback_implements {
            if let Some(source) = source.filter(|source| knockback_interface.is_match(source)) {
                if let Some(body) = first_method_body(source, &["getKnockbackResistance"]) {
                    knockback_resistance = source_scalar_return(&body)
                        .filter(|value| value.is_finite());
                }
            }
            if knockback_resistance.is_none() {
                knockback_resistance = compiled_class
                    .and_then(|class| compiled_scalar_return(class, "getKnockbackResistance"));
            }
            if knockback_resistance.is_none() {
                report.warnings.push(format!(
                    "{} implements IKnockbackImmunity; its getKnockbackResistance method is not a recoverable scalar constant.",
                    entity.class_name
                ));
            }
        }

        let owner_reactive_implements = source.is_some_and(|source| owner_reactive_interface.is_match(source))
            || compiled_implements_interface(&entity.class_name, "IOwnerReactive", &compiled);
        if owner_reactive_implements {
            let source_callbacks = source.map(|source| {
                ["maxHealthDamageEffect", "trueDamageEffect"].into_iter().any(|name| {
                    first_method_body(source, &[name]).is_some_and(|body| {
                        !body.trim().is_empty()
                            && !(body.contains("setHitMissed") || body.contains("markMissed"))
                    })
                })
            }).unwrap_or(false);
            let compiled_callbacks = compiled_class.is_some_and(|class| {
                ["maxHealthDamageEffect", "trueDamageEffect"].into_iter().any(|name| {
                    class.methods.iter().any(|method| method.name == name
                        && method.code.as_ref().is_some_and(|code| !code.code.is_empty()))
                        && !compiled_class_calls(class, "setHitMissed")
                        && !compiled_class_calls(class, "markMissed")
                })
            });
            if source_callbacks || compiled_callbacks {
                report.warnings.push(format!(
                    "{} implements IOwnerReactive; at least one owner damage callback remains outside the generic life-consuming reaction adapter.",
                    entity.class_name
                ));
            }
        }
        if hit_effect_multiplier.is_some() || knockback_resistance.is_some()
            || conditional_damage_owner_only.is_some()
        {
            report.max_attack_entity_hooks.push(LegacyMaxAttackEntityHooks {
                entity_class: entity.class_name.clone(),
                hit_effect_multiplier,
                knockback_resistance,
                conditional_damage_owner_only,
            });
        }
    }
    report.imax_attack_immune_entity_classes.sort();
    report.imax_attack_immune_entity_classes.dedup();
    report.conditional_damage_immune_entity_classes.sort();
    report.conditional_damage_immune_entity_classes.dedup();
    report.max_attack_entity_hooks.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));
    let prime_classes: BTreeSet<String> = report.prime_entity_classes.iter().cloned().collect();
    report.deviant_entity_classes.retain(|class| !prime_classes.contains(class));

    let transforms = resolve_deviator_transforms(&classes);
    for item in equipment {
        let class_name = simple_class_name(&item.class_name);
        let class_source = classes.get(class_name);
        let source = class_source.map(|class| class.source.as_str())
            .filter(|source| !source.trim().is_empty())
            .unwrap_or(item.source_text.as_str());
        let compiled_source = compiled.get(class_name);
        let body = first_method_body(source, &["onLeftClickEntity", "func_184609_a"]);
        let compiled_supermutates = compiled_source.is_some_and(|class| compiled_class_calls(class, "superMutateCreature"));
        let compiled_deviates = compiled_source.is_some_and(|class| compiled_class_calls(class, "deviateCreature"));
        let deviates = body.as_ref().is_some_and(|body| body.contains("deviateCreature")) || compiled_deviates;
        let supermutates = body.as_ref().is_some_and(|body| body.contains("superMutateCreature")) || compiled_supermutates;
        if deviates || supermutates {
            let mut valid_transforms = transforms.iter().filter(|transform| {
                entity_map.contains_key(&transform.replacement_entity_class)
            }).cloned().collect::<Vec<_>>();
            valid_transforms.sort_by(|a, b| a.source_entity_class.cmp(&b.source_entity_class));
            if deviates && valid_transforms.is_empty() {
                report.warnings.push(format!(
                    "{} invokes the shared deviation routine, but no registered replacement entity types were recovered.",
                    item.registry_name
                ));
            }
            report.deviator_items.push(LegacyDeviatorItemAction {
                registry_name: item.registry_name.clone(),
                item_class: item.class_name.clone(),
                source_path: item.source_path.clone(),
                deviates,
                supermutates,
                supported_deviants: report.deviant_entity_classes.clone(),
                prime_deviants: report.prime_entity_classes.clone(),
                transforms: valid_transforms,
            });
        }

        if !source.trim().is_empty() {
            if let Some(analyzer) = scan_analyzer(item, source, source_fields) {
                if analyzer.required_entity_classes.iter().any(|class| {
                    !vanilla_entity_type_field(class).is_some()
                        && !entity_map.contains_key(class)
                }) {
                    report.warnings.push(format!(
                        "{} requires one or more entity classes that do not have a generated or vanilla type mapping; those requirements are retained in the analysis report.",
                        item.registry_name
                    ));
                }
                report.analyzers.push(analyzer);
            }
        }
    }

    let class_list_pattern = Regex::new(r"(?is)\bList\s*<\s*Class\s*<").unwrap();
    let constructor_pattern = Regex::new(r"\bnew\s+[A-Za-z_$][A-Za-z0-9_$]*\s*\(").unwrap();
    for item in equipment {
        let class_name = item.class_name.rsplit(['/', '.', '$']).next().unwrap_or(&item.class_name);
        let Some(class_source) = classes.get(class_name) else { continue };
        let source = &class_source.source;
        let stores_entity_classes = class_list_pattern.is_match(source)
            && source.contains("passDeviantList")
            && source.contains("clear()");
        let creates_capture_and_deploy_entities = constructor_pattern.captures_iter(source).count() >= 2;
        if stores_entity_classes && creates_capture_and_deploy_entities {
            report.deviant_relocator_items.push(LegacyDeviantRelocatorItem {
                registry_name: item.registry_name.clone(),
                item_class: item.class_name.clone(),
                source_path: item.source_path.clone(),
            });
        }
    }
    report.deviant_relocator_items.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));

    if report.deviator_items.iter().any(|item| item.supermutates) {
        for class_name in &report.deviant_entity_classes {
            let source_behavior = classes.get(class_name)
                .and_then(|class_source| supermutation_ai_behavior(class_name, &class_source.source));
            let compiled_behavior = compiled.get(class_name)
                .and_then(|class| compiled_supermutation_ai_behavior(
                    class_name, class, &compiled, &custom_sound_names
                ));
            if let Some(mut behavior) = source_behavior.or(compiled_behavior) {
                behavior.ranged_attack_sound = normalize_recovered_sound(
                    behavior.ranged_attack_sound.take(), &custom_sound_names
                );
                behavior.ranged_before_shoot_sound = normalize_recovered_sound(
                    behavior.ranged_before_shoot_sound.take(), &custom_sound_names
                );
                if behavior.ranged_attack_delay_base.is_some() {
                    report.warnings.push(format!(
                        "{} has a mutation-scaled floating-projectile delay; a mutable NeoForge goal adapter will preserve the recovered tick cadence, while source-specific projectile effects remain subject to separate recovery.",
                        class_name
                    ));
                }
                report.supermutation_ai.push(behavior);
            }
            let source_attack = classes.get(class_name)
                .and_then(|class_source| source_mutation_attack_behavior(class_name, &class_source.source));
            let compiled_attack = compiled.get(class_name)
                .and_then(|class| compiled_mutation_attack_behavior(class_name, class));
            if let Some(attack) = source_attack.or(compiled_attack) {
                report.mutation_attacks.push(attack);
            }
        }
    }
    report.supermutation_ai.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));
    report.mutation_attacks.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));

    for (class_name, class_source) in &classes {
        if !class_is_a(class_name, "EntityDeviantMob", &parents) {
            continue;
        }
        if !entity_map.contains_key(class_name) {
            continue;
        }
        let input_field = returned_item_field(&class_source.source, &["playerInput"]);
        let output_field = returned_item_field(&class_source.source, &["mutantOutput"]);
        let (Some(input_field), Some(output_field)) = (input_field, output_field) else { continue };
        let (Some(input_item), Some(output_item)) = (
            registry_id(source_fields, &input_field),
            registry_id(source_fields, &output_field),
        ) else {
            report.warnings.push(format!(
                "{} has a source-specific mutation trade, but its input or output item registration could not be resolved.",
                class_name
            ));
            continue;
        };
        report.deviant_entity_inputs.push(LegacyDeviantEntityInput {
            entity_class: class_name.clone(),
            input_item,
            output_item,
        });
    }

    report.deviator_items.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));
    report.analyzers.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));
    report.deviant_entity_inputs.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));
    report.warnings.sort();
    report.warnings.dedup();
    report
}

/// Map a legacy vanilla entity class to its Mojmap EntityType constant.
pub fn vanilla_entity_type_field(class_name: &str) -> Option<String> {
    let name = class_name.rsplit('.').next().unwrap_or(class_name)
        .strip_prefix("Entity")?;
    let explicit = match name {
        "PigZombie" => "ZOMBIFIED_PIGLIN",
        "Snowman" => "SNOW_GOLEM",
        "MagmaCube" | "Magmacube" => "MAGMA_CUBE",
        "Ocelote" | "Ocelot" => "OCELOT",
        "Mooshroom" => "MOOSHROOM",
        "SlimeStrider" => return None,
        "DimensionalMerchant" => return None,
        _ => "",
    };
    if !explicit.is_empty() {
        return Some(explicit.to_owned());
    }
    let mut output = String::new();
    let chars: Vec<char> = name.chars().collect();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            output.push('_');
        }
        output.push(ch.to_ascii_uppercase());
    }
    (!output.is_empty()).then_some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn equipment(class_name: &str, registry_name: &str, source: &str) -> EquipmentSource {
        EquipmentSource {
            class_name: class_name.to_owned(),
            superclass: "Item".to_owned(),
            registry_name: registry_name.to_owned(),
            element_type: "item".to_owned(),
            tool_type: None,
            source_path: format!("{class_name}.java"),
            source_text: source.to_owned(),
        }
    }

    #[test]
    fn resolves_source_registered_custom_sound_fields() {
        let classes = BTreeMap::from([(
            "SoundInit".to_owned(),
            JavaClassSource {
                path: "SoundInit.java".to_owned(),
                source: r#"
                    class SoundInit {
                        static SoundEvent STARFORGE_SCREACHER_ATTACK =
                            registerCustomSound("starforge_screacher_attack");
                    }
                "#.to_owned(),
            },
        )]);
        let sound_names = source_sound_field_names(&classes);
        assert_eq!(
            sound_names.get("SoundInit.STARFORGE_SCREACHER_ATTACK")
                .map(String::as_str),
            Some("starforge_screacher_attack")
        );
        assert_eq!(
            normalize_recovered_sound(
                Some("@SoundInit.STARFORGE_SCREACHER_ATTACK".to_owned()),
                &sound_names
            ).as_deref(),
            Some("starforge_screacher_attack")
        );
    }

    fn entity(class_name: &str, registry_name: &str, superclass: &str) -> EntityMetadata {
        EntityMetadata {
            class_name: class_name.to_owned(),
            display_name: class_name.to_owned(),
            registry_name: registry_name.to_owned(),
            superclass: superclass.to_owned(),
            width: 0.6,
            height: 1.8,
            health: 20.0,
            movement_speed: 0.3,
            attack_damage: 2.0,
            armor: 0.0,
            follow_range: 16.0,
            xp: 5,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: Default::default(),
        }
    }

    #[test]
    fn recovers_multiple_projectile_block_drops_and_stack_counts() {
        let fireball = entity(
            "EntityDeviantFireball", "lostinfinity:deviant_fireball", "EntityFireball"
        );
        let classes = BTreeMap::from([(
            "EntityDeviantFireball".to_owned(),
            JavaClassSource {
                path: "EntityDeviantFireball.java".to_owned(),
                source: r#"
                    class EntityDeviantFireball {
                        void onImpact(RayTraceResult result) {
                            if (result.field_72313_a == Type.BLOCK
                                && world.getBlockState(result.func_178782_a()).getBlock()
                                    == Blocks.field_150366_p
                                    || world.getBlockState(result.func_178782_a()).getBlock()
                                        == Blocks.field_150347_e) {
                                EntityItem drop = new EntityItem(world, 0, 0, 0,
                                    new ItemStack(ItemInit.superheatedIngot, 3));
                                world.func_72838_d(drop);
                                EntityItem bonus = new EntityItem(world, 0, 0, 0,
                                    new ItemStack(ItemInit.bonusDust, 2));
                                world.func_72838_d(bonus);
                                world.func_175698_g(result.func_178782_a());
                            }
                            if (result.field_72313_a == Type.BLOCK
                                && world.getBlockState(result.func_178782_a()).getBlock()
                                    == BlockInit.factoryPlatform) {
                                EntityItem drop = new EntityItem(world, 0, 0, 0,
                                    new ItemStack(ItemInit.factoryScrap));
                                world.func_72838_d(drop);
                            }
                        }
                    }
                "#.to_owned(),
            },
        )]);
        let fields = BTreeMap::from([
            ("superheatedIngot".to_owned(), BTreeSet::from(["superheated_ingot".to_owned()])),
            ("bonusDust".to_owned(), BTreeSet::from(["bonus_dust".to_owned()])),
            ("factoryScrap".to_owned(), BTreeSet::from(["factory_scrap".to_owned()])),
            ("factoryPlatform".to_owned(), BTreeSet::from(["factory_platform".to_owned()])),
        ]);
        let rules = discover_projectile_block_drops(&fireball, &classes, &fields);
        assert_eq!(rules.len(), 5, "{rules:?}");

        let iron = rules.iter().find(|rule| rule.required_block_registry_name == "minecraft:iron_ore"
            && rule.drop_item_registry_name == "superheated_ingot").unwrap();
        assert_eq!(iron.drop_item_registry_name, "superheated_ingot");
        assert_eq!(iron.drop_count, 3);
        assert!(iron.removes_block);
        assert!(rules.iter().any(|rule| rule.required_block_registry_name == "minecraft:iron_ore"
            && rule.drop_item_registry_name == "bonus_dust" && rule.drop_count == 2));
        let cobblestone = rules.iter().find(|rule| rule.required_block_registry_name == "minecraft:cobblestone"
            && rule.drop_item_registry_name == "superheated_ingot").unwrap();
        assert_eq!(cobblestone.drop_item_registry_name, "superheated_ingot");
        assert_eq!(cobblestone.drop_count, 3);
        assert!(cobblestone.removes_block);
        assert!(rules.iter().any(|rule| rule.required_block_registry_name == "minecraft:cobblestone"
            && rule.drop_item_registry_name == "bonus_dust" && rule.drop_count == 2));

        let platform = rules.iter().find(|rule| rule.required_block_registry_name == "lostinfinity:factory_platform").unwrap();
        assert_eq!(platform.drop_item_registry_name, "factory_scrap");
        assert_eq!(platform.drop_count, 1);
        assert!(!platform.removes_block);
    }

    #[test]
    fn projectile_block_drop_scanner_ignores_unrewarded_or_unspawned_branches() {
        let fireball = entity("EntityDeviantFireball", "deviant_fireball", "EntityFireball");
        let classes = BTreeMap::from([(
            "EntityDeviantFireball".to_owned(),
            JavaClassSource {
                path: "EntityDeviantFireball.java".to_owned(),
                source: r#"
                    class EntityDeviantFireball {
                        void onImpact(RayTraceResult result) {
                            if (result.typeOfHit == Type.BLOCK
                                && world.getBlockState(result.getBlockPos()).getBlock()
                                    == BlockInit.oreBlock) {
                                ItemStack stack = new ItemStack(ItemInit.oreDrop);
                                world.setBlockToAir(result.getBlockPos());
                            }
                            if (result.typeOfHit == Type.BLOCK
                                && world.getBlockState(result.getBlockPos()).getBlock()
                                    == Blocks.field_150366_p) {
                                EntityItem drop = new EntityItem(world, 0, 0, 0,
                                    new ItemStack(ItemInit.ironDrop));
                                world.spawnEntity(drop);
                            }
                        }
                    }
                "#.to_owned(),
            },
        )]);
        let fields = BTreeMap::from([
            ("oreBlock".to_owned(), BTreeSet::from(["ore_block".to_owned()])),
            ("oreDrop".to_owned(), BTreeSet::from(["ore_drop".to_owned()])),
            ("ironDrop".to_owned(), BTreeSet::from(["iron_drop".to_owned()])),
        ]);
        let rules = discover_projectile_block_drops(&fireball, &classes, &fields);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].required_block_registry_name, "minecraft:iron_ore");
        assert!(!rules[0].removes_block);
    }


    #[test]
    fn recovers_deviation_and_supermutation_rods_from_left_click_hooks() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("IDeviator.java"), r#"
            interface IDeviator {
                boolean deviateCreature() { }
                Entity getDeviant(World world, Entity entity) {
                    if (entity instanceof EntityCow) return new EntityDeviantCow(world);
                    if (entity instanceof EntityPig) return new EntityDeviantPig(world);
                    return null;
                }
                boolean superMutateCreature() { }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"), "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantCow.java"), "class EntityDeviantCow extends EntityDeviantMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantPig.java"), "class EntityDeviantPig extends EntityDeviantMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantPrime.java"), "class EntityDeviantPrime extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityAzross.java"), "class EntityAzross extends EntityDeviantPrime {}").unwrap();
        fs::write(temp.path().join("ItemDeviationRod.java"), "class ItemDeviationRod extends Item { boolean onLeftClickEntity() { this.deviateCreature(); return true; } }").unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"), "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { this.superMutateCreature(); return true; } }").unwrap();
        let equipment = vec![
            equipment("ItemDeviationRod", "rodofdeviation", ""),
            equipment("ItemSupermutationRod", "supermutationrod", ""),
        ];
        let entities = vec![
            entity("EntityDeviantCow", "deviant_cow", "EntityDeviantMob"),
            entity("EntityDeviantPig", "deviant_pig", "EntityDeviantMob"),
            entity("EntityAzross", "azross", "EntityDeviantPrime"),
        ];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.deviator_items.len(), 2);
        let deviation = report.deviator_items.iter().find(|item| item.registry_name == "rodofdeviation").unwrap();
        assert!(deviation.deviates);
        assert_eq!(deviation.transforms.len(), 2);
        let supermutation = report.deviator_items.iter().find(|item| item.registry_name == "supermutationrod").unwrap();
        assert!(supermutation.supermutates);
        assert_eq!(supermutation.prime_deviants, vec!["EntityAzross"]);
    }

    #[test]
    fn discovers_relocator_using_stored_entity_classes_and_capture_deploy_flow() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"),
            "class EntityDeviantMob extends EntityMultipleLives {}").unwrap();
        fs::write(temp.path().join("EntityDeviantCow.java"),
            "class EntityDeviantCow extends EntityDeviantMob {}").unwrap();
        fs::write(temp.path().join("ItemCreatureRelocator.java"), r#"
            class ItemCreatureRelocator extends Item {
                private List<Class<? extends EntityLiving>> stored = new ArrayList<>();
                void use(World world, Player player) {
                    EntityCapture capture = new EntityCapture(world, player);
                    EntityDeploy deploy = new EntityDeploy(world, player);
                    deploy.giveList(this.stored);
                    this.stored.clear();
                }
                void passDeviantList(List<Class<? extends EntityLiving>> newList) {
                    this.stored.addAll(newList);
                }
            }
        "#).unwrap();
        let equipment = vec![equipment("ItemCreatureRelocator", "creature_relocator", "")];
        let entities = vec![entity("EntityDeviantCow", "deviant_cow", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.deviant_relocator_items.len(), 1);
        assert_eq!(report.deviant_relocator_items[0].registry_name, "creature_relocator");
        assert!(report.needs_mob_event_handlers());
    }

    #[test]
    fn recovers_species_supermutation_movement_and_ranged_attack_scaling() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("IDeviator.java"), r#"
            interface IDeviator {
                boolean superMutateCreature() { }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"),
            "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantBear.java"), r#"
            class EntityDeviantBear extends EntityDeviantMob {
                public void updateSupermutationAI() {
                    this.func_110148_a(SharedMonsterAttributes.field_111263_d)
                        .func_111128_a(0.54 + 0.3 * (double)this.getMutation());
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantSlime.java"), r#"
            class EntityDeviantSlime extends EntityDeviantMob {
                public void updateSupermutationAI() {
                    this.func_110148_a(SharedMonsterAttributes.field_111263_d)
                        .func_111128_a(0.35 + 0.07 * (double)this.getMutation());
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantGhast.java"), r#"
            class EntityDeviantGhast extends EntityDeviantMob {
                protected EntityAIFloatAttack createShootAI() {
                    return new EntityAIFloatAttack(this,
                        (world, parent, x, y, z, strength) -> new EntityDeviantFireball(world, parent, x, y, z, 8, 4.0F),
                        SoundEvents.GHAST_SHOOT, 8);
                }
                public void updateSupermutationAI() {
                    ((EntityAIFloatAttack) ai).updateDelay(10 - 2 * this.getMutation());
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"),
            "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { this.superMutateCreature(); return true; } }"
        ).unwrap();
        let equipment = vec![equipment("ItemSupermutationRod", "supermutationrod", "")];
        let entities = vec![
            entity("EntityDeviantBear", "deviant_bear", "EntityDeviantMob"),
            entity("EntityDeviantSlime", "deviant_slime", "EntityDeviantMob"),
            entity("EntityDeviantGhast", "deviant_ghast", "EntityDeviantMob"),
        ];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.supermutation_ai.len(), 3);
        let bear = report.supermutation_ai.iter().find(|entry| entry.entity_class == "EntityDeviantBear").unwrap();
        assert_eq!(bear.movement_speed_base, Some(0.54));
        assert_eq!(bear.movement_speed_per_mutation, Some(0.3));
        let slime = report.supermutation_ai.iter().find(|entry| entry.entity_class == "EntityDeviantSlime").unwrap();
        assert_eq!(slime.movement_speed_base, Some(0.35));
        assert_eq!(slime.movement_speed_per_mutation, Some(0.07));
        let ghast = report.supermutation_ai.iter().find(|entry| entry.entity_class == "EntityDeviantGhast").unwrap();
        assert_eq!(ghast.ranged_attack_delay_base, Some(10.0));
        assert_eq!(ghast.ranged_attack_delay_per_mutation, Some(-2.0));
        assert_eq!(ghast.ranged_attack_delay_default, Some(8.0));
        assert_eq!(ghast.ranged_projectile_class.as_deref(), Some("EntityDeviantFireball"));
        assert_eq!(ghast.ranged_projectile_explosion_power, Some(4));
        assert_eq!(ghast.ranged_projectile_damage_divisor, Some(8));
        assert!(report.warnings.iter().any(|warning| warning.contains("mutable NeoForge goal adapter")));
    }

    #[test]
    fn recovers_analyzer_charge_requirements_and_species_input_output_trade() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("ItemDNAAnalyzer.java"), r#"
            class ItemDNAAnalyzer extends Item {
                ActionResult use(World worldIn, Player playerIn, Hand handIn) {
                    for (EntityLiving li : worldIn.getEntities(playerIn.getBoundingBox().inflate(12.0D))) {
                        if (li instanceof EntityCreeper) foundCreeper = true;
                        if (li instanceof EntitySkeleton) foundSkeleton = true;
                        if (li instanceof EntityChicken) foundChicken = true;
                        if (li instanceof EntityCow) foundCow = true;
                        if (li instanceof EntityEnderman) foundEnderman = true;
                    }
                    if (foundCreeper && foundSkeleton && foundChicken && foundCow && foundEnderman) {
                        player.setItemInHand(handIn, new ItemStack(ItemInit.variantAnalyzerFull, 1));
                        EntityLostDeviant dev = new EntityLostDeviant(worldIn);
                        dev.setPos(li.getX(), li.getY(), li.getZ());
                        li.discard();
                    }
                    return null;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"), "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantCow.java"), r#"
            class EntityDeviantCow extends EntityDeviantMob {
                protected Item playerInput() { return ItemInit.mechanicalPowerCell; }
                protected Item mutantOutput() { return ItemInit.superchargedCell; }
            }
        "#).unwrap();
        let fields = BTreeMap::from([
            ("variantAnalyzerFull".to_owned(), BTreeSet::from(["variantanalyzerfull".to_owned()])),
            ("mechanicalPowerCell".to_owned(), BTreeSet::from(["mechanicalpowercell".to_owned()])),
            ("superchargedCell".to_owned(), BTreeSet::from(["superchargedcell".to_owned()])),
        ]);
        let equipment = vec![equipment("ItemDNAAnalyzer", "variantanalyzerempty", "")];
        let entities = vec![entity("EntityDeviantCow", "deviant_cow", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &fields, &entities
        );
        assert_eq!(report.analyzers.len(), 1);
        assert_eq!(report.analyzers[0].charged_item, "variantanalyzerfull");
        assert_eq!(report.analyzers[0].scan_radius, 12.0);
        assert_eq!(report.analyzers[0].required_entity_classes.len(), 5);
        assert_eq!(report.deviant_entity_inputs.len(), 1);
        assert_eq!(report.deviant_entity_inputs[0].input_item, "mechanicalpowercell");
        assert_eq!(report.deviant_entity_inputs[0].output_item, "superchargedcell");
    }

    #[test]
    fn recovers_simple_block_item_rewards_and_blockstate_replacements() {
        let fields = BTreeMap::from([
            ("darkGift".to_owned(), BTreeSet::from(["dark_gift".to_owned()])),
            ("bonusDust".to_owned(), BTreeSet::from(["bonus_dust".to_owned()])),
            ("vacuumContainer".to_owned(), BTreeSet::from(["vacuum_container".to_owned()])),
            ("voidVacuum".to_owned(), BTreeSet::from(["void_vacuum".to_owned()])),
        ]);
        let present = BlockSource {
            class_name: "BlockPresent".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "present".to_owned(),
            source_path: "BlockPresent.java".to_owned(),
            source_text: r#"
                class BlockPresent extends Block {
                    boolean func_180639_a(World worldIn, BlockPos pos, State state, Player player, Hand hand) {
                        if (!worldIn.isRemote) {
                            player.addItemStackToInventory(new ItemStack(ItemInit.darkGift, 4));
                            player.addItemStackToInventory(new ItemStack(ItemInit.bonusDust, 2));
                            worldIn.func_175698_g(pos);
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        };
        let flower = BlockSource {
            class_name: "BlockVoidFlower".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "void_flower".to_owned(),
            source_path: "BlockVoidFlower.java".to_owned(),
            source_text: r#"
                class BlockVoidFlower extends Block {
                    boolean func_180639_a(World worldIn, BlockPos pos, State state, Player player, Hand hand) {
                        if (!playerIn.func_70093_af() && player.getHeldItem(hand).func_77973_b().equals(ItemInit.vacuumContainer)) {
                            worldIn.func_175656_a(pos, BlockInit.voidVacuum.getDefaultState());
                            player.getHeldItem(hand).shrink(1);
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        };
        let (actions, warnings) = scan_legacy_specific_block_interactions(&[present, flower], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(actions.len(), 2);
        let present = actions.iter().find(|action| action.registry_name == "present").unwrap();
        assert_eq!(present.output_item.as_deref(), Some("dark_gift"));
        assert_eq!(present.output_count, 4);
        assert_eq!(present.output_items, vec![
            LegacyBlockInteractionReward { item: "dark_gift".into(), count: 4 },
            LegacyBlockInteractionReward { item: "bonus_dust".into(), count: 2 },
        ]);
        assert!(present.removes_block);
        let flower = actions.iter().find(|action| action.registry_name == "void_flower").unwrap();
        assert_eq!(flower.required_item.as_deref(), Some("vacuum_container"));
        assert_eq!(flower.replacement_block.as_deref(), Some("void_vacuum"));
        assert!(flower.consumes_item);
        assert!(flower.requires_not_sneaking);
    }

    #[test]
    fn skips_block_interactions_that_depend_on_custom_world_predicates() {
        let fields = BTreeMap::from([
            ("unpoweredCell".to_owned(), BTreeSet::from(["unpowered_cell".to_owned()])),
            ("eternoCell".to_owned(), BTreeSet::from(["eterno_cell".to_owned()])),
            ("blightedCore".to_owned(), BTreeSet::from(["blighted_core".to_owned()])),
        ]);
        let charger = BlockSource {
            class_name: "BlockCellCharger".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "cell_charger".to_owned(),
            source_path: "BlockCellCharger.java".to_owned(),
            source_text: r#"
                class BlockCellCharger extends Block {
                    boolean func_180639_a(World world, BlockPos pos, State state, Player player, Hand hand) {
                        if (stack.getItem() == ItemInit.unpoweredCell) {
                            if (world.getBlockState(core).is(BlockInit.blightedCore)) {
                                player.addItemStackToInventory(new ItemStack(ItemInit.eternoCell));
                            }
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        };
        let (actions, warnings) = scan_legacy_specific_block_interactions(&[charger], &fields);
        assert!(actions.is_empty());
        assert_eq!(warnings.len(), 1);
    }


    #[test]
    fn special_harvest_output_count_recovers_constant_and_both_random_expression_orders() {
        assert_eq!(
            legacy_harvest_output_count("int getHarvestAmount() { return 4; }"),
            Some((4, 4))
        );
        assert_eq!(
            legacy_harvest_output_count("int getHarvestCount() { return 2 + world.rand.nextInt(3); }"),
            Some((2, 4))
        );
        assert_eq!(
            legacy_harvest_output_count("int quantityDropped() { return random.nextInt(3) + 2; }"),
            Some((2, 4))
        );
    }

    #[test]
    fn special_harvest_accepts_full_probability_float_suffix() {
        let block = BlockSource {
            class_name: "BlockGuaranteedOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "guaranteed_ore".to_owned(),
            source_path: "BlockGuaranteedOre.java".to_owned(),
            source_text: r#"
                class BlockGuaranteedOre implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) { return true; }
                    Item getToolNeeded() { return ItemInit.orePickaxe; }
                    Item getHarvestResult() { return ItemInit.oreShard; }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {
                        if (world.rand.nextFloat() < 1.0F) {
                            world.setBlockState(pos, BlockInit.oreStone.defaultBlockState());
                        }
                    }
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("orePickaxe".to_owned(), BTreeSet::from(["ore_pickaxe".to_owned()])),
            ("oreShard".to_owned(), BTreeSet::from(["ore_shard".to_owned()])),
            ("oreStone".to_owned(), BTreeSet::from(["ore_stone".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(harvests[0].runtime_supported);
        assert_eq!((harvests[0].replacement_chance_denominator,
            harvests[0].replacement_chance_numerator), (10_000, 10_000));
    }

    #[test]
    fn special_harvest_does_not_claim_unsupported_dynamic_yield_as_one_item() {
        let block = BlockSource {
            class_name: "BlockVoidOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "void_ore".to_owned(),
            source_path: "BlockVoidOre.java".to_owned(),
            source_text: r#"
                class BlockVoidOre implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) { return true; }
                    Item getToolNeeded() { return ItemInit.voidPickaxe; }
                    Item getHarvestResult() { return ItemInit.voidShard; }
                    int getHarvestAmount() { return getMutation() + 1; }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {}
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("voidPickaxe".to_owned(), BTreeSet::from(["void_pickaxe".to_owned()])),
            ("voidShard".to_owned(), BTreeSet::from(["void_shard".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert_eq!(harvests.len(), 1);
        assert!(!harvests[0].runtime_supported);
        assert!(warnings.iter().any(|warning| warning.contains("unsupported harvest-result quantity")));
    }

    #[test]
    fn special_harvest_integer_equality_keeps_one_in_n_probability() {
        let block = BlockSource {
            class_name: "BlockVoidOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "void_ore".to_owned(),
            source_path: "BlockVoidOre.java".to_owned(),
            source_text: r#"
                class BlockVoidOre implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) { return true; }
                    Item getToolNeeded() { return ItemInit.voidPickaxe; }
                    Item getHarvestResult() { return ItemInit.voidShard; }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {
                        if (world.rand.nextInt(10) == 0) {
                            world.setBlockState(pos, BlockInit.voidStone.defaultBlockState());
                        }
                    }
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("voidPickaxe".to_owned(), BTreeSet::from(["void_pickaxe".to_owned()])),
            ("voidShard".to_owned(), BTreeSet::from(["void_shard".to_owned()])),
            ("voidStone".to_owned(), BTreeSet::from(["void_stone".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(harvests.len(), 1);
        assert!(harvests[0].runtime_supported);
        assert_eq!(harvests[0].replacement_chance_denominator, 10);
        assert_eq!(harvests[0].replacement_chance_numerator, 1);
    }

    #[test]
    fn special_harvest_accepts_fractional_replacement_probability() {
        let block = BlockSource {
            class_name: "BlockVoidOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "void_ore".to_owned(),
            source_path: "BlockVoidOre.java".to_owned(),
            source_text: r#"
                class BlockVoidOre implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) { return true; }
                    Item getToolNeeded() { return ItemInit.voidPickaxe; }
                    Item getHarvestResult() { return ItemInit.voidShard; }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {
                        if (world.rand.nextFloat() < 0.25F) {
                            world.setBlockState(pos, BlockInit.voidStone.defaultBlockState());
                        }
                    }
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("voidPickaxe".to_owned(), BTreeSet::from(["void_pickaxe".to_owned()])),
            ("voidShard".to_owned(), BTreeSet::from(["void_shard".to_owned()])),
            ("voidStone".to_owned(), BTreeSet::from(["void_stone".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(harvests.len(), 1);
        assert!(harvests[0].runtime_supported);
        assert_eq!(harvests[0].replacement_chance_denominator, 10_000);
        assert_eq!(harvests[0].replacement_chance_numerator, 2_500);
    }

    #[test]
    fn recovers_bool_state_special_harvest_with_randomized_replacement() {
        let block = BlockSource {
            class_name: "BlockAtomiteOre".to_owned(),
            superclass: "BlockBasicBoolState".to_owned(),
            registry_name: "atomite_ore".to_owned(),
            source_path: "BlockAtomiteOre.java".to_owned(),
            source_text: r#"
                class BlockAtomiteOre extends BlockBasicBoolState implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) {
                        return this.func_176201_c(world.getBlockState(pos)) == 1
                            && player.getOffhandItem().getItem() == ItemInit.nightmarePickaxe;
                    }
                    Item getToolNeeded() { return ItemInit.nightmarePickaxe; }
                    Item getHarvestResult() { return ItemInit.atomiteFragments; }
                    int getHarvestAmount() { return 2 + world.rand.nextInt(3); }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {
                        if (world.rand.nextInt(10) < 3) {
                            world.setBlockState(pos, BlockInit.murkstone.defaultBlockState());
                        }
                    }
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("nightmarePickaxe".to_owned(), BTreeSet::from(["nightmare_pickaxe".to_owned()])),
            ("atomiteFragments".to_owned(), BTreeSet::from(["atomite_fragments".to_owned()])),
            ("murkstone".to_owned(), BTreeSet::from(["murkstone".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(harvests.len(), 1);
        let harvest = &harvests[0];
        assert!(harvest.runtime_supported);
        assert!(!harvest.always_harvestable);
        assert_eq!(harvest.required_metadata, Some(1));
        assert_eq!(harvest.required_state_property.as_deref(), Some("active"));
        assert_eq!(harvest.required_state_value, Some(true));
        assert_eq!(harvest.required_item.as_deref(), Some("nightmare_pickaxe"));
        assert_eq!(harvest.output_item.as_deref(), Some("atomite_fragments"));
        assert!(harvest.required_item_offhand);
        assert_eq!((harvest.output_min_count, harvest.output_max_count), (2, 4));
        assert_eq!(harvest.replacement_block.as_deref(), Some("murkstone"));
        assert_eq!(harvest.replacement_chance_denominator, 10);
        assert_eq!(harvest.replacement_chance_numerator, 3);
    }

    #[test]
    fn recovers_deviant_attack_divisor_that_decreases_with_mutation() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"), "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantPiglin.java"), r#"
            class EntityDeviantPiglin extends EntityDeviantMob {
                public boolean func_70652_k(Entity target) {
                    boolean hit = super.func_70652_k(target);
                    IMaxAttack.dealMaxHealth(this, target, 4 - getMutation());
                    return hit;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"), r#"
            class ItemSupermutationRod extends Item {
                public boolean onLeftClickEntity() {
                    superMutateCreature();
                    return true;
                }
            }
        "#).unwrap();
        let equipment = vec![equipment("ItemSupermutationRod", "supermutationrod", "")];
        let entities = vec![entity("EntityDeviantPiglin", "deviant_piglin", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.deviator_items.len(), 1);
        assert!(report.deviator_items[0].supermutates);
        assert_eq!(report.mutation_attacks.len(), 1);
        assert_eq!(report.mutation_attacks[0].divisor_base, 4.0);
        assert_eq!(report.mutation_attacks[0].divisor_per_mutation, -1.0);
    }

    #[test]
    fn recovers_mutation_scaled_true_damage_from_target_max_health() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"),
            "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantHusk.java"), r#"
            class EntityDeviantHusk extends EntityDeviantMob {
                public boolean func_70652_k(Entity target) {
                    boolean hit = super.func_70652_k(target);
                    IMaxAttack.dealTrueDamage(this, this.func_70638_az(),
                        this.func_70638_az().func_110138_aP()
                            * (0.5F + 0.2F * (float)this.getMutation()));
                    return hit;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"),
            "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { this.superMutateCreature(); return true; } }"
        ).unwrap();
        let equipment = vec![equipment("ItemSupermutationRod", "supermutationrod", "")];
        let entities = vec![entity("EntityDeviantHusk", "deviant_husk", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.mutation_attacks.len(), 1);
        let attack = &report.mutation_attacks[0];
        assert!(attack.deals_true_damage);
        assert_eq!(attack.divisor_base, 0.5);
        assert_eq!(attack.divisor_per_mutation, 0.2);
    }

    #[test]
    fn recovers_constant_max_health_attacks_on_deviants() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"),
            "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantGolem.java"), r#"
            class EntityDeviantGolem extends EntityDeviantMob {
                public boolean func_70652_k(Entity target) {
                    IMaxAttack.dealMaxHealth(this, target, 2);
                    return true;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"),
            "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { this.superMutateCreature(); return true; } }"
        ).unwrap();
        let equipment = vec![equipment("ItemSupermutationRod", "supermutationrod", "")];
        let entities = vec![entity("EntityDeviantGolem", "deviant_golem", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.mutation_attacks.len(), 1);
        assert!(!report.mutation_attacks[0].deals_true_damage);
        assert_eq!(report.mutation_attacks[0].divisor_base, 2.0);
        assert_eq!(report.mutation_attacks[0].divisor_per_mutation, 0.0);
    }

    #[test]
    fn recovers_compiled_lost_infinity_deviant_max_health_attack() {
        let temp = tempdir().unwrap();
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity");
        let mut class_paths = BTreeMap::new();
        class_paths.insert(
            "EntityDeviantMob".to_owned(),
            fixture_root.join("mob/entity/base/EntityDeviantMob.class"),
        );
        class_paths.insert(
            "EntityDeviantPiglin".to_owned(),
            fixture_root.join("mob/entity/deviant/EntityDeviantPiglin.class"),
        );
        let equipment = vec![equipment(
            "ItemSupermutationRod",
            "supermutationrod",
            "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { superMutateCreature(); return true; } }",
        )];
        let entities = vec![entity(
            "EntityDeviantPiglin", "deviant_piglin", "EntityDeviantMob"
        )];
        let report = scan_legacy_mob_interactions_with_compiled(
            &[temp.path().to_path_buf()],
            &equipment,
            &BTreeMap::new(),
            &entities,
            &class_paths,
        );
        let attack = report.mutation_attacks.iter()
            .find(|attack| attack.entity_class == "EntityDeviantPiglin")
            .expect("compiled Piglin attack should be recovered");
        assert!(!attack.deals_true_damage);
        assert_eq!(attack.divisor_base, 4.0);
        assert_eq!(attack.divisor_per_mutation, -1.0);
    }

    #[test]
    fn parses_leading_decimal_supermutation_ai_expressions() {
        assert_eq!(
            parse_linear_mutation_expression("0.54 + 0.3 * (double)this.getMutation()"),
            Some((0.54, 0.3))
        );
        assert_eq!(
            parse_linear_mutation_expression(".35 + .07 * getMutation()"),
            Some((0.35, 0.07))
        );
    }
    #[test]
    fn recognizes_reversed_owner_conditional_damage_predicate() {
        let temp = tempdir().unwrap();
        let source = r#"
            class EntityOwnedGuardian implements IConditionalDamage {
                boolean canBeDamaged(Entity attacker) {
                    return this.owner == attacker;
                }
            }
        "#;
        fs::write(temp.path().join("EntityOwnedGuardian.java"), source).unwrap();
        let report = scan_legacy_mob_interactions_with_compiled(
            &[temp.path().to_path_buf()],
            &[],
            &BTreeMap::new(),
            &[entity("EntityOwnedGuardian", "owned_guardian", "EntityLiving")],
            &BTreeMap::new(),
        );
        let hooks = report.max_attack_entity_hooks.iter()
            .find(|hooks| hooks.entity_class == "EntityOwnedGuardian")
            .expect("owner predicate should be preserved");
        assert_eq!(hooks.conditional_damage_owner_only, Some(true));
        assert!(report.conditional_damage_immune_entity_classes.is_empty());
    }

    #[test]
    fn recovers_compiled_single_block_projectile_reward_and_removal() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/EntityImpactProjectile".into())), // 1
                Some(ConstantPoolEntry::Class { name_index: 1 }), // 2
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())), // 3
                Some(ConstantPoolEntry::Class { name_index: 3 }), // 4
                Some(ConstantPoolEntry::Utf8("test/BlockInit".into())), // 5
                Some(ConstantPoolEntry::Class { name_index: 5 }), // 6
                Some(ConstantPoolEntry::Utf8("test/ItemInit".into())), // 7
                Some(ConstantPoolEntry::Class { name_index: 7 }), // 8
                Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into())), // 9
                Some(ConstantPoolEntry::Class { name_index: 9 }), // 10
                Some(ConstantPoolEntry::Utf8("net/minecraft/entity/item/EntityItem".into())), // 11
                Some(ConstantPoolEntry::Class { name_index: 11 }), // 12
                Some(ConstantPoolEntry::Utf8("net/minecraft/world/WorldServer".into())), // 13
                Some(ConstantPoolEntry::Class { name_index: 13 }), // 14
                Some(ConstantPoolEntry::Utf8("ore".into())), // 15
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/block/Block;".into())), // 16
                Some(ConstantPoolEntry::NameAndType { name_index: 15, descriptor_index: 16 }), // 17
                Some(ConstantPoolEntry::Fieldref { class_index: 6, name_and_type_index: 17 }), // 18
                Some(ConstantPoolEntry::Utf8("dust".into())), // 19
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/item/Item;".into())), // 20
                Some(ConstantPoolEntry::NameAndType { name_index: 19, descriptor_index: 20 }), // 21
                Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 21 }), // 22
                Some(ConstantPoolEntry::Utf8("<init>".into())), // 23
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;I)V".into())), // 24
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 24 }), // 25
                Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 25 }), // 26
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/world/World;DDDLnet/minecraft/item/ItemStack;)V".into())), // 27
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 27 }), // 28
                Some(ConstantPoolEntry::Methodref { class_index: 12, name_and_type_index: 28 }), // 29
                Some(ConstantPoolEntry::Utf8("spawnEntity".into())), // 30
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/entity/Entity;)Z".into())), // 31
                Some(ConstantPoolEntry::NameAndType { name_index: 30, descriptor_index: 31 }), // 32
                Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 32 }), // 33
                Some(ConstantPoolEntry::Utf8("setBlockToAir".into())), // 34
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/util/BlockPos;)Z".into())), // 35
                Some(ConstantPoolEntry::NameAndType { name_index: 34, descriptor_index: 35 }), // 36
                Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 36 }), // 37
                Some(ConstantPoolEntry::Utf8("deep_ore".into())), // 38
                Some(ConstantPoolEntry::NameAndType { name_index: 38, descriptor_index: 16 }), // 39
                Some(ConstantPoolEntry::Fieldref { class_index: 6, name_and_type_index: 39 }), // 40
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "func_70184_a".into(),
                descriptor: "(Lnet/minecraft/util/MovingObjectPosition;)V".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 8,
                    max_locals: 2,
                    code: vec![
                        0xbb, 0, 12, 0x59,
                        0xbb, 0, 10, 0x59, 0xb2, 0, 22, 0x10, 4, 0xb7, 0, 26,
                        0xb7, 0, 29,
                        0xb6, 0, 33,
                        0xb2, 0, 18,
                        0xb6, 0, 37,
                        0xb1,
                    ],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let source_entity = entity(
            "EntityImpactProjectile", "sample:impact_projectile", "EntityThrowable"
        );
        let fields = BTreeMap::from([
            ("ore".to_owned(), BTreeSet::from(["stone_ore".to_owned()])),
            ("deep_ore".to_owned(), BTreeSet::from(["deep_ore".to_owned()])),
            ("dust".to_owned(), BTreeSet::from(["raw_dust".to_owned()])),
        ]);
        let drops = discover_compiled_projectile_block_drops(&source_entity, &class, &fields);
        assert_eq!(drops.len(), 1);
        assert_eq!(drops[0].projectile_registry_name, "impact_projectile");
        assert_eq!(drops[0].required_block_registry_name, "sample:stone_ore");
        assert_eq!(drops[0].drop_item_registry_name, "raw_dust");
        assert_eq!(drops[0].drop_count, 4);
        assert!(drops[0].removes_block);

        // Compiled handlers with multiple distinct block targets do not
        // receive a guessed cross-product of every block and every drop.
        let mut ambiguous = class.clone();
        ambiguous.methods[0].code.as_mut().unwrap().code.splice(
            25..25,
            [0xb2, 0, 40],
        );
        assert!(discover_compiled_projectile_block_drops(
            &source_entity, &ambiguous, &fields
        ).is_empty());
    }



    fn compiled_projectile_fixture_class() -> ClassFile {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};
        ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/EntityImpactProjectile".into())), // 1
                Some(ConstantPoolEntry::Class { name_index: 1 }), // 2
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())), // 3
                Some(ConstantPoolEntry::Class { name_index: 3 }), // 4
                Some(ConstantPoolEntry::Utf8("test/BlockInit".into())), // 5
                Some(ConstantPoolEntry::Class { name_index: 5 }), // 6
                Some(ConstantPoolEntry::Utf8("test/ItemInit".into())), // 7
                Some(ConstantPoolEntry::Class { name_index: 7 }), // 8
                Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into())), // 9
                Some(ConstantPoolEntry::Class { name_index: 9 }), // 10
                Some(ConstantPoolEntry::Utf8("net/minecraft/entity/item/EntityItem".into())), // 11
                Some(ConstantPoolEntry::Class { name_index: 11 }), // 12
                Some(ConstantPoolEntry::Utf8("net/minecraft/world/WorldServer".into())), // 13
                Some(ConstantPoolEntry::Class { name_index: 13 }), // 14
                Some(ConstantPoolEntry::Utf8("ore".into())), // 15
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/block/Block;".into())), // 16
                Some(ConstantPoolEntry::NameAndType { name_index: 15, descriptor_index: 16 }), // 17
                Some(ConstantPoolEntry::Fieldref { class_index: 6, name_and_type_index: 17 }), // 18
                Some(ConstantPoolEntry::Utf8("dust".into())), // 19
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/item/Item;".into())), // 20
                Some(ConstantPoolEntry::NameAndType { name_index: 19, descriptor_index: 20 }), // 21
                Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 21 }), // 22
                Some(ConstantPoolEntry::Utf8("<init>".into())), // 23
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;I)V".into())), // 24
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 24 }), // 25
                Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 25 }), // 26
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/world/World;DDDLnet/minecraft/item/ItemStack;)V".into())), // 27
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 27 }), // 28
                Some(ConstantPoolEntry::Methodref { class_index: 12, name_and_type_index: 28 }), // 29
                Some(ConstantPoolEntry::Utf8("spawnEntity".into())), // 30
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/entity/Entity;)Z".into())), // 31
                Some(ConstantPoolEntry::NameAndType { name_index: 30, descriptor_index: 31 }), // 32
                Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 32 }), // 33
                Some(ConstantPoolEntry::Utf8("setBlockToAir".into())), // 34
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/util/BlockPos;)Z".into())), // 35
                Some(ConstantPoolEntry::NameAndType { name_index: 34, descriptor_index: 35 }), // 36
                Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 36 }), // 37
                Some(ConstantPoolEntry::Utf8("deep_ore".into())), // 38
                Some(ConstantPoolEntry::NameAndType { name_index: 38, descriptor_index: 16 }), // 39
                Some(ConstantPoolEntry::Fieldref { class_index: 6, name_and_type_index: 39 }), // 40
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "func_70184_a".into(),
                descriptor: "(Lnet/minecraft/util/MovingObjectPosition;)V".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 8,
                    max_locals: 2,
                    code: vec![0xb1],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        }
    }


    #[test]
    fn recovers_compiled_float_attack_default_delay_from_constructor_overloads() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        fn attack_class(descriptor: &str, code: Vec<u8>) -> ClassFile {
            let mut pool = vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/AttackFactory".into())), // 1
                Some(ConstantPoolEntry::Class { name_index: 1 }), // 2
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())), // 3
                Some(ConstantPoolEntry::Class { name_index: 3 }), // 4
                Some(ConstantPoolEntry::Utf8("net/minecraft/entity/ai/EntityAIFloatAttack".into())), // 5
                Some(ConstantPoolEntry::Class { name_index: 5 }), // 6
                Some(ConstantPoolEntry::Utf8("<init>".into())), // 7
                Some(ConstantPoolEntry::Utf8(descriptor.to_owned())), // 8
                Some(ConstantPoolEntry::NameAndType { name_index: 7, descriptor_index: 8 }), // 9
                Some(ConstantPoolEntry::Methodref { class_index: 6, name_and_type_index: 9 }), // 10
            ];
            if descriptor.contains("FF") {
                pool.push(Some(ConstantPoolEntry::Float(8.0))); // 11
            }
            ClassFile {
                minor_version: 0,
                major_version: 52,
                access_flags: 0,
                this_class: 2,
                super_class: 4,
                interfaces: Vec::new(),
                constant_pool: pool,
                fields: Vec::new(),
                methods: vec![MemberInfo {
                    access_flags: 0x0001,
                    name: "createShootAI".into(),
                    descriptor: "()V".into(),
                    attributes: Vec::new(),
                    code: Some(CodeAttribute {
                        max_stack: 8,
                        max_locals: 2,
                        code,
                        exception_table: Vec::new(),
                        attributes: Vec::new(),
                        line_numbers: Vec::new(),
                    }),
                }],
                attributes: Vec::new(),
                bootstrap_methods: Vec::new(),
            }
        }

        let six_arg = attack_class(
            "(Ltest/Mob;Ltest/Factory;FFLnet/minecraft/util/SoundEvent;Lnet/minecraft/util/SoundEvent;)V",
            vec![0x10, 30, 0x12, 11, 0xb7, 0, 10, 0xb1],
        );
        assert_eq!(compiled_float_attack_delay_default(&six_arg), Some(30.0));

        let four_arg = attack_class(
            "(Ltest/Mob;Ltest/Factory;Lnet/minecraft/util/SoundEvent;I)V",
            vec![0x10, 45, 0xb7, 0, 10, 0xb1],
        );
        assert_eq!(compiled_float_attack_delay_default(&four_arg), Some(45.0));

        let short_overload = attack_class(
            "(Ltest/Mob;Ltest/Factory;)V",
            vec![0xb7, 0, 10, 0xb1],
        );
        assert_eq!(compiled_float_attack_delay_default(&short_overload), Some(20.0));

        let dynamic_delay = attack_class(
            "(Ltest/Mob;Ltest/Factory;FFLnet/minecraft/util/SoundEvent;Lnet/minecraft/util/SoundEvent;)V",
            vec![0x2a, 0x2b, 0x15, 2, 0x12, 11, 0xb7, 0, 10, 0xb1],
        );
        assert_eq!(compiled_float_attack_delay_default(&dynamic_delay), None);
    }

    #[test]
    fn recovers_compiled_projectile_rewards_from_independent_block_branches() {
        use crate::bytecode::ConstantPoolEntry;

        let mut class = compiled_projectile_fixture_class();
        // Add ItemInit.gem as a second output independent from ItemInit.dust.
        class.constant_pool.extend([
            Some(ConstantPoolEntry::Utf8("gem".into())), // 41
            Some(ConstantPoolEntry::NameAndType { name_index: 41, descriptor_index: 20 }), // 42
            Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 42 }), // 43
            Some(ConstantPoolEntry::Utf8("net/minecraft/init/Blocks".into())), // 44
            Some(ConstantPoolEntry::Class { name_index: 44 }), // 45
            Some(ConstantPoolEntry::Utf8("field_150348_b".into())), // 46
            Some(ConstantPoolEntry::NameAndType { name_index: 46, descriptor_index: 16 }), // 47
            Some(ConstantPoolEntry::Fieldref { class_index: 45, name_and_type_index: 47 }), // 48
            Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;II)V".into())), // 49
            Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 49 }), // 50
            Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 50 }), // 51
            Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;)V".into())), // 52
            Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 52 }), // 53
            Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 53 }), // 54
            Some(ConstantPoolEntry::Utf8("net/minecraft/world/World".into())), // 55
            Some(ConstantPoolEntry::Class { name_index: 55 }), // 56
            Some(ConstantPoolEntry::NameAndType { name_index: 30, descriptor_index: 31 }), // 57
            Some(ConstantPoolEntry::Methodref { class_index: 56, name_and_type_index: 57 }), // 58
            Some(ConstantPoolEntry::Integer(12)), // 59
        ]);

        fn append_spawned_stack(
            code: &mut Vec<u8>,
            item_field: u16,
            amount: &[u8],
            stack_constructor: u16,
            spawn_method: u16,
        ) {
            code.extend([0xbb, 0, 12, 0x59, 0xbb, 0, 10, 0x59]);
            code.extend([0xb2, (item_field >> 8) as u8, item_field as u8]);
            code.extend_from_slice(amount);
            code.extend([
                0xb7, (stack_constructor >> 8) as u8, stack_constructor as u8,
                0xb7, 0, 29,
                0xb6, (spawn_method >> 8) as u8, spawn_method as u8,
            ]);
        }

        fn append_guarded_block(
            code: &mut Vec<u8>,
            block_field: u16,
            rewards: &[(u16, Vec<u8>, u16, u16)],
            removes_block: bool,
        ) {
            code.extend([0xb2, (block_field >> 8) as u8, block_field as u8, 0x01]);
            let branch_offset = code.len();
            code.extend([0xa6, 0, 0]); // IF_ACMPNE -> next independent block check
            for (item_field, amount, stack_constructor, spawn_method) in rewards {
                append_spawned_stack(
                    code, *item_field, amount, *stack_constructor, *spawn_method
                );
            }
            if removes_block {
                code.extend([
                    0xb2, (block_field >> 8) as u8, block_field as u8,
                    0xb6, 0, 37, // setBlockToAir
                ]);
            }
            let displacement = (code.len() as i32 - branch_offset as i32) as i16;
            code[branch_offset + 1..branch_offset + 3]
                .copy_from_slice(&displacement.to_be_bytes());
        }

        fn append_taken_guarded_block(
            code: &mut Vec<u8>,
            block_field: u16,
            rewards: &[(u16, Vec<u8>, u16, u16)],
            removes_block: bool,
        ) {
            code.extend([0xb2, (block_field >> 8) as u8, block_field as u8, 0x01]);
            let branch_offset = code.len();
            code.extend([0xa5, 0, 0]); // IF_ACMPEQ -> matching reward body
            let skip_offset = code.len();
            code.extend([0xa7, 0, 0]); // non-match skips the body
            let body_offset = code.len();
            for (item_field, amount, stack_constructor, spawn_method) in rewards {
                append_spawned_stack(
                    code, *item_field, amount, *stack_constructor, *spawn_method
                );
            }
            if removes_block {
                code.extend([
                    0xb2, (block_field >> 8) as u8, block_field as u8,
                    0xb6, 0, 37, // setBlockToAir
                ]);
            }
            let exit_offset = code.len();
            code.extend([0xa7, 0, 0]); // matching body rejoins after the case
            let end_offset = code.len();
            let matching_displacement = (body_offset as i32 - branch_offset as i32) as i16;
            code[branch_offset + 1..branch_offset + 3]
                .copy_from_slice(&matching_displacement.to_be_bytes());
            let skip_displacement = (end_offset as i32 - skip_offset as i32) as i16;
            code[skip_offset + 1..skip_offset + 3]
                .copy_from_slice(&skip_displacement.to_be_bytes());
            let exit_displacement = (end_offset as i32 - exit_offset as i32) as i16;
            code[exit_offset + 1..exit_offset + 3]
                .copy_from_slice(&exit_displacement.to_be_bytes());
        }

        let mut bytecode = Vec::new();
        append_guarded_block(&mut bytecode, 18, &[
            (22, vec![0x10, 4], 26, 33), // BIPUSH count, WorldServer spawn
            (43, vec![0x04], 26, 33),    // ICONST_1 second reward
        ], true);
        append_guarded_block(&mut bytecode, 40, &[
            (43, vec![0x05], 26, 33),    // ICONST_2
        ], true);
        append_taken_guarded_block(&mut bytecode, 18, &[
            (43, vec![0x10, 3, 0x04], 51, 33), // BIPUSH 3 + metadata through IF_ACMPEQ
        ], true);
        append_guarded_block(&mut bytecode, 40, &[
            (22, vec![0x12, 59, 0x03], 51, 33), // LDC 12, metadata ICONST_0, three-arg ItemStack
        ], true);
        append_guarded_block(&mut bytecode, 48, &[
            (43, Vec::new(), 54, 58), // one-arg ItemStack, vanilla Blocks, World.spawnEntity
        ], false);
        bytecode.push(0xb1); // RETURN
        class.methods[0].code.as_mut().unwrap().code = bytecode;

        let source_entity = entity(
            "EntityImpactProjectile", "sample:impact_projectile", "EntityThrowable"
        );
        let fields = BTreeMap::from([
            ("ore".to_owned(), BTreeSet::from(["stone_ore".to_owned()])),
            ("deep_ore".to_owned(), BTreeSet::from(["deep_ore".to_owned()])),
            ("dust".to_owned(), BTreeSet::from(["raw_dust".to_owned()])),
            ("gem".to_owned(), BTreeSet::from(["raw_gem".to_owned()])),
        ]);
        let drops = discover_compiled_projectile_block_drops(&source_entity, &class, &fields);
        assert_eq!(drops.len(), 6);

        let ore_dust = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:stone_ore"
                && drop.drop_item_registry_name == "raw_dust"
        }).expect("ore branch must retain its dust drop");
        assert_eq!(ore_dust.drop_count, 4);
        assert!(ore_dust.removes_block);

        let ore_gem = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:stone_ore"
                && drop.drop_item_registry_name == "raw_gem"
        }).expect("second reward in the ore branch must remain attached to that branch");
        assert_eq!(ore_gem.drop_count, 1);

        let deep_ore_gem = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:deep_ore"
                && drop.drop_item_registry_name == "raw_gem"
        }).expect("deep-ore reward must remain attached to its own branch");
        assert_eq!(deep_ore_gem.drop_count, 2);

        let ore_gem_three = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:stone_ore"
                && drop.drop_item_registry_name == "raw_gem"
                && drop.drop_count == 3
        }).expect("IF_ACMPEQ taken branch must be retained as its own guarded case");
        assert!(ore_gem_three.removes_block);

        let deep_ore_large_dust = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:deep_ore"
                && drop.drop_item_registry_name == "raw_dust"
                && drop.drop_count == 12
        }).expect("LDC amounts and the metadata ItemStack constructor must be preserved");
        assert!(deep_ore_large_dust.removes_block);

        let vanilla_stone = drops.iter().find(|drop| {
            drop.required_block_registry_name == "minecraft:stone"
                && drop.drop_item_registry_name == "raw_gem"
                && drop.drop_count == 1
        }).expect("vanilla Blocks and one-argument ItemStack targets must be recovered");
        assert!(!vanilla_stone.removes_block);
        assert!(drops.iter().filter(|drop| {
            drop.required_block_registry_name != "minecraft:stone"
        }).all(|drop| drop.removes_block));
    }

    #[test]
    fn recovers_reversed_entity_reactive_damage_multiplier() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityReactiveArmor.java"), r#"
            class EntityReactiveArmor implements IEntityReactive {
                float hitEffect(Entity attacker, float incomingDamage) {
                    return 0.65F * incomingDamage;
                }
            }
        "#).unwrap();
        let report = scan_legacy_mob_interactions_with_compiled(
            &[temp.path().to_path_buf()],
            &[],
            &BTreeMap::new(),
            &[entity("EntityReactiveArmor", "reactive_armor", "EntityLiving")],
            &BTreeMap::new(),
        );
        let hooks = report.max_attack_entity_hooks.iter()
            .find(|hooks| hooks.entity_class == "EntityReactiveArmor")
            .expect("IEntityReactive should produce a scalar hit hook");
        assert!((hooks.hit_effect_multiplier.unwrap() - 0.65).abs() < 0.0001);
    }

    #[test]
    fn recovers_reversed_compiled_entity_reactive_damage_multiplier() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/EntityReactive".into())),
                Some(ConstantPoolEntry::Class { name_index: 1 }),
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())),
                Some(ConstantPoolEntry::Class { name_index: 3 }),
                Some(ConstantPoolEntry::Float(0.65)),
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "hitEffect".into(),
                descriptor: "(Lnet/minecraft/entity/Entity;F)F".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 2,
                    max_locals: 3,
                    code: vec![0x12, 5, 0x24, 0x6a, 0xae],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        assert!((compiled_hit_effect_multiplier(&class).unwrap() - 0.65).abs() < 0.0001);
    }


    #[test]
    fn compiled_scalar_reactions_evaluate_constant_arithmetic() {
        use crate::bytecode::{CodeAttribute, MemberInfo};

        fn class_with_return(code: Vec<u8>) -> ClassFile {
            ClassFile {
                minor_version: 0,
                major_version: 52,
                access_flags: 0,
                this_class: 2,
                super_class: 4,
                interfaces: Vec::new(),
                constant_pool: vec![
                    None,
                    Some(crate::bytecode::ConstantPoolEntry::Utf8("test/Reaction".into())),
                    Some(crate::bytecode::ConstantPoolEntry::Class { name_index: 1 }),
                    Some(crate::bytecode::ConstantPoolEntry::Utf8("java/lang/Object".into())),
                    Some(crate::bytecode::ConstantPoolEntry::Class { name_index: 3 }),
                ],
                fields: Vec::new(),
                methods: vec![MemberInfo {
                    access_flags: 0x0001,
                    name: "getKnockbackResistance".into(),
                    descriptor: "()F".into(),
                    attributes: Vec::new(),
                    code: Some(CodeAttribute {
                        max_stack: 4,
                        max_locals: 1,
                        code,
                        exception_table: Vec::new(),
                        attributes: Vec::new(),
                        line_numbers: Vec::new(),
                    }),
                }],
                attributes: Vec::new(),
                bootstrap_methods: Vec::new(),
            }
        }

        let cases = [
            // ICONST_3 + ICONST_2, followed by integer addition.
            (vec![0x06, 0x05, 0x60, 0x86, 0xae], 5.0),
            (vec![0x06, 0x05, 0x64, 0x86, 0xae], 1.0),
            (vec![0x06, 0x05, 0x68, 0x86, 0xae], 6.0),
            (vec![0x06, 0x05, 0x6c, 0x86, 0xae], 1.0),
            (vec![0x06, 0x05, 0x70, 0x86, 0xae], 1.0),
            // Float arithmetic, including a computed fractional constant.
            (vec![0x0c, 0x0d, 0x62, 0xae], 3.0),
            (vec![0x0d, 0x0c, 0x66, 0xae], 1.0),
            (vec![0x0d, 0x0c, 0x6a, 0xae], 2.0),
            (vec![0x0c, 0x0d, 0x6e, 0xae], 0.5),
            (vec![0x0d, 0x0c, 0x72, 0xae], 0.0),
            // Double arithmetic, conversion, and unary sign.
            (vec![0x0f, 0x0f, 0x63, 0x90, 0xae], 2.0),
            (vec![0x0c, 0x0d, 0x6e, 0x76, 0xae], -0.5),
        ];

        for (code, expected) in cases {
            let class = class_with_return(code);
            let recovered = compiled_scalar_return(&class, "getKnockbackResistance")
                .expect("constant scalar return should be evaluated");
            assert!(
                (recovered - expected).abs() < 0.0001,
                "expected {expected}, got {recovered}"
            );
        }
    }

    #[test]
    fn compiled_entity_reactive_multiplier_evaluates_constant_expressions() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        fn reaction_class(code: Vec<u8>) -> ClassFile {
            ClassFile {
                minor_version: 0,
                major_version: 52,
                access_flags: 0,
                this_class: 2,
                super_class: 4,
                interfaces: Vec::new(),
                constant_pool: vec![
                    None,
                    Some(ConstantPoolEntry::Utf8("test/EntityReactive".into())),
                    Some(ConstantPoolEntry::Class { name_index: 1 }),
                    Some(ConstantPoolEntry::Utf8("java/lang/Object".into())),
                    Some(ConstantPoolEntry::Class { name_index: 3 }),
                ],
                fields: Vec::new(),
                methods: vec![MemberInfo {
                    access_flags: 0x0001,
                    name: "hitEffect".into(),
                    descriptor: "(Lnet/minecraft/entity/Entity;F)F".into(),
                    attributes: Vec::new(),
                    code: Some(CodeAttribute {
                        max_stack: 4,
                        max_locals: 3,
                        code,
                        exception_table: Vec::new(),
                        attributes: Vec::new(),
                        line_numbers: Vec::new(),
                    }),
                }],
                attributes: Vec::new(),
                bootstrap_methods: Vec::new(),
            }
        }

        // The divisor is folded before the incoming damage load.
        let constant_first = reaction_class(vec![0x0c, 0x0d, 0x6e, 0x24, 0x6a, 0xae]);
        assert!((compiled_hit_effect_multiplier(&constant_first).unwrap() - 0.5).abs() < 0.0001);

        // Equivalent bytecode with the damage load first.
        let damage_first = reaction_class(vec![0x24, 0x0c, 0x0d, 0x6e, 0x6a, 0xae]);
        assert!((compiled_hit_effect_multiplier(&damage_first).unwrap() - 0.5).abs() < 0.0001);

        // Dividing damage by a computed constant is a valid scalar multiplier.
        let divided = reaction_class(vec![0x24, 0x0d, 0x0c, 0x62, 0x6e, 0xae]);
        assert!((compiled_hit_effect_multiplier(&divided).unwrap() - (1.0 / 3.0)).abs() < 0.0001);

        // A constant divided by damage is nonlinear and must not be inferred as
        // a scalar multiplier.
        let reciprocal = reaction_class(vec![0x0c, 0x24, 0x6e, 0xae]);
        assert_eq!(compiled_hit_effect_multiplier(&reciprocal), None);
    }

}
 => {
                let start = self.position;
                self.position += 1;
                while self.chars.get(self.position).is_some_and(|character| {
                    character.is_ascii_alphanumeric() || *character == '_' || *character == '
    let method = class.methods.iter().find(|method| method.name == "canBeDamaged")?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let owner_field_loaded = instructions.iter().enumerate().any(|(index, instruction)| {
        instruction.opcode == 0xb4 && instruction.operands.get(0..2).is_some_and(|bytes| {
            class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
                .is_some_and(|(_, field, _)| field == "owner")
        }) && instructions.iter().skip(index + 1).take(6).any(|candidate| {
            matches!(candidate.opcode, 0xa5 | 0xa6)
        })
    });
    if !owner_field_loaded { return None; }
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xa5 | 0xa6) || instruction.operands.len() < 2 {
            continue;
        }
        let branch = i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i32;
        let target = (instruction.offset as i32).checked_add(branch)?;
        let equality_offset = if instruction.opcode == 0xa5 {
            target
        } else {
            (instruction.offset + 3) as i32
        };
        let start = instructions.iter().position(|candidate| candidate.offset as i32 == equality_offset)?;
        for return_index in start..instructions.len().min(start + 10) {
            if instructions[return_index].opcode == 0xac {
                if return_index == 0 { return None; }
                return compiled_boolean_constant(class, &instructions[return_index - 1]);
            }
            if matches!(instructions[return_index].opcode, 0xa7 | 0xaa | 0xab) { break; }
        }
        if index + 1 >= instructions.len() { break; }
    }
    None
}

fn compiled_combat_numeric_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<f32> {
    match instruction.opcode {
        0x0b => Some(0.0),
        0x0c => Some(1.0),
        0x0d => Some(2.0),
        0x0e => Some(0.0),
        0x0f => Some(1.0),
        0x10 => Some(*instruction.operands.first()? as i8 as f32),
        0x11 if instruction.operands.len() >= 2 =>
            Some(i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as f32),
        0x12 => match class.constant(*instruction.operands.first()? as u16)? {
            ConstantValue::Float(value) => Some(value),
            ConstantValue::Double(value) => Some(value as f32),
            ConstantValue::Integer(value) => Some(value as f32),
            _ => None,
        },
        0x13 if instruction.operands.len() >= 2 => match class.constant(
            u16::from_be_bytes([instruction.operands[0], instruction.operands[1]])
        )? {
            ConstantValue::Float(value) => Some(value),
            ConstantValue::Double(value) => Some(value as f32),
            ConstantValue::Integer(value) => Some(value as f32),
            _ => None,
        },
        _ => None,
    }
}

fn compiled_constant_expression(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
) -> Option<f32> {
    let mut stack = Vec::<f64>::new();
    for instruction in instructions {
        if let Some(value) = compiled_combat_numeric_constant(class, instruction) {
            stack.push(value as f64);
            continue;
        }
        match instruction.opcode {
            // Unary integer, float, and double negation.
            0x74..=0x77 => {
                let value = stack.last_mut()?;
                *value = -*value;
            }
            // Integer/long/float/double arithmetic. Long values are represented
            // as f64 here because these combat callbacks return scalar values.
            0x60..=0x63 | 0x64..=0x67 | 0x68..=0x6b | 0x6c..=0x6f
            | 0x70..=0x73 => {
                let right = stack.pop()?;
                let left = stack.pop()?;
                let value = match instruction.opcode {
                    0x60..=0x63 => left + right,
                    0x64..=0x67 => left - right,
                    0x68..=0x6b => left * right,
                    0x6c..=0x6f if right.abs() > f64::EPSILON => left / right,
                    0x70..=0x73 if right.abs() > f64::EPSILON => left % right,
                    _ => return None,
                };
                if !value.is_finite() { return None; }
                stack.push(value);
            }
            // Numeric primitive conversions do not change the recovered scalar.
            0x85..=0x90 => {}
            _ => return None,
        }
    }
    if stack.len() != 1 { return None; }
    let value = stack[0];
    (value.is_finite() && value.abs() <= f32::MAX as f64).then_some(value as f32)
}

fn compiled_constant_suffix(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    end: usize,
) -> Option<f32> {
    let earliest = end.saturating_sub(10);
    for start in (earliest..end).rev() {
        if let Some(value) = compiled_constant_expression(class, &instructions[start..end]) {
            return Some(value);
        }
    }
    None
}

fn compiled_scalar_return(class: &ClassFile, method_name: &str) -> Option<f32> {
    let method = class.methods.iter().find(|method| method.name == method_name)?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xae | 0xaf) { continue; }
        if let Some(value) = compiled_constant_suffix(class, &instructions, index) {
            return Some(value);
        }
    }
    None
}


fn compiled_hit_effect_multiplier(class: &ClassFile) -> Option<f32> {
    let method = class.methods.iter().find(|method| method.name == "hitEffect")?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0x6a | 0x6b | 0x6e | 0x6f) {
            continue;
        }

        // Only accept a multiplication/division where one operand is the
        // incoming damage parameter and the other is a constant-only expression.
        // Searching a short suffix allows javac's FCONST/FDIV/FLOAD/FMUL form
        // without treating unrelated method constants as damage multipliers.
        let mut recovered = None;
        let start = index.saturating_sub(10);
        for load_index in (start..index).rev() {
            let load = instructions[load_index].opcode;
            let is_float_or_double_load = matches!(load, 0x17 | 0x18 | 0x22..=0x29);
            if !is_float_or_double_load { continue; }
            let left = compiled_constant_suffix(class, &instructions, load_index);
            let right = compiled_constant_expression(
                class,
                &instructions[load_index + 1..index],
            );
            match (left, right) {
                (Some(value), None) if instruction.opcode == 0x6a || instruction.opcode == 0x6b => {
                    recovered = Some(value);
                    break;
                }
                (None, Some(value)) => {
                    recovered = match instruction.opcode {
                        0x6a | 0x6b => Some(value),
                        0x6e | 0x6f if value.abs() > f32::EPSILON => Some(1.0 / value),
                        _ => None,
                    };
                    break;
                }
                _ => {}
            }
        }
        if let Some(value) = recovered.filter(|value| value.is_finite()) {
            return Some(value);
        }
    }
    None
}


fn discover_projectile_block_drops(
    entity: &EntityMetadata,
    classes: &BTreeMap<String, JavaClassSource>,
    source_fields: &RegistryFields,
) -> Vec<LegacyProjectileBlockDrop> {
    let Some(source) = classes.get(simple_class_name(&entity.class_name)).map(|class| class.source.as_str()) else {
        return Vec::new();
    };
    let Some(body) = first_method_body(source, &["onImpact", "func_70184_a"]) else {
        return Vec::new();
    };
    if !body.contains("Type.BLOCK") && !body.contains("field_72313_a") {
        return Vec::new();
    }

    let if_pattern = Regex::new(r"(?is)\bif\s*\(").unwrap();
    let block_reference = Regex::new(
        r"(?is)\b(Blocks|BlockInit)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)"
    ).unwrap();
    let stack_reference = Regex::new(
        r"(?is)new\s+ItemStack\s*\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)\s*(?:,\s*(\d+)\s*)?"
    ).unwrap();
    let removes_block_pattern = Regex::new(
        r"(?is)(?:func_175698_g|setBlockToAir|removeBlock)\s*\("
    ).unwrap();
    let spawns_drop_pattern = Regex::new(
        r"(?is)(?:func_72838_d|spawnEntity|addFreshEntity)\s*\("
    ).unwrap();
    let vanilla_fields = include_str!("mcp_1710_item_block_fields.csv");
    let namespace = entity.registry_name.split_once(':')
        .map(|(namespace, _)| namespace).unwrap_or("mod");
    let mut rules = Vec::new();

    // Preserve each independently guarded impact branch. A single projectile can
    // legitimately mine several different blocks, with different drops.
    for condition_match in if_pattern.find_iter(&body) {
        let Some(relative_open) = body[condition_match.start()..condition_match.end()].find('(') else {
            continue;
        };
        let condition_open = condition_match.start() + relative_open;
        let Ok((condition, condition_end)) =
            crate::source::java::extract_balanced(&body, condition_open, '(', ')')
        else {
            continue;
        };
        let block_references = block_reference.captures_iter(&condition)
            .filter_map(|capture| Some((
                capture.get(1)?.as_str().to_owned(),
                capture.get(2)?.as_str().to_owned(),
            )))
            .collect::<Vec<_>>();
        if block_references.is_empty() {
            continue;
        }
        let Some(relative_brace) = body[condition_end..].find('{') else {
            continue;
        };
        let branch_open = condition_end + relative_brace;
        if body[condition_end..branch_open].contains(';') {
            continue;
        }
        let Ok((branch, _)) =
            crate::source::java::extract_balanced(&body, branch_open, '{', '}')
        else {
            continue;
        };
        if !branch.contains("EntityItem") || !spawns_drop_pattern.is_match(&branch) {
            continue;
        }

        let removes_block = removes_block_pattern.is_match(&branch)
            || Regex::new(r"(?is)\b(?:setBlock|func_180501_a)\s*\([^;]*?(?:Blocks\.air|Blocks\.field_150350_a)")
                .unwrap().is_match(&branch);
        let drop_stacks = stack_reference.captures_iter(&branch)
            .filter_map(|stack| {
                let drop_field = stack.get(1)?.as_str();
                let drop_item_registry_name = registry_id(source_fields, drop_field)?;
                let drop_count = stack.get(2)
                    .and_then(|value| value.as_str().parse::<u32>().ok())
                    .filter(|value| (1..=127).contains(value))
                    .unwrap_or(1);
                Some((drop_item_registry_name, drop_count))
            })
            .collect::<Vec<_>>();
        for (block_owner, block_field) in block_references {
            let required_block_registry_name = if block_owner == "Blocks" {
                let Some(path) = vanilla_fields.lines().find_map(|line| {
                    let (field, path) = line.split_once(',')?;
                    (field == block_field).then_some(path)
                }) else {
                    continue;
                };
                format!("minecraft:{path}")
            } else {
                let Some(path) = registry_id(source_fields, &block_field) else {
                    continue;
                };
                format!("{namespace}:{path}")
            };
            for (drop_item_registry_name, drop_count) in &drop_stacks {
                rules.push(LegacyProjectileBlockDrop {
                    projectile_class: simple_class_name(&entity.class_name).to_owned(),
                    projectile_registry_name: entity.registry_name.rsplit(':').next()
                        .unwrap_or(&entity.registry_name).to_ascii_lowercase(),
                    required_block_registry_name: required_block_registry_name.clone(),
                    drop_item_registry_name: drop_item_registry_name.clone(),
                    drop_count: *drop_count,
                    removes_block,
                });
            }
        }
    }

    rules.sort_by(|left, right| {
        (
            &left.required_block_registry_name,
            &left.drop_item_registry_name,
            left.drop_count,
            left.removes_block,
        ).cmp(&(
            &right.required_block_registry_name,
            &right.drop_item_registry_name,
            right.drop_count,
            right.removes_block,
        ))
    });
    rules.dedup_by(|left, right| {
        left.required_block_registry_name == right.required_block_registry_name
            && left.drop_item_registry_name == right.drop_item_registry_name
            && left.drop_count == right.drop_count
            && left.removes_block == right.removes_block
    });
    rules
}

fn compiled_projectile_integer_constant(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some(instruction.opcode as i32 - 0x03),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 =>
            Some(i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i32),
        0x12 => match class.constant(*instruction.operands.first()? as u16)? {
            ConstantValue::Integer(value) => Some(value),
            _ => None,
        },
        0x13 if instruction.operands.len() >= 2 => match class.constant(
            u16::from_be_bytes([instruction.operands[0], instruction.operands[1]])
        )? {
            ConstantValue::Integer(value) => Some(value),
            _ => None,
        },
        _ => None,
    }
}

/// Compiled-only fallback for a projectile with a single unambiguous block/drop
/// pair in its impact handler. Multi-block impact handlers are left to the
/// source branch scanner so unrelated item and block references are never paired.
fn discover_compiled_projectile_block_drops(
    entity: &EntityMetadata,
    class: &ClassFile,
    source_fields: &RegistryFields,
) -> Vec<LegacyProjectileBlockDrop> {
    let Some(method) = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "onImpact" | "func_70184_a")
    }) else {
        return Vec::new();
    };
    let Some(code) = method.code.as_ref() else { return Vec::new() };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new() };
    let namespace = entity.registry_name.split_once(':')
        .map(|(namespace, _)| namespace).unwrap_or("mod");
    let vanilla_fields = include_str!("mcp_1710_item_block_fields.csv");

    let resolve_block_field = |instruction: &crate::bytecode::Instruction| -> Option<String> {
        if instruction.opcode != 0xb2 { return None; }
        let bytes = instruction.operands.get(0..2)?;
        let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
        let (owner, field, descriptor) = class.member_reference(constant)?;
        let owner_name = simple_class_name(&owner);
        if owner_name == "BlockInit" && descriptor.contains("/block/Block;") {
            return registry_id(source_fields, &field)
                .map(|path| format!("{namespace}:{path}"));
        }
        if owner_name == "Blocks" {
            return vanilla_fields.lines().find_map(|line| {
                let (known_field, path) = line.split_once(',')?;
                (known_field == field).then(|| format!("minecraft:{path}"))
            });
        }
        None
    };

    // javac commonly emits IF_ACMPNE to skip the reward logic when the block
    // comparison fails. Recover each guarded fall-through region independently
    // so multiple block targets never become a guessed block/drop cross-product.
    let mut branch_drops = Vec::<LegacyProjectileBlockDrop>::new();
    for (branch_index, branch) in instructions.iter().enumerate() {
        if !matches!(branch.opcode, 0xa5 | 0xa6) || branch.operands.len() < 2 {
            continue;
        }
        let displacement = i16::from_be_bytes([branch.operands[0], branch.operands[1]]) as i32;
        let Some(target_offset) = (branch.offset as i32).checked_add(displacement) else { continue; };
        let Some(target_index) = instructions.iter()
            .position(|candidate| candidate.offset as i32 == target_offset)
        else { continue; };
        if target_index <= branch_index + 1 { continue; }

        // IF_ACMPNE executes the matching case in the fall-through region.
        // IF_ACMPEQ is accepted only when its taken region ends at a forward GOTO,
        // so its matching body can be isolated without consuming the following case.
        let (region_start, region_end) = if branch.opcode == 0xa6 {
            (branch_index + 1, target_index)
        } else {
            let Some(skip_goto) = instructions.get(branch_index + 1)
                .filter(|candidate| candidate.opcode == 0xa7 && candidate.operands.len() >= 2)
            else { continue; };
            let skip_offset = i16::from_be_bytes([
                skip_goto.operands[0], skip_goto.operands[1]
            ]) as i32;
            let Some(skip_destination) = (skip_goto.offset as i32).checked_add(skip_offset) else {
                continue;
            };
            if !instructions.iter().any(|candidate| candidate.offset as i32 == skip_destination) {
                continue;
            }
            let Some((goto_index, exit_destination)) = instructions.iter().enumerate()
                .skip(target_index)
                .find_map(|(index, candidate)| {
                    if candidate.opcode != 0xa7 || candidate.operands.len() < 2 {
                        return None;
                    }
                    let offset = i16::from_be_bytes([
                        candidate.operands[0], candidate.operands[1]
                    ]) as i32;
                    let destination = (candidate.offset as i32).checked_add(offset)?;
                    (destination > candidate.offset as i32
                        && instructions.iter().any(|next| next.offset as i32 == destination))
                        .then_some((index, destination))
                })
            else { continue; };
            // Accept only the ordinary if/else layout where both paths rejoin
            // at the same instruction. Nested or more complex control flow stays
            // unsupported instead of broadening the inferred reward region.
            if exit_destination != skip_destination { continue; }
            (target_index, goto_index)
        };
        if region_end <= region_start { continue; }

        // The compared block field should be immediately adjacent to the branch.
        // Taking the nearest candidate avoids capturing an earlier branch's field
        // when two independent checks are back-to-back.
        let Some(block_id) = instructions[..branch_index].iter().rev().take(8)
            .find_map(|candidate| resolve_block_field(candidate))
        else { continue; };

        let region = &instructions[region_start..region_end];
        // Keep this fallback limited to a straight-line reward body. Any nested
        // conditional or switch needs its own branch-to-target association.
        if region.iter().any(|candidate| {
            matches!(candidate.opcode, 0x99..=0xa6 | 0xaa | 0xab | 0xc6 | 0xc7)
        }) {
            continue;
        }
        let mut inside_item_stack = false;
        let mut pending_drop_item = None::<String>;
        let mut has_entity_item = false;
        let mut spawns_entity = false;
        let mut removes_block = false;
        let mut drop_stacks = Vec::<(String, u32)>::new();

        for (region_index, instruction) in region.iter().enumerate() {
            if instruction.opcode == 0xbb {
                if let Some(bytes) = instruction.operands.get(0..2) {
                    let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
                    if class.class_name(constant)
                        .is_some_and(|name| simple_class_name(name) == "EntityItem")
                    {
                        has_entity_item = true;
                    }
                    if class.class_name(constant)
                        .is_some_and(|name| simple_class_name(name) == "ItemStack")
                    {
                        inside_item_stack = true;
                        pending_drop_item = None;
                    }
                }
            }

            if instruction.opcode == 0xb2 && inside_item_stack {
                let Some(bytes) = instruction.operands.get(0..2) else { continue };
                let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
                let Some((owner, field, descriptor)) = class.member_reference(constant) else { continue };
                if simple_class_name(&owner) == "ItemInit" && descriptor.contains("/item/Item;") {
                    pending_drop_item = registry_id(source_fields, &field);
                }
            } else if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) {
                let Some(bytes) = instruction.operands.get(0..2) else { continue };
                let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
                let Some((owner, name, descriptor)) = class.member_reference(constant) else { continue };
                let owner_name = simple_class_name(&owner);
                if owner_name == "ItemStack" && name == "<init>" && inside_item_stack {
                    if let Some(item) = pending_drop_item.take() {
                        let absolute_index = region_start + region_index;
                        let count = if descriptor.ends_with("/item/Item;I)V") {
                            absolute_index.checked_sub(1)
                                .and_then(|amount_index| instructions.get(amount_index))
                                .and_then(|amount| compiled_projectile_integer_constant(class, amount))
                                .and_then(|value| u32::try_from(value).ok())
                                .filter(|value| (1..=127).contains(value))
                        } else if descriptor.ends_with("/item/Item;II)V") {
                            absolute_index.checked_sub(2)
                                .and_then(|amount_index| instructions.get(amount_index))
                                .and_then(|amount| compiled_projectile_integer_constant(class, amount))
                                .and_then(|value| u32::try_from(value).ok())
                                .filter(|value| (1..=127).contains(value))
                        } else if descriptor.ends_with("/item/Item;)V") {
                            Some(1)
                        } else {
                            None
                        };
                        if let Some(count) = count {
                            drop_stacks.push((item, count));
                        }
                    }
                    inside_item_stack = false;
                }
                if matches!(owner_name, "World" | "WorldServer" | "ServerLevel")
                    && matches!(name.as_str(), "func_72838_d" | "spawnEntity" | "addFreshEntity") {
                    spawns_entity = true;
                }
                if matches!(name.as_str(), "func_175698_g" | "setBlockToAir" | "removeBlock") {
                    removes_block = true;
                }
            }
        }

        drop_stacks.sort();
        drop_stacks.dedup();
        if !has_entity_item || !spawns_entity || drop_stacks.is_empty() { continue; }
        for (drop_item_registry_name, drop_count) in drop_stacks {
            branch_drops.push(LegacyProjectileBlockDrop {
                projectile_class: simple_class_name(&entity.class_name).to_owned(),
                projectile_registry_name: entity.registry_name.rsplit(':').next()
                    .unwrap_or(&entity.registry_name).to_ascii_lowercase(),
                required_block_registry_name: block_id.clone(),
                drop_item_registry_name,
                drop_count,
                removes_block,
            });
        }
    }

    branch_drops.sort_by(|left, right| (
        &left.required_block_registry_name,
        &left.drop_item_registry_name,
        left.drop_count,
        left.removes_block,
    ).cmp(&(
        &right.required_block_registry_name,
        &right.drop_item_registry_name,
        right.drop_count,
        right.removes_block,
    )));
    branch_drops.dedup_by(|left, right| {
        left.required_block_registry_name == right.required_block_registry_name
            && left.drop_item_registry_name == right.drop_item_registry_name
            && left.drop_count == right.drop_count
            && left.removes_block == right.removes_block
    });
    if !branch_drops.is_empty() {
        return branch_drops;
    }

    // Conservative compatibility fallback for straight-line compiled methods
    // with exactly one distinct block target and no branch structure.
    let mut block_ids = BTreeSet::new();
    let mut drop_stacks = Vec::<(String, u32)>::new();
    let mut inside_item_stack = false;
    let mut pending_drop_item = None::<String>;
    let mut has_entity_item = false;
    let mut spawns_entity = false;
    let mut removes_block = false;

    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode == 0xbb {
            if let Some(bytes) = instruction.operands.get(0..2) {
                let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
                if class.class_name(constant)
                    .is_some_and(|name| simple_class_name(name) == "EntityItem")
                {
                    has_entity_item = true;
                }
                if class.class_name(constant)
                    .is_some_and(|name| simple_class_name(name) == "ItemStack")
                {
                    inside_item_stack = true;
                    pending_drop_item = None;
                }
            }
        }

        if instruction.opcode == 0xb2 {
            if let Some(block_id) = resolve_block_field(instruction) {
                block_ids.insert(block_id);
            }
            let Some(bytes) = instruction.operands.get(0..2) else { continue };
            let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
            let Some((owner, field, descriptor)) = class.member_reference(constant) else { continue };
            if inside_item_stack && simple_class_name(&owner) == "ItemInit"
                && descriptor.contains("/item/Item;")
            {
                pending_drop_item = registry_id(source_fields, &field);
            }
        } else if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) {
            let Some(bytes) = instruction.operands.get(0..2) else { continue };
            let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
            let Some((owner, name, descriptor)) = class.member_reference(constant) else { continue };
            let owner_name = simple_class_name(&owner);
            if owner_name == "ItemStack" && name == "<init>" && inside_item_stack {
                if let Some(item) = pending_drop_item.take() {
                    let count = if descriptor.ends_with("/item/Item;I)V") {
                        index.checked_sub(1)
                            .and_then(|amount_index| instructions.get(amount_index))
                            .and_then(|amount| compiled_projectile_integer_constant(class, amount))
                            .and_then(|value| u32::try_from(value).ok())
                            .filter(|value| (1..=127).contains(value))
                    } else if descriptor.ends_with("/item/Item;II)V") {
                        index.checked_sub(2)
                            .and_then(|amount_index| instructions.get(amount_index))
                            .and_then(|amount| compiled_projectile_integer_constant(class, amount))
                            .and_then(|value| u32::try_from(value).ok())
                            .filter(|value| (1..=127).contains(value))
                    } else if descriptor.ends_with("/item/Item;)V") {
                        Some(1)
                    } else {
                        None
                    };
                    if let Some(count) = count { drop_stacks.push((item, count)); }
                }
                inside_item_stack = false;
            }
            if matches!(owner_name, "World" | "WorldServer" | "ServerLevel")
                && matches!(name.as_str(), "func_72838_d" | "spawnEntity" | "addFreshEntity") {
                spawns_entity = true;
            }
            if matches!(name.as_str(), "func_175698_g" | "setBlockToAir" | "removeBlock") {
                removes_block = true;
            }
        }
    }

    drop_stacks.sort();
    drop_stacks.dedup();
    if !has_entity_item || !spawns_entity || block_ids.len() != 1 || drop_stacks.is_empty() {
        return Vec::new();
    }
    let required_block_registry_name = block_ids.into_iter().next().unwrap_or_default();
    drop_stacks.into_iter().map(|(drop_item_registry_name, drop_count)| {
        LegacyProjectileBlockDrop {
            projectile_class: simple_class_name(&entity.class_name).to_owned(),
            projectile_registry_name: entity.registry_name.rsplit(':').next()
                .unwrap_or(&entity.registry_name).to_ascii_lowercase(),
            required_block_registry_name: required_block_registry_name.clone(),
            drop_item_registry_name,
            drop_count,
            removes_block,
        }
    }).collect()
}

pub fn scan_legacy_mob_interactions_with_compiled(
    roots: &[PathBuf],
    equipment: &[EquipmentSource],
    source_fields: &RegistryFields,
    entities: &[EntityMetadata],
    class_paths: &BTreeMap<String, PathBuf>,
) -> LegacyMobInteractionReport {
    let (classes, parents) = java_classes(roots);
    let compiled: HashMap<String, ClassFile> = class_paths.values().filter_map(|path| {
        let bytes = fs::read(path).ok()?;
        let class = ClassFile::parse(&bytes).ok()?;
        let name = class.this_name().map(simple_class_name)?.to_owned();
        Some((name, class))
    }).collect();
    let entity_map = entity_metadata_map(entities);
    let custom_sound_names = source_sound_field_names(&classes)
        .into_iter().chain(compiled_sound_field_names(&compiled))
        .collect::<HashMap<_, _>>();
    let mut report = LegacyMobInteractionReport::default();

    for entity in entities {
        let mut projectile_drops = discover_projectile_block_drops(entity, &classes, source_fields);
        if projectile_drops.is_empty() {
            if let Some(class) = compiled.get(simple_class_name(&entity.class_name)) {
                projectile_drops.extend(
                    discover_compiled_projectile_block_drops(entity, class, source_fields)
                );
            }
        }
        report.projectile_block_drops.extend(projectile_drops);
        if class_is_a(&entity.class_name, "EntityDeviantMob", &parents)
            || compiled_class_is_a(&entity.class_name, "EntityDeviantMob", &compiled)
            || entity.superclass == "EntityDeviantMob"
            || entity.superclass.ends_with("/EntityDeviantMob")
        {
            report.deviant_entity_classes.push(entity.class_name.clone());
        }
        if class_is_a(&entity.class_name, "EntityDeviantPrime", &parents)
            || compiled_class_is_a(&entity.class_name, "EntityDeviantPrime", &compiled)
            || entity.superclass == "EntityDeviantPrime"
            || entity.superclass.ends_with("/EntityDeviantPrime")
        {
            report.prime_entity_classes.push(entity.class_name.clone());
        }
    }
    report.deviant_entity_classes.sort();
    report.prime_entity_classes.sort();
    report.projectile_block_drops.sort_by(|left, right| {
        (
            &left.projectile_registry_name,
            &left.required_block_registry_name,
            &left.drop_item_registry_name,
            left.drop_count,
            left.removes_block,
        ).cmp(&(
            &right.projectile_registry_name,
            &right.required_block_registry_name,
            &right.drop_item_registry_name,
            right.drop_count,
            right.removes_block,
        ))
    });
    report.projectile_block_drops.dedup_by(|left, right| {
        left.projectile_registry_name == right.projectile_registry_name
            && left.required_block_registry_name == right.required_block_registry_name
            && left.drop_item_registry_name == right.drop_item_registry_name
            && left.drop_count == right.drop_count
            && left.removes_block == right.removes_block
    });

    let conditional_damage_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIConditionalDamage\b"
    ).unwrap();
    let entity_reactive_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIEntityReactive\b"
    ).unwrap();
    let knockback_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIKnockbackImmunity\b"
    ).unwrap();
    let owner_reactive_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIOwnerReactive\b"
    ).unwrap();
    let unconditional_deny = Regex::new(r"(?is)^\s*return\s+false\s*;\s*$").unwrap();
    let unconditional_allow = Regex::new(r"(?is)^\s*return\s+true\s*;\s*$").unwrap();
    let owner_conditional = Regex::new(
        r"(?is)^\s*return\s+[A-Za-z_$][A-Za-z0-9_$]*\s*([!=]=)\s*(?:this\s*\.\s*)?owner\s*;\s*$"
    ).unwrap();
    let owner_conditional_reversed = Regex::new(
        r"(?is)^\s*return\s*(?:this\s*\.\s*)?owner\s*([!=]=)\s*[A-Za-z_$][A-Za-z0-9_$]*\s*;\s*$"
    ).unwrap();
    let literal = r"(-?(?:\d+(?:\.\d*)?|\.\d+)[fFdD]?)";
    let hit_effect_parameter = Regex::new(
        r"(?is)\bhitEffect\s*\(\s*[^,]+,\s*(?:float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).unwrap();
    for entity in entities {
        let immaterial = class_is_a(&entity.class_name, "EntityImmaterial", &parents)
            || compiled_class_is_a(&entity.class_name, "EntityImmaterial", &compiled)
            || entity.superclass == "EntityImmaterial"
            || entity.superclass.ends_with("/EntityImmaterial");
        let source = classes.get(simple_class_name(&entity.class_name)).map(|class| class.source.as_str());
        let compiled_class = compiled.get(simple_class_name(&entity.class_name));
        let conditional_implements = source.is_some_and(|source| conditional_damage_interface.is_match(source))
            || compiled_implements_interface(&entity.class_name, "IConditionalDamage", &compiled);
        let conditional_body = source.and_then(|source| first_method_body(source, &["canBeDamaged"]));
        let source_owner_only = conditional_body.as_ref().and_then(|body| {
            owner_conditional.captures(body)
                .or_else(|| owner_conditional_reversed.captures(body))
                .and_then(|capture| {
                    capture.get(1).map(|operator| operator.as_str() == "==")
                })
        });
        let compiled_owner_only = compiled_class.and_then(compiled_owner_predicate);
        let conditional_damage_owner_only = source_owner_only.or(compiled_owner_only);
        let conditionally_immune = conditional_implements && (
            conditional_body.as_ref().is_some_and(|body| unconditional_deny.is_match(body))
                || compiled_owner_only == Some(false)
        );
        if immaterial {
            report.imax_attack_immune_entity_classes.push(entity.class_name.clone());
        }
        if conditionally_immune {
            report.conditional_damage_immune_entity_classes.push(entity.class_name.clone());
        } else if conditional_implements && conditional_damage_owner_only.is_none()
            && !conditional_body.as_ref().is_some_and(|body| unconditional_allow.is_match(body))
            && compiled_owner_only.is_none()
        {
            report.warnings.push(format!(
                "{} implements IConditionalDamage, but its canBeDamaged predicate is not a recovered constant or owner comparison.",
                entity.class_name
            ));
        }

        let entity_reactive_implements = source.is_some_and(|source| entity_reactive_interface.is_match(source))
            || compiled_implements_interface(&entity.class_name, "IEntityReactive", &compiled);
        let mut hit_effect_multiplier = None;
        if entity_reactive_implements {
            if let Some(source) = source.filter(|source| entity_reactive_interface.is_match(source)) {
                if let Some(body) = first_method_body(source, &["hitEffect"]) {
                    if let Some(parameter) = hit_effect_parameter.captures(source)
                        .and_then(|capture| capture.get(1))
                        .map(|value| value.as_str())
                    {
                        let multiply = Regex::new(&format!(
                            r"(?is)^\s*return\s+{}\s*\*\s*{}\s*;\s*$",
                            regex::escape(parameter), literal
                        )).unwrap();
                        let divide = Regex::new(&format!(
                            r"(?is)^\s*return\s+{}\s*/\s*{}\s*;\s*$",
                            regex::escape(parameter), literal
                        )).unwrap();
                        let reverse_multiply = Regex::new(&format!(
                            r"(?is)^\s*return\s+{}\s*\*\s*{}\s*;\s*$",
                            literal, regex::escape(parameter)
                        )).unwrap();
                        if let Some(value) = multiply.captures(&body).and_then(|capture| capture.get(1)) {
                            hit_effect_multiplier = value.as_str().trim_end_matches(['f', 'F', 'd', 'D']).parse::<f32>().ok();
                        } else if let Some(value) = divide.captures(&body).and_then(|capture| capture.get(1)) {
                            let divisor = value.as_str().trim_end_matches(['f', 'F', 'd', 'D']).parse::<f32>().ok();
                            hit_effect_multiplier = divisor.filter(|value| *value > 0.0).map(|value| 1.0 / value);
                        } else if let Some(value) = reverse_multiply.captures(&body).and_then(|capture| capture.get(1)) {
                            hit_effect_multiplier = value.as_str()
                                .trim_end_matches(['f', 'F', 'd', 'D'])
                                .parse::<f32>().ok();
                        } else if Regex::new(&format!(
                            r"(?is)^\s*return\s+{}\s*;\s*$", regex::escape(parameter)
                        )).unwrap().is_match(&body) {
                            hit_effect_multiplier = Some(1.0);
                        } else if Regex::new(r"(?is)^\s*return\s+0(?:\.0*)?[fFdD]?\s*;\s*$")
                            .unwrap().is_match(&body)
                        {
                            hit_effect_multiplier = Some(0.0);
                        }
                    }
                }
            }
            if hit_effect_multiplier.is_none() {
                hit_effect_multiplier = compiled_class.and_then(compiled_hit_effect_multiplier);
            }
            if hit_effect_multiplier.is_none() {
                report.warnings.push(format!(
                    "{} implements IEntityReactive; its hitEffect callback was not recovered as a scalar damage transform.",
                    entity.class_name
                ));
            }
        }

        let knockback_implements = source.is_some_and(|source| knockback_interface.is_match(source))
            || compiled_implements_interface(&entity.class_name, "IKnockbackImmunity", &compiled);
        let mut knockback_resistance = None;
        if knockback_implements {
            if let Some(source) = source.filter(|source| knockback_interface.is_match(source)) {
                if let Some(body) = first_method_body(source, &["getKnockbackResistance"]) {
                    let expression = Regex::new(&format!(r"(?is)^\s*return\s+{}\s*;\s*$", literal)).unwrap();
                    knockback_resistance = expression.captures(&body)
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().trim_end_matches(['f', 'F', 'd', 'D']).parse::<f32>().ok())
                        .filter(|value| value.is_finite());
                }
            }
            if knockback_resistance.is_none() {
                knockback_resistance = compiled_class
                    .and_then(|class| compiled_scalar_return(class, "getKnockbackResistance"));
            }
            if knockback_resistance.is_none() {
                report.warnings.push(format!(
                    "{} implements IKnockbackImmunity; its getKnockbackResistance method is not a recoverable scalar constant.",
                    entity.class_name
                ));
            }
        }

        let owner_reactive_implements = source.is_some_and(|source| owner_reactive_interface.is_match(source))
            || compiled_implements_interface(&entity.class_name, "IOwnerReactive", &compiled);
        if owner_reactive_implements {
            let source_callbacks = source.map(|source| {
                ["maxHealthDamageEffect", "trueDamageEffect"].into_iter().any(|name| {
                    first_method_body(source, &[name]).is_some_and(|body| {
                        !body.trim().is_empty()
                            && !(body.contains("setHitMissed") || body.contains("markMissed"))
                    })
                })
            }).unwrap_or(false);
            let compiled_callbacks = compiled_class.is_some_and(|class| {
                ["maxHealthDamageEffect", "trueDamageEffect"].into_iter().any(|name| {
                    class.methods.iter().any(|method| method.name == name
                        && method.code.as_ref().is_some_and(|code| !code.code.is_empty()))
                        && !compiled_class_calls(class, "setHitMissed")
                        && !compiled_class_calls(class, "markMissed")
                })
            });
            if source_callbacks || compiled_callbacks {
                report.warnings.push(format!(
                    "{} implements IOwnerReactive; at least one owner damage callback remains outside the generic life-consuming reaction adapter.",
                    entity.class_name
                ));
            }
        }
        if hit_effect_multiplier.is_some() || knockback_resistance.is_some()
            || conditional_damage_owner_only.is_some()
        {
            report.max_attack_entity_hooks.push(LegacyMaxAttackEntityHooks {
                entity_class: entity.class_name.clone(),
                hit_effect_multiplier,
                knockback_resistance,
                conditional_damage_owner_only,
            });
        }
    }
    report.imax_attack_immune_entity_classes.sort();
    report.imax_attack_immune_entity_classes.dedup();
    report.conditional_damage_immune_entity_classes.sort();
    report.conditional_damage_immune_entity_classes.dedup();
    report.max_attack_entity_hooks.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));
    let prime_classes: BTreeSet<String> = report.prime_entity_classes.iter().cloned().collect();
    report.deviant_entity_classes.retain(|class| !prime_classes.contains(class));

    let transforms = resolve_deviator_transforms(&classes);
    for item in equipment {
        let class_name = simple_class_name(&item.class_name);
        let class_source = classes.get(class_name);
        let source = class_source.map(|class| class.source.as_str())
            .filter(|source| !source.trim().is_empty())
            .unwrap_or(item.source_text.as_str());
        let compiled_source = compiled.get(class_name);
        let body = first_method_body(source, &["onLeftClickEntity", "func_184609_a"]);
        let compiled_supermutates = compiled_source.is_some_and(|class| compiled_class_calls(class, "superMutateCreature"));
        let compiled_deviates = compiled_source.is_some_and(|class| compiled_class_calls(class, "deviateCreature"));
        let deviates = body.as_ref().is_some_and(|body| body.contains("deviateCreature")) || compiled_deviates;
        let supermutates = body.as_ref().is_some_and(|body| body.contains("superMutateCreature")) || compiled_supermutates;
        if deviates || supermutates {
            let mut valid_transforms = transforms.iter().filter(|transform| {
                entity_map.contains_key(&transform.replacement_entity_class)
            }).cloned().collect::<Vec<_>>();
            valid_transforms.sort_by(|a, b| a.source_entity_class.cmp(&b.source_entity_class));
            if deviates && valid_transforms.is_empty() {
                report.warnings.push(format!(
                    "{} invokes the shared deviation routine, but no registered replacement entity types were recovered.",
                    item.registry_name
                ));
            }
            report.deviator_items.push(LegacyDeviatorItemAction {
                registry_name: item.registry_name.clone(),
                item_class: item.class_name.clone(),
                source_path: item.source_path.clone(),
                deviates,
                supermutates,
                supported_deviants: report.deviant_entity_classes.clone(),
                prime_deviants: report.prime_entity_classes.clone(),
                transforms: valid_transforms,
            });
        }

        if !source.trim().is_empty() {
            if let Some(analyzer) = scan_analyzer(item, source, source_fields) {
                if analyzer.required_entity_classes.iter().any(|class| {
                    !vanilla_entity_type_field(class).is_some()
                        && !entity_map.contains_key(class)
                }) {
                    report.warnings.push(format!(
                        "{} requires one or more entity classes that do not have a generated or vanilla type mapping; those requirements are retained in the analysis report.",
                        item.registry_name
                    ));
                }
                report.analyzers.push(analyzer);
            }
        }
    }

    let class_list_pattern = Regex::new(r"(?is)\bList\s*<\s*Class\s*<").unwrap();
    let constructor_pattern = Regex::new(r"\bnew\s+[A-Za-z_$][A-Za-z0-9_$]*\s*\(").unwrap();
    for item in equipment {
        let class_name = item.class_name.rsplit(['/', '.', '$']).next().unwrap_or(&item.class_name);
        let Some(class_source) = classes.get(class_name) else { continue };
        let source = &class_source.source;
        let stores_entity_classes = class_list_pattern.is_match(source)
            && source.contains("passDeviantList")
            && source.contains("clear()");
        let creates_capture_and_deploy_entities = constructor_pattern.captures_iter(source).count() >= 2;
        if stores_entity_classes && creates_capture_and_deploy_entities {
            report.deviant_relocator_items.push(LegacyDeviantRelocatorItem {
                registry_name: item.registry_name.clone(),
                item_class: item.class_name.clone(),
                source_path: item.source_path.clone(),
            });
        }
    }
    report.deviant_relocator_items.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));

    if report.deviator_items.iter().any(|item| item.supermutates) {
        for class_name in &report.deviant_entity_classes {
            let source_behavior = classes.get(class_name)
                .and_then(|class_source| supermutation_ai_behavior(class_name, &class_source.source));
            let compiled_behavior = compiled.get(class_name)
                .and_then(|class| compiled_supermutation_ai_behavior(
                    class_name, class, &compiled, &custom_sound_names
                ));
            if let Some(mut behavior) = source_behavior.or(compiled_behavior) {
                behavior.ranged_attack_sound = normalize_recovered_sound(
                    behavior.ranged_attack_sound.take(), &custom_sound_names
                );
                behavior.ranged_before_shoot_sound = normalize_recovered_sound(
                    behavior.ranged_before_shoot_sound.take(), &custom_sound_names
                );
                if behavior.ranged_attack_delay_base.is_some() {
                    report.warnings.push(format!(
                        "{} has a mutation-scaled floating-projectile delay; a mutable NeoForge goal adapter will preserve the recovered tick cadence, while source-specific projectile effects remain subject to separate recovery.",
                        class_name
                    ));
                }
                report.supermutation_ai.push(behavior);
            }
            let source_attack = classes.get(class_name)
                .and_then(|class_source| source_mutation_attack_behavior(class_name, &class_source.source));
            let compiled_attack = compiled.get(class_name)
                .and_then(|class| compiled_mutation_attack_behavior(class_name, class));
            if let Some(attack) = source_attack.or(compiled_attack) {
                report.mutation_attacks.push(attack);
            }
        }
    }
    report.supermutation_ai.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));
    report.mutation_attacks.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));

    for (class_name, class_source) in &classes {
        if !class_is_a(class_name, "EntityDeviantMob", &parents) {
            continue;
        }
        if !entity_map.contains_key(class_name) {
            continue;
        }
        let input_field = returned_item_field(&class_source.source, &["playerInput"]);
        let output_field = returned_item_field(&class_source.source, &["mutantOutput"]);
        let (Some(input_field), Some(output_field)) = (input_field, output_field) else { continue };
        let (Some(input_item), Some(output_item)) = (
            registry_id(source_fields, &input_field),
            registry_id(source_fields, &output_field),
        ) else {
            report.warnings.push(format!(
                "{} has a source-specific mutation trade, but its input or output item registration could not be resolved.",
                class_name
            ));
            continue;
        };
        report.deviant_entity_inputs.push(LegacyDeviantEntityInput {
            entity_class: class_name.clone(),
            input_item,
            output_item,
        });
    }

    report.deviator_items.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));
    report.analyzers.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));
    report.deviant_entity_inputs.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));
    report.warnings.sort();
    report.warnings.dedup();
    report
}

/// Map a legacy vanilla entity class to its Mojmap EntityType constant.
pub fn vanilla_entity_type_field(class_name: &str) -> Option<String> {
    let name = class_name.rsplit('.').next().unwrap_or(class_name)
        .strip_prefix("Entity")?;
    let explicit = match name {
        "PigZombie" => "ZOMBIFIED_PIGLIN",
        "Snowman" => "SNOW_GOLEM",
        "MagmaCube" | "Magmacube" => "MAGMA_CUBE",
        "Ocelote" | "Ocelot" => "OCELOT",
        "Mooshroom" => "MOOSHROOM",
        "SlimeStrider" => return None,
        "DimensionalMerchant" => return None,
        _ => "",
    };
    if !explicit.is_empty() {
        return Some(explicit.to_owned());
    }
    let mut output = String::new();
    let chars: Vec<char> = name.chars().collect();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            output.push('_');
        }
        output.push(ch.to_ascii_uppercase());
    }
    (!output.is_empty()).then_some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn equipment(class_name: &str, registry_name: &str, source: &str) -> EquipmentSource {
        EquipmentSource {
            class_name: class_name.to_owned(),
            superclass: "Item".to_owned(),
            registry_name: registry_name.to_owned(),
            element_type: "item".to_owned(),
            tool_type: None,
            source_path: format!("{class_name}.java"),
            source_text: source.to_owned(),
        }
    }

    #[test]
    fn resolves_source_registered_custom_sound_fields() {
        let classes = BTreeMap::from([(
            "SoundInit".to_owned(),
            JavaClassSource {
                path: "SoundInit.java".to_owned(),
                source: r#"
                    class SoundInit {
                        static SoundEvent STARFORGE_SCREACHER_ATTACK =
                            registerCustomSound("starforge_screacher_attack");
                    }
                "#.to_owned(),
            },
        )]);
        let sound_names = source_sound_field_names(&classes);
        assert_eq!(
            sound_names.get("SoundInit.STARFORGE_SCREACHER_ATTACK")
                .map(String::as_str),
            Some("starforge_screacher_attack")
        );
        assert_eq!(
            normalize_recovered_sound(
                Some("@SoundInit.STARFORGE_SCREACHER_ATTACK".to_owned()),
                &sound_names
            ).as_deref(),
            Some("starforge_screacher_attack")
        );
    }

    fn entity(class_name: &str, registry_name: &str, superclass: &str) -> EntityMetadata {
        EntityMetadata {
            class_name: class_name.to_owned(),
            display_name: class_name.to_owned(),
            registry_name: registry_name.to_owned(),
            superclass: superclass.to_owned(),
            width: 0.6,
            height: 1.8,
            health: 20.0,
            movement_speed: 0.3,
            attack_damage: 2.0,
            armor: 0.0,
            follow_range: 16.0,
            xp: 5,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: Default::default(),
        }
    }

    #[test]
    fn recovers_multiple_projectile_block_drops_and_stack_counts() {
        let fireball = entity(
            "EntityDeviantFireball", "lostinfinity:deviant_fireball", "EntityFireball"
        );
        let classes = BTreeMap::from([(
            "EntityDeviantFireball".to_owned(),
            JavaClassSource {
                path: "EntityDeviantFireball.java".to_owned(),
                source: r#"
                    class EntityDeviantFireball {
                        void onImpact(RayTraceResult result) {
                            if (result.field_72313_a == Type.BLOCK
                                && world.getBlockState(result.func_178782_a()).getBlock()
                                    == Blocks.field_150366_p
                                    || world.getBlockState(result.func_178782_a()).getBlock()
                                        == Blocks.field_150347_e) {
                                EntityItem drop = new EntityItem(world, 0, 0, 0,
                                    new ItemStack(ItemInit.superheatedIngot, 3));
                                world.func_72838_d(drop);
                                EntityItem bonus = new EntityItem(world, 0, 0, 0,
                                    new ItemStack(ItemInit.bonusDust, 2));
                                world.func_72838_d(bonus);
                                world.func_175698_g(result.func_178782_a());
                            }
                            if (result.field_72313_a == Type.BLOCK
                                && world.getBlockState(result.func_178782_a()).getBlock()
                                    == BlockInit.factoryPlatform) {
                                EntityItem drop = new EntityItem(world, 0, 0, 0,
                                    new ItemStack(ItemInit.factoryScrap));
                                world.func_72838_d(drop);
                            }
                        }
                    }
                "#.to_owned(),
            },
        )]);
        let fields = BTreeMap::from([
            ("superheatedIngot".to_owned(), BTreeSet::from(["superheated_ingot".to_owned()])),
            ("bonusDust".to_owned(), BTreeSet::from(["bonus_dust".to_owned()])),
            ("factoryScrap".to_owned(), BTreeSet::from(["factory_scrap".to_owned()])),
            ("factoryPlatform".to_owned(), BTreeSet::from(["factory_platform".to_owned()])),
        ]);
        let rules = discover_projectile_block_drops(&fireball, &classes, &fields);
        assert_eq!(rules.len(), 5, "{rules:?}");

        let iron = rules.iter().find(|rule| rule.required_block_registry_name == "minecraft:iron_ore"
            && rule.drop_item_registry_name == "superheated_ingot").unwrap();
        assert_eq!(iron.drop_item_registry_name, "superheated_ingot");
        assert_eq!(iron.drop_count, 3);
        assert!(iron.removes_block);
        assert!(rules.iter().any(|rule| rule.required_block_registry_name == "minecraft:iron_ore"
            && rule.drop_item_registry_name == "bonus_dust" && rule.drop_count == 2));
        let cobblestone = rules.iter().find(|rule| rule.required_block_registry_name == "minecraft:cobblestone"
            && rule.drop_item_registry_name == "superheated_ingot").unwrap();
        assert_eq!(cobblestone.drop_item_registry_name, "superheated_ingot");
        assert_eq!(cobblestone.drop_count, 3);
        assert!(cobblestone.removes_block);
        assert!(rules.iter().any(|rule| rule.required_block_registry_name == "minecraft:cobblestone"
            && rule.drop_item_registry_name == "bonus_dust" && rule.drop_count == 2));

        let platform = rules.iter().find(|rule| rule.required_block_registry_name == "lostinfinity:factory_platform").unwrap();
        assert_eq!(platform.drop_item_registry_name, "factory_scrap");
        assert_eq!(platform.drop_count, 1);
        assert!(!platform.removes_block);
    }

    #[test]
    fn projectile_block_drop_scanner_ignores_unrewarded_or_unspawned_branches() {
        let fireball = entity("EntityDeviantFireball", "deviant_fireball", "EntityFireball");
        let classes = BTreeMap::from([(
            "EntityDeviantFireball".to_owned(),
            JavaClassSource {
                path: "EntityDeviantFireball.java".to_owned(),
                source: r#"
                    class EntityDeviantFireball {
                        void onImpact(RayTraceResult result) {
                            if (result.typeOfHit == Type.BLOCK
                                && world.getBlockState(result.getBlockPos()).getBlock()
                                    == BlockInit.oreBlock) {
                                ItemStack stack = new ItemStack(ItemInit.oreDrop);
                                world.setBlockToAir(result.getBlockPos());
                            }
                            if (result.typeOfHit == Type.BLOCK
                                && world.getBlockState(result.getBlockPos()).getBlock()
                                    == Blocks.field_150366_p) {
                                EntityItem drop = new EntityItem(world, 0, 0, 0,
                                    new ItemStack(ItemInit.ironDrop));
                                world.spawnEntity(drop);
                            }
                        }
                    }
                "#.to_owned(),
            },
        )]);
        let fields = BTreeMap::from([
            ("oreBlock".to_owned(), BTreeSet::from(["ore_block".to_owned()])),
            ("oreDrop".to_owned(), BTreeSet::from(["ore_drop".to_owned()])),
            ("ironDrop".to_owned(), BTreeSet::from(["iron_drop".to_owned()])),
        ]);
        let rules = discover_projectile_block_drops(&fireball, &classes, &fields);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].required_block_registry_name, "minecraft:iron_ore");
        assert!(!rules[0].removes_block);
    }


    #[test]
    fn recovers_deviation_and_supermutation_rods_from_left_click_hooks() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("IDeviator.java"), r#"
            interface IDeviator {
                boolean deviateCreature() { }
                Entity getDeviant(World world, Entity entity) {
                    if (entity instanceof EntityCow) return new EntityDeviantCow(world);
                    if (entity instanceof EntityPig) return new EntityDeviantPig(world);
                    return null;
                }
                boolean superMutateCreature() { }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"), "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantCow.java"), "class EntityDeviantCow extends EntityDeviantMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantPig.java"), "class EntityDeviantPig extends EntityDeviantMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantPrime.java"), "class EntityDeviantPrime extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityAzross.java"), "class EntityAzross extends EntityDeviantPrime {}").unwrap();
        fs::write(temp.path().join("ItemDeviationRod.java"), "class ItemDeviationRod extends Item { boolean onLeftClickEntity() { this.deviateCreature(); return true; } }").unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"), "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { this.superMutateCreature(); return true; } }").unwrap();
        let equipment = vec![
            equipment("ItemDeviationRod", "rodofdeviation", ""),
            equipment("ItemSupermutationRod", "supermutationrod", ""),
        ];
        let entities = vec![
            entity("EntityDeviantCow", "deviant_cow", "EntityDeviantMob"),
            entity("EntityDeviantPig", "deviant_pig", "EntityDeviantMob"),
            entity("EntityAzross", "azross", "EntityDeviantPrime"),
        ];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.deviator_items.len(), 2);
        let deviation = report.deviator_items.iter().find(|item| item.registry_name == "rodofdeviation").unwrap();
        assert!(deviation.deviates);
        assert_eq!(deviation.transforms.len(), 2);
        let supermutation = report.deviator_items.iter().find(|item| item.registry_name == "supermutationrod").unwrap();
        assert!(supermutation.supermutates);
        assert_eq!(supermutation.prime_deviants, vec!["EntityAzross"]);
    }

    #[test]
    fn discovers_relocator_using_stored_entity_classes_and_capture_deploy_flow() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"),
            "class EntityDeviantMob extends EntityMultipleLives {}").unwrap();
        fs::write(temp.path().join("EntityDeviantCow.java"),
            "class EntityDeviantCow extends EntityDeviantMob {}").unwrap();
        fs::write(temp.path().join("ItemCreatureRelocator.java"), r#"
            class ItemCreatureRelocator extends Item {
                private List<Class<? extends EntityLiving>> stored = new ArrayList<>();
                void use(World world, Player player) {
                    EntityCapture capture = new EntityCapture(world, player);
                    EntityDeploy deploy = new EntityDeploy(world, player);
                    deploy.giveList(this.stored);
                    this.stored.clear();
                }
                void passDeviantList(List<Class<? extends EntityLiving>> newList) {
                    this.stored.addAll(newList);
                }
            }
        "#).unwrap();
        let equipment = vec![equipment("ItemCreatureRelocator", "creature_relocator", "")];
        let entities = vec![entity("EntityDeviantCow", "deviant_cow", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.deviant_relocator_items.len(), 1);
        assert_eq!(report.deviant_relocator_items[0].registry_name, "creature_relocator");
        assert!(report.needs_mob_event_handlers());
    }

    #[test]
    fn recovers_species_supermutation_movement_and_ranged_attack_scaling() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("IDeviator.java"), r#"
            interface IDeviator {
                boolean superMutateCreature() { }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"),
            "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantBear.java"), r#"
            class EntityDeviantBear extends EntityDeviantMob {
                public void updateSupermutationAI() {
                    this.func_110148_a(SharedMonsterAttributes.field_111263_d)
                        .func_111128_a(0.54 + 0.3 * (double)this.getMutation());
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantSlime.java"), r#"
            class EntityDeviantSlime extends EntityDeviantMob {
                public void updateSupermutationAI() {
                    this.func_110148_a(SharedMonsterAttributes.field_111263_d)
                        .func_111128_a(0.35 + 0.07 * (double)this.getMutation());
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantGhast.java"), r#"
            class EntityDeviantGhast extends EntityDeviantMob {
                protected EntityAIFloatAttack createShootAI() {
                    return new EntityAIFloatAttack(this,
                        (world, parent, x, y, z, strength) -> new EntityDeviantFireball(world, parent, x, y, z, 8, 4.0F),
                        SoundEvents.GHAST_SHOOT, 8);
                }
                public void updateSupermutationAI() {
                    ((EntityAIFloatAttack) ai).updateDelay(10 - 2 * this.getMutation());
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"),
            "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { this.superMutateCreature(); return true; } }"
        ).unwrap();
        let equipment = vec![equipment("ItemSupermutationRod", "supermutationrod", "")];
        let entities = vec![
            entity("EntityDeviantBear", "deviant_bear", "EntityDeviantMob"),
            entity("EntityDeviantSlime", "deviant_slime", "EntityDeviantMob"),
            entity("EntityDeviantGhast", "deviant_ghast", "EntityDeviantMob"),
        ];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.supermutation_ai.len(), 3);
        let bear = report.supermutation_ai.iter().find(|entry| entry.entity_class == "EntityDeviantBear").unwrap();
        assert_eq!(bear.movement_speed_base, Some(0.54));
        assert_eq!(bear.movement_speed_per_mutation, Some(0.3));
        let slime = report.supermutation_ai.iter().find(|entry| entry.entity_class == "EntityDeviantSlime").unwrap();
        assert_eq!(slime.movement_speed_base, Some(0.35));
        assert_eq!(slime.movement_speed_per_mutation, Some(0.07));
        let ghast = report.supermutation_ai.iter().find(|entry| entry.entity_class == "EntityDeviantGhast").unwrap();
        assert_eq!(ghast.ranged_attack_delay_base, Some(10.0));
        assert_eq!(ghast.ranged_attack_delay_per_mutation, Some(-2.0));
        assert_eq!(ghast.ranged_attack_delay_default, Some(8.0));
        assert_eq!(ghast.ranged_projectile_class.as_deref(), Some("EntityDeviantFireball"));
        assert_eq!(ghast.ranged_projectile_explosion_power, Some(4));
        assert_eq!(ghast.ranged_projectile_damage_divisor, Some(8));
        assert!(report.warnings.iter().any(|warning| warning.contains("mutable NeoForge goal adapter")));
    }

    #[test]
    fn recovers_analyzer_charge_requirements_and_species_input_output_trade() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("ItemDNAAnalyzer.java"), r#"
            class ItemDNAAnalyzer extends Item {
                ActionResult use(World worldIn, Player playerIn, Hand handIn) {
                    for (EntityLiving li : worldIn.getEntities(playerIn.getBoundingBox().inflate(12.0D))) {
                        if (li instanceof EntityCreeper) foundCreeper = true;
                        if (li instanceof EntitySkeleton) foundSkeleton = true;
                        if (li instanceof EntityChicken) foundChicken = true;
                        if (li instanceof EntityCow) foundCow = true;
                        if (li instanceof EntityEnderman) foundEnderman = true;
                    }
                    if (foundCreeper && foundSkeleton && foundChicken && foundCow && foundEnderman) {
                        player.setItemInHand(handIn, new ItemStack(ItemInit.variantAnalyzerFull, 1));
                        EntityLostDeviant dev = new EntityLostDeviant(worldIn);
                        dev.setPos(li.getX(), li.getY(), li.getZ());
                        li.discard();
                    }
                    return null;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"), "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantCow.java"), r#"
            class EntityDeviantCow extends EntityDeviantMob {
                protected Item playerInput() { return ItemInit.mechanicalPowerCell; }
                protected Item mutantOutput() { return ItemInit.superchargedCell; }
            }
        "#).unwrap();
        let fields = BTreeMap::from([
            ("variantAnalyzerFull".to_owned(), BTreeSet::from(["variantanalyzerfull".to_owned()])),
            ("mechanicalPowerCell".to_owned(), BTreeSet::from(["mechanicalpowercell".to_owned()])),
            ("superchargedCell".to_owned(), BTreeSet::from(["superchargedcell".to_owned()])),
        ]);
        let equipment = vec![equipment("ItemDNAAnalyzer", "variantanalyzerempty", "")];
        let entities = vec![entity("EntityDeviantCow", "deviant_cow", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &fields, &entities
        );
        assert_eq!(report.analyzers.len(), 1);
        assert_eq!(report.analyzers[0].charged_item, "variantanalyzerfull");
        assert_eq!(report.analyzers[0].scan_radius, 12.0);
        assert_eq!(report.analyzers[0].required_entity_classes.len(), 5);
        assert_eq!(report.deviant_entity_inputs.len(), 1);
        assert_eq!(report.deviant_entity_inputs[0].input_item, "mechanicalpowercell");
        assert_eq!(report.deviant_entity_inputs[0].output_item, "superchargedcell");
    }

    #[test]
    fn recovers_simple_block_item_rewards_and_blockstate_replacements() {
        let fields = BTreeMap::from([
            ("darkGift".to_owned(), BTreeSet::from(["dark_gift".to_owned()])),
            ("bonusDust".to_owned(), BTreeSet::from(["bonus_dust".to_owned()])),
            ("vacuumContainer".to_owned(), BTreeSet::from(["vacuum_container".to_owned()])),
            ("voidVacuum".to_owned(), BTreeSet::from(["void_vacuum".to_owned()])),
        ]);
        let present = BlockSource {
            class_name: "BlockPresent".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "present".to_owned(),
            source_path: "BlockPresent.java".to_owned(),
            source_text: r#"
                class BlockPresent extends Block {
                    boolean func_180639_a(World worldIn, BlockPos pos, State state, Player player, Hand hand) {
                        if (!worldIn.isRemote) {
                            player.addItemStackToInventory(new ItemStack(ItemInit.darkGift, 4));
                            player.addItemStackToInventory(new ItemStack(ItemInit.bonusDust, 2));
                            worldIn.func_175698_g(pos);
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        };
        let flower = BlockSource {
            class_name: "BlockVoidFlower".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "void_flower".to_owned(),
            source_path: "BlockVoidFlower.java".to_owned(),
            source_text: r#"
                class BlockVoidFlower extends Block {
                    boolean func_180639_a(World worldIn, BlockPos pos, State state, Player player, Hand hand) {
                        if (!playerIn.func_70093_af() && player.getHeldItem(hand).func_77973_b().equals(ItemInit.vacuumContainer)) {
                            worldIn.func_175656_a(pos, BlockInit.voidVacuum.getDefaultState());
                            player.getHeldItem(hand).shrink(1);
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        };
        let (actions, warnings) = scan_legacy_specific_block_interactions(&[present, flower], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(actions.len(), 2);
        let present = actions.iter().find(|action| action.registry_name == "present").unwrap();
        assert_eq!(present.output_item.as_deref(), Some("dark_gift"));
        assert_eq!(present.output_count, 4);
        assert_eq!(present.output_items, vec![
            LegacyBlockInteractionReward { item: "dark_gift".into(), count: 4 },
            LegacyBlockInteractionReward { item: "bonus_dust".into(), count: 2 },
        ]);
        assert!(present.removes_block);
        let flower = actions.iter().find(|action| action.registry_name == "void_flower").unwrap();
        assert_eq!(flower.required_item.as_deref(), Some("vacuum_container"));
        assert_eq!(flower.replacement_block.as_deref(), Some("void_vacuum"));
        assert!(flower.consumes_item);
        assert!(flower.requires_not_sneaking);
    }

    #[test]
    fn skips_block_interactions_that_depend_on_custom_world_predicates() {
        let fields = BTreeMap::from([
            ("unpoweredCell".to_owned(), BTreeSet::from(["unpowered_cell".to_owned()])),
            ("eternoCell".to_owned(), BTreeSet::from(["eterno_cell".to_owned()])),
            ("blightedCore".to_owned(), BTreeSet::from(["blighted_core".to_owned()])),
        ]);
        let charger = BlockSource {
            class_name: "BlockCellCharger".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "cell_charger".to_owned(),
            source_path: "BlockCellCharger.java".to_owned(),
            source_text: r#"
                class BlockCellCharger extends Block {
                    boolean func_180639_a(World world, BlockPos pos, State state, Player player, Hand hand) {
                        if (stack.getItem() == ItemInit.unpoweredCell) {
                            if (world.getBlockState(core).is(BlockInit.blightedCore)) {
                                player.addItemStackToInventory(new ItemStack(ItemInit.eternoCell));
                            }
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        };
        let (actions, warnings) = scan_legacy_specific_block_interactions(&[charger], &fields);
        assert!(actions.is_empty());
        assert_eq!(warnings.len(), 1);
    }


    #[test]
    fn special_harvest_output_count_recovers_constant_and_both_random_expression_orders() {
        assert_eq!(
            legacy_harvest_output_count("int getHarvestAmount() { return 4; }"),
            Some((4, 4))
        );
        assert_eq!(
            legacy_harvest_output_count("int getHarvestCount() { return 2 + world.rand.nextInt(3); }"),
            Some((2, 4))
        );
        assert_eq!(
            legacy_harvest_output_count("int quantityDropped() { return random.nextInt(3) + 2; }"),
            Some((2, 4))
        );
    }

    #[test]
    fn special_harvest_accepts_full_probability_float_suffix() {
        let block = BlockSource {
            class_name: "BlockGuaranteedOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "guaranteed_ore".to_owned(),
            source_path: "BlockGuaranteedOre.java".to_owned(),
            source_text: r#"
                class BlockGuaranteedOre implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) { return true; }
                    Item getToolNeeded() { return ItemInit.orePickaxe; }
                    Item getHarvestResult() { return ItemInit.oreShard; }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {
                        if (world.rand.nextFloat() < 1.0F) {
                            world.setBlockState(pos, BlockInit.oreStone.defaultBlockState());
                        }
                    }
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("orePickaxe".to_owned(), BTreeSet::from(["ore_pickaxe".to_owned()])),
            ("oreShard".to_owned(), BTreeSet::from(["ore_shard".to_owned()])),
            ("oreStone".to_owned(), BTreeSet::from(["ore_stone".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(harvests[0].runtime_supported);
        assert_eq!((harvests[0].replacement_chance_denominator,
            harvests[0].replacement_chance_numerator), (10_000, 10_000));
    }

    #[test]
    fn special_harvest_does_not_claim_unsupported_dynamic_yield_as_one_item() {
        let block = BlockSource {
            class_name: "BlockVoidOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "void_ore".to_owned(),
            source_path: "BlockVoidOre.java".to_owned(),
            source_text: r#"
                class BlockVoidOre implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) { return true; }
                    Item getToolNeeded() { return ItemInit.voidPickaxe; }
                    Item getHarvestResult() { return ItemInit.voidShard; }
                    int getHarvestAmount() { return getMutation() + 1; }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {}
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("voidPickaxe".to_owned(), BTreeSet::from(["void_pickaxe".to_owned()])),
            ("voidShard".to_owned(), BTreeSet::from(["void_shard".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert_eq!(harvests.len(), 1);
        assert!(!harvests[0].runtime_supported);
        assert!(warnings.iter().any(|warning| warning.contains("unsupported harvest-result quantity")));
    }

    #[test]
    fn special_harvest_integer_equality_keeps_one_in_n_probability() {
        let block = BlockSource {
            class_name: "BlockVoidOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "void_ore".to_owned(),
            source_path: "BlockVoidOre.java".to_owned(),
            source_text: r#"
                class BlockVoidOre implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) { return true; }
                    Item getToolNeeded() { return ItemInit.voidPickaxe; }
                    Item getHarvestResult() { return ItemInit.voidShard; }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {
                        if (world.rand.nextInt(10) == 0) {
                            world.setBlockState(pos, BlockInit.voidStone.defaultBlockState());
                        }
                    }
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("voidPickaxe".to_owned(), BTreeSet::from(["void_pickaxe".to_owned()])),
            ("voidShard".to_owned(), BTreeSet::from(["void_shard".to_owned()])),
            ("voidStone".to_owned(), BTreeSet::from(["void_stone".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(harvests.len(), 1);
        assert!(harvests[0].runtime_supported);
        assert_eq!(harvests[0].replacement_chance_denominator, 10);
        assert_eq!(harvests[0].replacement_chance_numerator, 1);
    }

    #[test]
    fn special_harvest_accepts_fractional_replacement_probability() {
        let block = BlockSource {
            class_name: "BlockVoidOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "void_ore".to_owned(),
            source_path: "BlockVoidOre.java".to_owned(),
            source_text: r#"
                class BlockVoidOre implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) { return true; }
                    Item getToolNeeded() { return ItemInit.voidPickaxe; }
                    Item getHarvestResult() { return ItemInit.voidShard; }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {
                        if (world.rand.nextFloat() < 0.25F) {
                            world.setBlockState(pos, BlockInit.voidStone.defaultBlockState());
                        }
                    }
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("voidPickaxe".to_owned(), BTreeSet::from(["void_pickaxe".to_owned()])),
            ("voidShard".to_owned(), BTreeSet::from(["void_shard".to_owned()])),
            ("voidStone".to_owned(), BTreeSet::from(["void_stone".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(harvests.len(), 1);
        assert!(harvests[0].runtime_supported);
        assert_eq!(harvests[0].replacement_chance_denominator, 10_000);
        assert_eq!(harvests[0].replacement_chance_numerator, 2_500);
    }

    #[test]
    fn recovers_bool_state_special_harvest_with_randomized_replacement() {
        let block = BlockSource {
            class_name: "BlockAtomiteOre".to_owned(),
            superclass: "BlockBasicBoolState".to_owned(),
            registry_name: "atomite_ore".to_owned(),
            source_path: "BlockAtomiteOre.java".to_owned(),
            source_text: r#"
                class BlockAtomiteOre extends BlockBasicBoolState implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) {
                        return this.func_176201_c(world.getBlockState(pos)) == 1
                            && player.getOffhandItem().getItem() == ItemInit.nightmarePickaxe;
                    }
                    Item getToolNeeded() { return ItemInit.nightmarePickaxe; }
                    Item getHarvestResult() { return ItemInit.atomiteFragments; }
                    int getHarvestAmount() { return 2 + world.rand.nextInt(3); }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {
                        if (world.rand.nextInt(10) < 3) {
                            world.setBlockState(pos, BlockInit.murkstone.defaultBlockState());
                        }
                    }
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("nightmarePickaxe".to_owned(), BTreeSet::from(["nightmare_pickaxe".to_owned()])),
            ("atomiteFragments".to_owned(), BTreeSet::from(["atomite_fragments".to_owned()])),
            ("murkstone".to_owned(), BTreeSet::from(["murkstone".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(harvests.len(), 1);
        let harvest = &harvests[0];
        assert!(harvest.runtime_supported);
        assert!(!harvest.always_harvestable);
        assert_eq!(harvest.required_metadata, Some(1));
        assert_eq!(harvest.required_state_property.as_deref(), Some("active"));
        assert_eq!(harvest.required_state_value, Some(true));
        assert_eq!(harvest.required_item.as_deref(), Some("nightmare_pickaxe"));
        assert_eq!(harvest.output_item.as_deref(), Some("atomite_fragments"));
        assert!(harvest.required_item_offhand);
        assert_eq!((harvest.output_min_count, harvest.output_max_count), (2, 4));
        assert_eq!(harvest.replacement_block.as_deref(), Some("murkstone"));
        assert_eq!(harvest.replacement_chance_denominator, 10);
        assert_eq!(harvest.replacement_chance_numerator, 3);
    }

    #[test]
    fn recovers_deviant_attack_divisor_that_decreases_with_mutation() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"), "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantPiglin.java"), r#"
            class EntityDeviantPiglin extends EntityDeviantMob {
                public boolean func_70652_k(Entity target) {
                    boolean hit = super.func_70652_k(target);
                    IMaxAttack.dealMaxHealth(this, target, 4 - getMutation());
                    return hit;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"), r#"
            class ItemSupermutationRod extends Item {
                public boolean onLeftClickEntity() {
                    superMutateCreature();
                    return true;
                }
            }
        "#).unwrap();
        let equipment = vec![equipment("ItemSupermutationRod", "supermutationrod", "")];
        let entities = vec![entity("EntityDeviantPiglin", "deviant_piglin", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.deviator_items.len(), 1);
        assert!(report.deviator_items[0].supermutates);
        assert_eq!(report.mutation_attacks.len(), 1);
        assert_eq!(report.mutation_attacks[0].divisor_base, 4.0);
        assert_eq!(report.mutation_attacks[0].divisor_per_mutation, -1.0);
    }

    #[test]
    fn recovers_mutation_scaled_true_damage_from_target_max_health() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"),
            "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantHusk.java"), r#"
            class EntityDeviantHusk extends EntityDeviantMob {
                public boolean func_70652_k(Entity target) {
                    boolean hit = super.func_70652_k(target);
                    IMaxAttack.dealTrueDamage(this, this.func_70638_az(),
                        this.func_70638_az().func_110138_aP()
                            * (0.5F + 0.2F * (float)this.getMutation()));
                    return hit;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"),
            "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { this.superMutateCreature(); return true; } }"
        ).unwrap();
        let equipment = vec![equipment("ItemSupermutationRod", "supermutationrod", "")];
        let entities = vec![entity("EntityDeviantHusk", "deviant_husk", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.mutation_attacks.len(), 1);
        let attack = &report.mutation_attacks[0];
        assert!(attack.deals_true_damage);
        assert_eq!(attack.divisor_base, 0.5);
        assert_eq!(attack.divisor_per_mutation, 0.2);
    }

    #[test]
    fn recovers_constant_max_health_attacks_on_deviants() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"),
            "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantGolem.java"), r#"
            class EntityDeviantGolem extends EntityDeviantMob {
                public boolean func_70652_k(Entity target) {
                    IMaxAttack.dealMaxHealth(this, target, 2);
                    return true;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"),
            "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { this.superMutateCreature(); return true; } }"
        ).unwrap();
        let equipment = vec![equipment("ItemSupermutationRod", "supermutationrod", "")];
        let entities = vec![entity("EntityDeviantGolem", "deviant_golem", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.mutation_attacks.len(), 1);
        assert!(!report.mutation_attacks[0].deals_true_damage);
        assert_eq!(report.mutation_attacks[0].divisor_base, 2.0);
        assert_eq!(report.mutation_attacks[0].divisor_per_mutation, 0.0);
    }

    #[test]
    fn recovers_compiled_lost_infinity_deviant_max_health_attack() {
        let temp = tempdir().unwrap();
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity");
        let mut class_paths = BTreeMap::new();
        class_paths.insert(
            "EntityDeviantMob".to_owned(),
            fixture_root.join("mob/entity/base/EntityDeviantMob.class"),
        );
        class_paths.insert(
            "EntityDeviantPiglin".to_owned(),
            fixture_root.join("mob/entity/deviant/EntityDeviantPiglin.class"),
        );
        let equipment = vec![equipment(
            "ItemSupermutationRod",
            "supermutationrod",
            "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { superMutateCreature(); return true; } }",
        )];
        let entities = vec![entity(
            "EntityDeviantPiglin", "deviant_piglin", "EntityDeviantMob"
        )];
        let report = scan_legacy_mob_interactions_with_compiled(
            &[temp.path().to_path_buf()],
            &equipment,
            &BTreeMap::new(),
            &entities,
            &class_paths,
        );
        let attack = report.mutation_attacks.iter()
            .find(|attack| attack.entity_class == "EntityDeviantPiglin")
            .expect("compiled Piglin attack should be recovered");
        assert!(!attack.deals_true_damage);
        assert_eq!(attack.divisor_base, 4.0);
        assert_eq!(attack.divisor_per_mutation, -1.0);
    }

    #[test]
    fn parses_leading_decimal_supermutation_ai_expressions() {
        assert_eq!(
            parse_linear_mutation_expression("0.54 + 0.3 * (double)this.getMutation()"),
            Some((0.54, 0.3))
        );
        assert_eq!(
            parse_linear_mutation_expression(".35 + .07 * getMutation()"),
            Some((0.35, 0.07))
        );
    }
    #[test]
    fn recognizes_reversed_owner_conditional_damage_predicate() {
        let temp = tempdir().unwrap();
        let source = r#"
            class EntityOwnedGuardian implements IConditionalDamage {
                boolean canBeDamaged(Entity attacker) {
                    return this.owner == attacker;
                }
            }
        "#;
        fs::write(temp.path().join("EntityOwnedGuardian.java"), source).unwrap();
        let report = scan_legacy_mob_interactions_with_compiled(
            &[temp.path().to_path_buf()],
            &[],
            &BTreeMap::new(),
            &[entity("EntityOwnedGuardian", "owned_guardian", "EntityLiving")],
            &BTreeMap::new(),
        );
        let hooks = report.max_attack_entity_hooks.iter()
            .find(|hooks| hooks.entity_class == "EntityOwnedGuardian")
            .expect("owner predicate should be preserved");
        assert_eq!(hooks.conditional_damage_owner_only, Some(true));
        assert!(report.conditional_damage_immune_entity_classes.is_empty());
    }

    #[test]
    fn recovers_compiled_single_block_projectile_reward_and_removal() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/EntityImpactProjectile".into())), // 1
                Some(ConstantPoolEntry::Class { name_index: 1 }), // 2
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())), // 3
                Some(ConstantPoolEntry::Class { name_index: 3 }), // 4
                Some(ConstantPoolEntry::Utf8("test/BlockInit".into())), // 5
                Some(ConstantPoolEntry::Class { name_index: 5 }), // 6
                Some(ConstantPoolEntry::Utf8("test/ItemInit".into())), // 7
                Some(ConstantPoolEntry::Class { name_index: 7 }), // 8
                Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into())), // 9
                Some(ConstantPoolEntry::Class { name_index: 9 }), // 10
                Some(ConstantPoolEntry::Utf8("net/minecraft/entity/item/EntityItem".into())), // 11
                Some(ConstantPoolEntry::Class { name_index: 11 }), // 12
                Some(ConstantPoolEntry::Utf8("net/minecraft/world/WorldServer".into())), // 13
                Some(ConstantPoolEntry::Class { name_index: 13 }), // 14
                Some(ConstantPoolEntry::Utf8("ore".into())), // 15
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/block/Block;".into())), // 16
                Some(ConstantPoolEntry::NameAndType { name_index: 15, descriptor_index: 16 }), // 17
                Some(ConstantPoolEntry::Fieldref { class_index: 6, name_and_type_index: 17 }), // 18
                Some(ConstantPoolEntry::Utf8("dust".into())), // 19
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/item/Item;".into())), // 20
                Some(ConstantPoolEntry::NameAndType { name_index: 19, descriptor_index: 20 }), // 21
                Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 21 }), // 22
                Some(ConstantPoolEntry::Utf8("<init>".into())), // 23
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;I)V".into())), // 24
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 24 }), // 25
                Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 25 }), // 26
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/world/World;DDDLnet/minecraft/item/ItemStack;)V".into())), // 27
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 27 }), // 28
                Some(ConstantPoolEntry::Methodref { class_index: 12, name_and_type_index: 28 }), // 29
                Some(ConstantPoolEntry::Utf8("spawnEntity".into())), // 30
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/entity/Entity;)Z".into())), // 31
                Some(ConstantPoolEntry::NameAndType { name_index: 30, descriptor_index: 31 }), // 32
                Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 32 }), // 33
                Some(ConstantPoolEntry::Utf8("setBlockToAir".into())), // 34
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/util/BlockPos;)Z".into())), // 35
                Some(ConstantPoolEntry::NameAndType { name_index: 34, descriptor_index: 35 }), // 36
                Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 36 }), // 37
                Some(ConstantPoolEntry::Utf8("deep_ore".into())), // 38
                Some(ConstantPoolEntry::NameAndType { name_index: 38, descriptor_index: 16 }), // 39
                Some(ConstantPoolEntry::Fieldref { class_index: 6, name_and_type_index: 39 }), // 40
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "func_70184_a".into(),
                descriptor: "(Lnet/minecraft/util/MovingObjectPosition;)V".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 8,
                    max_locals: 2,
                    code: vec![
                        0xbb, 0, 12, 0x59,
                        0xbb, 0, 10, 0x59, 0xb2, 0, 22, 0x10, 4, 0xb7, 0, 26,
                        0xb7, 0, 29,
                        0xb6, 0, 33,
                        0xb2, 0, 18,
                        0xb6, 0, 37,
                        0xb1,
                    ],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let source_entity = entity(
            "EntityImpactProjectile", "sample:impact_projectile", "EntityThrowable"
        );
        let fields = BTreeMap::from([
            ("ore".to_owned(), BTreeSet::from(["stone_ore".to_owned()])),
            ("deep_ore".to_owned(), BTreeSet::from(["deep_ore".to_owned()])),
            ("dust".to_owned(), BTreeSet::from(["raw_dust".to_owned()])),
        ]);
        let drops = discover_compiled_projectile_block_drops(&source_entity, &class, &fields);
        assert_eq!(drops.len(), 1);
        assert_eq!(drops[0].projectile_registry_name, "impact_projectile");
        assert_eq!(drops[0].required_block_registry_name, "sample:stone_ore");
        assert_eq!(drops[0].drop_item_registry_name, "raw_dust");
        assert_eq!(drops[0].drop_count, 4);
        assert!(drops[0].removes_block);

        // Compiled handlers with multiple distinct block targets do not
        // receive a guessed cross-product of every block and every drop.
        let mut ambiguous = class.clone();
        ambiguous.methods[0].code.as_mut().unwrap().code.splice(
            25..25,
            [0xb2, 0, 40],
        );
        assert!(discover_compiled_projectile_block_drops(
            &source_entity, &ambiguous, &fields
        ).is_empty());
    }



    fn compiled_projectile_fixture_class() -> ClassFile {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};
        ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/EntityImpactProjectile".into())), // 1
                Some(ConstantPoolEntry::Class { name_index: 1 }), // 2
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())), // 3
                Some(ConstantPoolEntry::Class { name_index: 3 }), // 4
                Some(ConstantPoolEntry::Utf8("test/BlockInit".into())), // 5
                Some(ConstantPoolEntry::Class { name_index: 5 }), // 6
                Some(ConstantPoolEntry::Utf8("test/ItemInit".into())), // 7
                Some(ConstantPoolEntry::Class { name_index: 7 }), // 8
                Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into())), // 9
                Some(ConstantPoolEntry::Class { name_index: 9 }), // 10
                Some(ConstantPoolEntry::Utf8("net/minecraft/entity/item/EntityItem".into())), // 11
                Some(ConstantPoolEntry::Class { name_index: 11 }), // 12
                Some(ConstantPoolEntry::Utf8("net/minecraft/world/WorldServer".into())), // 13
                Some(ConstantPoolEntry::Class { name_index: 13 }), // 14
                Some(ConstantPoolEntry::Utf8("ore".into())), // 15
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/block/Block;".into())), // 16
                Some(ConstantPoolEntry::NameAndType { name_index: 15, descriptor_index: 16 }), // 17
                Some(ConstantPoolEntry::Fieldref { class_index: 6, name_and_type_index: 17 }), // 18
                Some(ConstantPoolEntry::Utf8("dust".into())), // 19
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/item/Item;".into())), // 20
                Some(ConstantPoolEntry::NameAndType { name_index: 19, descriptor_index: 20 }), // 21
                Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 21 }), // 22
                Some(ConstantPoolEntry::Utf8("<init>".into())), // 23
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;I)V".into())), // 24
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 24 }), // 25
                Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 25 }), // 26
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/world/World;DDDLnet/minecraft/item/ItemStack;)V".into())), // 27
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 27 }), // 28
                Some(ConstantPoolEntry::Methodref { class_index: 12, name_and_type_index: 28 }), // 29
                Some(ConstantPoolEntry::Utf8("spawnEntity".into())), // 30
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/entity/Entity;)Z".into())), // 31
                Some(ConstantPoolEntry::NameAndType { name_index: 30, descriptor_index: 31 }), // 32
                Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 32 }), // 33
                Some(ConstantPoolEntry::Utf8("setBlockToAir".into())), // 34
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/util/BlockPos;)Z".into())), // 35
                Some(ConstantPoolEntry::NameAndType { name_index: 34, descriptor_index: 35 }), // 36
                Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 36 }), // 37
                Some(ConstantPoolEntry::Utf8("deep_ore".into())), // 38
                Some(ConstantPoolEntry::NameAndType { name_index: 38, descriptor_index: 16 }), // 39
                Some(ConstantPoolEntry::Fieldref { class_index: 6, name_and_type_index: 39 }), // 40
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "func_70184_a".into(),
                descriptor: "(Lnet/minecraft/util/MovingObjectPosition;)V".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 8,
                    max_locals: 2,
                    code: vec![0xb1],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        }
    }


    #[test]
    fn recovers_compiled_float_attack_default_delay_from_constructor_overloads() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        fn attack_class(descriptor: &str, code: Vec<u8>) -> ClassFile {
            let mut pool = vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/AttackFactory".into())), // 1
                Some(ConstantPoolEntry::Class { name_index: 1 }), // 2
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())), // 3
                Some(ConstantPoolEntry::Class { name_index: 3 }), // 4
                Some(ConstantPoolEntry::Utf8("net/minecraft/entity/ai/EntityAIFloatAttack".into())), // 5
                Some(ConstantPoolEntry::Class { name_index: 5 }), // 6
                Some(ConstantPoolEntry::Utf8("<init>".into())), // 7
                Some(ConstantPoolEntry::Utf8(descriptor.to_owned())), // 8
                Some(ConstantPoolEntry::NameAndType { name_index: 7, descriptor_index: 8 }), // 9
                Some(ConstantPoolEntry::Methodref { class_index: 6, name_and_type_index: 9 }), // 10
            ];
            if descriptor.contains("FF") {
                pool.push(Some(ConstantPoolEntry::Float(8.0))); // 11
            }
            ClassFile {
                minor_version: 0,
                major_version: 52,
                access_flags: 0,
                this_class: 2,
                super_class: 4,
                interfaces: Vec::new(),
                constant_pool: pool,
                fields: Vec::new(),
                methods: vec![MemberInfo {
                    access_flags: 0x0001,
                    name: "createShootAI".into(),
                    descriptor: "()V".into(),
                    attributes: Vec::new(),
                    code: Some(CodeAttribute {
                        max_stack: 8,
                        max_locals: 2,
                        code,
                        exception_table: Vec::new(),
                        attributes: Vec::new(),
                        line_numbers: Vec::new(),
                    }),
                }],
                attributes: Vec::new(),
                bootstrap_methods: Vec::new(),
            }
        }

        let six_arg = attack_class(
            "(Ltest/Mob;Ltest/Factory;FFLnet/minecraft/util/SoundEvent;Lnet/minecraft/util/SoundEvent;)V",
            vec![0x10, 30, 0x12, 11, 0xb7, 0, 10, 0xb1],
        );
        assert_eq!(compiled_float_attack_delay_default(&six_arg), Some(30.0));

        let four_arg = attack_class(
            "(Ltest/Mob;Ltest/Factory;Lnet/minecraft/util/SoundEvent;I)V",
            vec![0x10, 45, 0xb7, 0, 10, 0xb1],
        );
        assert_eq!(compiled_float_attack_delay_default(&four_arg), Some(45.0));

        let short_overload = attack_class(
            "(Ltest/Mob;Ltest/Factory;)V",
            vec![0xb7, 0, 10, 0xb1],
        );
        assert_eq!(compiled_float_attack_delay_default(&short_overload), Some(20.0));

        let dynamic_delay = attack_class(
            "(Ltest/Mob;Ltest/Factory;FFLnet/minecraft/util/SoundEvent;Lnet/minecraft/util/SoundEvent;)V",
            vec![0x2a, 0x2b, 0x15, 2, 0x12, 11, 0xb7, 0, 10, 0xb1],
        );
        assert_eq!(compiled_float_attack_delay_default(&dynamic_delay), None);
    }

    #[test]
    fn recovers_compiled_projectile_rewards_from_independent_block_branches() {
        use crate::bytecode::ConstantPoolEntry;

        let mut class = compiled_projectile_fixture_class();
        // Add ItemInit.gem as a second output independent from ItemInit.dust.
        class.constant_pool.extend([
            Some(ConstantPoolEntry::Utf8("gem".into())), // 41
            Some(ConstantPoolEntry::NameAndType { name_index: 41, descriptor_index: 20 }), // 42
            Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 42 }), // 43
            Some(ConstantPoolEntry::Utf8("net/minecraft/init/Blocks".into())), // 44
            Some(ConstantPoolEntry::Class { name_index: 44 }), // 45
            Some(ConstantPoolEntry::Utf8("field_150348_b".into())), // 46
            Some(ConstantPoolEntry::NameAndType { name_index: 46, descriptor_index: 16 }), // 47
            Some(ConstantPoolEntry::Fieldref { class_index: 45, name_and_type_index: 47 }), // 48
            Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;II)V".into())), // 49
            Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 49 }), // 50
            Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 50 }), // 51
            Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;)V".into())), // 52
            Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 52 }), // 53
            Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 53 }), // 54
            Some(ConstantPoolEntry::Utf8("net/minecraft/world/World".into())), // 55
            Some(ConstantPoolEntry::Class { name_index: 55 }), // 56
            Some(ConstantPoolEntry::NameAndType { name_index: 30, descriptor_index: 31 }), // 57
            Some(ConstantPoolEntry::Methodref { class_index: 56, name_and_type_index: 57 }), // 58
            Some(ConstantPoolEntry::Integer(12)), // 59
        ]);

        fn append_spawned_stack(
            code: &mut Vec<u8>,
            item_field: u16,
            amount: &[u8],
            stack_constructor: u16,
            spawn_method: u16,
        ) {
            code.extend([0xbb, 0, 12, 0x59, 0xbb, 0, 10, 0x59]);
            code.extend([0xb2, (item_field >> 8) as u8, item_field as u8]);
            code.extend_from_slice(amount);
            code.extend([
                0xb7, (stack_constructor >> 8) as u8, stack_constructor as u8,
                0xb7, 0, 29,
                0xb6, (spawn_method >> 8) as u8, spawn_method as u8,
            ]);
        }

        fn append_guarded_block(
            code: &mut Vec<u8>,
            block_field: u16,
            rewards: &[(u16, Vec<u8>, u16, u16)],
            removes_block: bool,
        ) {
            code.extend([0xb2, (block_field >> 8) as u8, block_field as u8, 0x01]);
            let branch_offset = code.len();
            code.extend([0xa6, 0, 0]); // IF_ACMPNE -> next independent block check
            for (item_field, amount, stack_constructor, spawn_method) in rewards {
                append_spawned_stack(
                    code, *item_field, amount, *stack_constructor, *spawn_method
                );
            }
            if removes_block {
                code.extend([
                    0xb2, (block_field >> 8) as u8, block_field as u8,
                    0xb6, 0, 37, // setBlockToAir
                ]);
            }
            let displacement = (code.len() as i32 - branch_offset as i32) as i16;
            code[branch_offset + 1..branch_offset + 3]
                .copy_from_slice(&displacement.to_be_bytes());
        }

        fn append_taken_guarded_block(
            code: &mut Vec<u8>,
            block_field: u16,
            rewards: &[(u16, Vec<u8>, u16, u16)],
            removes_block: bool,
        ) {
            code.extend([0xb2, (block_field >> 8) as u8, block_field as u8, 0x01]);
            let branch_offset = code.len();
            code.extend([0xa5, 0, 0]); // IF_ACMPEQ -> matching reward body
            let skip_offset = code.len();
            code.extend([0xa7, 0, 0]); // non-match skips the body
            let body_offset = code.len();
            for (item_field, amount, stack_constructor, spawn_method) in rewards {
                append_spawned_stack(
                    code, *item_field, amount, *stack_constructor, *spawn_method
                );
            }
            if removes_block {
                code.extend([
                    0xb2, (block_field >> 8) as u8, block_field as u8,
                    0xb6, 0, 37, // setBlockToAir
                ]);
            }
            let exit_offset = code.len();
            code.extend([0xa7, 0, 0]); // matching body rejoins after the case
            let end_offset = code.len();
            let matching_displacement = (body_offset as i32 - branch_offset as i32) as i16;
            code[branch_offset + 1..branch_offset + 3]
                .copy_from_slice(&matching_displacement.to_be_bytes());
            let skip_displacement = (end_offset as i32 - skip_offset as i32) as i16;
            code[skip_offset + 1..skip_offset + 3]
                .copy_from_slice(&skip_displacement.to_be_bytes());
            let exit_displacement = (end_offset as i32 - exit_offset as i32) as i16;
            code[exit_offset + 1..exit_offset + 3]
                .copy_from_slice(&exit_displacement.to_be_bytes());
        }

        let mut bytecode = Vec::new();
        append_guarded_block(&mut bytecode, 18, &[
            (22, vec![0x10, 4], 26, 33), // BIPUSH count, WorldServer spawn
            (43, vec![0x04], 26, 33),    // ICONST_1 second reward
        ], true);
        append_guarded_block(&mut bytecode, 40, &[
            (43, vec![0x05], 26, 33),    // ICONST_2
        ], true);
        append_taken_guarded_block(&mut bytecode, 18, &[
            (43, vec![0x10, 3, 0x04], 51, 33), // BIPUSH 3 + metadata through IF_ACMPEQ
        ], true);
        append_guarded_block(&mut bytecode, 40, &[
            (22, vec![0x12, 59, 0x03], 51, 33), // LDC 12, metadata ICONST_0, three-arg ItemStack
        ], true);
        append_guarded_block(&mut bytecode, 48, &[
            (43, Vec::new(), 54, 58), // one-arg ItemStack, vanilla Blocks, World.spawnEntity
        ], false);
        bytecode.push(0xb1); // RETURN
        class.methods[0].code.as_mut().unwrap().code = bytecode;

        let source_entity = entity(
            "EntityImpactProjectile", "sample:impact_projectile", "EntityThrowable"
        );
        let fields = BTreeMap::from([
            ("ore".to_owned(), BTreeSet::from(["stone_ore".to_owned()])),
            ("deep_ore".to_owned(), BTreeSet::from(["deep_ore".to_owned()])),
            ("dust".to_owned(), BTreeSet::from(["raw_dust".to_owned()])),
            ("gem".to_owned(), BTreeSet::from(["raw_gem".to_owned()])),
        ]);
        let drops = discover_compiled_projectile_block_drops(&source_entity, &class, &fields);
        assert_eq!(drops.len(), 6);

        let ore_dust = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:stone_ore"
                && drop.drop_item_registry_name == "raw_dust"
        }).expect("ore branch must retain its dust drop");
        assert_eq!(ore_dust.drop_count, 4);
        assert!(ore_dust.removes_block);

        let ore_gem = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:stone_ore"
                && drop.drop_item_registry_name == "raw_gem"
        }).expect("second reward in the ore branch must remain attached to that branch");
        assert_eq!(ore_gem.drop_count, 1);

        let deep_ore_gem = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:deep_ore"
                && drop.drop_item_registry_name == "raw_gem"
        }).expect("deep-ore reward must remain attached to its own branch");
        assert_eq!(deep_ore_gem.drop_count, 2);

        let ore_gem_three = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:stone_ore"
                && drop.drop_item_registry_name == "raw_gem"
                && drop.drop_count == 3
        }).expect("IF_ACMPEQ taken branch must be retained as its own guarded case");
        assert!(ore_gem_three.removes_block);

        let deep_ore_large_dust = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:deep_ore"
                && drop.drop_item_registry_name == "raw_dust"
                && drop.drop_count == 12
        }).expect("LDC amounts and the metadata ItemStack constructor must be preserved");
        assert!(deep_ore_large_dust.removes_block);

        let vanilla_stone = drops.iter().find(|drop| {
            drop.required_block_registry_name == "minecraft:stone"
                && drop.drop_item_registry_name == "raw_gem"
                && drop.drop_count == 1
        }).expect("vanilla Blocks and one-argument ItemStack targets must be recovered");
        assert!(!vanilla_stone.removes_block);
        assert!(drops.iter().filter(|drop| {
            drop.required_block_registry_name != "minecraft:stone"
        }).all(|drop| drop.removes_block));
    }

    #[test]
    fn recovers_reversed_entity_reactive_damage_multiplier() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityReactiveArmor.java"), r#"
            class EntityReactiveArmor implements IEntityReactive {
                float hitEffect(Entity attacker, float incomingDamage) {
                    return 0.65F * incomingDamage;
                }
            }
        "#).unwrap();
        let report = scan_legacy_mob_interactions_with_compiled(
            &[temp.path().to_path_buf()],
            &[],
            &BTreeMap::new(),
            &[entity("EntityReactiveArmor", "reactive_armor", "EntityLiving")],
            &BTreeMap::new(),
        );
        let hooks = report.max_attack_entity_hooks.iter()
            .find(|hooks| hooks.entity_class == "EntityReactiveArmor")
            .expect("IEntityReactive should produce a scalar hit hook");
        assert!((hooks.hit_effect_multiplier.unwrap() - 0.65).abs() < 0.0001);
    }

    #[test]
    fn recovers_reversed_compiled_entity_reactive_damage_multiplier() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/EntityReactive".into())),
                Some(ConstantPoolEntry::Class { name_index: 1 }),
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())),
                Some(ConstantPoolEntry::Class { name_index: 3 }),
                Some(ConstantPoolEntry::Float(0.65)),
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "hitEffect".into(),
                descriptor: "(Lnet/minecraft/entity/Entity;F)F".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 2,
                    max_locals: 3,
                    code: vec![0x12, 5, 0x24, 0x6a, 0xae],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        assert!((compiled_hit_effect_multiplier(&class).unwrap() - 0.65).abs() < 0.0001);
    }


    #[test]
    fn compiled_scalar_reactions_evaluate_constant_arithmetic() {
        use crate::bytecode::{CodeAttribute, MemberInfo};

        fn class_with_return(code: Vec<u8>) -> ClassFile {
            ClassFile {
                minor_version: 0,
                major_version: 52,
                access_flags: 0,
                this_class: 2,
                super_class: 4,
                interfaces: Vec::new(),
                constant_pool: vec![
                    None,
                    Some(crate::bytecode::ConstantPoolEntry::Utf8("test/Reaction".into())),
                    Some(crate::bytecode::ConstantPoolEntry::Class { name_index: 1 }),
                    Some(crate::bytecode::ConstantPoolEntry::Utf8("java/lang/Object".into())),
                    Some(crate::bytecode::ConstantPoolEntry::Class { name_index: 3 }),
                ],
                fields: Vec::new(),
                methods: vec![MemberInfo {
                    access_flags: 0x0001,
                    name: "getKnockbackResistance".into(),
                    descriptor: "()F".into(),
                    attributes: Vec::new(),
                    code: Some(CodeAttribute {
                        max_stack: 4,
                        max_locals: 1,
                        code,
                        exception_table: Vec::new(),
                        attributes: Vec::new(),
                        line_numbers: Vec::new(),
                    }),
                }],
                attributes: Vec::new(),
                bootstrap_methods: Vec::new(),
            }
        }

        let cases = [
            // ICONST_3 + ICONST_2, followed by integer addition.
            (vec![0x06, 0x05, 0x60, 0x86, 0xae], 5.0),
            (vec![0x06, 0x05, 0x64, 0x86, 0xae], 1.0),
            (vec![0x06, 0x05, 0x68, 0x86, 0xae], 6.0),
            (vec![0x06, 0x05, 0x6c, 0x86, 0xae], 1.0),
            (vec![0x06, 0x05, 0x70, 0x86, 0xae], 1.0),
            // Float arithmetic, including a computed fractional constant.
            (vec![0x0c, 0x0d, 0x62, 0xae], 3.0),
            (vec![0x0d, 0x0c, 0x66, 0xae], 1.0),
            (vec![0x0d, 0x0c, 0x6a, 0xae], 2.0),
            (vec![0x0c, 0x0d, 0x6e, 0xae], 0.5),
            (vec![0x0d, 0x0c, 0x72, 0xae], 0.0),
            // Double arithmetic, conversion, and unary sign.
            (vec![0x0f, 0x0f, 0x63, 0x90, 0xae], 2.0),
            (vec![0x0c, 0x0d, 0x6e, 0x76, 0xae], -0.5),
        ];

        for (code, expected) in cases {
            let class = class_with_return(code);
            let recovered = compiled_scalar_return(&class, "getKnockbackResistance")
                .expect("constant scalar return should be evaluated");
            assert!(
                (recovered - expected).abs() < 0.0001,
                "expected {expected}, got {recovered}"
            );
        }
    }

    #[test]
    fn compiled_entity_reactive_multiplier_evaluates_constant_expressions() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        fn reaction_class(code: Vec<u8>) -> ClassFile {
            ClassFile {
                minor_version: 0,
                major_version: 52,
                access_flags: 0,
                this_class: 2,
                super_class: 4,
                interfaces: Vec::new(),
                constant_pool: vec![
                    None,
                    Some(ConstantPoolEntry::Utf8("test/EntityReactive".into())),
                    Some(ConstantPoolEntry::Class { name_index: 1 }),
                    Some(ConstantPoolEntry::Utf8("java/lang/Object".into())),
                    Some(ConstantPoolEntry::Class { name_index: 3 }),
                ],
                fields: Vec::new(),
                methods: vec![MemberInfo {
                    access_flags: 0x0001,
                    name: "hitEffect".into(),
                    descriptor: "(Lnet/minecraft/entity/Entity;F)F".into(),
                    attributes: Vec::new(),
                    code: Some(CodeAttribute {
                        max_stack: 4,
                        max_locals: 3,
                        code,
                        exception_table: Vec::new(),
                        attributes: Vec::new(),
                        line_numbers: Vec::new(),
                    }),
                }],
                attributes: Vec::new(),
                bootstrap_methods: Vec::new(),
            }
        }

        // The divisor is folded before the incoming damage load.
        let constant_first = reaction_class(vec![0x0c, 0x0d, 0x6e, 0x24, 0x6a, 0xae]);
        assert!((compiled_hit_effect_multiplier(&constant_first).unwrap() - 0.5).abs() < 0.0001);

        // Equivalent bytecode with the damage load first.
        let damage_first = reaction_class(vec![0x24, 0x0c, 0x0d, 0x6e, 0x6a, 0xae]);
        assert!((compiled_hit_effect_multiplier(&damage_first).unwrap() - 0.5).abs() < 0.0001);

        // Dividing damage by a computed constant is a valid scalar multiplier.
        let divided = reaction_class(vec![0x24, 0x0d, 0x0c, 0x62, 0x6e, 0xae]);
        assert!((compiled_hit_effect_multiplier(&divided).unwrap() - (1.0 / 3.0)).abs() < 0.0001);

        // A constant divided by damage is nonlinear and must not be inferred as
        // a scalar multiplier.
        let reciprocal = reaction_class(vec![0x0c, 0x24, 0x6e, 0xae]);
        assert_eq!(compiled_hit_effect_multiplier(&reciprocal), None);
    }

}

                }) {
                    self.position += 1;
                }
                let name = self.chars[start..self.position].iter().collect::<String>();
                (self.variable == Some(name.as_str())).then_some((1.0, 0.0))
            }
            character if character.is_ascii_digit() || character == '.' => {
                let start = self.position;
                while self.chars.get(self.position).is_some_and(|character| {
                    character.is_ascii_digit() || *character == '.'
                }) {
                    self.position += 1;
                }
                if self.chars.get(self.position).is_some_and(|character| *character == 'e' || *character == 'E') {
                    self.position += 1;
                    if self.chars.get(self.position).is_some_and(|character| *character == '+' || *character == '-') {
                        self.position += 1;
                    }
                    let exponent_start = self.position;
                    while self.chars.get(self.position).is_some_and(|character| character.is_ascii_digit()) {
                        self.position += 1;
                    }
                    if exponent_start == self.position { return None; }
                }
                if self.chars.get(self.position).is_some_and(|character| {
                    matches!(*character, 'f' | 'F' | 'd' | 'D')
                }) {
                    self.position += 1;
                }
                let raw = self.chars[start..self.position].iter().collect::<String>();
                let number = raw.trim_end_matches(['f', 'F', 'd', 'D']).parse::<f64>().ok()?;
                number.is_finite().then_some((0.0, number))
            }
            _ => None,
        }
    }
}

fn parse_java_combat_scalar_expression(
    expression: &str,
    variable: Option<&str>,
) -> Option<(f64, f64)> {
    let mut parser = JavaCombatScalarExpressionParser::new(expression, variable);
    let value = parser.parse_expression()?;
    parser.skip_whitespace();
    (parser.position == parser.chars.len()
        && value.0.is_finite()
        && value.1.is_finite())
        .then_some(value)
}

fn source_java_return_expression(
    body: &str,
    variable: Option<&str>,
) -> Option<(f64, f64)> {
    let statement = Regex::new(r"(?is)^\s*return\s+(.+?)\s*;\s*$").unwrap();
    let expression = statement.captures(body)?.get(1)?.as_str();
    parse_java_combat_scalar_expression(expression, variable)
}

fn source_scalar_return(body: &str) -> Option<f32> {
    let (coefficient, constant) = source_java_return_expression(body, None)?;
    (coefficient.abs() <= f64::EPSILON
        && constant.is_finite()
        && constant.abs() <= f32::MAX as f64)
        .then_some(constant as f32)
}

fn compiled_owner_predicate(class: &ClassFile) -> Option<bool> {
    let method = class.methods.iter().find(|method| method.name == "canBeDamaged")?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let owner_field_loaded = instructions.iter().enumerate().any(|(index, instruction)| {
        instruction.opcode == 0xb4 && instruction.operands.get(0..2).is_some_and(|bytes| {
            class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
                .is_some_and(|(_, field, _)| field == "owner")
        }) && instructions.iter().skip(index + 1).take(6).any(|candidate| {
            matches!(candidate.opcode, 0xa5 | 0xa6)
        })
    });
    if !owner_field_loaded { return None; }
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xa5 | 0xa6) || instruction.operands.len() < 2 {
            continue;
        }
        let branch = i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i32;
        let target = (instruction.offset as i32).checked_add(branch)?;
        let equality_offset = if instruction.opcode == 0xa5 {
            target
        } else {
            (instruction.offset + 3) as i32
        };
        let start = instructions.iter().position(|candidate| candidate.offset as i32 == equality_offset)?;
        for return_index in start..instructions.len().min(start + 10) {
            if instructions[return_index].opcode == 0xac {
                if return_index == 0 { return None; }
                return compiled_boolean_constant(class, &instructions[return_index - 1]);
            }
            if matches!(instructions[return_index].opcode, 0xa7 | 0xaa | 0xab) { break; }
        }
        if index + 1 >= instructions.len() { break; }
    }
    None
}

fn compiled_combat_numeric_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<f32> {
    match instruction.opcode {
        0x0b => Some(0.0),
        0x0c => Some(1.0),
        0x0d => Some(2.0),
        0x0e => Some(0.0),
        0x0f => Some(1.0),
        0x10 => Some(*instruction.operands.first()? as i8 as f32),
        0x11 if instruction.operands.len() >= 2 =>
            Some(i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as f32),
        0x12 => match class.constant(*instruction.operands.first()? as u16)? {
            ConstantValue::Float(value) => Some(value),
            ConstantValue::Double(value) => Some(value as f32),
            ConstantValue::Integer(value) => Some(value as f32),
            _ => None,
        },
        0x13 if instruction.operands.len() >= 2 => match class.constant(
            u16::from_be_bytes([instruction.operands[0], instruction.operands[1]])
        )? {
            ConstantValue::Float(value) => Some(value),
            ConstantValue::Double(value) => Some(value as f32),
            ConstantValue::Integer(value) => Some(value as f32),
            _ => None,
        },
        _ => None,
    }
}

fn compiled_constant_expression(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
) -> Option<f32> {
    let mut stack = Vec::<f64>::new();
    for instruction in instructions {
        if let Some(value) = compiled_combat_numeric_constant(class, instruction) {
            stack.push(value as f64);
            continue;
        }
        match instruction.opcode {
            // Unary integer, float, and double negation.
            0x74..=0x77 => {
                let value = stack.last_mut()?;
                *value = -*value;
            }
            // Integer/long/float/double arithmetic. Long values are represented
            // as f64 here because these combat callbacks return scalar values.
            0x60..=0x63 | 0x64..=0x67 | 0x68..=0x6b | 0x6c..=0x6f
            | 0x70..=0x73 => {
                let right = stack.pop()?;
                let left = stack.pop()?;
                let value = match instruction.opcode {
                    0x60..=0x63 => left + right,
                    0x64..=0x67 => left - right,
                    0x68..=0x6b => left * right,
                    0x6c..=0x6f if right.abs() > f64::EPSILON => left / right,
                    0x70..=0x73 if right.abs() > f64::EPSILON => left % right,
                    _ => return None,
                };
                if !value.is_finite() { return None; }
                stack.push(value);
            }
            // Numeric primitive conversions do not change the recovered scalar.
            0x85..=0x90 => {}
            _ => return None,
        }
    }
    if stack.len() != 1 { return None; }
    let value = stack[0];
    (value.is_finite() && value.abs() <= f32::MAX as f64).then_some(value as f32)
}

fn compiled_constant_suffix(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    end: usize,
) -> Option<f32> {
    let earliest = end.saturating_sub(10);
    for start in (earliest..end).rev() {
        if let Some(value) = compiled_constant_expression(class, &instructions[start..end]) {
            return Some(value);
        }
    }
    None
}

fn compiled_scalar_return(class: &ClassFile, method_name: &str) -> Option<f32> {
    let method = class.methods.iter().find(|method| method.name == method_name)?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xae | 0xaf) { continue; }
        if let Some(value) = compiled_constant_suffix(class, &instructions, index) {
            return Some(value);
        }
    }
    None
}


fn compiled_hit_effect_multiplier(class: &ClassFile) -> Option<f32> {
    let method = class.methods.iter().find(|method| method.name == "hitEffect")?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0x6a | 0x6b | 0x6e | 0x6f) {
            continue;
        }

        // Only accept a multiplication/division where one operand is the
        // incoming damage parameter and the other is a constant-only expression.
        // Searching a short suffix allows javac's FCONST/FDIV/FLOAD/FMUL form
        // without treating unrelated method constants as damage multipliers.
        let mut recovered = None;
        let start = index.saturating_sub(10);
        for load_index in (start..index).rev() {
            let load = instructions[load_index].opcode;
            let is_float_or_double_load = matches!(load, 0x17 | 0x18 | 0x22..=0x29);
            if !is_float_or_double_load { continue; }
            let left = compiled_constant_suffix(class, &instructions, load_index);
            let right = compiled_constant_expression(
                class,
                &instructions[load_index + 1..index],
            );
            match (left, right) {
                (Some(value), None) if instruction.opcode == 0x6a || instruction.opcode == 0x6b => {
                    recovered = Some(value);
                    break;
                }
                (None, Some(value)) => {
                    recovered = match instruction.opcode {
                        0x6a | 0x6b => Some(value),
                        0x6e | 0x6f if value.abs() > f32::EPSILON => Some(1.0 / value),
                        _ => None,
                    };
                    break;
                }
                _ => {}
            }
        }
        if let Some(value) = recovered.filter(|value| value.is_finite()) {
            return Some(value);
        }
    }
    None
}


fn discover_projectile_block_drops(
    entity: &EntityMetadata,
    classes: &BTreeMap<String, JavaClassSource>,
    source_fields: &RegistryFields,
) -> Vec<LegacyProjectileBlockDrop> {
    let Some(source) = classes.get(simple_class_name(&entity.class_name)).map(|class| class.source.as_str()) else {
        return Vec::new();
    };
    let Some(body) = first_method_body(source, &["onImpact", "func_70184_a"]) else {
        return Vec::new();
    };
    if !body.contains("Type.BLOCK") && !body.contains("field_72313_a") {
        return Vec::new();
    }

    let if_pattern = Regex::new(r"(?is)\bif\s*\(").unwrap();
    let block_reference = Regex::new(
        r"(?is)\b(Blocks|BlockInit)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)"
    ).unwrap();
    let stack_reference = Regex::new(
        r"(?is)new\s+ItemStack\s*\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)\s*(?:,\s*(\d+)\s*)?"
    ).unwrap();
    let removes_block_pattern = Regex::new(
        r"(?is)(?:func_175698_g|setBlockToAir|removeBlock)\s*\("
    ).unwrap();
    let spawns_drop_pattern = Regex::new(
        r"(?is)(?:func_72838_d|spawnEntity|addFreshEntity)\s*\("
    ).unwrap();
    let vanilla_fields = include_str!("mcp_1710_item_block_fields.csv");
    let namespace = entity.registry_name.split_once(':')
        .map(|(namespace, _)| namespace).unwrap_or("mod");
    let mut rules = Vec::new();

    // Preserve each independently guarded impact branch. A single projectile can
    // legitimately mine several different blocks, with different drops.
    for condition_match in if_pattern.find_iter(&body) {
        let Some(relative_open) = body[condition_match.start()..condition_match.end()].find('(') else {
            continue;
        };
        let condition_open = condition_match.start() + relative_open;
        let Ok((condition, condition_end)) =
            crate::source::java::extract_balanced(&body, condition_open, '(', ')')
        else {
            continue;
        };
        let block_references = block_reference.captures_iter(&condition)
            .filter_map(|capture| Some((
                capture.get(1)?.as_str().to_owned(),
                capture.get(2)?.as_str().to_owned(),
            )))
            .collect::<Vec<_>>();
        if block_references.is_empty() {
            continue;
        }
        let Some(relative_brace) = body[condition_end..].find('{') else {
            continue;
        };
        let branch_open = condition_end + relative_brace;
        if body[condition_end..branch_open].contains(';') {
            continue;
        }
        let Ok((branch, _)) =
            crate::source::java::extract_balanced(&body, branch_open, '{', '}')
        else {
            continue;
        };
        if !branch.contains("EntityItem") || !spawns_drop_pattern.is_match(&branch) {
            continue;
        }

        let removes_block = removes_block_pattern.is_match(&branch)
            || Regex::new(r"(?is)\b(?:setBlock|func_180501_a)\s*\([^;]*?(?:Blocks\.air|Blocks\.field_150350_a)")
                .unwrap().is_match(&branch);
        let drop_stacks = stack_reference.captures_iter(&branch)
            .filter_map(|stack| {
                let drop_field = stack.get(1)?.as_str();
                let drop_item_registry_name = registry_id(source_fields, drop_field)?;
                let drop_count = stack.get(2)
                    .and_then(|value| value.as_str().parse::<u32>().ok())
                    .filter(|value| (1..=127).contains(value))
                    .unwrap_or(1);
                Some((drop_item_registry_name, drop_count))
            })
            .collect::<Vec<_>>();
        for (block_owner, block_field) in block_references {
            let required_block_registry_name = if block_owner == "Blocks" {
                let Some(path) = vanilla_fields.lines().find_map(|line| {
                    let (field, path) = line.split_once(',')?;
                    (field == block_field).then_some(path)
                }) else {
                    continue;
                };
                format!("minecraft:{path}")
            } else {
                let Some(path) = registry_id(source_fields, &block_field) else {
                    continue;
                };
                format!("{namespace}:{path}")
            };
            for (drop_item_registry_name, drop_count) in &drop_stacks {
                rules.push(LegacyProjectileBlockDrop {
                    projectile_class: simple_class_name(&entity.class_name).to_owned(),
                    projectile_registry_name: entity.registry_name.rsplit(':').next()
                        .unwrap_or(&entity.registry_name).to_ascii_lowercase(),
                    required_block_registry_name: required_block_registry_name.clone(),
                    drop_item_registry_name: drop_item_registry_name.clone(),
                    drop_count: *drop_count,
                    removes_block,
                });
            }
        }
    }

    rules.sort_by(|left, right| {
        (
            &left.required_block_registry_name,
            &left.drop_item_registry_name,
            left.drop_count,
            left.removes_block,
        ).cmp(&(
            &right.required_block_registry_name,
            &right.drop_item_registry_name,
            right.drop_count,
            right.removes_block,
        ))
    });
    rules.dedup_by(|left, right| {
        left.required_block_registry_name == right.required_block_registry_name
            && left.drop_item_registry_name == right.drop_item_registry_name
            && left.drop_count == right.drop_count
            && left.removes_block == right.removes_block
    });
    rules
}

fn compiled_projectile_integer_constant(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some(instruction.opcode as i32 - 0x03),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 =>
            Some(i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i32),
        0x12 => match class.constant(*instruction.operands.first()? as u16)? {
            ConstantValue::Integer(value) => Some(value),
            _ => None,
        },
        0x13 if instruction.operands.len() >= 2 => match class.constant(
            u16::from_be_bytes([instruction.operands[0], instruction.operands[1]])
        )? {
            ConstantValue::Integer(value) => Some(value),
            _ => None,
        },
        _ => None,
    }
}

/// Compiled-only fallback for a projectile with a single unambiguous block/drop
/// pair in its impact handler. Multi-block impact handlers are left to the
/// source branch scanner so unrelated item and block references are never paired.
fn discover_compiled_projectile_block_drops(
    entity: &EntityMetadata,
    class: &ClassFile,
    source_fields: &RegistryFields,
) -> Vec<LegacyProjectileBlockDrop> {
    let Some(method) = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "onImpact" | "func_70184_a")
    }) else {
        return Vec::new();
    };
    let Some(code) = method.code.as_ref() else { return Vec::new() };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new() };
    let namespace = entity.registry_name.split_once(':')
        .map(|(namespace, _)| namespace).unwrap_or("mod");
    let vanilla_fields = include_str!("mcp_1710_item_block_fields.csv");

    let resolve_block_field = |instruction: &crate::bytecode::Instruction| -> Option<String> {
        if instruction.opcode != 0xb2 { return None; }
        let bytes = instruction.operands.get(0..2)?;
        let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
        let (owner, field, descriptor) = class.member_reference(constant)?;
        let owner_name = simple_class_name(&owner);
        if owner_name == "BlockInit" && descriptor.contains("/block/Block;") {
            return registry_id(source_fields, &field)
                .map(|path| format!("{namespace}:{path}"));
        }
        if owner_name == "Blocks" {
            return vanilla_fields.lines().find_map(|line| {
                let (known_field, path) = line.split_once(',')?;
                (known_field == field).then(|| format!("minecraft:{path}"))
            });
        }
        None
    };

    // javac commonly emits IF_ACMPNE to skip the reward logic when the block
    // comparison fails. Recover each guarded fall-through region independently
    // so multiple block targets never become a guessed block/drop cross-product.
    let mut branch_drops = Vec::<LegacyProjectileBlockDrop>::new();
    for (branch_index, branch) in instructions.iter().enumerate() {
        if !matches!(branch.opcode, 0xa5 | 0xa6) || branch.operands.len() < 2 {
            continue;
        }
        let displacement = i16::from_be_bytes([branch.operands[0], branch.operands[1]]) as i32;
        let Some(target_offset) = (branch.offset as i32).checked_add(displacement) else { continue; };
        let Some(target_index) = instructions.iter()
            .position(|candidate| candidate.offset as i32 == target_offset)
        else { continue; };
        if target_index <= branch_index + 1 { continue; }

        // IF_ACMPNE executes the matching case in the fall-through region.
        // IF_ACMPEQ is accepted only when its taken region ends at a forward GOTO,
        // so its matching body can be isolated without consuming the following case.
        let (region_start, region_end) = if branch.opcode == 0xa6 {
            (branch_index + 1, target_index)
        } else {
            let Some(skip_goto) = instructions.get(branch_index + 1)
                .filter(|candidate| candidate.opcode == 0xa7 && candidate.operands.len() >= 2)
            else { continue; };
            let skip_offset = i16::from_be_bytes([
                skip_goto.operands[0], skip_goto.operands[1]
            ]) as i32;
            let Some(skip_destination) = (skip_goto.offset as i32).checked_add(skip_offset) else {
                continue;
            };
            if !instructions.iter().any(|candidate| candidate.offset as i32 == skip_destination) {
                continue;
            }
            let Some((goto_index, exit_destination)) = instructions.iter().enumerate()
                .skip(target_index)
                .find_map(|(index, candidate)| {
                    if candidate.opcode != 0xa7 || candidate.operands.len() < 2 {
                        return None;
                    }
                    let offset = i16::from_be_bytes([
                        candidate.operands[0], candidate.operands[1]
                    ]) as i32;
                    let destination = (candidate.offset as i32).checked_add(offset)?;
                    (destination > candidate.offset as i32
                        && instructions.iter().any(|next| next.offset as i32 == destination))
                        .then_some((index, destination))
                })
            else { continue; };
            // Accept only the ordinary if/else layout where both paths rejoin
            // at the same instruction. Nested or more complex control flow stays
            // unsupported instead of broadening the inferred reward region.
            if exit_destination != skip_destination { continue; }
            (target_index, goto_index)
        };
        if region_end <= region_start { continue; }

        // The compared block field should be immediately adjacent to the branch.
        // Taking the nearest candidate avoids capturing an earlier branch's field
        // when two independent checks are back-to-back.
        let Some(block_id) = instructions[..branch_index].iter().rev().take(8)
            .find_map(|candidate| resolve_block_field(candidate))
        else { continue; };

        let region = &instructions[region_start..region_end];
        // Keep this fallback limited to a straight-line reward body. Any nested
        // conditional or switch needs its own branch-to-target association.
        if region.iter().any(|candidate| {
            matches!(candidate.opcode, 0x99..=0xa6 | 0xaa | 0xab | 0xc6 | 0xc7)
        }) {
            continue;
        }
        let mut inside_item_stack = false;
        let mut pending_drop_item = None::<String>;
        let mut has_entity_item = false;
        let mut spawns_entity = false;
        let mut removes_block = false;
        let mut drop_stacks = Vec::<(String, u32)>::new();

        for (region_index, instruction) in region.iter().enumerate() {
            if instruction.opcode == 0xbb {
                if let Some(bytes) = instruction.operands.get(0..2) {
                    let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
                    if class.class_name(constant)
                        .is_some_and(|name| simple_class_name(name) == "EntityItem")
                    {
                        has_entity_item = true;
                    }
                    if class.class_name(constant)
                        .is_some_and(|name| simple_class_name(name) == "ItemStack")
                    {
                        inside_item_stack = true;
                        pending_drop_item = None;
                    }
                }
            }

            if instruction.opcode == 0xb2 && inside_item_stack {
                let Some(bytes) = instruction.operands.get(0..2) else { continue };
                let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
                let Some((owner, field, descriptor)) = class.member_reference(constant) else { continue };
                if simple_class_name(&owner) == "ItemInit" && descriptor.contains("/item/Item;") {
                    pending_drop_item = registry_id(source_fields, &field);
                }
            } else if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) {
                let Some(bytes) = instruction.operands.get(0..2) else { continue };
                let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
                let Some((owner, name, descriptor)) = class.member_reference(constant) else { continue };
                let owner_name = simple_class_name(&owner);
                if owner_name == "ItemStack" && name == "<init>" && inside_item_stack {
                    if let Some(item) = pending_drop_item.take() {
                        let absolute_index = region_start + region_index;
                        let count = if descriptor.ends_with("/item/Item;I)V") {
                            absolute_index.checked_sub(1)
                                .and_then(|amount_index| instructions.get(amount_index))
                                .and_then(|amount| compiled_projectile_integer_constant(class, amount))
                                .and_then(|value| u32::try_from(value).ok())
                                .filter(|value| (1..=127).contains(value))
                        } else if descriptor.ends_with("/item/Item;II)V") {
                            absolute_index.checked_sub(2)
                                .and_then(|amount_index| instructions.get(amount_index))
                                .and_then(|amount| compiled_projectile_integer_constant(class, amount))
                                .and_then(|value| u32::try_from(value).ok())
                                .filter(|value| (1..=127).contains(value))
                        } else if descriptor.ends_with("/item/Item;)V") {
                            Some(1)
                        } else {
                            None
                        };
                        if let Some(count) = count {
                            drop_stacks.push((item, count));
                        }
                    }
                    inside_item_stack = false;
                }
                if matches!(owner_name, "World" | "WorldServer" | "ServerLevel")
                    && matches!(name.as_str(), "func_72838_d" | "spawnEntity" | "addFreshEntity") {
                    spawns_entity = true;
                }
                if matches!(name.as_str(), "func_175698_g" | "setBlockToAir" | "removeBlock") {
                    removes_block = true;
                }
            }
        }

        drop_stacks.sort();
        drop_stacks.dedup();
        if !has_entity_item || !spawns_entity || drop_stacks.is_empty() { continue; }
        for (drop_item_registry_name, drop_count) in drop_stacks {
            branch_drops.push(LegacyProjectileBlockDrop {
                projectile_class: simple_class_name(&entity.class_name).to_owned(),
                projectile_registry_name: entity.registry_name.rsplit(':').next()
                    .unwrap_or(&entity.registry_name).to_ascii_lowercase(),
                required_block_registry_name: block_id.clone(),
                drop_item_registry_name,
                drop_count,
                removes_block,
            });
        }
    }

    branch_drops.sort_by(|left, right| (
        &left.required_block_registry_name,
        &left.drop_item_registry_name,
        left.drop_count,
        left.removes_block,
    ).cmp(&(
        &right.required_block_registry_name,
        &right.drop_item_registry_name,
        right.drop_count,
        right.removes_block,
    )));
    branch_drops.dedup_by(|left, right| {
        left.required_block_registry_name == right.required_block_registry_name
            && left.drop_item_registry_name == right.drop_item_registry_name
            && left.drop_count == right.drop_count
            && left.removes_block == right.removes_block
    });
    if !branch_drops.is_empty() {
        return branch_drops;
    }

    // Conservative compatibility fallback for straight-line compiled methods
    // with exactly one distinct block target and no branch structure.
    let mut block_ids = BTreeSet::new();
    let mut drop_stacks = Vec::<(String, u32)>::new();
    let mut inside_item_stack = false;
    let mut pending_drop_item = None::<String>;
    let mut has_entity_item = false;
    let mut spawns_entity = false;
    let mut removes_block = false;

    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode == 0xbb {
            if let Some(bytes) = instruction.operands.get(0..2) {
                let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
                if class.class_name(constant)
                    .is_some_and(|name| simple_class_name(name) == "EntityItem")
                {
                    has_entity_item = true;
                }
                if class.class_name(constant)
                    .is_some_and(|name| simple_class_name(name) == "ItemStack")
                {
                    inside_item_stack = true;
                    pending_drop_item = None;
                }
            }
        }

        if instruction.opcode == 0xb2 {
            if let Some(block_id) = resolve_block_field(instruction) {
                block_ids.insert(block_id);
            }
            let Some(bytes) = instruction.operands.get(0..2) else { continue };
            let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
            let Some((owner, field, descriptor)) = class.member_reference(constant) else { continue };
            if inside_item_stack && simple_class_name(&owner) == "ItemInit"
                && descriptor.contains("/item/Item;")
            {
                pending_drop_item = registry_id(source_fields, &field);
            }
        } else if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) {
            let Some(bytes) = instruction.operands.get(0..2) else { continue };
            let constant = u16::from_be_bytes([bytes[0], bytes[1]]);
            let Some((owner, name, descriptor)) = class.member_reference(constant) else { continue };
            let owner_name = simple_class_name(&owner);
            if owner_name == "ItemStack" && name == "<init>" && inside_item_stack {
                if let Some(item) = pending_drop_item.take() {
                    let count = if descriptor.ends_with("/item/Item;I)V") {
                        index.checked_sub(1)
                            .and_then(|amount_index| instructions.get(amount_index))
                            .and_then(|amount| compiled_projectile_integer_constant(class, amount))
                            .and_then(|value| u32::try_from(value).ok())
                            .filter(|value| (1..=127).contains(value))
                    } else if descriptor.ends_with("/item/Item;II)V") {
                        index.checked_sub(2)
                            .and_then(|amount_index| instructions.get(amount_index))
                            .and_then(|amount| compiled_projectile_integer_constant(class, amount))
                            .and_then(|value| u32::try_from(value).ok())
                            .filter(|value| (1..=127).contains(value))
                    } else if descriptor.ends_with("/item/Item;)V") {
                        Some(1)
                    } else {
                        None
                    };
                    if let Some(count) = count { drop_stacks.push((item, count)); }
                }
                inside_item_stack = false;
            }
            if matches!(owner_name, "World" | "WorldServer" | "ServerLevel")
                && matches!(name.as_str(), "func_72838_d" | "spawnEntity" | "addFreshEntity") {
                spawns_entity = true;
            }
            if matches!(name.as_str(), "func_175698_g" | "setBlockToAir" | "removeBlock") {
                removes_block = true;
            }
        }
    }

    drop_stacks.sort();
    drop_stacks.dedup();
    if !has_entity_item || !spawns_entity || block_ids.len() != 1 || drop_stacks.is_empty() {
        return Vec::new();
    }
    let required_block_registry_name = block_ids.into_iter().next().unwrap_or_default();
    drop_stacks.into_iter().map(|(drop_item_registry_name, drop_count)| {
        LegacyProjectileBlockDrop {
            projectile_class: simple_class_name(&entity.class_name).to_owned(),
            projectile_registry_name: entity.registry_name.rsplit(':').next()
                .unwrap_or(&entity.registry_name).to_ascii_lowercase(),
            required_block_registry_name: required_block_registry_name.clone(),
            drop_item_registry_name,
            drop_count,
            removes_block,
        }
    }).collect()
}

pub fn scan_legacy_mob_interactions_with_compiled(
    roots: &[PathBuf],
    equipment: &[EquipmentSource],
    source_fields: &RegistryFields,
    entities: &[EntityMetadata],
    class_paths: &BTreeMap<String, PathBuf>,
) -> LegacyMobInteractionReport {
    let (classes, parents) = java_classes(roots);
    let compiled: HashMap<String, ClassFile> = class_paths.values().filter_map(|path| {
        let bytes = fs::read(path).ok()?;
        let class = ClassFile::parse(&bytes).ok()?;
        let name = class.this_name().map(simple_class_name)?.to_owned();
        Some((name, class))
    }).collect();
    let entity_map = entity_metadata_map(entities);
    let custom_sound_names = source_sound_field_names(&classes)
        .into_iter().chain(compiled_sound_field_names(&compiled))
        .collect::<HashMap<_, _>>();
    let mut report = LegacyMobInteractionReport::default();

    for entity in entities {
        let mut projectile_drops = discover_projectile_block_drops(entity, &classes, source_fields);
        if projectile_drops.is_empty() {
            if let Some(class) = compiled.get(simple_class_name(&entity.class_name)) {
                projectile_drops.extend(
                    discover_compiled_projectile_block_drops(entity, class, source_fields)
                );
            }
        }
        report.projectile_block_drops.extend(projectile_drops);
        if class_is_a(&entity.class_name, "EntityDeviantMob", &parents)
            || compiled_class_is_a(&entity.class_name, "EntityDeviantMob", &compiled)
            || entity.superclass == "EntityDeviantMob"
            || entity.superclass.ends_with("/EntityDeviantMob")
        {
            report.deviant_entity_classes.push(entity.class_name.clone());
        }
        if class_is_a(&entity.class_name, "EntityDeviantPrime", &parents)
            || compiled_class_is_a(&entity.class_name, "EntityDeviantPrime", &compiled)
            || entity.superclass == "EntityDeviantPrime"
            || entity.superclass.ends_with("/EntityDeviantPrime")
        {
            report.prime_entity_classes.push(entity.class_name.clone());
        }
    }
    report.deviant_entity_classes.sort();
    report.prime_entity_classes.sort();
    report.projectile_block_drops.sort_by(|left, right| {
        (
            &left.projectile_registry_name,
            &left.required_block_registry_name,
            &left.drop_item_registry_name,
            left.drop_count,
            left.removes_block,
        ).cmp(&(
            &right.projectile_registry_name,
            &right.required_block_registry_name,
            &right.drop_item_registry_name,
            right.drop_count,
            right.removes_block,
        ))
    });
    report.projectile_block_drops.dedup_by(|left, right| {
        left.projectile_registry_name == right.projectile_registry_name
            && left.required_block_registry_name == right.required_block_registry_name
            && left.drop_item_registry_name == right.drop_item_registry_name
            && left.drop_count == right.drop_count
            && left.removes_block == right.removes_block
    });

    let conditional_damage_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIConditionalDamage\b"
    ).unwrap();
    let entity_reactive_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIEntityReactive\b"
    ).unwrap();
    let knockback_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIKnockbackImmunity\b"
    ).unwrap();
    let owner_reactive_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIOwnerReactive\b"
    ).unwrap();
    let unconditional_deny = Regex::new(r"(?is)^\s*return\s+false\s*;\s*$").unwrap();
    let unconditional_allow = Regex::new(r"(?is)^\s*return\s+true\s*;\s*$").unwrap();
    let owner_conditional = Regex::new(
        r"(?is)^\s*return\s+[A-Za-z_$][A-Za-z0-9_$]*\s*([!=]=)\s*(?:this\s*\.\s*)?owner\s*;\s*$"
    ).unwrap();
    let owner_conditional_reversed = Regex::new(
        r"(?is)^\s*return\s*(?:this\s*\.\s*)?owner\s*([!=]=)\s*[A-Za-z_$][A-Za-z0-9_$]*\s*;\s*$"
    ).unwrap();
    let literal = r"(-?(?:\d+(?:\.\d*)?|\.\d+)[fFdD]?)";
    let hit_effect_parameter = Regex::new(
        r"(?is)\bhitEffect\s*\(\s*[^,]+,\s*(?:float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).unwrap();
    for entity in entities {
        let immaterial = class_is_a(&entity.class_name, "EntityImmaterial", &parents)
            || compiled_class_is_a(&entity.class_name, "EntityImmaterial", &compiled)
            || entity.superclass == "EntityImmaterial"
            || entity.superclass.ends_with("/EntityImmaterial");
        let source = classes.get(simple_class_name(&entity.class_name)).map(|class| class.source.as_str());
        let compiled_class = compiled.get(simple_class_name(&entity.class_name));
        let conditional_implements = source.is_some_and(|source| conditional_damage_interface.is_match(source))
            || compiled_implements_interface(&entity.class_name, "IConditionalDamage", &compiled);
        let conditional_body = source.and_then(|source| first_method_body(source, &["canBeDamaged"]));
        let source_owner_only = conditional_body.as_ref().and_then(|body| {
            owner_conditional.captures(body)
                .or_else(|| owner_conditional_reversed.captures(body))
                .and_then(|capture| {
                    capture.get(1).map(|operator| operator.as_str() == "==")
                })
        });
        let compiled_owner_only = compiled_class.and_then(compiled_owner_predicate);
        let conditional_damage_owner_only = source_owner_only.or(compiled_owner_only);
        let conditionally_immune = conditional_implements && (
            conditional_body.as_ref().is_some_and(|body| unconditional_deny.is_match(body))
                || compiled_owner_only == Some(false)
        );
        if immaterial {
            report.imax_attack_immune_entity_classes.push(entity.class_name.clone());
        }
        if conditionally_immune {
            report.conditional_damage_immune_entity_classes.push(entity.class_name.clone());
        } else if conditional_implements && conditional_damage_owner_only.is_none()
            && !conditional_body.as_ref().is_some_and(|body| unconditional_allow.is_match(body))
            && compiled_owner_only.is_none()
        {
            report.warnings.push(format!(
                "{} implements IConditionalDamage, but its canBeDamaged predicate is not a recovered constant or owner comparison.",
                entity.class_name
            ));
        }

        let entity_reactive_implements = source.is_some_and(|source| entity_reactive_interface.is_match(source))
            || compiled_implements_interface(&entity.class_name, "IEntityReactive", &compiled);
        let mut hit_effect_multiplier = None;
        if entity_reactive_implements {
            if let Some(source) = source.filter(|source| entity_reactive_interface.is_match(source)) {
                if let Some(body) = first_method_body(source, &["hitEffect"]) {
                    if let Some(parameter) = hit_effect_parameter.captures(source)
                        .and_then(|capture| capture.get(1))
                        .map(|value| value.as_str())
                    {
                        let multiply = Regex::new(&format!(
                            r"(?is)^\s*return\s+{}\s*\*\s*{}\s*;\s*$",
                            regex::escape(parameter), literal
                        )).unwrap();
                        let divide = Regex::new(&format!(
                            r"(?is)^\s*return\s+{}\s*/\s*{}\s*;\s*$",
                            regex::escape(parameter), literal
                        )).unwrap();
                        let reverse_multiply = Regex::new(&format!(
                            r"(?is)^\s*return\s+{}\s*\*\s*{}\s*;\s*$",
                            literal, regex::escape(parameter)
                        )).unwrap();
                        if let Some(value) = multiply.captures(&body).and_then(|capture| capture.get(1)) {
                            hit_effect_multiplier = value.as_str().trim_end_matches(['f', 'F', 'd', 'D']).parse::<f32>().ok();
                        } else if let Some(value) = divide.captures(&body).and_then(|capture| capture.get(1)) {
                            let divisor = value.as_str().trim_end_matches(['f', 'F', 'd', 'D']).parse::<f32>().ok();
                            hit_effect_multiplier = divisor.filter(|value| *value > 0.0).map(|value| 1.0 / value);
                        } else if let Some(value) = reverse_multiply.captures(&body).and_then(|capture| capture.get(1)) {
                            hit_effect_multiplier = value.as_str()
                                .trim_end_matches(['f', 'F', 'd', 'D'])
                                .parse::<f32>().ok();
                        } else if Regex::new(&format!(
                            r"(?is)^\s*return\s+{}\s*;\s*$", regex::escape(parameter)
                        )).unwrap().is_match(&body) {
                            hit_effect_multiplier = Some(1.0);
                        } else if Regex::new(r"(?is)^\s*return\s+0(?:\.0*)?[fFdD]?\s*;\s*$")
                            .unwrap().is_match(&body)
                        {
                            hit_effect_multiplier = Some(0.0);
                        }
                    }
                }
            }
            if hit_effect_multiplier.is_none() {
                hit_effect_multiplier = compiled_class.and_then(compiled_hit_effect_multiplier);
            }
            if hit_effect_multiplier.is_none() {
                report.warnings.push(format!(
                    "{} implements IEntityReactive; its hitEffect callback was not recovered as a scalar damage transform.",
                    entity.class_name
                ));
            }
        }

        let knockback_implements = source.is_some_and(|source| knockback_interface.is_match(source))
            || compiled_implements_interface(&entity.class_name, "IKnockbackImmunity", &compiled);
        let mut knockback_resistance = None;
        if knockback_implements {
            if let Some(source) = source.filter(|source| knockback_interface.is_match(source)) {
                if let Some(body) = first_method_body(source, &["getKnockbackResistance"]) {
                    let expression = Regex::new(&format!(r"(?is)^\s*return\s+{}\s*;\s*$", literal)).unwrap();
                    knockback_resistance = expression.captures(&body)
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().trim_end_matches(['f', 'F', 'd', 'D']).parse::<f32>().ok())
                        .filter(|value| value.is_finite());
                }
            }
            if knockback_resistance.is_none() {
                knockback_resistance = compiled_class
                    .and_then(|class| compiled_scalar_return(class, "getKnockbackResistance"));
            }
            if knockback_resistance.is_none() {
                report.warnings.push(format!(
                    "{} implements IKnockbackImmunity; its getKnockbackResistance method is not a recoverable scalar constant.",
                    entity.class_name
                ));
            }
        }

        let owner_reactive_implements = source.is_some_and(|source| owner_reactive_interface.is_match(source))
            || compiled_implements_interface(&entity.class_name, "IOwnerReactive", &compiled);
        if owner_reactive_implements {
            let source_callbacks = source.map(|source| {
                ["maxHealthDamageEffect", "trueDamageEffect"].into_iter().any(|name| {
                    first_method_body(source, &[name]).is_some_and(|body| {
                        !body.trim().is_empty()
                            && !(body.contains("setHitMissed") || body.contains("markMissed"))
                    })
                })
            }).unwrap_or(false);
            let compiled_callbacks = compiled_class.is_some_and(|class| {
                ["maxHealthDamageEffect", "trueDamageEffect"].into_iter().any(|name| {
                    class.methods.iter().any(|method| method.name == name
                        && method.code.as_ref().is_some_and(|code| !code.code.is_empty()))
                        && !compiled_class_calls(class, "setHitMissed")
                        && !compiled_class_calls(class, "markMissed")
                })
            });
            if source_callbacks || compiled_callbacks {
                report.warnings.push(format!(
                    "{} implements IOwnerReactive; at least one owner damage callback remains outside the generic life-consuming reaction adapter.",
                    entity.class_name
                ));
            }
        }
        if hit_effect_multiplier.is_some() || knockback_resistance.is_some()
            || conditional_damage_owner_only.is_some()
        {
            report.max_attack_entity_hooks.push(LegacyMaxAttackEntityHooks {
                entity_class: entity.class_name.clone(),
                hit_effect_multiplier,
                knockback_resistance,
                conditional_damage_owner_only,
            });
        }
    }
    report.imax_attack_immune_entity_classes.sort();
    report.imax_attack_immune_entity_classes.dedup();
    report.conditional_damage_immune_entity_classes.sort();
    report.conditional_damage_immune_entity_classes.dedup();
    report.max_attack_entity_hooks.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));
    let prime_classes: BTreeSet<String> = report.prime_entity_classes.iter().cloned().collect();
    report.deviant_entity_classes.retain(|class| !prime_classes.contains(class));

    let transforms = resolve_deviator_transforms(&classes);
    for item in equipment {
        let class_name = simple_class_name(&item.class_name);
        let class_source = classes.get(class_name);
        let source = class_source.map(|class| class.source.as_str())
            .filter(|source| !source.trim().is_empty())
            .unwrap_or(item.source_text.as_str());
        let compiled_source = compiled.get(class_name);
        let body = first_method_body(source, &["onLeftClickEntity", "func_184609_a"]);
        let compiled_supermutates = compiled_source.is_some_and(|class| compiled_class_calls(class, "superMutateCreature"));
        let compiled_deviates = compiled_source.is_some_and(|class| compiled_class_calls(class, "deviateCreature"));
        let deviates = body.as_ref().is_some_and(|body| body.contains("deviateCreature")) || compiled_deviates;
        let supermutates = body.as_ref().is_some_and(|body| body.contains("superMutateCreature")) || compiled_supermutates;
        if deviates || supermutates {
            let mut valid_transforms = transforms.iter().filter(|transform| {
                entity_map.contains_key(&transform.replacement_entity_class)
            }).cloned().collect::<Vec<_>>();
            valid_transforms.sort_by(|a, b| a.source_entity_class.cmp(&b.source_entity_class));
            if deviates && valid_transforms.is_empty() {
                report.warnings.push(format!(
                    "{} invokes the shared deviation routine, but no registered replacement entity types were recovered.",
                    item.registry_name
                ));
            }
            report.deviator_items.push(LegacyDeviatorItemAction {
                registry_name: item.registry_name.clone(),
                item_class: item.class_name.clone(),
                source_path: item.source_path.clone(),
                deviates,
                supermutates,
                supported_deviants: report.deviant_entity_classes.clone(),
                prime_deviants: report.prime_entity_classes.clone(),
                transforms: valid_transforms,
            });
        }

        if !source.trim().is_empty() {
            if let Some(analyzer) = scan_analyzer(item, source, source_fields) {
                if analyzer.required_entity_classes.iter().any(|class| {
                    !vanilla_entity_type_field(class).is_some()
                        && !entity_map.contains_key(class)
                }) {
                    report.warnings.push(format!(
                        "{} requires one or more entity classes that do not have a generated or vanilla type mapping; those requirements are retained in the analysis report.",
                        item.registry_name
                    ));
                }
                report.analyzers.push(analyzer);
            }
        }
    }

    let class_list_pattern = Regex::new(r"(?is)\bList\s*<\s*Class\s*<").unwrap();
    let constructor_pattern = Regex::new(r"\bnew\s+[A-Za-z_$][A-Za-z0-9_$]*\s*\(").unwrap();
    for item in equipment {
        let class_name = item.class_name.rsplit(['/', '.', '$']).next().unwrap_or(&item.class_name);
        let Some(class_source) = classes.get(class_name) else { continue };
        let source = &class_source.source;
        let stores_entity_classes = class_list_pattern.is_match(source)
            && source.contains("passDeviantList")
            && source.contains("clear()");
        let creates_capture_and_deploy_entities = constructor_pattern.captures_iter(source).count() >= 2;
        if stores_entity_classes && creates_capture_and_deploy_entities {
            report.deviant_relocator_items.push(LegacyDeviantRelocatorItem {
                registry_name: item.registry_name.clone(),
                item_class: item.class_name.clone(),
                source_path: item.source_path.clone(),
            });
        }
    }
    report.deviant_relocator_items.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));

    if report.deviator_items.iter().any(|item| item.supermutates) {
        for class_name in &report.deviant_entity_classes {
            let source_behavior = classes.get(class_name)
                .and_then(|class_source| supermutation_ai_behavior(class_name, &class_source.source));
            let compiled_behavior = compiled.get(class_name)
                .and_then(|class| compiled_supermutation_ai_behavior(
                    class_name, class, &compiled, &custom_sound_names
                ));
            if let Some(mut behavior) = source_behavior.or(compiled_behavior) {
                behavior.ranged_attack_sound = normalize_recovered_sound(
                    behavior.ranged_attack_sound.take(), &custom_sound_names
                );
                behavior.ranged_before_shoot_sound = normalize_recovered_sound(
                    behavior.ranged_before_shoot_sound.take(), &custom_sound_names
                );
                if behavior.ranged_attack_delay_base.is_some() {
                    report.warnings.push(format!(
                        "{} has a mutation-scaled floating-projectile delay; a mutable NeoForge goal adapter will preserve the recovered tick cadence, while source-specific projectile effects remain subject to separate recovery.",
                        class_name
                    ));
                }
                report.supermutation_ai.push(behavior);
            }
            let source_attack = classes.get(class_name)
                .and_then(|class_source| source_mutation_attack_behavior(class_name, &class_source.source));
            let compiled_attack = compiled.get(class_name)
                .and_then(|class| compiled_mutation_attack_behavior(class_name, class));
            if let Some(attack) = source_attack.or(compiled_attack) {
                report.mutation_attacks.push(attack);
            }
        }
    }
    report.supermutation_ai.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));
    report.mutation_attacks.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));

    for (class_name, class_source) in &classes {
        if !class_is_a(class_name, "EntityDeviantMob", &parents) {
            continue;
        }
        if !entity_map.contains_key(class_name) {
            continue;
        }
        let input_field = returned_item_field(&class_source.source, &["playerInput"]);
        let output_field = returned_item_field(&class_source.source, &["mutantOutput"]);
        let (Some(input_field), Some(output_field)) = (input_field, output_field) else { continue };
        let (Some(input_item), Some(output_item)) = (
            registry_id(source_fields, &input_field),
            registry_id(source_fields, &output_field),
        ) else {
            report.warnings.push(format!(
                "{} has a source-specific mutation trade, but its input or output item registration could not be resolved.",
                class_name
            ));
            continue;
        };
        report.deviant_entity_inputs.push(LegacyDeviantEntityInput {
            entity_class: class_name.clone(),
            input_item,
            output_item,
        });
    }

    report.deviator_items.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));
    report.analyzers.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));
    report.deviant_entity_inputs.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));
    report.warnings.sort();
    report.warnings.dedup();
    report
}

/// Map a legacy vanilla entity class to its Mojmap EntityType constant.
pub fn vanilla_entity_type_field(class_name: &str) -> Option<String> {
    let name = class_name.rsplit('.').next().unwrap_or(class_name)
        .strip_prefix("Entity")?;
    let explicit = match name {
        "PigZombie" => "ZOMBIFIED_PIGLIN",
        "Snowman" => "SNOW_GOLEM",
        "MagmaCube" | "Magmacube" => "MAGMA_CUBE",
        "Ocelote" | "Ocelot" => "OCELOT",
        "Mooshroom" => "MOOSHROOM",
        "SlimeStrider" => return None,
        "DimensionalMerchant" => return None,
        _ => "",
    };
    if !explicit.is_empty() {
        return Some(explicit.to_owned());
    }
    let mut output = String::new();
    let chars: Vec<char> = name.chars().collect();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            output.push('_');
        }
        output.push(ch.to_ascii_uppercase());
    }
    (!output.is_empty()).then_some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn equipment(class_name: &str, registry_name: &str, source: &str) -> EquipmentSource {
        EquipmentSource {
            class_name: class_name.to_owned(),
            superclass: "Item".to_owned(),
            registry_name: registry_name.to_owned(),
            element_type: "item".to_owned(),
            tool_type: None,
            source_path: format!("{class_name}.java"),
            source_text: source.to_owned(),
        }
    }

    #[test]
    fn resolves_source_registered_custom_sound_fields() {
        let classes = BTreeMap::from([(
            "SoundInit".to_owned(),
            JavaClassSource {
                path: "SoundInit.java".to_owned(),
                source: r#"
                    class SoundInit {
                        static SoundEvent STARFORGE_SCREACHER_ATTACK =
                            registerCustomSound("starforge_screacher_attack");
                    }
                "#.to_owned(),
            },
        )]);
        let sound_names = source_sound_field_names(&classes);
        assert_eq!(
            sound_names.get("SoundInit.STARFORGE_SCREACHER_ATTACK")
                .map(String::as_str),
            Some("starforge_screacher_attack")
        );
        assert_eq!(
            normalize_recovered_sound(
                Some("@SoundInit.STARFORGE_SCREACHER_ATTACK".to_owned()),
                &sound_names
            ).as_deref(),
            Some("starforge_screacher_attack")
        );
    }

    fn entity(class_name: &str, registry_name: &str, superclass: &str) -> EntityMetadata {
        EntityMetadata {
            class_name: class_name.to_owned(),
            display_name: class_name.to_owned(),
            registry_name: registry_name.to_owned(),
            superclass: superclass.to_owned(),
            width: 0.6,
            height: 1.8,
            health: 20.0,
            movement_speed: 0.3,
            attack_damage: 2.0,
            armor: 0.0,
            follow_range: 16.0,
            xp: 5,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: Default::default(),
        }
    }

    #[test]
    fn recovers_multiple_projectile_block_drops_and_stack_counts() {
        let fireball = entity(
            "EntityDeviantFireball", "lostinfinity:deviant_fireball", "EntityFireball"
        );
        let classes = BTreeMap::from([(
            "EntityDeviantFireball".to_owned(),
            JavaClassSource {
                path: "EntityDeviantFireball.java".to_owned(),
                source: r#"
                    class EntityDeviantFireball {
                        void onImpact(RayTraceResult result) {
                            if (result.field_72313_a == Type.BLOCK
                                && world.getBlockState(result.func_178782_a()).getBlock()
                                    == Blocks.field_150366_p
                                    || world.getBlockState(result.func_178782_a()).getBlock()
                                        == Blocks.field_150347_e) {
                                EntityItem drop = new EntityItem(world, 0, 0, 0,
                                    new ItemStack(ItemInit.superheatedIngot, 3));
                                world.func_72838_d(drop);
                                EntityItem bonus = new EntityItem(world, 0, 0, 0,
                                    new ItemStack(ItemInit.bonusDust, 2));
                                world.func_72838_d(bonus);
                                world.func_175698_g(result.func_178782_a());
                            }
                            if (result.field_72313_a == Type.BLOCK
                                && world.getBlockState(result.func_178782_a()).getBlock()
                                    == BlockInit.factoryPlatform) {
                                EntityItem drop = new EntityItem(world, 0, 0, 0,
                                    new ItemStack(ItemInit.factoryScrap));
                                world.func_72838_d(drop);
                            }
                        }
                    }
                "#.to_owned(),
            },
        )]);
        let fields = BTreeMap::from([
            ("superheatedIngot".to_owned(), BTreeSet::from(["superheated_ingot".to_owned()])),
            ("bonusDust".to_owned(), BTreeSet::from(["bonus_dust".to_owned()])),
            ("factoryScrap".to_owned(), BTreeSet::from(["factory_scrap".to_owned()])),
            ("factoryPlatform".to_owned(), BTreeSet::from(["factory_platform".to_owned()])),
        ]);
        let rules = discover_projectile_block_drops(&fireball, &classes, &fields);
        assert_eq!(rules.len(), 5, "{rules:?}");

        let iron = rules.iter().find(|rule| rule.required_block_registry_name == "minecraft:iron_ore"
            && rule.drop_item_registry_name == "superheated_ingot").unwrap();
        assert_eq!(iron.drop_item_registry_name, "superheated_ingot");
        assert_eq!(iron.drop_count, 3);
        assert!(iron.removes_block);
        assert!(rules.iter().any(|rule| rule.required_block_registry_name == "minecraft:iron_ore"
            && rule.drop_item_registry_name == "bonus_dust" && rule.drop_count == 2));
        let cobblestone = rules.iter().find(|rule| rule.required_block_registry_name == "minecraft:cobblestone"
            && rule.drop_item_registry_name == "superheated_ingot").unwrap();
        assert_eq!(cobblestone.drop_item_registry_name, "superheated_ingot");
        assert_eq!(cobblestone.drop_count, 3);
        assert!(cobblestone.removes_block);
        assert!(rules.iter().any(|rule| rule.required_block_registry_name == "minecraft:cobblestone"
            && rule.drop_item_registry_name == "bonus_dust" && rule.drop_count == 2));

        let platform = rules.iter().find(|rule| rule.required_block_registry_name == "lostinfinity:factory_platform").unwrap();
        assert_eq!(platform.drop_item_registry_name, "factory_scrap");
        assert_eq!(platform.drop_count, 1);
        assert!(!platform.removes_block);
    }

    #[test]
    fn projectile_block_drop_scanner_ignores_unrewarded_or_unspawned_branches() {
        let fireball = entity("EntityDeviantFireball", "deviant_fireball", "EntityFireball");
        let classes = BTreeMap::from([(
            "EntityDeviantFireball".to_owned(),
            JavaClassSource {
                path: "EntityDeviantFireball.java".to_owned(),
                source: r#"
                    class EntityDeviantFireball {
                        void onImpact(RayTraceResult result) {
                            if (result.typeOfHit == Type.BLOCK
                                && world.getBlockState(result.getBlockPos()).getBlock()
                                    == BlockInit.oreBlock) {
                                ItemStack stack = new ItemStack(ItemInit.oreDrop);
                                world.setBlockToAir(result.getBlockPos());
                            }
                            if (result.typeOfHit == Type.BLOCK
                                && world.getBlockState(result.getBlockPos()).getBlock()
                                    == Blocks.field_150366_p) {
                                EntityItem drop = new EntityItem(world, 0, 0, 0,
                                    new ItemStack(ItemInit.ironDrop));
                                world.spawnEntity(drop);
                            }
                        }
                    }
                "#.to_owned(),
            },
        )]);
        let fields = BTreeMap::from([
            ("oreBlock".to_owned(), BTreeSet::from(["ore_block".to_owned()])),
            ("oreDrop".to_owned(), BTreeSet::from(["ore_drop".to_owned()])),
            ("ironDrop".to_owned(), BTreeSet::from(["iron_drop".to_owned()])),
        ]);
        let rules = discover_projectile_block_drops(&fireball, &classes, &fields);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].required_block_registry_name, "minecraft:iron_ore");
        assert!(!rules[0].removes_block);
    }


    #[test]
    fn recovers_deviation_and_supermutation_rods_from_left_click_hooks() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("IDeviator.java"), r#"
            interface IDeviator {
                boolean deviateCreature() { }
                Entity getDeviant(World world, Entity entity) {
                    if (entity instanceof EntityCow) return new EntityDeviantCow(world);
                    if (entity instanceof EntityPig) return new EntityDeviantPig(world);
                    return null;
                }
                boolean superMutateCreature() { }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"), "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantCow.java"), "class EntityDeviantCow extends EntityDeviantMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantPig.java"), "class EntityDeviantPig extends EntityDeviantMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantPrime.java"), "class EntityDeviantPrime extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityAzross.java"), "class EntityAzross extends EntityDeviantPrime {}").unwrap();
        fs::write(temp.path().join("ItemDeviationRod.java"), "class ItemDeviationRod extends Item { boolean onLeftClickEntity() { this.deviateCreature(); return true; } }").unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"), "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { this.superMutateCreature(); return true; } }").unwrap();
        let equipment = vec![
            equipment("ItemDeviationRod", "rodofdeviation", ""),
            equipment("ItemSupermutationRod", "supermutationrod", ""),
        ];
        let entities = vec![
            entity("EntityDeviantCow", "deviant_cow", "EntityDeviantMob"),
            entity("EntityDeviantPig", "deviant_pig", "EntityDeviantMob"),
            entity("EntityAzross", "azross", "EntityDeviantPrime"),
        ];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.deviator_items.len(), 2);
        let deviation = report.deviator_items.iter().find(|item| item.registry_name == "rodofdeviation").unwrap();
        assert!(deviation.deviates);
        assert_eq!(deviation.transforms.len(), 2);
        let supermutation = report.deviator_items.iter().find(|item| item.registry_name == "supermutationrod").unwrap();
        assert!(supermutation.supermutates);
        assert_eq!(supermutation.prime_deviants, vec!["EntityAzross"]);
    }

    #[test]
    fn discovers_relocator_using_stored_entity_classes_and_capture_deploy_flow() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"),
            "class EntityDeviantMob extends EntityMultipleLives {}").unwrap();
        fs::write(temp.path().join("EntityDeviantCow.java"),
            "class EntityDeviantCow extends EntityDeviantMob {}").unwrap();
        fs::write(temp.path().join("ItemCreatureRelocator.java"), r#"
            class ItemCreatureRelocator extends Item {
                private List<Class<? extends EntityLiving>> stored = new ArrayList<>();
                void use(World world, Player player) {
                    EntityCapture capture = new EntityCapture(world, player);
                    EntityDeploy deploy = new EntityDeploy(world, player);
                    deploy.giveList(this.stored);
                    this.stored.clear();
                }
                void passDeviantList(List<Class<? extends EntityLiving>> newList) {
                    this.stored.addAll(newList);
                }
            }
        "#).unwrap();
        let equipment = vec![equipment("ItemCreatureRelocator", "creature_relocator", "")];
        let entities = vec![entity("EntityDeviantCow", "deviant_cow", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.deviant_relocator_items.len(), 1);
        assert_eq!(report.deviant_relocator_items[0].registry_name, "creature_relocator");
        assert!(report.needs_mob_event_handlers());
    }

    #[test]
    fn recovers_species_supermutation_movement_and_ranged_attack_scaling() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("IDeviator.java"), r#"
            interface IDeviator {
                boolean superMutateCreature() { }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"),
            "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantBear.java"), r#"
            class EntityDeviantBear extends EntityDeviantMob {
                public void updateSupermutationAI() {
                    this.func_110148_a(SharedMonsterAttributes.field_111263_d)
                        .func_111128_a(0.54 + 0.3 * (double)this.getMutation());
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantSlime.java"), r#"
            class EntityDeviantSlime extends EntityDeviantMob {
                public void updateSupermutationAI() {
                    this.func_110148_a(SharedMonsterAttributes.field_111263_d)
                        .func_111128_a(0.35 + 0.07 * (double)this.getMutation());
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantGhast.java"), r#"
            class EntityDeviantGhast extends EntityDeviantMob {
                protected EntityAIFloatAttack createShootAI() {
                    return new EntityAIFloatAttack(this,
                        (world, parent, x, y, z, strength) -> new EntityDeviantFireball(world, parent, x, y, z, 8, 4.0F),
                        SoundEvents.GHAST_SHOOT, 8);
                }
                public void updateSupermutationAI() {
                    ((EntityAIFloatAttack) ai).updateDelay(10 - 2 * this.getMutation());
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"),
            "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { this.superMutateCreature(); return true; } }"
        ).unwrap();
        let equipment = vec![equipment("ItemSupermutationRod", "supermutationrod", "")];
        let entities = vec![
            entity("EntityDeviantBear", "deviant_bear", "EntityDeviantMob"),
            entity("EntityDeviantSlime", "deviant_slime", "EntityDeviantMob"),
            entity("EntityDeviantGhast", "deviant_ghast", "EntityDeviantMob"),
        ];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.supermutation_ai.len(), 3);
        let bear = report.supermutation_ai.iter().find(|entry| entry.entity_class == "EntityDeviantBear").unwrap();
        assert_eq!(bear.movement_speed_base, Some(0.54));
        assert_eq!(bear.movement_speed_per_mutation, Some(0.3));
        let slime = report.supermutation_ai.iter().find(|entry| entry.entity_class == "EntityDeviantSlime").unwrap();
        assert_eq!(slime.movement_speed_base, Some(0.35));
        assert_eq!(slime.movement_speed_per_mutation, Some(0.07));
        let ghast = report.supermutation_ai.iter().find(|entry| entry.entity_class == "EntityDeviantGhast").unwrap();
        assert_eq!(ghast.ranged_attack_delay_base, Some(10.0));
        assert_eq!(ghast.ranged_attack_delay_per_mutation, Some(-2.0));
        assert_eq!(ghast.ranged_attack_delay_default, Some(8.0));
        assert_eq!(ghast.ranged_projectile_class.as_deref(), Some("EntityDeviantFireball"));
        assert_eq!(ghast.ranged_projectile_explosion_power, Some(4));
        assert_eq!(ghast.ranged_projectile_damage_divisor, Some(8));
        assert!(report.warnings.iter().any(|warning| warning.contains("mutable NeoForge goal adapter")));
    }

    #[test]
    fn recovers_analyzer_charge_requirements_and_species_input_output_trade() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("ItemDNAAnalyzer.java"), r#"
            class ItemDNAAnalyzer extends Item {
                ActionResult use(World worldIn, Player playerIn, Hand handIn) {
                    for (EntityLiving li : worldIn.getEntities(playerIn.getBoundingBox().inflate(12.0D))) {
                        if (li instanceof EntityCreeper) foundCreeper = true;
                        if (li instanceof EntitySkeleton) foundSkeleton = true;
                        if (li instanceof EntityChicken) foundChicken = true;
                        if (li instanceof EntityCow) foundCow = true;
                        if (li instanceof EntityEnderman) foundEnderman = true;
                    }
                    if (foundCreeper && foundSkeleton && foundChicken && foundCow && foundEnderman) {
                        player.setItemInHand(handIn, new ItemStack(ItemInit.variantAnalyzerFull, 1));
                        EntityLostDeviant dev = new EntityLostDeviant(worldIn);
                        dev.setPos(li.getX(), li.getY(), li.getZ());
                        li.discard();
                    }
                    return null;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"), "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantCow.java"), r#"
            class EntityDeviantCow extends EntityDeviantMob {
                protected Item playerInput() { return ItemInit.mechanicalPowerCell; }
                protected Item mutantOutput() { return ItemInit.superchargedCell; }
            }
        "#).unwrap();
        let fields = BTreeMap::from([
            ("variantAnalyzerFull".to_owned(), BTreeSet::from(["variantanalyzerfull".to_owned()])),
            ("mechanicalPowerCell".to_owned(), BTreeSet::from(["mechanicalpowercell".to_owned()])),
            ("superchargedCell".to_owned(), BTreeSet::from(["superchargedcell".to_owned()])),
        ]);
        let equipment = vec![equipment("ItemDNAAnalyzer", "variantanalyzerempty", "")];
        let entities = vec![entity("EntityDeviantCow", "deviant_cow", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &fields, &entities
        );
        assert_eq!(report.analyzers.len(), 1);
        assert_eq!(report.analyzers[0].charged_item, "variantanalyzerfull");
        assert_eq!(report.analyzers[0].scan_radius, 12.0);
        assert_eq!(report.analyzers[0].required_entity_classes.len(), 5);
        assert_eq!(report.deviant_entity_inputs.len(), 1);
        assert_eq!(report.deviant_entity_inputs[0].input_item, "mechanicalpowercell");
        assert_eq!(report.deviant_entity_inputs[0].output_item, "superchargedcell");
    }

    #[test]
    fn recovers_simple_block_item_rewards_and_blockstate_replacements() {
        let fields = BTreeMap::from([
            ("darkGift".to_owned(), BTreeSet::from(["dark_gift".to_owned()])),
            ("bonusDust".to_owned(), BTreeSet::from(["bonus_dust".to_owned()])),
            ("vacuumContainer".to_owned(), BTreeSet::from(["vacuum_container".to_owned()])),
            ("voidVacuum".to_owned(), BTreeSet::from(["void_vacuum".to_owned()])),
        ]);
        let present = BlockSource {
            class_name: "BlockPresent".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "present".to_owned(),
            source_path: "BlockPresent.java".to_owned(),
            source_text: r#"
                class BlockPresent extends Block {
                    boolean func_180639_a(World worldIn, BlockPos pos, State state, Player player, Hand hand) {
                        if (!worldIn.isRemote) {
                            player.addItemStackToInventory(new ItemStack(ItemInit.darkGift, 4));
                            player.addItemStackToInventory(new ItemStack(ItemInit.bonusDust, 2));
                            worldIn.func_175698_g(pos);
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        };
        let flower = BlockSource {
            class_name: "BlockVoidFlower".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "void_flower".to_owned(),
            source_path: "BlockVoidFlower.java".to_owned(),
            source_text: r#"
                class BlockVoidFlower extends Block {
                    boolean func_180639_a(World worldIn, BlockPos pos, State state, Player player, Hand hand) {
                        if (!playerIn.func_70093_af() && player.getHeldItem(hand).func_77973_b().equals(ItemInit.vacuumContainer)) {
                            worldIn.func_175656_a(pos, BlockInit.voidVacuum.getDefaultState());
                            player.getHeldItem(hand).shrink(1);
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        };
        let (actions, warnings) = scan_legacy_specific_block_interactions(&[present, flower], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(actions.len(), 2);
        let present = actions.iter().find(|action| action.registry_name == "present").unwrap();
        assert_eq!(present.output_item.as_deref(), Some("dark_gift"));
        assert_eq!(present.output_count, 4);
        assert_eq!(present.output_items, vec![
            LegacyBlockInteractionReward { item: "dark_gift".into(), count: 4 },
            LegacyBlockInteractionReward { item: "bonus_dust".into(), count: 2 },
        ]);
        assert!(present.removes_block);
        let flower = actions.iter().find(|action| action.registry_name == "void_flower").unwrap();
        assert_eq!(flower.required_item.as_deref(), Some("vacuum_container"));
        assert_eq!(flower.replacement_block.as_deref(), Some("void_vacuum"));
        assert!(flower.consumes_item);
        assert!(flower.requires_not_sneaking);
    }

    #[test]
    fn skips_block_interactions_that_depend_on_custom_world_predicates() {
        let fields = BTreeMap::from([
            ("unpoweredCell".to_owned(), BTreeSet::from(["unpowered_cell".to_owned()])),
            ("eternoCell".to_owned(), BTreeSet::from(["eterno_cell".to_owned()])),
            ("blightedCore".to_owned(), BTreeSet::from(["blighted_core".to_owned()])),
        ]);
        let charger = BlockSource {
            class_name: "BlockCellCharger".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "cell_charger".to_owned(),
            source_path: "BlockCellCharger.java".to_owned(),
            source_text: r#"
                class BlockCellCharger extends Block {
                    boolean func_180639_a(World world, BlockPos pos, State state, Player player, Hand hand) {
                        if (stack.getItem() == ItemInit.unpoweredCell) {
                            if (world.getBlockState(core).is(BlockInit.blightedCore)) {
                                player.addItemStackToInventory(new ItemStack(ItemInit.eternoCell));
                            }
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        };
        let (actions, warnings) = scan_legacy_specific_block_interactions(&[charger], &fields);
        assert!(actions.is_empty());
        assert_eq!(warnings.len(), 1);
    }


    #[test]
    fn special_harvest_output_count_recovers_constant_and_both_random_expression_orders() {
        assert_eq!(
            legacy_harvest_output_count("int getHarvestAmount() { return 4; }"),
            Some((4, 4))
        );
        assert_eq!(
            legacy_harvest_output_count("int getHarvestCount() { return 2 + world.rand.nextInt(3); }"),
            Some((2, 4))
        );
        assert_eq!(
            legacy_harvest_output_count("int quantityDropped() { return random.nextInt(3) + 2; }"),
            Some((2, 4))
        );
    }

    #[test]
    fn special_harvest_accepts_full_probability_float_suffix() {
        let block = BlockSource {
            class_name: "BlockGuaranteedOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "guaranteed_ore".to_owned(),
            source_path: "BlockGuaranteedOre.java".to_owned(),
            source_text: r#"
                class BlockGuaranteedOre implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) { return true; }
                    Item getToolNeeded() { return ItemInit.orePickaxe; }
                    Item getHarvestResult() { return ItemInit.oreShard; }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {
                        if (world.rand.nextFloat() < 1.0F) {
                            world.setBlockState(pos, BlockInit.oreStone.defaultBlockState());
                        }
                    }
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("orePickaxe".to_owned(), BTreeSet::from(["ore_pickaxe".to_owned()])),
            ("oreShard".to_owned(), BTreeSet::from(["ore_shard".to_owned()])),
            ("oreStone".to_owned(), BTreeSet::from(["ore_stone".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(harvests[0].runtime_supported);
        assert_eq!((harvests[0].replacement_chance_denominator,
            harvests[0].replacement_chance_numerator), (10_000, 10_000));
    }

    #[test]
    fn special_harvest_does_not_claim_unsupported_dynamic_yield_as_one_item() {
        let block = BlockSource {
            class_name: "BlockVoidOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "void_ore".to_owned(),
            source_path: "BlockVoidOre.java".to_owned(),
            source_text: r#"
                class BlockVoidOre implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) { return true; }
                    Item getToolNeeded() { return ItemInit.voidPickaxe; }
                    Item getHarvestResult() { return ItemInit.voidShard; }
                    int getHarvestAmount() { return getMutation() + 1; }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {}
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("voidPickaxe".to_owned(), BTreeSet::from(["void_pickaxe".to_owned()])),
            ("voidShard".to_owned(), BTreeSet::from(["void_shard".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert_eq!(harvests.len(), 1);
        assert!(!harvests[0].runtime_supported);
        assert!(warnings.iter().any(|warning| warning.contains("unsupported harvest-result quantity")));
    }

    #[test]
    fn special_harvest_integer_equality_keeps_one_in_n_probability() {
        let block = BlockSource {
            class_name: "BlockVoidOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "void_ore".to_owned(),
            source_path: "BlockVoidOre.java".to_owned(),
            source_text: r#"
                class BlockVoidOre implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) { return true; }
                    Item getToolNeeded() { return ItemInit.voidPickaxe; }
                    Item getHarvestResult() { return ItemInit.voidShard; }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {
                        if (world.rand.nextInt(10) == 0) {
                            world.setBlockState(pos, BlockInit.voidStone.defaultBlockState());
                        }
                    }
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("voidPickaxe".to_owned(), BTreeSet::from(["void_pickaxe".to_owned()])),
            ("voidShard".to_owned(), BTreeSet::from(["void_shard".to_owned()])),
            ("voidStone".to_owned(), BTreeSet::from(["void_stone".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(harvests.len(), 1);
        assert!(harvests[0].runtime_supported);
        assert_eq!(harvests[0].replacement_chance_denominator, 10);
        assert_eq!(harvests[0].replacement_chance_numerator, 1);
    }

    #[test]
    fn special_harvest_accepts_fractional_replacement_probability() {
        let block = BlockSource {
            class_name: "BlockVoidOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "void_ore".to_owned(),
            source_path: "BlockVoidOre.java".to_owned(),
            source_text: r#"
                class BlockVoidOre implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) { return true; }
                    Item getToolNeeded() { return ItemInit.voidPickaxe; }
                    Item getHarvestResult() { return ItemInit.voidShard; }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {
                        if (world.rand.nextFloat() < 0.25F) {
                            world.setBlockState(pos, BlockInit.voidStone.defaultBlockState());
                        }
                    }
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("voidPickaxe".to_owned(), BTreeSet::from(["void_pickaxe".to_owned()])),
            ("voidShard".to_owned(), BTreeSet::from(["void_shard".to_owned()])),
            ("voidStone".to_owned(), BTreeSet::from(["void_stone".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(harvests.len(), 1);
        assert!(harvests[0].runtime_supported);
        assert_eq!(harvests[0].replacement_chance_denominator, 10_000);
        assert_eq!(harvests[0].replacement_chance_numerator, 2_500);
    }

    #[test]
    fn recovers_bool_state_special_harvest_with_randomized_replacement() {
        let block = BlockSource {
            class_name: "BlockAtomiteOre".to_owned(),
            superclass: "BlockBasicBoolState".to_owned(),
            registry_name: "atomite_ore".to_owned(),
            source_path: "BlockAtomiteOre.java".to_owned(),
            source_text: r#"
                class BlockAtomiteOre extends BlockBasicBoolState implements ISpecialHarvest {
                    boolean isHarvestable(World world, BlockPos pos, Player player) {
                        return this.func_176201_c(world.getBlockState(pos)) == 1
                            && player.getOffhandItem().getItem() == ItemInit.nightmarePickaxe;
                    }
                    Item getToolNeeded() { return ItemInit.nightmarePickaxe; }
                    Item getHarvestResult() { return ItemInit.atomiteFragments; }
                    int getHarvestAmount() { return 2 + world.rand.nextInt(3); }
                    void worldHarvestEffect(World world, BlockPos pos, Player player) {
                        if (world.rand.nextInt(10) < 3) {
                            world.setBlockState(pos, BlockInit.murkstone.defaultBlockState());
                        }
                    }
                    void failedHarvest(World world, BlockPos pos, Player player) {}
                }
            "#.to_owned(),
        };
        let fields = BTreeMap::from([
            ("nightmarePickaxe".to_owned(), BTreeSet::from(["nightmare_pickaxe".to_owned()])),
            ("atomiteFragments".to_owned(), BTreeSet::from(["atomite_fragments".to_owned()])),
            ("murkstone".to_owned(), BTreeSet::from(["murkstone".to_owned()])),
        ]);
        let (harvests, warnings) = scan_legacy_special_harvests(&[block], &fields);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(harvests.len(), 1);
        let harvest = &harvests[0];
        assert!(harvest.runtime_supported);
        assert!(!harvest.always_harvestable);
        assert_eq!(harvest.required_metadata, Some(1));
        assert_eq!(harvest.required_state_property.as_deref(), Some("active"));
        assert_eq!(harvest.required_state_value, Some(true));
        assert_eq!(harvest.required_item.as_deref(), Some("nightmare_pickaxe"));
        assert_eq!(harvest.output_item.as_deref(), Some("atomite_fragments"));
        assert!(harvest.required_item_offhand);
        assert_eq!((harvest.output_min_count, harvest.output_max_count), (2, 4));
        assert_eq!(harvest.replacement_block.as_deref(), Some("murkstone"));
        assert_eq!(harvest.replacement_chance_denominator, 10);
        assert_eq!(harvest.replacement_chance_numerator, 3);
    }

    #[test]
    fn recovers_deviant_attack_divisor_that_decreases_with_mutation() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"), "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantPiglin.java"), r#"
            class EntityDeviantPiglin extends EntityDeviantMob {
                public boolean func_70652_k(Entity target) {
                    boolean hit = super.func_70652_k(target);
                    IMaxAttack.dealMaxHealth(this, target, 4 - getMutation());
                    return hit;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"), r#"
            class ItemSupermutationRod extends Item {
                public boolean onLeftClickEntity() {
                    superMutateCreature();
                    return true;
                }
            }
        "#).unwrap();
        let equipment = vec![equipment("ItemSupermutationRod", "supermutationrod", "")];
        let entities = vec![entity("EntityDeviantPiglin", "deviant_piglin", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.deviator_items.len(), 1);
        assert!(report.deviator_items[0].supermutates);
        assert_eq!(report.mutation_attacks.len(), 1);
        assert_eq!(report.mutation_attacks[0].divisor_base, 4.0);
        assert_eq!(report.mutation_attacks[0].divisor_per_mutation, -1.0);
    }

    #[test]
    fn recovers_mutation_scaled_true_damage_from_target_max_health() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"),
            "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantHusk.java"), r#"
            class EntityDeviantHusk extends EntityDeviantMob {
                public boolean func_70652_k(Entity target) {
                    boolean hit = super.func_70652_k(target);
                    IMaxAttack.dealTrueDamage(this, this.func_70638_az(),
                        this.func_70638_az().func_110138_aP()
                            * (0.5F + 0.2F * (float)this.getMutation()));
                    return hit;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"),
            "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { this.superMutateCreature(); return true; } }"
        ).unwrap();
        let equipment = vec![equipment("ItemSupermutationRod", "supermutationrod", "")];
        let entities = vec![entity("EntityDeviantHusk", "deviant_husk", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.mutation_attacks.len(), 1);
        let attack = &report.mutation_attacks[0];
        assert!(attack.deals_true_damage);
        assert_eq!(attack.divisor_base, 0.5);
        assert_eq!(attack.divisor_per_mutation, 0.2);
    }

    #[test]
    fn recovers_constant_max_health_attacks_on_deviants() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityDeviantMob.java"),
            "class EntityDeviantMob extends EntityMob {}").unwrap();
        fs::write(temp.path().join("EntityDeviantGolem.java"), r#"
            class EntityDeviantGolem extends EntityDeviantMob {
                public boolean func_70652_k(Entity target) {
                    IMaxAttack.dealMaxHealth(this, target, 2);
                    return true;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSupermutationRod.java"),
            "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { this.superMutateCreature(); return true; } }"
        ).unwrap();
        let equipment = vec![equipment("ItemSupermutationRod", "supermutationrod", "")];
        let entities = vec![entity("EntityDeviantGolem", "deviant_golem", "EntityDeviantMob")];
        let report = scan_legacy_mob_interactions(
            &[temp.path().to_path_buf()], &equipment, &BTreeMap::new(), &entities
        );
        assert_eq!(report.mutation_attacks.len(), 1);
        assert!(!report.mutation_attacks[0].deals_true_damage);
        assert_eq!(report.mutation_attacks[0].divisor_base, 2.0);
        assert_eq!(report.mutation_attacks[0].divisor_per_mutation, 0.0);
    }

    #[test]
    fn recovers_compiled_lost_infinity_deviant_max_health_attack() {
        let temp = tempdir().unwrap();
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity");
        let mut class_paths = BTreeMap::new();
        class_paths.insert(
            "EntityDeviantMob".to_owned(),
            fixture_root.join("mob/entity/base/EntityDeviantMob.class"),
        );
        class_paths.insert(
            "EntityDeviantPiglin".to_owned(),
            fixture_root.join("mob/entity/deviant/EntityDeviantPiglin.class"),
        );
        let equipment = vec![equipment(
            "ItemSupermutationRod",
            "supermutationrod",
            "class ItemSupermutationRod extends Item { boolean onLeftClickEntity() { superMutateCreature(); return true; } }",
        )];
        let entities = vec![entity(
            "EntityDeviantPiglin", "deviant_piglin", "EntityDeviantMob"
        )];
        let report = scan_legacy_mob_interactions_with_compiled(
            &[temp.path().to_path_buf()],
            &equipment,
            &BTreeMap::new(),
            &entities,
            &class_paths,
        );
        let attack = report.mutation_attacks.iter()
            .find(|attack| attack.entity_class == "EntityDeviantPiglin")
            .expect("compiled Piglin attack should be recovered");
        assert!(!attack.deals_true_damage);
        assert_eq!(attack.divisor_base, 4.0);
        assert_eq!(attack.divisor_per_mutation, -1.0);
    }

    #[test]
    fn parses_leading_decimal_supermutation_ai_expressions() {
        assert_eq!(
            parse_linear_mutation_expression("0.54 + 0.3 * (double)this.getMutation()"),
            Some((0.54, 0.3))
        );
        assert_eq!(
            parse_linear_mutation_expression(".35 + .07 * getMutation()"),
            Some((0.35, 0.07))
        );
    }
    #[test]
    fn recognizes_reversed_owner_conditional_damage_predicate() {
        let temp = tempdir().unwrap();
        let source = r#"
            class EntityOwnedGuardian implements IConditionalDamage {
                boolean canBeDamaged(Entity attacker) {
                    return this.owner == attacker;
                }
            }
        "#;
        fs::write(temp.path().join("EntityOwnedGuardian.java"), source).unwrap();
        let report = scan_legacy_mob_interactions_with_compiled(
            &[temp.path().to_path_buf()],
            &[],
            &BTreeMap::new(),
            &[entity("EntityOwnedGuardian", "owned_guardian", "EntityLiving")],
            &BTreeMap::new(),
        );
        let hooks = report.max_attack_entity_hooks.iter()
            .find(|hooks| hooks.entity_class == "EntityOwnedGuardian")
            .expect("owner predicate should be preserved");
        assert_eq!(hooks.conditional_damage_owner_only, Some(true));
        assert!(report.conditional_damage_immune_entity_classes.is_empty());
    }

    #[test]
    fn recovers_compiled_single_block_projectile_reward_and_removal() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/EntityImpactProjectile".into())), // 1
                Some(ConstantPoolEntry::Class { name_index: 1 }), // 2
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())), // 3
                Some(ConstantPoolEntry::Class { name_index: 3 }), // 4
                Some(ConstantPoolEntry::Utf8("test/BlockInit".into())), // 5
                Some(ConstantPoolEntry::Class { name_index: 5 }), // 6
                Some(ConstantPoolEntry::Utf8("test/ItemInit".into())), // 7
                Some(ConstantPoolEntry::Class { name_index: 7 }), // 8
                Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into())), // 9
                Some(ConstantPoolEntry::Class { name_index: 9 }), // 10
                Some(ConstantPoolEntry::Utf8("net/minecraft/entity/item/EntityItem".into())), // 11
                Some(ConstantPoolEntry::Class { name_index: 11 }), // 12
                Some(ConstantPoolEntry::Utf8("net/minecraft/world/WorldServer".into())), // 13
                Some(ConstantPoolEntry::Class { name_index: 13 }), // 14
                Some(ConstantPoolEntry::Utf8("ore".into())), // 15
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/block/Block;".into())), // 16
                Some(ConstantPoolEntry::NameAndType { name_index: 15, descriptor_index: 16 }), // 17
                Some(ConstantPoolEntry::Fieldref { class_index: 6, name_and_type_index: 17 }), // 18
                Some(ConstantPoolEntry::Utf8("dust".into())), // 19
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/item/Item;".into())), // 20
                Some(ConstantPoolEntry::NameAndType { name_index: 19, descriptor_index: 20 }), // 21
                Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 21 }), // 22
                Some(ConstantPoolEntry::Utf8("<init>".into())), // 23
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;I)V".into())), // 24
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 24 }), // 25
                Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 25 }), // 26
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/world/World;DDDLnet/minecraft/item/ItemStack;)V".into())), // 27
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 27 }), // 28
                Some(ConstantPoolEntry::Methodref { class_index: 12, name_and_type_index: 28 }), // 29
                Some(ConstantPoolEntry::Utf8("spawnEntity".into())), // 30
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/entity/Entity;)Z".into())), // 31
                Some(ConstantPoolEntry::NameAndType { name_index: 30, descriptor_index: 31 }), // 32
                Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 32 }), // 33
                Some(ConstantPoolEntry::Utf8("setBlockToAir".into())), // 34
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/util/BlockPos;)Z".into())), // 35
                Some(ConstantPoolEntry::NameAndType { name_index: 34, descriptor_index: 35 }), // 36
                Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 36 }), // 37
                Some(ConstantPoolEntry::Utf8("deep_ore".into())), // 38
                Some(ConstantPoolEntry::NameAndType { name_index: 38, descriptor_index: 16 }), // 39
                Some(ConstantPoolEntry::Fieldref { class_index: 6, name_and_type_index: 39 }), // 40
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "func_70184_a".into(),
                descriptor: "(Lnet/minecraft/util/MovingObjectPosition;)V".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 8,
                    max_locals: 2,
                    code: vec![
                        0xbb, 0, 12, 0x59,
                        0xbb, 0, 10, 0x59, 0xb2, 0, 22, 0x10, 4, 0xb7, 0, 26,
                        0xb7, 0, 29,
                        0xb6, 0, 33,
                        0xb2, 0, 18,
                        0xb6, 0, 37,
                        0xb1,
                    ],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let source_entity = entity(
            "EntityImpactProjectile", "sample:impact_projectile", "EntityThrowable"
        );
        let fields = BTreeMap::from([
            ("ore".to_owned(), BTreeSet::from(["stone_ore".to_owned()])),
            ("deep_ore".to_owned(), BTreeSet::from(["deep_ore".to_owned()])),
            ("dust".to_owned(), BTreeSet::from(["raw_dust".to_owned()])),
        ]);
        let drops = discover_compiled_projectile_block_drops(&source_entity, &class, &fields);
        assert_eq!(drops.len(), 1);
        assert_eq!(drops[0].projectile_registry_name, "impact_projectile");
        assert_eq!(drops[0].required_block_registry_name, "sample:stone_ore");
        assert_eq!(drops[0].drop_item_registry_name, "raw_dust");
        assert_eq!(drops[0].drop_count, 4);
        assert!(drops[0].removes_block);

        // Compiled handlers with multiple distinct block targets do not
        // receive a guessed cross-product of every block and every drop.
        let mut ambiguous = class.clone();
        ambiguous.methods[0].code.as_mut().unwrap().code.splice(
            25..25,
            [0xb2, 0, 40],
        );
        assert!(discover_compiled_projectile_block_drops(
            &source_entity, &ambiguous, &fields
        ).is_empty());
    }



    fn compiled_projectile_fixture_class() -> ClassFile {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};
        ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/EntityImpactProjectile".into())), // 1
                Some(ConstantPoolEntry::Class { name_index: 1 }), // 2
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())), // 3
                Some(ConstantPoolEntry::Class { name_index: 3 }), // 4
                Some(ConstantPoolEntry::Utf8("test/BlockInit".into())), // 5
                Some(ConstantPoolEntry::Class { name_index: 5 }), // 6
                Some(ConstantPoolEntry::Utf8("test/ItemInit".into())), // 7
                Some(ConstantPoolEntry::Class { name_index: 7 }), // 8
                Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into())), // 9
                Some(ConstantPoolEntry::Class { name_index: 9 }), // 10
                Some(ConstantPoolEntry::Utf8("net/minecraft/entity/item/EntityItem".into())), // 11
                Some(ConstantPoolEntry::Class { name_index: 11 }), // 12
                Some(ConstantPoolEntry::Utf8("net/minecraft/world/WorldServer".into())), // 13
                Some(ConstantPoolEntry::Class { name_index: 13 }), // 14
                Some(ConstantPoolEntry::Utf8("ore".into())), // 15
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/block/Block;".into())), // 16
                Some(ConstantPoolEntry::NameAndType { name_index: 15, descriptor_index: 16 }), // 17
                Some(ConstantPoolEntry::Fieldref { class_index: 6, name_and_type_index: 17 }), // 18
                Some(ConstantPoolEntry::Utf8("dust".into())), // 19
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/item/Item;".into())), // 20
                Some(ConstantPoolEntry::NameAndType { name_index: 19, descriptor_index: 20 }), // 21
                Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 21 }), // 22
                Some(ConstantPoolEntry::Utf8("<init>".into())), // 23
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;I)V".into())), // 24
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 24 }), // 25
                Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 25 }), // 26
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/world/World;DDDLnet/minecraft/item/ItemStack;)V".into())), // 27
                Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 27 }), // 28
                Some(ConstantPoolEntry::Methodref { class_index: 12, name_and_type_index: 28 }), // 29
                Some(ConstantPoolEntry::Utf8("spawnEntity".into())), // 30
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/entity/Entity;)Z".into())), // 31
                Some(ConstantPoolEntry::NameAndType { name_index: 30, descriptor_index: 31 }), // 32
                Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 32 }), // 33
                Some(ConstantPoolEntry::Utf8("setBlockToAir".into())), // 34
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/util/BlockPos;)Z".into())), // 35
                Some(ConstantPoolEntry::NameAndType { name_index: 34, descriptor_index: 35 }), // 36
                Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 36 }), // 37
                Some(ConstantPoolEntry::Utf8("deep_ore".into())), // 38
                Some(ConstantPoolEntry::NameAndType { name_index: 38, descriptor_index: 16 }), // 39
                Some(ConstantPoolEntry::Fieldref { class_index: 6, name_and_type_index: 39 }), // 40
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "func_70184_a".into(),
                descriptor: "(Lnet/minecraft/util/MovingObjectPosition;)V".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 8,
                    max_locals: 2,
                    code: vec![0xb1],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        }
    }


    #[test]
    fn recovers_compiled_float_attack_default_delay_from_constructor_overloads() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        fn attack_class(descriptor: &str, code: Vec<u8>) -> ClassFile {
            let mut pool = vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/AttackFactory".into())), // 1
                Some(ConstantPoolEntry::Class { name_index: 1 }), // 2
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())), // 3
                Some(ConstantPoolEntry::Class { name_index: 3 }), // 4
                Some(ConstantPoolEntry::Utf8("net/minecraft/entity/ai/EntityAIFloatAttack".into())), // 5
                Some(ConstantPoolEntry::Class { name_index: 5 }), // 6
                Some(ConstantPoolEntry::Utf8("<init>".into())), // 7
                Some(ConstantPoolEntry::Utf8(descriptor.to_owned())), // 8
                Some(ConstantPoolEntry::NameAndType { name_index: 7, descriptor_index: 8 }), // 9
                Some(ConstantPoolEntry::Methodref { class_index: 6, name_and_type_index: 9 }), // 10
            ];
            if descriptor.contains("FF") {
                pool.push(Some(ConstantPoolEntry::Float(8.0))); // 11
            }
            ClassFile {
                minor_version: 0,
                major_version: 52,
                access_flags: 0,
                this_class: 2,
                super_class: 4,
                interfaces: Vec::new(),
                constant_pool: pool,
                fields: Vec::new(),
                methods: vec![MemberInfo {
                    access_flags: 0x0001,
                    name: "createShootAI".into(),
                    descriptor: "()V".into(),
                    attributes: Vec::new(),
                    code: Some(CodeAttribute {
                        max_stack: 8,
                        max_locals: 2,
                        code,
                        exception_table: Vec::new(),
                        attributes: Vec::new(),
                        line_numbers: Vec::new(),
                    }),
                }],
                attributes: Vec::new(),
                bootstrap_methods: Vec::new(),
            }
        }

        let six_arg = attack_class(
            "(Ltest/Mob;Ltest/Factory;FFLnet/minecraft/util/SoundEvent;Lnet/minecraft/util/SoundEvent;)V",
            vec![0x10, 30, 0x12, 11, 0xb7, 0, 10, 0xb1],
        );
        assert_eq!(compiled_float_attack_delay_default(&six_arg), Some(30.0));

        let four_arg = attack_class(
            "(Ltest/Mob;Ltest/Factory;Lnet/minecraft/util/SoundEvent;I)V",
            vec![0x10, 45, 0xb7, 0, 10, 0xb1],
        );
        assert_eq!(compiled_float_attack_delay_default(&four_arg), Some(45.0));

        let short_overload = attack_class(
            "(Ltest/Mob;Ltest/Factory;)V",
            vec![0xb7, 0, 10, 0xb1],
        );
        assert_eq!(compiled_float_attack_delay_default(&short_overload), Some(20.0));

        let dynamic_delay = attack_class(
            "(Ltest/Mob;Ltest/Factory;FFLnet/minecraft/util/SoundEvent;Lnet/minecraft/util/SoundEvent;)V",
            vec![0x2a, 0x2b, 0x15, 2, 0x12, 11, 0xb7, 0, 10, 0xb1],
        );
        assert_eq!(compiled_float_attack_delay_default(&dynamic_delay), None);
    }

    #[test]
    fn recovers_compiled_projectile_rewards_from_independent_block_branches() {
        use crate::bytecode::ConstantPoolEntry;

        let mut class = compiled_projectile_fixture_class();
        // Add ItemInit.gem as a second output independent from ItemInit.dust.
        class.constant_pool.extend([
            Some(ConstantPoolEntry::Utf8("gem".into())), // 41
            Some(ConstantPoolEntry::NameAndType { name_index: 41, descriptor_index: 20 }), // 42
            Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 42 }), // 43
            Some(ConstantPoolEntry::Utf8("net/minecraft/init/Blocks".into())), // 44
            Some(ConstantPoolEntry::Class { name_index: 44 }), // 45
            Some(ConstantPoolEntry::Utf8("field_150348_b".into())), // 46
            Some(ConstantPoolEntry::NameAndType { name_index: 46, descriptor_index: 16 }), // 47
            Some(ConstantPoolEntry::Fieldref { class_index: 45, name_and_type_index: 47 }), // 48
            Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;II)V".into())), // 49
            Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 49 }), // 50
            Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 50 }), // 51
            Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;)V".into())), // 52
            Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 52 }), // 53
            Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 53 }), // 54
            Some(ConstantPoolEntry::Utf8("net/minecraft/world/World".into())), // 55
            Some(ConstantPoolEntry::Class { name_index: 55 }), // 56
            Some(ConstantPoolEntry::NameAndType { name_index: 30, descriptor_index: 31 }), // 57
            Some(ConstantPoolEntry::Methodref { class_index: 56, name_and_type_index: 57 }), // 58
            Some(ConstantPoolEntry::Integer(12)), // 59
        ]);

        fn append_spawned_stack(
            code: &mut Vec<u8>,
            item_field: u16,
            amount: &[u8],
            stack_constructor: u16,
            spawn_method: u16,
        ) {
            code.extend([0xbb, 0, 12, 0x59, 0xbb, 0, 10, 0x59]);
            code.extend([0xb2, (item_field >> 8) as u8, item_field as u8]);
            code.extend_from_slice(amount);
            code.extend([
                0xb7, (stack_constructor >> 8) as u8, stack_constructor as u8,
                0xb7, 0, 29,
                0xb6, (spawn_method >> 8) as u8, spawn_method as u8,
            ]);
        }

        fn append_guarded_block(
            code: &mut Vec<u8>,
            block_field: u16,
            rewards: &[(u16, Vec<u8>, u16, u16)],
            removes_block: bool,
        ) {
            code.extend([0xb2, (block_field >> 8) as u8, block_field as u8, 0x01]);
            let branch_offset = code.len();
            code.extend([0xa6, 0, 0]); // IF_ACMPNE -> next independent block check
            for (item_field, amount, stack_constructor, spawn_method) in rewards {
                append_spawned_stack(
                    code, *item_field, amount, *stack_constructor, *spawn_method
                );
            }
            if removes_block {
                code.extend([
                    0xb2, (block_field >> 8) as u8, block_field as u8,
                    0xb6, 0, 37, // setBlockToAir
                ]);
            }
            let displacement = (code.len() as i32 - branch_offset as i32) as i16;
            code[branch_offset + 1..branch_offset + 3]
                .copy_from_slice(&displacement.to_be_bytes());
        }

        fn append_taken_guarded_block(
            code: &mut Vec<u8>,
            block_field: u16,
            rewards: &[(u16, Vec<u8>, u16, u16)],
            removes_block: bool,
        ) {
            code.extend([0xb2, (block_field >> 8) as u8, block_field as u8, 0x01]);
            let branch_offset = code.len();
            code.extend([0xa5, 0, 0]); // IF_ACMPEQ -> matching reward body
            let skip_offset = code.len();
            code.extend([0xa7, 0, 0]); // non-match skips the body
            let body_offset = code.len();
            for (item_field, amount, stack_constructor, spawn_method) in rewards {
                append_spawned_stack(
                    code, *item_field, amount, *stack_constructor, *spawn_method
                );
            }
            if removes_block {
                code.extend([
                    0xb2, (block_field >> 8) as u8, block_field as u8,
                    0xb6, 0, 37, // setBlockToAir
                ]);
            }
            let exit_offset = code.len();
            code.extend([0xa7, 0, 0]); // matching body rejoins after the case
            let end_offset = code.len();
            let matching_displacement = (body_offset as i32 - branch_offset as i32) as i16;
            code[branch_offset + 1..branch_offset + 3]
                .copy_from_slice(&matching_displacement.to_be_bytes());
            let skip_displacement = (end_offset as i32 - skip_offset as i32) as i16;
            code[skip_offset + 1..skip_offset + 3]
                .copy_from_slice(&skip_displacement.to_be_bytes());
            let exit_displacement = (end_offset as i32 - exit_offset as i32) as i16;
            code[exit_offset + 1..exit_offset + 3]
                .copy_from_slice(&exit_displacement.to_be_bytes());
        }

        let mut bytecode = Vec::new();
        append_guarded_block(&mut bytecode, 18, &[
            (22, vec![0x10, 4], 26, 33), // BIPUSH count, WorldServer spawn
            (43, vec![0x04], 26, 33),    // ICONST_1 second reward
        ], true);
        append_guarded_block(&mut bytecode, 40, &[
            (43, vec![0x05], 26, 33),    // ICONST_2
        ], true);
        append_taken_guarded_block(&mut bytecode, 18, &[
            (43, vec![0x10, 3, 0x04], 51, 33), // BIPUSH 3 + metadata through IF_ACMPEQ
        ], true);
        append_guarded_block(&mut bytecode, 40, &[
            (22, vec![0x12, 59, 0x03], 51, 33), // LDC 12, metadata ICONST_0, three-arg ItemStack
        ], true);
        append_guarded_block(&mut bytecode, 48, &[
            (43, Vec::new(), 54, 58), // one-arg ItemStack, vanilla Blocks, World.spawnEntity
        ], false);
        bytecode.push(0xb1); // RETURN
        class.methods[0].code.as_mut().unwrap().code = bytecode;

        let source_entity = entity(
            "EntityImpactProjectile", "sample:impact_projectile", "EntityThrowable"
        );
        let fields = BTreeMap::from([
            ("ore".to_owned(), BTreeSet::from(["stone_ore".to_owned()])),
            ("deep_ore".to_owned(), BTreeSet::from(["deep_ore".to_owned()])),
            ("dust".to_owned(), BTreeSet::from(["raw_dust".to_owned()])),
            ("gem".to_owned(), BTreeSet::from(["raw_gem".to_owned()])),
        ]);
        let drops = discover_compiled_projectile_block_drops(&source_entity, &class, &fields);
        assert_eq!(drops.len(), 6);

        let ore_dust = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:stone_ore"
                && drop.drop_item_registry_name == "raw_dust"
        }).expect("ore branch must retain its dust drop");
        assert_eq!(ore_dust.drop_count, 4);
        assert!(ore_dust.removes_block);

        let ore_gem = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:stone_ore"
                && drop.drop_item_registry_name == "raw_gem"
        }).expect("second reward in the ore branch must remain attached to that branch");
        assert_eq!(ore_gem.drop_count, 1);

        let deep_ore_gem = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:deep_ore"
                && drop.drop_item_registry_name == "raw_gem"
        }).expect("deep-ore reward must remain attached to its own branch");
        assert_eq!(deep_ore_gem.drop_count, 2);

        let ore_gem_three = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:stone_ore"
                && drop.drop_item_registry_name == "raw_gem"
                && drop.drop_count == 3
        }).expect("IF_ACMPEQ taken branch must be retained as its own guarded case");
        assert!(ore_gem_three.removes_block);

        let deep_ore_large_dust = drops.iter().find(|drop| {
            drop.required_block_registry_name == "sample:deep_ore"
                && drop.drop_item_registry_name == "raw_dust"
                && drop.drop_count == 12
        }).expect("LDC amounts and the metadata ItemStack constructor must be preserved");
        assert!(deep_ore_large_dust.removes_block);

        let vanilla_stone = drops.iter().find(|drop| {
            drop.required_block_registry_name == "minecraft:stone"
                && drop.drop_item_registry_name == "raw_gem"
                && drop.drop_count == 1
        }).expect("vanilla Blocks and one-argument ItemStack targets must be recovered");
        assert!(!vanilla_stone.removes_block);
        assert!(drops.iter().filter(|drop| {
            drop.required_block_registry_name != "minecraft:stone"
        }).all(|drop| drop.removes_block));
    }

    #[test]
    fn recovers_reversed_entity_reactive_damage_multiplier() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityReactiveArmor.java"), r#"
            class EntityReactiveArmor implements IEntityReactive {
                float hitEffect(Entity attacker, float incomingDamage) {
                    return 0.65F * incomingDamage;
                }
            }
        "#).unwrap();
        let report = scan_legacy_mob_interactions_with_compiled(
            &[temp.path().to_path_buf()],
            &[],
            &BTreeMap::new(),
            &[entity("EntityReactiveArmor", "reactive_armor", "EntityLiving")],
            &BTreeMap::new(),
        );
        let hooks = report.max_attack_entity_hooks.iter()
            .find(|hooks| hooks.entity_class == "EntityReactiveArmor")
            .expect("IEntityReactive should produce a scalar hit hook");
        assert!((hooks.hit_effect_multiplier.unwrap() - 0.65).abs() < 0.0001);
    }

    #[test]
    fn recovers_reversed_compiled_entity_reactive_damage_multiplier() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/EntityReactive".into())),
                Some(ConstantPoolEntry::Class { name_index: 1 }),
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())),
                Some(ConstantPoolEntry::Class { name_index: 3 }),
                Some(ConstantPoolEntry::Float(0.65)),
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "hitEffect".into(),
                descriptor: "(Lnet/minecraft/entity/Entity;F)F".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 2,
                    max_locals: 3,
                    code: vec![0x12, 5, 0x24, 0x6a, 0xae],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        assert!((compiled_hit_effect_multiplier(&class).unwrap() - 0.65).abs() < 0.0001);
    }


    #[test]
    fn compiled_scalar_reactions_evaluate_constant_arithmetic() {
        use crate::bytecode::{CodeAttribute, MemberInfo};

        fn class_with_return(code: Vec<u8>) -> ClassFile {
            ClassFile {
                minor_version: 0,
                major_version: 52,
                access_flags: 0,
                this_class: 2,
                super_class: 4,
                interfaces: Vec::new(),
                constant_pool: vec![
                    None,
                    Some(crate::bytecode::ConstantPoolEntry::Utf8("test/Reaction".into())),
                    Some(crate::bytecode::ConstantPoolEntry::Class { name_index: 1 }),
                    Some(crate::bytecode::ConstantPoolEntry::Utf8("java/lang/Object".into())),
                    Some(crate::bytecode::ConstantPoolEntry::Class { name_index: 3 }),
                ],
                fields: Vec::new(),
                methods: vec![MemberInfo {
                    access_flags: 0x0001,
                    name: "getKnockbackResistance".into(),
                    descriptor: "()F".into(),
                    attributes: Vec::new(),
                    code: Some(CodeAttribute {
                        max_stack: 4,
                        max_locals: 1,
                        code,
                        exception_table: Vec::new(),
                        attributes: Vec::new(),
                        line_numbers: Vec::new(),
                    }),
                }],
                attributes: Vec::new(),
                bootstrap_methods: Vec::new(),
            }
        }

        let cases = [
            // ICONST_3 + ICONST_2, followed by integer addition.
            (vec![0x06, 0x05, 0x60, 0x86, 0xae], 5.0),
            (vec![0x06, 0x05, 0x64, 0x86, 0xae], 1.0),
            (vec![0x06, 0x05, 0x68, 0x86, 0xae], 6.0),
            (vec![0x06, 0x05, 0x6c, 0x86, 0xae], 1.0),
            (vec![0x06, 0x05, 0x70, 0x86, 0xae], 1.0),
            // Float arithmetic, including a computed fractional constant.
            (vec![0x0c, 0x0d, 0x62, 0xae], 3.0),
            (vec![0x0d, 0x0c, 0x66, 0xae], 1.0),
            (vec![0x0d, 0x0c, 0x6a, 0xae], 2.0),
            (vec![0x0c, 0x0d, 0x6e, 0xae], 0.5),
            (vec![0x0d, 0x0c, 0x72, 0xae], 0.0),
            // Double arithmetic, conversion, and unary sign.
            (vec![0x0f, 0x0f, 0x63, 0x90, 0xae], 2.0),
            (vec![0x0c, 0x0d, 0x6e, 0x76, 0xae], -0.5),
        ];

        for (code, expected) in cases {
            let class = class_with_return(code);
            let recovered = compiled_scalar_return(&class, "getKnockbackResistance")
                .expect("constant scalar return should be evaluated");
            assert!(
                (recovered - expected).abs() < 0.0001,
                "expected {expected}, got {recovered}"
            );
        }
    }

    #[test]
    fn compiled_entity_reactive_multiplier_evaluates_constant_expressions() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        fn reaction_class(code: Vec<u8>) -> ClassFile {
            ClassFile {
                minor_version: 0,
                major_version: 52,
                access_flags: 0,
                this_class: 2,
                super_class: 4,
                interfaces: Vec::new(),
                constant_pool: vec![
                    None,
                    Some(ConstantPoolEntry::Utf8("test/EntityReactive".into())),
                    Some(ConstantPoolEntry::Class { name_index: 1 }),
                    Some(ConstantPoolEntry::Utf8("java/lang/Object".into())),
                    Some(ConstantPoolEntry::Class { name_index: 3 }),
                ],
                fields: Vec::new(),
                methods: vec![MemberInfo {
                    access_flags: 0x0001,
                    name: "hitEffect".into(),
                    descriptor: "(Lnet/minecraft/entity/Entity;F)F".into(),
                    attributes: Vec::new(),
                    code: Some(CodeAttribute {
                        max_stack: 4,
                        max_locals: 3,
                        code,
                        exception_table: Vec::new(),
                        attributes: Vec::new(),
                        line_numbers: Vec::new(),
                    }),
                }],
                attributes: Vec::new(),
                bootstrap_methods: Vec::new(),
            }
        }

        // The divisor is folded before the incoming damage load.
        let constant_first = reaction_class(vec![0x0c, 0x0d, 0x6e, 0x24, 0x6a, 0xae]);
        assert!((compiled_hit_effect_multiplier(&constant_first).unwrap() - 0.5).abs() < 0.0001);

        // Equivalent bytecode with the damage load first.
        let damage_first = reaction_class(vec![0x24, 0x0c, 0x0d, 0x6e, 0x6a, 0xae]);
        assert!((compiled_hit_effect_multiplier(&damage_first).unwrap() - 0.5).abs() < 0.0001);

        // Dividing damage by a computed constant is a valid scalar multiplier.
        let divided = reaction_class(vec![0x24, 0x0d, 0x0c, 0x62, 0x6e, 0xae]);
        assert!((compiled_hit_effect_multiplier(&divided).unwrap() - (1.0 / 3.0)).abs() < 0.0001);

        // A constant divided by damage is nonlinear and must not be inferred as
        // a scalar multiplier.
        let reciprocal = reaction_class(vec![0x0c, 0x24, 0x6e, 0xae]);
        assert_eq!(compiled_hit_effect_multiplier(&reciprocal), None);
    }


    #[test]
    fn recovers_source_combat_reactions_from_constant_arithmetic() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityReactiveArithmetic.java"), r#"
            class EntityReactiveArithmetic implements IEntityReactive, IKnockbackImmunity {
                float hitEffect(Entity attacker, float incomingDamage) {
                    return incomingDamage * (1.0F - 0.25F);
                }
                float getKnockbackResistance() {
                    return (0.1F + 0.2F) * 1.0F;
                }
            }
        "#).unwrap();

        let report = scan_legacy_mob_interactions_with_compiled(
            &[temp.path().to_path_buf()],
            &[],
            &BTreeMap::new(),
            &[entity(
                "EntityReactiveArithmetic",
                "sample:reactive_arithmetic",
                "EntityLiving",
            )],
            &BTreeMap::new(),
        );
        let hooks = report.max_attack_entity_hooks.iter()
            .find(|hooks| hooks.entity_class == "EntityReactiveArithmetic")
            .expect("source arithmetic must produce combat hooks");
        assert!((hooks.hit_effect_multiplier.unwrap() - 0.75).abs() < 0.0001);
        assert!((hooks.knockback_resistance.unwrap() - 0.3).abs() < 0.0001);
    }

    #[test]
    fn source_combat_reactions_reject_nonlinear_or_nonconstant_expressions() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("EntityReactiveNonlinear.java"), r#"
            class EntityReactiveNonlinear implements IEntityReactive {
                float hitEffect(Entity attacker, float incomingDamage) {
                    return 1.0F / incomingDamage;
                }
            }
        "#).unwrap();

        let report = scan_legacy_mob_interactions_with_compiled(
            &[temp.path().to_path_buf()],
            &[],
            &BTreeMap::new(),
            &[entity(
                "EntityReactiveNonlinear",
                "sample:reactive_nonlinear",
                "EntityLiving",
            )],
            &BTreeMap::new(),
        );
        assert!(report.max_attack_entity_hooks.iter().all(|hooks| {
            hooks.entity_class != "EntityReactiveNonlinear"
                || hooks.hit_effect_multiplier.is_none()
        }));
        assert!(report.warnings.iter().any(|warning| {
            warning.contains("EntityReactiveNonlinear")
                && warning.contains("hitEffect callback")
        }));
    }

}
