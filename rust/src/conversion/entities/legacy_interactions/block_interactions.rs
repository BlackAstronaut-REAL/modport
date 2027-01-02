//! Source and compiled recovery for generic legacy block interactions.
//!
//! Includes collectible/replacement interactions, special-harvest contracts,
//! and projectile reward/drop behavior. Runtime Java emission lives in the
//! NeoForge target layer.

use super::*;

pub(super) fn first_resolved_registry_field(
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

pub(super) fn scan_specific_block_interaction(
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
    let required_item_expr = crate::parsing::regex_cache::cached_regex(
        r"(?:(?:func_77973_b|getItem)\s*\(\s*\)\s*(?:\.\s*equals\s*\(\s*|==\s*)|==\s*)ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ).expect("block required item regex");
    let required_item = first_resolved_registry_field(&body, &required_item_expr, fields);

    let output_expr = crate::parsing::regex_cache::cached_regex(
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

    let replacement_expr = crate::parsing::regex_cache::cached_regex(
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
pub(super) fn scan_legacy_specific_block_interactions(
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

pub(super) fn legacy_harvest_default_denominator() -> u32 { 1 }

pub(super) fn legacy_harvest_default_numerator() -> u32 { 1 }

pub(super) fn legacy_harvest_default_count() -> u32 { 1 }

pub(super) fn legacy_harvest_output_count(source: &str) -> Option<(u32, u32)> {
    let methods = [
        "getHarvestCount", "getHarvestAmount", "getHarvestQuantity",
        "quantityDropped", "quantityDroppedWithBonus", "func_149745_a",
    ];
    let constant = crate::parsing::regex_cache::cached_regex(r"(?is)^\s*return\s+(\d+)\s*;\s*$").unwrap();
    let range = crate::parsing::regex_cache::cached_regex(
        r"(?is)^\s*return\s*(\d+)\s*\+\s*[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*(?:nextInt|func_76136_a)\s*\(\s*(\d+)\s*\)\s*;\s*$"
    ).unwrap();
    let reverse_range = crate::parsing::regex_cache::cached_regex(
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
pub(super) fn scan_legacy_special_harvests(
    blocks: &[BlockSource],
    source_fields: &RegistryFields,
) -> (Vec<LegacySpecialHarvest>, Vec<String>) {
    let implements_contract = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bimplements\b[^;{]*\bISpecialHarvest\b"
    ).unwrap();
    let returns_field = |source: &str, method: &str, registry: &str| -> Option<String> {
        let body = first_method_body(source, &[method])?;
        let pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\breturn\s+{}\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*;",
            regex::escape(registry)
        )).ok()?;
        let field = pattern.captures(&body)?.get(1)?.as_str();
        registry_id(source_fields, field)
    };
    let metadata_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_176201_c|getMetaFromState)\s*\((?:[^()]|\([^()]*\))*\)\s*==\s*(\d+)"
    ).unwrap();
    let replacement_call = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:world|worldIn)\s*\.\s*(?:func_175656_a|setBlockState)\s*\(\s*pos\s*,\s*BlockInit\s*\.\s*([A-Za-z_][A-Za-z0-9_]*)(?:\s*\.\s*(?:func_176223_P|defaultBlockState)\s*\(\s*\))?\s*\)\s*;"
    ).unwrap();
    let random_chance = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*(?:nextInt|func_76136_a)\s*\(\s*(\d+)\s*\)\s*(==|<)\s*(\d+)"
    ).unwrap();
    let random_float_chance = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*(?:nextFloat|nextDouble)\s*\(\s*\)\s*<\s*((?:0?\.\d+|1(?:\.0+)?))[fFdD]?"
    ).unwrap();
    let empty_if = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(\s*\)\s*\{\s*\}").unwrap();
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
        let always_harvestable = crate::parsing::regex_cache::cached_regex(r"(?is)^\s*return\s+true\s*;\s*$")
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

pub(super) fn discover_projectile_block_drops(
    entity: &EntityMetadata,
    classes: &BTreeMap<String, JavaClassSource>,
    source_fields: &RegistryFields,
) -> Vec<LegacyProjectileBlockDrop> {
    discover_projectile_block_drops_for_projectile(
        &entity.class_name, &entity.registry_name, classes, source_fields
    )
}

pub(super) fn discover_projectile_block_drops_for_projectile(
    projectile_class: &str,
    projectile_registry_name: &str,
    classes: &BTreeMap<String, JavaClassSource>,
    source_fields: &RegistryFields,
) -> Vec<LegacyProjectileBlockDrop> {
    let Some(source) = classes.get(simple_class_name(projectile_class)).map(|class| class.source.as_str()) else {
        return Vec::new();
    };
    let Some(body) = first_method_body(source, &["onImpact", "func_70184_a", "func_70227_a"]) else {
        return Vec::new();
    };
    if !body.contains("Type.BLOCK") && !body.contains("field_72313_a") {
        return Vec::new();
    }

    let if_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(").unwrap();
    let block_reference = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(Blocks|BlockInit)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)"
    ).unwrap();
    let stack_reference = crate::parsing::regex_cache::cached_regex(
        r"(?is)new\s+ItemStack\s*\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)\s*(?:,\s*(\d+)\s*)?"
    ).unwrap();
    let removes_block_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_175698_g|setBlockToAir|removeBlock)\s*\("
    ).unwrap();
    let spawns_drop_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_72838_d|spawnEntity|addFreshEntity)\s*\("
    ).unwrap();
    let vanilla_fields = include_str!("../../../source/forge/v1_7_10/mappings/item_block_fields.csv");
    let namespace = projectile_registry_name.split_once(':')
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
            || crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:setBlock|func_180501_a)\s*\([^;]*?(?:Blocks\.air|Blocks\.field_150350_a)")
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
                    projectile_class: simple_class_name(projectile_class).to_owned(),
                    projectile_registry_name: projectile_registry_name.rsplit(':').next()
                        .unwrap_or(&projectile_registry_name).to_ascii_lowercase(),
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

pub(super) fn compiled_projectile_integer_constant(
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
pub(super) fn discover_compiled_projectile_block_drops(
    entity: &EntityMetadata,
    class: &ClassFile,
    source_fields: &RegistryFields,
) -> Vec<LegacyProjectileBlockDrop> {
    discover_compiled_projectile_block_drops_for_projectile(
        &entity.class_name, &entity.registry_name, class, source_fields
    )
}

pub(super) fn discover_compiled_projectile_block_drops_for_projectile(
    projectile_class: &str,
    projectile_registry_name: &str,
    class: &ClassFile,
    source_fields: &RegistryFields,
) -> Vec<LegacyProjectileBlockDrop> {
    let Some(method) = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "onImpact" | "func_70184_a" | "func_70227_a")
    }) else {
        return Vec::new();
    };
    let Some(code) = method.code.as_ref() else { return Vec::new() };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new() };
    let namespace = projectile_registry_name.split_once(':')
        .map(|(namespace, _)| namespace).unwrap_or("mod");
    let vanilla_fields = include_str!("../../../source/forge/v1_7_10/mappings/item_block_fields.csv");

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
                projectile_class: simple_class_name(projectile_class).to_owned(),
                projectile_registry_name: projectile_registry_name.rsplit(':').next()
                    .unwrap_or(&projectile_registry_name).to_ascii_lowercase(),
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
            projectile_class: simple_class_name(projectile_class).to_owned(),
            projectile_registry_name: projectile_registry_name.rsplit(':').next()
                .unwrap_or(&projectile_registry_name).to_ascii_lowercase(),
            required_block_registry_name: required_block_registry_name.clone(),
            drop_item_registry_name,
            drop_count,
            removes_block,
        }
    }).collect()
}
