//! Source-driven recovery of legacy mob-item interactions.
//!
//! This module recognizes behavior contracts instead of matching a mod id:
//! deviator item hooks, analyzer items that scan nearby entity groups, and
//! living entities that accept a specific input item at a mutation threshold.

use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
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
pub struct LegacySupermutationAiBehavior {
    pub entity_class: String,
    pub movement_speed_base: Option<f64>,
    pub movement_speed_per_mutation: Option<f64>,
    pub ranged_attack_delay_base: Option<f64>,
    pub ranged_attack_delay_per_mutation: Option<f64>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LegacySpecificBlockInteraction {
    pub registry_name: String,
    pub block_class: String,
    pub source_path: String,
    pub required_item: Option<String>,
    pub output_item: Option<String>,
    pub replacement_block: Option<String>,
    pub removes_block: bool,
    pub consumes_item: bool,
    pub requires_not_sneaking: bool,
}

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
    pub deviant_entity_classes: Vec<String>,
    pub prime_entity_classes: Vec<String>,
    pub supermutation_ai: Vec<LegacySupermutationAiBehavior>,
    pub warnings: Vec<String>,
}

impl LegacyMobInteractionReport {
    pub fn is_empty(&self) -> bool {
        self.deviator_items.is_empty()
            && self.deviant_relocator_items.is_empty()
            && self.analyzers.is_empty()
            && self.deviant_entity_inputs.is_empty()
            && self.block_interactions.is_empty()
            && self.supermutation_ai.is_empty()
    }

    pub fn needs_mob_event_handlers(&self) -> bool {
        !self.deviator_items.is_empty()
            || !self.deviant_relocator_items.is_empty()
            || !self.analyzers.is_empty()
    }

    pub fn needs_event_handlers(&self) -> bool {
        self.needs_mob_event_handlers() || !self.block_interactions.is_empty()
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
        r"(?is)^\s*(-?\d+(?:\.\d+)?)[fFdD]?\s*([+-])\s*(\d+(?:\.\d+)?)[fFdD]?\s*\*\s*(?:\(double\)\s*)?(?:this\.)?getMutation\s*\(\s*\)\s*$"
    ).ok()?;
    let capture = linear.captures(expression.trim())?;
    let base = capture.get(1)?.as_str().parse::<f64>().ok()?;
    let scale = capture.get(3)?.as_str().parse::<f64>().ok()?;
    let scale = if capture.get(2)?.as_str() == "-" { -scale } else { scale };
    (base.is_finite() && scale.is_finite()).then_some((base, scale))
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
    Some(LegacySupermutationAiBehavior {
        entity_class: entity_class.to_owned(),
        movement_speed_base: movement_speed.map(|value| value.0),
        movement_speed_per_mutation: movement_speed.map(|value| value.1),
        ranged_attack_delay_base: attack_delay.map(|value| value.0),
        ranged_attack_delay_per_mutation: attack_delay.map(|value| value.1),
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
        r"new\s+ItemStack\s*\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ).expect("block reward item regex");
    let output_item = first_resolved_registry_field(&body, &output_expr, fields);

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
        if required_item.is_some() || output_item.is_some() || replacement_block.is_some() || removes_block {
            return None;
        }
    }
    if output_item.is_none() && replacement_block.is_none() && !removes_block {
        return None;
    }

    Some(LegacySpecificBlockInteraction {
        registry_name: block.registry_name.clone(),
        block_class: block.class_name.clone(),
        source_path: block.source_path.clone(),
        required_item,
        output_item,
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

/// Recover deviator rods, multi-mob analyzers, and input/output trades on
/// mutation-capable entities from the Java source tree.
pub fn scan_legacy_mob_interactions(
    roots: &[PathBuf],
    equipment: &[EquipmentSource],
    source_fields: &RegistryFields,
    entities: &[EntityMetadata],
) -> LegacyMobInteractionReport {
    let (classes, parents) = java_classes(roots);
    let entity_map = entity_metadata_map(entities);
    let mut report = LegacyMobInteractionReport::default();

    for entity in entities {
        if class_is_a(&entity.class_name, "EntityDeviantMob", &parents) {
            report.deviant_entity_classes.push(entity.class_name.clone());
        }
        if class_is_a(&entity.class_name, "EntityDeviantPrime", &parents) {
            report.prime_entity_classes.push(entity.class_name.clone());
        }
    }
    report.deviant_entity_classes.sort();
    report.prime_entity_classes.sort();
    let prime_classes: BTreeSet<String> = report.prime_entity_classes.iter().cloned().collect();
    report.deviant_entity_classes.retain(|class| !prime_classes.contains(class));

    let transforms = resolve_deviator_transforms(&classes);
    for item in equipment {
        let Some(class_source) = classes.get(&item.class_name) else {
            if item.source_text.is_empty() {
                continue;
            }
            let body = first_method_body(&item.source_text, &["onLeftClickEntity", "func_184609_a"]);
            if body.as_ref().is_some_and(|body| body.contains("deviateCreature") || body.contains("superMutateCreature")) {
                report.warnings.push(format!(
                    "{} declares a deviator hook but its shared deviator implementation was not found in source.",
                    item.registry_name
                ));
            }
            continue;
        };
        let body = first_method_body(&class_source.source, &["onLeftClickEntity", "func_184609_a"]);
        if let Some(body) = body {
            let deviates = body.contains("deviateCreature");
            let supermutates = body.contains("superMutateCreature");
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
        }

        let class_source_text = if !item.source_text.is_empty() {
            item.source_text.as_str()
        } else {
            class_source.source.as_str()
        };
        if let Some(analyzer) = scan_analyzer(item, class_source_text, source_fields) {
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
            let Some(class_source) = classes.get(class_name) else { continue };
            if let Some(behavior) = supermutation_ai_behavior(class_name, &class_source.source) {
                if behavior.ranged_attack_delay_base.is_some() {
                    report.warnings.push(format!(
                        "{} changes a legacy floating-projectile attack delay during supermutation; the mutation level is preserved, but that custom goal delay has no equivalent mutable NeoForge adapter yet.",
                        class_name
                    ));
                }
                report.supermutation_ai.push(behavior);
            }
        }
    }
    report.supermutation_ai.sort_by(|a, b| a.entity_class.cmp(&b.entity_class));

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
        assert!(report.warnings.iter().any(|warning| warning.contains("EntityDeviantGhast")));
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
                            player.addItemStackToInventory(new ItemStack(ItemInit.darkGift));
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

}
