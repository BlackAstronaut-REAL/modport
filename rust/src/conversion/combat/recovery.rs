//! Shared source/bytecode recovery for legacy combat and item abilities.
//!
//! This module contains conversion decisions only. The feature-specific plans
//! are defined in `plan`, while all NeoForge Java/resource emission lives under
//! `targets/neoforge/v1_21_1/runtime`. The remaining scanner families can be
//! split by recovered behavior during the later module-decomposition phase.

use anyhow::Result;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};
use crate::conversion::combat::plan::*;
use crate::conversion::combat::java_source::source_method_bodies;
use crate::conversion::combat::legacy_patterns::source_max_health_attack_parameters;
use crate::conversion::combat::biome_damage::{collect_custom_damage_types, snake_case_damage_identifier};
use crate::conversion::combat::bytecode::compiled_method_strings;
use crate::conversion::combat::potion_effects::discover_potion_field_registry_names;

/// Find custom damage behavior through health arithmetic and custom DamageSource subclasses.
pub fn discover_combat_system(roots: &[std::path::PathBuf]) -> Option<NativeCombatPlan> {
    let max_health = Regex::new(r"(?i)(?:getMaxHealth|func_110138_aP)\s*\([^)]*\)\s*/").ok()?;
    let health_read = Regex::new(r"(?i)(?:getHealth|func_110143_aJ)\s*\(").ok()?;
    let health_write = Regex::new(r"(?i)(?:setHealth|func_70606_j)\s*\(").ok()?;
    let health_subtraction = Regex::new(
        r"(?is)(?:\b[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*-\s*[A-Za-z_$][A-Za-z0-9_$]*|(?:getHealth|func_110143_aJ)\s*\([^)]*\)\s*-)"
    ).ok()?;
    let result_tracking = Regex::new(r"(?i)(?:preTargetHealth|postTargetHealth|damageDealt|setIntendedDamage|finishHitData)").ok()?;
    let damage_types = collect_custom_damage_types(roots);
    let mut candidates = Vec::new();

    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let max_fraction = max_health.is_match(&source);
            let fixed_true = health_read.is_match(&source) && health_subtraction.is_match(&source) && health_write.is_match(&source);
            if !max_fraction && !fixed_true { continue; }

            let source_class = entry.path().file_stem().and_then(|name| name.to_str())
                .unwrap_or("CombatAdapter").to_owned();
            let plan = NativeCombatPlan {
                source_class,
                source_path: entry.path().to_string_lossy().to_string(),
                max_health_fraction: max_fraction,
                fixed_true_damage: fixed_true,
                result_tracking: result_tracking.is_match(&source),
                damage_types: damage_types.clone(),
                biome_damage_classes: Vec::new(),
                projectile_trails: Vec::new(),
                equipment_reduction: None,
                effect_damage_rules: Vec::new(),
                max_health_attack_items: Vec::new(),
                melee_true_damage_items: Vec::new(),
                hotbar_death_save_items: Vec::new(),
                forbidden_blade_area_items: Vec::new(),
            hotbar_damage_charge_items: Vec::new(),
            right_click_true_damage_items: Vec::new(),
                hyper_knuckle_execute_items: Vec::new(),
                right_click_max_health_items: Vec::new(),
                mode_switch_melee_items: Vec::new(),
                name_selection_items: Vec::new(),
                phantom_blade_items: Vec::new(),
                mining_bonus_drops: Vec::new(),
                melee_potion_effect_items: Vec::new(),
                projectile_ward_hit_reactions: Vec::new(),
                cooldown_acceleration_hit_reactions: Vec::new(),
                owner_reactive_minions: Vec::new(),
                minion_summon_rules: Vec::new(),
                hotbar_minion_target_reactions: Vec::new(),
                damage_redirect_rules: Vec::new(),
            };
            let score = (max_fraction as usize) * 4
                + (fixed_true as usize) * 4
                + (plan.result_tracking as usize);
            candidates.push((score, plan));
        }
    }

    if candidates.is_empty() && damage_types.is_empty() { return None; }
    candidates.sort_by(|left, right| right.0.cmp(&left.0));
    if let Some((_, mut plan)) = candidates.into_iter().next() {
        plan.damage_types = damage_types;
        Some(plan)
    } else {
        let first = damage_types.first()?;
        Some(NativeCombatPlan {
            source_class: first.source_class.clone(),
            source_path: String::new(),
            max_health_fraction: false,
            fixed_true_damage: false,
            result_tracking: false,
            damage_types,
            biome_damage_classes: Vec::new(),
                projectile_trails: Vec::new(),
                equipment_reduction: None,
                effect_damage_rules: Vec::new(),
                max_health_attack_items: Vec::new(),
                melee_true_damage_items: Vec::new(),
                hotbar_death_save_items: Vec::new(),
                forbidden_blade_area_items: Vec::new(),
                hotbar_damage_charge_items: Vec::new(),
                right_click_true_damage_items: Vec::new(),
                hyper_knuckle_execute_items: Vec::new(),
                right_click_max_health_items: Vec::new(),
                mode_switch_melee_items: Vec::new(),
                name_selection_items: Vec::new(),
                phantom_blade_items: Vec::new(),
                mining_bonus_drops: Vec::new(),
                melee_potion_effect_items: Vec::new(),
                projectile_ward_hit_reactions: Vec::new(),
                cooldown_acceleration_hit_reactions: Vec::new(),
                owner_reactive_minions: Vec::new(),
                minion_summon_rules: Vec::new(),
                hotbar_minion_target_reactions: Vec::new(),
                damage_redirect_rules: Vec::new(),

        })
    }
}

pub(crate) fn is_damage_identifier_candidate(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value.len() <= 96
        && !value.chars().any(char::is_whitespace)
        && !value.starts_with('%')
        && !value.to_ascii_lowercase().contains("texture")
        && value.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | ':' | '.' | '/'))
}

pub(crate) fn normalize_compiled_damage_identifier(value: Option<&str>, source_class: &str) -> String {
    let candidate = value.filter(|value| is_damage_identifier_candidate(value));
    if let Some(candidate) = candidate {
        let tail = candidate.rsplit([':', '.', '/']).next().unwrap_or(candidate);
        let normalized = snake_case_damage_identifier(tail);
        if !normalized.is_empty() { return normalized; }
    }
    snake_case_damage_identifier(source_class)
}

/// Recover concrete DamageSource subclasses from bytecode without assuming a
/// mod namespace or a particular catalog/helper class name.
fn discover_compiled_damage_types(class_files: &BTreeMap<String, PathBuf>) -> Vec<NativeDamageTypePlan> {
    let mut parsed = Vec::new();
    let mut superclasses = BTreeMap::new();

    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let Some(name) = class.this_name().map(str::to_owned) else { continue; };
        superclasses.insert(name.clone(), class.super_name().map(str::to_owned));
        parsed.push((name, path.clone(), class));
    }

    let mut damage_source_classes = BTreeMap::<String, bool>::new();
    for (name, _, class) in &parsed {
        let mut parent = class.super_name().map(str::to_owned);
        let mut inherits_damage_source = false;
        for _ in 0..16 {
            let Some(super_name) = parent else { break; };
            if super_name.contains("DamageSource") {
                inherits_damage_source = true;
                break;
            }
            parent = superclasses.get(&super_name).cloned().flatten();
        }
        if inherits_damage_source {
            damage_source_classes.insert(name.clone(), true);
        }
    }

    // Many legacy mods construct concrete DamageSource subclasses in a central
    // static catalog, then assign them to fields. Recover those field identifiers
    // by following NEW -> PUTSTATIC bytecode; catalog and class names are not fixed.
    let mut static_aliases = BTreeMap::<String, String>::new();
    for (catalog_name, _, catalog) in &parsed {
        for method in catalog.methods.iter().filter(|method| method.name == "<clinit>") {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            let mut pending_damage_source: Option<String> = None;
            for instruction in instructions {
                match instruction.opcode {
                    0xbb if instruction.operands.len() >= 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        pending_damage_source = catalog.class_name(index).map(str::to_owned)
                            .filter(|name| damage_source_classes.contains_key(name));
                    }
                    0xb3 if instruction.operands.len() >= 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let (Some(source_name), Some((owner, field_name, _))) =
                            (pending_damage_source.take(), catalog.member_reference(index))
                        {
                            if owner == *catalog_name && !field_name.is_empty() {
                                static_aliases.entry(source_name).or_insert(field_name);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    let mut results = Vec::new();
    for (name, path, class) in &parsed {
        if !damage_source_classes.contains_key(name) { continue; }

        let source_class = name.rsplit('/').next().unwrap_or(name).to_owned();
        let mut constructor_strings = Vec::new();
        let mut death_message = None;
        let mut death_message_suffix = None;
        for method in &class.methods {
            let strings = compiled_method_strings(class, method);
            if method.name == "<init>" {
                constructor_strings.extend(strings.iter().cloned());
            }
            let is_message_method = method.name.to_ascii_lowercase().contains("deathmessage")
                || method.name.to_ascii_lowercase().contains("death_message");
            if is_message_method {
                death_message = strings.iter().find(|value| value.contains('%')).cloned();
            }
            // Legacy APIs often build a TextComponent from literals inside an
            // obfuscated method such as func_151519_b. Recover the message fragments
            // by their translation placeholders instead of requiring a named method.
            if death_message.is_none() {
                if let Some(base) = strings.iter().find(|value| {
                    value.contains("%l$s") || value.contains("%1$s")
                }) {
                    death_message = Some(base.clone());
                }
            }
            if let Some(suffix) = strings.iter().find(|value| value.contains("%2$s")) {
                if !suffix.contains("%l$s") && !suffix.contains("%1$s") {
                    death_message_suffix = Some(suffix.clone());
                }
            }
        }

        let id_literal = constructor_strings.iter()
            .find(|value| is_damage_identifier_candidate(value))
            .map(String::as_str);
        let static_alias = static_aliases.get(name).map(String::as_str);
        let registry_name = normalize_compiled_damage_identifier(
            id_literal.or(static_alias),
            &source_class
        );
        if registry_name.is_empty() || results.iter().any(|item: &NativeDamageTypePlan| item.registry_name == registry_name) {
            continue;
        }

        let default_message = format!("%1$s was killed by {}", registry_name.replace('_', " "));
        let base_message = death_message.as_deref()
            .map(|message| message.replace("%s", "%1$s").replace("%l$s", "%1$s"))
            .unwrap_or(default_message);
        let player_message = if base_message.contains("%2$s") {
            base_message.clone()
        } else if let Some(suffix) = death_message_suffix.as_deref() {
            format!("{}{}", base_message, suffix)
                .replace("%l$s", "%1$s")
                .replace("%s", "%1$s")
        } else {
            format!("{base_message}, caused by %2$s")
        };
        results.push(NativeDamageTypePlan {
            registry_name,
            source_class,
            base_message,
            player_message,
        });
        let _ = path;
    }

    results.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    results
}

/// Recover health arithmetic from compiled classes when decompiled/source Java is absent.
pub fn discover_compiled_combat_system(class_files: &BTreeMap<String, PathBuf>) -> Option<NativeCombatPlan> {
    let damage_types = discover_compiled_damage_types(class_files);
    let mut candidates = Vec::new();

    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let mut max_health_fraction = false;
        let mut fixed_true_damage = false;

        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            let mut names = Vec::new();
            for instruction in &instructions {
                if !(0xb6..=0xb9).contains(&instruction.opcode) || instruction.operands.len() < 2 {
                    continue;
                }
                let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                if let Some((_, name, _)) = class.member_reference(index) {
                    names.push(name);
                }
            }

            let reads_maximum = names.iter().any(|name| matches!(name.as_str(), "getMaxHealth" | "func_110138_aP"));
            let reads_current = names.iter().any(|name| matches!(name.as_str(), "getHealth" | "func_110143_aJ"));
            let writes_current = names.iter().any(|name| matches!(name.as_str(), "setHealth" | "func_70606_j"));
            let divides = instructions.iter().any(|instruction| matches!(instruction.opcode, 0x6c | 0x6e | 0x6a));
            let subtracts = instructions.iter().any(|instruction| matches!(instruction.opcode, 0x64 | 0x66 | 0x68 | 0x6a));

            max_health_fraction |= reads_maximum && divides;
            fixed_true_damage |= reads_current && writes_current && subtracts;
        }

        if !max_health_fraction && !fixed_true_damage { continue; }
        let source_class = class.this_name()
            .map(|name| name.rsplit('/').next().unwrap_or(name).to_owned())
            .unwrap_or_else(|| path.file_stem().and_then(|name| name.to_str()).unwrap_or("CompiledCombat").to_owned());
        let result_tracking = class.methods.iter().any(|method| {
            matches!(method.name.as_str(), "finishHitData" | "setIntendedDamage")
        }) || class.constant_pool.iter().enumerate().any(|(index, entry)| {
            entry.is_some() && class.string_constant(index as u16).is_some_and(|value| {
                matches!(value, "preTargetHealth" | "postTargetHealth" | "damageDealt")
            })
        });
        let score = (max_health_fraction as usize) * 4
            + (fixed_true_damage as usize) * 4
            + (result_tracking as usize);
        candidates.push((score, NativeCombatPlan {
            source_class,
            source_path: path.to_string_lossy().to_string(),
            max_health_fraction,
            fixed_true_damage,
            result_tracking,
            damage_types: Vec::new(),
            biome_damage_classes: Vec::new(),
                projectile_trails: Vec::new(),
                equipment_reduction: None,
                effect_damage_rules: Vec::new(),
                max_health_attack_items: Vec::new(),
                melee_true_damage_items: Vec::new(),
                hotbar_death_save_items: Vec::new(),
                forbidden_blade_area_items: Vec::new(),
                hotbar_damage_charge_items: Vec::new(),
                right_click_true_damage_items: Vec::new(),
                hyper_knuckle_execute_items: Vec::new(),
                right_click_max_health_items: Vec::new(),
                mode_switch_melee_items: Vec::new(),
                name_selection_items: Vec::new(),
                phantom_blade_items: Vec::new(),
                mining_bonus_drops: Vec::new(),
                melee_potion_effect_items: Vec::new(),
                projectile_ward_hit_reactions: Vec::new(),
                cooldown_acceleration_hit_reactions: Vec::new(),
                owner_reactive_minions: Vec::new(),
                minion_summon_rules: Vec::new(),
                hotbar_minion_target_reactions: Vec::new(),
                damage_redirect_rules: Vec::new(),

        }));
    }

    candidates.sort_by(|left, right| right.0.cmp(&left.0));
    if let Some((_, mut plan)) = candidates.into_iter().next() {
        plan.damage_types = damage_types;
        Some(plan)
    } else if let Some(first) = damage_types.first() {
        Some(NativeCombatPlan {
            source_class: first.source_class.clone(),
            source_path: String::new(),
            max_health_fraction: false,
            fixed_true_damage: false,
            result_tracking: false,
            damage_types,
            biome_damage_classes: Vec::new(),
                projectile_trails: Vec::new(),
                equipment_reduction: None,
                effect_damage_rules: Vec::new(),
                max_health_attack_items: Vec::new(),
                melee_true_damage_items: Vec::new(),
                hotbar_death_save_items: Vec::new(),
                forbidden_blade_area_items: Vec::new(),
                hotbar_damage_charge_items: Vec::new(),
                right_click_true_damage_items: Vec::new(),
                hyper_knuckle_execute_items: Vec::new(),
                right_click_max_health_items: Vec::new(),
                mode_switch_melee_items: Vec::new(),
                name_selection_items: Vec::new(),
                phantom_blade_items: Vec::new(),
                mining_bonus_drops: Vec::new(),
                melee_potion_effect_items: Vec::new(),
                projectile_ward_hit_reactions: Vec::new(),
                cooldown_acceleration_hit_reactions: Vec::new(),
                owner_reactive_minions: Vec::new(),
                minion_summon_rules: Vec::new(),
                hotbar_minion_target_reactions: Vec::new(),
                damage_redirect_rules: Vec::new(),

        })
    } else {
        None
    }
}



/// Recover target/attacker effect multipliers from source damage routines without
/// assuming a particular mod namespace, potion class, effect name, or multiplier.
/// Recover hotbar items which accumulate charge from max-health-scaled hits.
/// The resolver is based on inventory iteration, an item registry field, an NBT
/// float read/write pair, and a max-health-normalized damage increment.

fn is_legacy_hit_hook(name: &str) -> bool {
    matches!(name, "func_77644_a" | "hit" | "hitEntity" | "hurtEnemy" | "postHit" | "onLeftClickEntity")
}


fn source_true_damage_max_health_parameters(body: &str) -> Option<(f32, Vec<String>)> {
    let call = Regex::new(r"(?is)\bdealTrueDamage\s*\(").ok()?;
    let multiplied = Regex::new(
        r"(?is)(?:getMaxHealth|func_110138_aP)\s*\(\s*\)\s*\*\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).ok()?;
    let divided = Regex::new(
        r"(?is)(?:getMaxHealth|func_110138_aP)\s*\(\s*\)\s*/\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).ok()?;
    for matched in call.find_iter(body) {
        let open = matched.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        let Some(amount) = arguments.get(2) else { continue; };
        let amount = amount.trim();
        let multiplier = multiplied.captures(amount)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .or_else(|| divided.captures(amount)
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f32>().ok())
                .filter(|value| *value > 0.0)
                .map(|value| 1.0 / value))
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 8.0);
        let Some(multiplier) = multiplier else { continue; };
        let mut classes = Vec::new();
        if let Some(expression) = arguments.get(3) {
            let strings = Regex::new(r#""([^"]+)""#).ok()?;
            for capture in strings.captures_iter(expression) {
                let Some(value) = capture.get(1).map(|value| value.as_str().trim()) else { continue; };
                if value.is_empty() || value.len() > 64
                    || !value.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | ':'))
                { continue; }
                if !classes.iter().any(|existing| existing == value) {
                    classes.push(value.to_owned());
                }
            }
        }
        return Some((multiplier, classes));
    }
    None
}

fn source_cooldown_gated_true_damage_branch(
    hit_body: &str,
    methods: &[(String, String)],
) -> Option<NativeCooldownTrueDamageBranch> {
    let (multiplier, _) = source_true_damage_max_health_parameters(hit_body)?;
    let if_pattern = Regex::new(r"(?is)\bif\s*\(").ok()?;
    let method_pattern = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\("
    ).ok()?;

    for if_match in if_pattern.find_iter(hit_body) {
        let condition_open = if_match.end().checked_sub(1)?;
        let (condition, after_condition) =
            crate::source::java::extract_balanced(hit_body, condition_open, '(', ')').ok()?;

        let mut gate_offset = None;
        let mut gate_body = None;
        for capture in method_pattern.captures_iter(&condition) {
            let Some(method_name) = capture.get(1).map(|value| value.as_str()) else { continue; };
            let Some((_, body)) = methods.iter().find(|(name, body)| {
                name == method_name
                    && body.contains("currentTimeMillis")
                    && (body.contains("getLong") || body.contains("func_74763_f"))
                    && body.contains("getCooldown")
            }) else { continue; };
            gate_offset = capture.get(0).map(|value| value.start());
            gate_body = Some(body.as_str());
            break;
        }
        let (Some(gate_offset), Some(gate_body)) = (gate_offset, gate_body) else { continue; };

        let negated = condition[..gate_offset].trim_end().ends_with('!');
        let Some(body_offset) = hit_body[after_condition..].find(|ch: char| !ch.is_whitespace())
            .map(|offset| after_condition + offset) else { continue; };
        if hit_body[body_offset..].chars().next() != Some('{') { continue; }
        let (then_body, after_then) =
            crate::source::java::extract_balanced(hit_body, body_offset, '{', '}').ok()?;
        let rest = &hit_body[after_then..];
        let rest_trimmed = rest.trim_start();
        let else_body = if rest_trimmed.starts_with("else") {
            let else_offset = after_then + (rest.len() - rest_trimmed.len()) + "else".len();
            let Some(brace_offset) = hit_body[else_offset..].find(|ch: char| !ch.is_whitespace())
                .map(|offset| else_offset + offset) else { continue; };
            if hit_body[brace_offset..].chars().next() != Some('{') { continue; }
            Some(crate::source::java::extract_balanced(hit_body, brace_offset, '{', '}').ok()?.0)
        } else {
            None
        };

        let true_damage_in_then = Regex::new(r"(?is)\bdealTrueDamage\s*\(")
            .ok()?.is_match(&then_body);
        let true_damage_in_else = else_body.as_ref().is_some_and(|body| {
            Regex::new(r"(?is)\bdealTrueDamage\s*\(")
                .is_ok_and(|pattern| pattern.is_match(body))
        });
        if !((true_damage_in_then && !negated) || (true_damage_in_else && negated)) {
            continue;
        }

        let last_use_tag = Regex::new(
            r#"(?is)(?:getLong|func_74763_f)\s*\(\s*"([^"]+)"\s*\)"#
        ).ok()?.captures(gate_body)
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().to_owned())?;
        let cooldown_divisor = Regex::new(
            r"(?is)\bgetCooldown\s*\(\s*\)\s*/\s*(\d+)"
        ).ok()?.captures(gate_body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0)?;
        let cooldown_body = methods.iter().find(|(name, _)| name == "getCooldown")
            .map(|(_, body)| body.as_str())?;
        let cooldown_millis = Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()?
            .captures(cooldown_body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())?;
        let window_millis = cooldown_millis.checked_div(cooldown_divisor)
            .filter(|value| (1..=300_000).contains(value))?;

        return Some(NativeCooldownTrueDamageBranch {
            last_use_tag,
            window_millis,
            multiplier,
        });
    }
    None
}

fn source_kill_reward_method(source: &str, hit_body: &str) -> Option<String> {
    if !hit_body.contains("wasTargetKilled") { return None; }
    let call = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
    ).ok()?;
    let methods = source_method_bodies(source);
    for capture in call.captures_iter(hit_body) {
        let method = capture.get(1)?.as_str();
        if method.to_ascii_lowercase().contains("kill")
            && methods.iter().any(|(name, _)| name == method)
        {
            return Some(method.to_owned());
        }
    }
    None
}

/// Discover source-driven percentage true-damage melee hooks and their follow-up
/// lifesteal / kill-reward behavior without depending on specific item identifiers.
pub fn discover_melee_true_damage_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeMeleeTrueDamageRule> {
    let mut rules = Vec::new();
    for item in items {
        if item.source_text.trim().is_empty() { continue; }
        let variant = crate::conversion::items::lore::filter_legacy_registry_variant(
            &item.source_text, &item.registry_name
        ).unwrap_or_else(|| item.source_text.clone());
        let source = crate::source::java::strip_java_comments(&variant);
        let methods = source_method_bodies(&source);
        for (_name, hit_body) in methods.iter().filter(|(name, _)| is_legacy_hit_hook(name)) {
            if !hit_body.contains("dealTrueDamage") { continue; }
            let Some((max_health_multiplier, damage_classes)) =
                source_true_damage_max_health_parameters(hit_body) else { continue; };
            let has_lifesteal = Regex::new(
                r"(?is)(?:heal|func_70691_i)\s*\("
            ).is_ok_and(|pattern| pattern.is_match(hit_body))
                && hit_body.contains("getDamageDealt")
                && hit_body.contains("didSuccessfulHit");
            let reward_method = source_kill_reward_method(&source, hit_body);
            let reward_body = reward_method.as_ref().and_then(|method| {
                methods.iter().find(|(name, _)| name == method).map(|(_, body)| body.as_str())
            }).unwrap_or("");
            let cleanse_negative_effects_on_kill = reward_body.contains("removeAllEffects")
                || reward_body.contains("func_70674_bp")
                || reward_body.contains("removePotionEffect");
            let reduce_negative_effect_amplifiers = reward_body.contains("negativeLostEffect")
                || reward_body.contains("isBadEffect")
                || reward_body.contains("level - 1")
                || reward_body.contains("level-1")
                || Regex::new(r"(?is)(?:getAmplifier|func_76441_d)\s*\(\s*\)\s*-\s*1")
                    .is_ok_and(|pattern| pattern.is_match(reward_body));
            let heal_to_full_on_kill = Regex::new(
                r"(?is)(?:heal|func_70691_i|setHealth|func_70606_j)\s*\([^;]*(?:getMaxHealth|func_110138_aP)\s*\("
            ).is_ok_and(|pattern| pattern.is_match(reward_body));
            if !has_lifesteal
                && (reward_method.is_none()
                    || (!cleanse_negative_effects_on_kill
                        && !reduce_negative_effect_amplifiers
                        && !heal_to_full_on_kill))
            { continue; }
            rules.push(NativeMeleeTrueDamageRule {
                registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                    .trim().to_ascii_lowercase(),
                max_health_multiplier,
                damage_classes,
                lifesteal_on_hit: has_lifesteal,
                cleanse_negative_effects_on_kill,
                reduce_negative_effect_amplifiers,
                heal_to_full_on_kill,
            });
            break;
        }
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_max_health_attack_has_lifesteal(body: &str) -> bool {
    let Some(capture) = Regex::new(
        r"(?is)\b(?:float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*\bdealMaxHealth\s*\([^;]*\)\s*\.\s*getDamageDealt\s*\(\s*\)"
    ).ok().and_then(|pattern| pattern.captures(body)) else { return false; };
    let Some(variable) = capture.get(1).map(|value| value.as_str()) else { return false; };
    Regex::new(&format!(
        r"(?is)(?:heal|func_70691_i)\s*\(\s*{}\s*\)",
        regex::escape(variable)
    )).is_ok_and(|pattern| pattern.is_match(body))
}

pub(crate) fn source_max_health_attack_uses_target_effect_count(body: &str) -> bool {
    let Ok(call) = Regex::new(r"(?is)\bdealMaxHealth\s*\(") else { return false; };
    let Ok(effect_count) = Regex::new(
        r"(?is)\b(?:int|Integer)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70651_bq|getActiveEffects|getActivePotionEffects)\s*\(\s*\)\s*\.\s*size\s*\(\s*\)"
    ) else { return false; };
    for matched in call.find_iter(body) {
        let Some(open) = matched.end().checked_sub(1) else { continue; };
        let Ok((arguments, _)) = crate::source::java::extract_balanced(body, open, '(', ')') else { continue; };
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        let Some(multiplier) = arguments.get(3).map(|value| value.trim()) else { continue; };
        let variable = Regex::new(
            r"(?is)^\s*\(?\s*(?:float|double|int)?\s*\)?\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\)?\s*$"
        ).ok().and_then(|pattern| pattern.captures(multiplier))
            .and_then(|capture| capture.get(1)).map(|value| value.as_str());
        if let Some(variable) = variable {
            if effect_count.captures_iter(body).any(|capture| {
                capture.get(1).is_some_and(|name| name.as_str() == variable)
            }) {
                return true;
            }
        }
    }
    false
}

fn source_stack_boolean_tag(source: &str, hit_body: &str) -> Option<String> {
    // Decompilers preserve the source parameter's name, which is not necessarily
    // "stack". Follow helpers that receive a stack under any identifier, then
    // verify that the helper actually reads a boolean tag.
    let called_method = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
    ).ok()?;
    let is_boolean_getter = Regex::new(
        r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?;
    let methods = source_method_bodies(source);
    for call in called_method.captures_iter(hit_body) {
        let Some(method_name) = call.get(1).map(|value| value.as_str()) else { continue; };
        for (name, body) in &methods {
            if name != method_name { continue; }
            if let Some(tag) = is_boolean_getter.captures(body).and_then(|value| value.get(1)) {
                return Some(tag.as_str().to_owned());
            }
        }
    }
    None
}

fn source_mode_toggle_tag(source: &str) -> Option<String> {
    let methods = source_method_bodies(source);
    let mode_update = methods.iter().find(|(name, _)| name == "modeUpdate")?;
    // The stack argument's local name varies between source and decompiler output.
    let calls_with_stack = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*(?:\s*,|\s*\))"
    ).ok()?;
    let setter_pattern = Regex::new(
        r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
    ).ok()?;
    let getter_pattern = Regex::new(
        r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?;

    let mut queue = calls_with_stack.captures_iter(&mode_update.1)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    let mut visited = BTreeSet::new();
    for _depth in 0..4 {
        let mut next = Vec::new();
        for method_name in queue {
            if !visited.insert(method_name.clone()) { continue; }
            let Some((_, body)) = methods.iter().find(|(name, _)| name == &method_name) else {
                continue;
            };
            if let Some(tag) = setter_pattern.captures(body).and_then(|capture| capture.get(1)) {
                let tag = tag.as_str();
                let has_reader = methods.iter().any(|(_, method_body)| {
                    getter_pattern.captures_iter(method_body)
                        .any(|capture| capture.get(1).is_some_and(|read| read.as_str() == tag))
                });
                if has_reader { return Some(tag.to_owned()); }
            }
            next.extend(calls_with_stack.captures_iter(body)
                .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        }
        queue = next;
        if queue.is_empty() { break; }
    }
    None
}

fn source_max_health_attack_health_conditions(
    body: &str,
) -> NativeMaxHealthAttackHealthConditions {
    let mut conditions = NativeMaxHealthAttackHealthConditions::default();
    let Ok(pattern) = Regex::new(
        r"(?is)\b(attacker|target)\s*\.\s*(?:func_110143_aJ|getHealth)\s*\(\s*\)\s*(>=|>|<=|<)\s*(?:(\d+(?:\.\d*)?|\.\d+)\s*[fFdD]?\s*\*\s*)?\(?\s*(attacker|target)\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(\d+(?:\.\d*)?|\.\d+)\s*[fFdD]?\s*\)?"
    ) else {
        return conditions;
    };
    for capture in pattern.captures_iter(body) {
        let (Some(subject), Some(operator), Some(max_health_subject), Some(divisor)) =
            (capture.get(1), capture.get(2), capture.get(4), capture.get(5))
        else {
            continue;
        };
        if subject.as_str() != max_health_subject.as_str() { continue; }
        let Ok(divisor) = divisor.as_str().parse::<f32>() else { continue; };
        let coefficient = capture.get(3)
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .unwrap_or(1.0);
        if !divisor.is_finite() || divisor <= 0.0
            || !coefficient.is_finite() || coefficient < 0.0 {
            continue;
        }
        let fraction = coefficient / divisor;
        if !fraction.is_finite() || fraction > 2.0 { continue; }
        let minimum = matches!(operator.as_str(), ">=" | ">");
        match (subject.as_str(), minimum) {
            ("attacker", true) => {
                conditions.attacker_health_min_fraction = Some(
                    conditions.attacker_health_min_fraction.unwrap_or(0.0).max(fraction)
                );
            }
            ("attacker", false) => {
                conditions.attacker_health_max_fraction = Some(
                    conditions.attacker_health_max_fraction.unwrap_or(2.0).min(fraction)
                );
            }
            ("target", true) => {
                conditions.target_health_min_fraction = Some(
                    conditions.target_health_min_fraction.unwrap_or(0.0).max(fraction)
                );
            }
            ("target", false) => {
                conditions.target_health_max_fraction = Some(
                    conditions.target_health_max_fraction.unwrap_or(2.0).min(fraction)
                );
            }
            _ => {}
        }
    }
    conditions
}

fn is_legacy_item_use_hook(name: &str) -> bool {
    matches!(
        name,
        "func_77659_a" | "onItemRightClick" | "use" | "useOn" | "interactLivingEntity"
    )
}

fn source_right_click_true_damage_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeRightClickTrueDamageRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let player_loop = Regex::new(
        r"(?is)\bfor\s*\(\s*(?:EntityPlayer|ServerPlayer|Player)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*:"
    ).ok()?;
    let damage_call = Regex::new(r"(?is)\bdealTrueDamage\s*\(").ok()?;
    let health_multiplier = Regex::new(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*\*\s*(\d+(?:\.\d+)?)\s*[fFdD]?"
    ).ok()?;
    let range_sqr = Regex::new(
        r"(?is)\b(?:lSqr|distanceSqr|distanceSquared)\s*>\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?"
    ).ok()?;
    let eye_position = Regex::new(r"(?is)(?:func_174824_e|getEyePosition)\s*\(").ok()?;
    let look_vector = Regex::new(r"(?is)(?:func_70040_Z|getLookAngle)\s*\(").ok()?;
    let ray_box = Regex::new(r"(?is)(?:func_186668_a|clip)\s*\(").ok()?;
    let cooldown_method = Regex::new(
        r"(?is)\b(?:protected|public)\s+(?:int|long)\s+getCooldown\s*\(\s*\)\s*\{"
    ).ok()?;

    for (method_name, body) in source_method_bodies(&source) {
        if !is_legacy_item_use_hook(&method_name)
            || !player_loop.is_match(&body)
            || !eye_position.is_match(&body)
            || !look_vector.is_match(&body)
            || !ray_box.is_match(&body) {
            continue;
        }
        let mut multiplier = None;
        for call in damage_call.find_iter(&body) {
            let open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            if arguments.len() < 3 { continue; }
            multiplier = health_multiplier.captures(arguments[2].trim())
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f32>().ok())
                .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0);
            if multiplier.is_some() { break; }
        }
        let multiplier = multiplier?;
        let maximum_distance_squared = range_sqr.captures(&body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0)?;
        let range = maximum_distance_squared.sqrt() as f32;
        if !range.is_finite() || range <= 0.0 || range > 4096.0 { continue; }
        let tolerance = Regex::new(
            r"(?is)(?:func_186668_a|clip)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*[A-Za-z_$][A-Za-z0-9_$]*\s*-\s*(\d+(?:\.\d+)?)"
        ).ok()?.captures(&body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)
            .unwrap_or(0.3);
        let cooldown_millis = cooldown_method.captures(&source).and_then(|capture| {
            let full = capture.get(0)?;
            let open = full.end().checked_sub(1)?;
            let (body, _) = crate::source::java::extract_balanced(&source, open, '{', '}').ok()?;
            Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()?
                .captures(&body)?.get(1)?.as_str().parse::<u32>().ok()
        }).unwrap_or(0);
        let cooldown_ticks = cooldown_millis.saturating_add(49) / 50;
        let packet_update = Regex::new(
            r"(?is)\bnew\s+[A-Za-z_$][A-Za-z0-9_$]*Update\s*\("
        ).ok();
        let track_players_while_held = source_method_bodies(&source).iter().any(|(name, body)| {
            name.eq_ignore_ascii_case("heldTick")
                && player_loop.is_match(body)
                && body.contains("sendToPlayer")
                && packet_update.as_ref().is_some_and(|regex| regex.is_match(body))
        });
        return Some(NativeRightClickTrueDamageRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            max_health_multiplier: multiplier,
            range,
            ray_tolerance: tolerance,
            cooldown_ticks,
            target_players_only: true,
            track_players_while_held,
            ghost_entity_class_name: None,
            ghost_entity_registry_name: None,
        });
    }
    None
}



/// Recover owner-registered minion callbacks and ISummon right-click handlers.
/// The runtime uses persistent owner UUIDs and life counters rather than depending
/// on the legacy CommonMinionHandler singleton or entity data-parameter IDs.
pub fn discover_owner_reactive_minions(
    entities: &[NativeHeldItemReductionInput],
    items: &[NativeHeldItemReductionInput],
) -> (Vec<NativeOwnerReactiveMinionRule>, Vec<NativeMinionSummonRule>, Vec<String>) {
    let owner_reactive = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIOwnerReactive\b"
    ).unwrap();
    let entity_minion = Regex::new(
        r"(?is)\bextends\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?EntityMinion\b"
    ).unwrap();
    let summon_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bISummon\b"
    ).unwrap();
    let maximum_lives_pattern = Regex::new(
        r"(?is)\bMAX_LIVES\s*=\s*(\d+)"
    ).unwrap();
    let initial_lives_pattern = Regex::new(
        r"(?is)(?:func_187214_a|define|set)\s*\(\s*LIVES\s*,\s*(\d+)\s*\)"
    ).unwrap();
    let remove_one_life = Regex::new(
        r"(?is)\bremoveLives\s*\(\s*1\s*\)"
    ).unwrap();
    let life_depleted = Regex::new(
        r"(?is)\bgetLives\s*\(\s*\)\s*<=\s*0"
    ).unwrap();
    let set_hit_missed = Regex::new(
        r"(?is)\b(?:setHitMissed|markMissed)\s*\(\s*\)"
    ).unwrap();
    let discard = Regex::new(
        r"(?is)(?:func_70106_y|setDead|discard)\s*\(\s*\)"
    ).unwrap();
    let new_entity = Regex::new(
        r"(?is)\bnew\s+(Entity[A-Za-z0-9_$]*)\s*\("
    ).unwrap();
    let spawn_entity = Regex::new(
        r"(?is)(?:func_72838_d|addFreshEntity|spawnEntity)\s*\("
    ).unwrap();
    let set_lives_pattern = Regex::new(
        r"(?is)\.setLives\s*\(\s*(\d+)\s*\)"
    ).unwrap();
    let add_lives_pattern = Regex::new(
        r"(?is)\.addLives\s*\(\s*(\d+)\s*\)"
    ).unwrap();
    let cooldown_pattern = Regex::new(
        r"(?is)\breturn\s+(\d+)\s*;"
    ).unwrap();
    let mode_tag_pattern = Regex::new(
        r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).unwrap();
    let spawn_count_pattern = Regex::new(
        r"(?is)for\s*\(\s*int\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)"
    ).unwrap();
    let pose_loop_pattern = Regex::new(
        r"(?is)\.setPose\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
    ).unwrap();
    let deal_max_health = Regex::new(r"(?is)\bdealMaxHealth\s*\(").unwrap();
    let attack_cooldown_pattern = Regex::new(
        r"(?is)\bATTACK_COOLDOWN\s*=\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)"
    ).unwrap();
    let attack_speed_pattern = Regex::new(
        r"(?is)\bVELOCITY\s*=\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)"
    ).unwrap();
    let genocide_radius_pattern = Regex::new(
        r"(?is)(?:func_186662_g|inflate|grow)\s*\(\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)"
    ).unwrap();

    let mut minion_rules = Vec::new();
    let mut warnings = Vec::new();
    for entity in entities {
        let source = crate::source::java::strip_java_comments(&entity.source_text);
        let is_owner_reactive = owner_reactive.is_match(&source);
        if !is_owner_reactive && !entity_minion.is_match(&source) { continue; }
        let methods = source_method_bodies(&source);
        let true_body = methods.iter().find(|(name, _)| name == "trueDamageEffect")
            .map(|(_, body)| body.as_str());
        let owner_reaction_supported = is_owner_reactive && true_body.is_some_and(|body| {
            set_hit_missed.is_match(body)
                && remove_one_life.is_match(body)
                && life_depleted.is_match(body)
                && discard.is_match(body)
        });
        let max_health_body = methods.iter().find(|(name, _)| name == "maxHealthDamageEffect")
            .map(|(_, body)| body.as_str());
        let max_health_reaction_supported = is_owner_reactive && max_health_body.is_some_and(|body| {
            set_hit_missed.is_match(body)
                && remove_one_life.is_match(body)
                && life_depleted.is_match(body)
                && discard.is_match(body)
        });
        if is_owner_reactive && true_body.is_some_and(|body| !body.trim().is_empty())
            && !owner_reaction_supported
        {
            warnings.push(format!(
                "{} implements IOwnerReactive, but its trueDamageEffect is not the generic life-consuming cancellation pattern.",
                entity.class_name
            ));
        }
        if is_owner_reactive && max_health_body.is_some_and(|body| !body.trim().is_empty())
            && !max_health_reaction_supported
        {
            warnings.push(format!(
                "{} implements IOwnerReactive, but its maxHealthDamageEffect is not the generic life-consuming cancellation pattern.",
                entity.class_name
            ));
        }
        let maximum_lives = maximum_lives_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0 && *value <= 128)
            .unwrap_or(1);
        let initial_lives = initial_lives_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .unwrap_or(1)
            .min(maximum_lives);
        let living_update = methods.iter().find(|(name, _)| name == "livingUpdate")
            .map(|(_, body)| body.as_str()).unwrap_or("");
        let position_update = methods.iter().find(|(name, _)| name == "updatePosition")
            .map(|(_, body)| body.as_str()).unwrap_or("");
        let follows_owner = living_update.contains("updatePosition")
            && position_update.contains("owner")
            && (position_update.contains("field_70165_t") || position_update.contains("posX") || position_update.contains("getX"))
            && (position_update.contains("field_70163_u") || position_update.contains("posY") || position_update.contains("getY"))
            && (position_update.contains("field_70161_v") || position_update.contains("posZ") || position_update.contains("getZ"));
        let mode_tag = methods.iter().find(|(name, _)| name == "getMode")
            .and_then(|(_, body)| mode_tag_pattern.captures(body))
            .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned());
        let attack_body = methods.iter()
            .find(|(name, _)| matches!(name.as_str(), "func_82167_n" | "applyEntityCollision" | "onCollision"))
            .map(|(_, body)| body.as_str()).unwrap_or(&source);
        let mut attack_divisor = 0;
        let mut attack_damage_classes = Vec::new();
        for call in deal_max_health.find_iter(attack_body) {
            let Some(open) = call.end().checked_sub(1) else { continue; };
            let Ok((arguments, _)) = crate::source::java::extract_balanced(attack_body, open, '(', ')') else { continue; };
            let args = crate::source::java::split_top_level(&arguments, ',');
            if let Some(divisor) = args.get(2).and_then(|value| value.trim().parse::<u32>().ok()).filter(|value| *value > 0) {
                attack_divisor = divisor;
                if let Some(classes) = args.iter().find(|value| value.contains("Arrays.asList") || value.contains("List.of")) {
                    if let Ok(regex) = Regex::new(r#""([^"]+)""#) {
                        attack_damage_classes.extend(regex.captures_iter(classes)
                            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
                    }
                }
                break;
            }
        }
        let attack_cooldown_millis = attack_cooldown_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0)
            .map(|value| value.round() as u64).unwrap_or(0);
        let attack_speed = attack_speed_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0).unwrap_or(0.0);
        let genocide_radius = genocide_radius_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0).unwrap_or(0.0);
        minion_rules.push(NativeOwnerReactiveMinionRule {
            registry_name: entity.registry_name.rsplit(':').next().unwrap_or(&entity.registry_name)
                .trim().to_ascii_lowercase(),
            entity_class: entity.class_name.rsplit(['.', '/', '$']).next()
                .unwrap_or(&entity.class_name).to_owned(),
            owner_reactive: owner_reaction_supported,
            max_health_reactive: max_health_reaction_supported,
            maximum_lives,
            initial_lives,
            follows_owner,
            mode_tag,
            standby_mode: 0,
            reactive_mode: 1,
            target_mode: 2,
            genocide_mode: 3,
            pose_count: 0,
            attack_divisor,
            attack_cooldown_millis,
            attack_speed,
            genocide_radius,
            attack_damage_classes,
        });
    }
    minion_rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    minion_rules.dedup_by(|left, right| left.registry_name == right.registry_name);

    let mut summon_rules = Vec::new();
    for item in items {
        let source = crate::source::java::strip_java_comments(
            &crate::conversion::items::lore::filter_legacy_registry_variant(&item.source_text, &item.registry_name)
                .unwrap_or_else(|| item.source_text.clone())
        );
        if !summon_interface.is_match(&source) { continue; }
        let methods = source_method_bodies(&source);
        let use_body = methods.iter()
            .find(|(name, _)| matches!(name.as_str(), "func_77659_a" | "onItemRightClick" | "use" | "useItem"))
            .map(|(_, body)| body.as_str());
        let has_right_click_method = Regex::new(
            r"(?is)\b(?:func_77659_a|onItemRightClick|use|useItem)\s*\("
        ).unwrap().is_match(&source);
        if !has_right_click_method {
            warnings.push(format!(
                "{} implements ISummon but has no recoverable right-click summon method.",
                item.class_name
            ));
            continue;
        }
        let body = use_body.unwrap_or(&source);
        if !body.contains("setOwner") || !spawn_entity.is_match(body) {
            continue;
        }
        let Some(entity_class) = new_entity.captures(body)
            .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned())
        else { continue; };
        let Some(minion_index) = minion_rules.iter().position(|rule| rule.entity_class == entity_class) else {
            continue;
        };
        let spawn_count = spawn_count_pattern.captures(body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .unwrap_or(1).clamp(1, 64);
        let sets_pose = pose_loop_pattern.is_match(body);
        let tracks_item_stack = body.contains("setTrackedItemStack");
        let sets_hand = body.contains("setHand");
        let sets_last_slot = body.contains("setLastSlot");
        let initial_lives = set_lives_pattern.captures(body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .unwrap_or(minion_rules[minion_index].initial_lives)
            .min(minion_rules[minion_index].maximum_lives);
        let added_lives = add_lives_pattern.captures(body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .unwrap_or(0)
            .min(minion_rules[minion_index].maximum_lives);
        let cooldown_millis = methods.iter().find(|(name, _)| name == "getCooldown")
            .and_then(|(_, method)| cooldown_pattern.captures(method))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u64>().ok())
            .unwrap_or(5_000);
        let enum_body = Regex::new(r"(?is)\benum\s+[A-Za-z_$][A-Za-z0-9_$]*Mode\s*\{([^}]*)\}")
            .ok().and_then(|pattern| pattern.captures(&source))
            .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned());
        if let Some(enum_body) = enum_body {
            let constants = enum_body.split([';', ',']).filter_map(|part| {
                Regex::new(r"\b([A-Z][A-Z0-9_]*)\b").ok()?
                    .captures(part).and_then(|capture| capture.get(1))
                    .map(|value| value.as_str().to_owned())
            }).collect::<Vec<_>>();
            let ordinal = |name: &str| constants.iter().position(|value| value == name).map(|value| value as i32);
            if let Some(mode) = minion_rules[minion_index].mode_tag.as_ref() {
                let _ = mode;
            }
            if !constants.is_empty() {
                minion_rules[minion_index].standby_mode = ordinal("STANDBY").unwrap_or(0);
                minion_rules[minion_index].reactive_mode = ordinal("REACTIVE").unwrap_or(1);
                minion_rules[minion_index].target_mode = ordinal("TARGET").unwrap_or(2);
                minion_rules[minion_index].genocide_mode = ordinal("GENOCIDE").unwrap_or(3);
            }
        }
        minion_rules[minion_index].pose_count = minion_rules[minion_index].pose_count.max(spawn_count);
        summon_rules.push(NativeMinionSummonRule {
            item_registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            entity_registry_name: minion_rules[minion_index].registry_name.clone(),
            maximum_lives: minion_rules[minion_index].maximum_lives,
            initial_lives,
            added_lives,
            cooldown_millis,
            despawn_previous: body.contains("despawnPrevious"),
            spawn_count,
            sets_pose,
            tracks_item_stack,
            sets_hand,
            sets_last_slot,
        });
    }
    summon_rules.sort_by(|left, right| left.item_registry_name.cmp(&right.item_registry_name));
    summon_rules.dedup_by(|left, right| left.item_registry_name == right.item_registry_name);
    for rule in &minion_rules {
        if rule.owner_reactive && !summon_rules.iter().any(|summon| summon.entity_registry_name == rule.registry_name) {
            warnings.push(format!(
                "Owner-reactive minion '{}' was recovered, but no registered ISummon item creates it; owner UUID binding remains unavailable.",
                rule.registry_name
            ));
        }
    }
    warnings.sort();
    warnings.dedup();
    (minion_rules, summon_rules, warnings)
}


fn compiled_class_path_for_name<'a>(
    class_name: &str,
    class_files: &'a BTreeMap<String, PathBuf>,
) -> Option<&'a PathBuf> {
    let simple = simple_java_class_name(class_name);
    class_files.get(simple).or_else(|| {
        class_files.iter().find(|(name, path)| {
            simple_java_class_name(name) == simple
                || path.file_stem().and_then(|stem| stem.to_str()) == Some(simple)
        }).map(|(_, path)| path)
    })
}

fn compiled_class_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<ClassFile> {
    let mut hierarchy = Vec::new();
    let mut pending = class_name.to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..32 {
        let simple = simple_java_class_name(&pending).to_owned();
        if simple.is_empty() || !visited.insert(simple.clone()) { break; }
        let Some(path) = compiled_class_path_for_name(&simple, class_files) else { break; };
        let Ok(bytes) = fs::read(path) else { break; };
        let Ok(class) = ClassFile::parse(&bytes) else { break; };
        let Some(parent) = class.super_name().map(str::to_owned) else {
            hierarchy.push(class);
            break;
        };
        hierarchy.push(class);
        if simple_java_class_name(&parent) == "Object" { break; }
        pending = parent;
    }
    hierarchy
}

fn compiled_hierarchy_implements(
    hierarchy: &[ClassFile],
    interface_name: &str,
) -> bool {
    hierarchy.iter().any(|class| class.interfaces_contain(interface_name))
}

fn compiled_method_named<'a>(
    hierarchy: &'a [ClassFile],
    names: &[&str],
) -> Option<(&'a ClassFile, &'a crate::bytecode::MemberInfo)> {
    hierarchy.iter().find_map(|class| {
        class.methods.iter().find(|method| names.contains(&method.name.as_str()))
            .map(|method| (class, method))
    })
}

fn compiled_method_has_call(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    call_names: &[&str],
) -> bool {
    compiled_method_member_calls(class, method).iter()
        .any(|(_, name, _)| call_names.contains(&name.as_str()))
}

fn compiled_method_integer_argument(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    call_name: &str,
) -> Option<i32> {
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
            || instruction.operands.len() < 2 { continue; }
        let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        if class.member_reference(reference).is_none_or(|(_, name, _)| name != call_name) {
            continue;
        }
        if let Some(value) = instructions[..index].iter().rev().take(5)
            .find_map(|candidate| compiled_attack_integer(class, candidate)) {
            return Some(value);
        }
    }
    None
}

fn compiled_method_integer_return(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<i32> {
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    for (index, instruction) in instructions.iter().enumerate().rev() {
        if instruction.opcode != 0xac { continue; } // IRETURN
        if let Some(value) = instructions[..index].iter().rev().take(8)
            .find_map(|candidate| compiled_attack_integer(class, candidate)) {
            return Some(value);
        }
    }
    None
}

fn compiled_constant_integer_field(class: &ClassFile, field_name: &str) -> Option<i32> {
    let field = class.fields.iter().find(|field| field.name == field_name)?;
    let attribute = field.attributes.iter().find(|attribute| attribute.name == "ConstantValue")?;
    if attribute.info.len() != 2 { return None; }
    let index = u16::from_be_bytes([attribute.info[0], attribute.info[1]]);
    match class.constant(index)? {
        ConstantValue::Integer(value) => Some(value),
        _ => None,
    }
}

fn compiled_owner_callback_supported(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> bool {
    let calls = compiled_method_member_calls(class, method);
    let has_cancel = calls.iter().any(|(_, name, _)| {
        matches!(name.as_str(), "setHitMissed" | "markMissed")
    });
    let has_remove_one_life = compiled_method_integer_argument(class, method, "removeLives") == Some(1);
    let has_life_check = calls.iter().any(|(_, name, _)| name == "getLives");
    let removes_at_zero = calls.iter().any(|(_, name, _)| {
        matches!(name.as_str(), "setDead" | "discard" | "func_70106_y")
    });
    has_cancel && has_remove_one_life && has_life_check && removes_at_zero
}

fn compiled_method_field_names(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> BTreeSet<String> {
    let Some(code) = method.code.as_ref() else { return BTreeSet::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return BTreeSet::new(); };
    instructions.iter().filter_map(|instruction| {
        if !matches!(instruction.opcode, 0xb2 | 0xb3 | 0xb4 | 0xb5)
            || instruction.operands.len() < 2 { return None; }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.member_reference(index).map(|(_, name, _)| name)
    }).collect()
}

/// Extend owner-linked minion recovery to compiled classes. Source remains the
/// preferred path; bytecode fills only the registrations/callbacks which source
/// scanning cannot see in a compiled-only jar.
pub fn discover_owner_reactive_minions_with_classes(
    roots: &[PathBuf],
    entities: &[NativeHeldItemReductionInput],
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> (Vec<NativeOwnerReactiveMinionRule>, Vec<NativeMinionSummonRule>, Vec<String>) {
    let (mut minion_rules, mut summon_rules, mut warnings) =
        discover_owner_reactive_minions(entities, items);

    for entity in entities {
        let hierarchy = compiled_class_hierarchy(&entity.class_name, class_files);
        if hierarchy.is_empty() { continue; }
        let compiled_minion = hierarchy.iter().any(|class| {
            class.super_name().is_some_and(|parent| simple_java_class_name(parent) == "EntityMinion")
                || class.this_name().is_some_and(|name| simple_java_class_name(name) == "EntityMinion")
        }) || class_is_derived_from(&entity.class_name, "EntityMinion", roots, class_files);
        let compiled_owner_reactive = compiled_hierarchy_implements(&hierarchy, "IOwnerReactive");
        if !compiled_minion && !compiled_owner_reactive { continue; }

        let true_callback = compiled_method_named(
            &hierarchy, &["trueDamageEffect"]
        );
        let max_health_callback = compiled_method_named(
            &hierarchy, &["maxHealthDamageEffect"]
        );
        let owner_reactive = true_callback.is_some_and(|(class, method)| {
            compiled_owner_callback_supported(class, method)
        });
        let max_health_reactive = max_health_callback.is_some_and(|(class, method)| {
            compiled_owner_callback_supported(class, method)
        });

        if compiled_owner_reactive {
            let prefix = format!("{} implements IOwnerReactive", entity.class_name);
            warnings.retain(|warning| !warning.starts_with(&prefix));
            for (name, callback, supported) in [
                ("trueDamageEffect", true_callback, owner_reactive),
                ("maxHealthDamageEffect", max_health_callback, max_health_reactive),
            ] {
                if callback.is_some() && !supported {
                    warnings.push(format!(
                        "{} implements IOwnerReactive, but its compiled {} callback is not the generic life-consuming cancellation pattern.",
                        entity.class_name, name
                    ));
                }
            }
        }

        let maximum_lives = hierarchy.iter().find_map(|class| {
            compiled_constant_integer_field(class, "MAX_LIVES")
                .or_else(|| compiled_constant_integer_field(class, "NUMBER_OF_LIVES"))
        }).or_else(|| {
            compiled_method_named(&hierarchy, &["numberOfLives", "getMaxLives", "getMaximumLives"])
                .and_then(|(class, method)| compiled_method_integer_return(class, method))
        }).filter(|value| (1..=128).contains(value))
            .map(|value| value as u32).unwrap_or(1);
        let initial_lives = compiled_method_named(
            &hierarchy, &["entityInit", "func_70088_a", "defineSynchedData"]
        ).and_then(|(class, method)| {
            compiled_method_integer_argument(class, method, "set")
                .or_else(|| compiled_method_integer_argument(class, method, "define"))
        }).filter(|value| (0..=128).contains(value))
            .map(|value| value as u32).unwrap_or(1).min(maximum_lives);

        let follows_owner = compiled_method_named(&hierarchy, &["livingUpdate", "tick"])
            .is_some_and(|(class, method)| compiled_method_has_call(class, method, &["updatePosition"]))
            && compiled_method_named(&hierarchy, &["updatePosition"])
                .is_some_and(|(class, method)| {
                    let fields = compiled_method_field_names(class, method);
                    let calls = compiled_method_member_calls(class, method);
                    let has_owner = fields.iter().any(|field| field.to_ascii_lowercase().contains("owner"));
                    let has_x = fields.iter().any(|field| matches!(field.as_str(), "posX" | "field_70165_t"))
                        || calls.iter().any(|(_, name, _)| matches!(name.as_str(), "getX" | "func_70026_G"));
                    let has_y = fields.iter().any(|field| matches!(field.as_str(), "posY" | "field_70163_u"))
                        || calls.iter().any(|(_, name, _)| name == "getY");
                    let has_z = fields.iter().any(|field| matches!(field.as_str(), "posZ" | "field_70161_v"))
                        || calls.iter().any(|(_, name, _)| name == "getZ");
                    has_owner && has_x && has_y && has_z
                });

        let mode_tag = compiled_method_named(&hierarchy, &["getMode"])
            .and_then(|(class, method)| compiled_method_strings(class, method).into_iter()
                .find(|value| value.to_ascii_lowercase().contains("mode")));

        let simple_class = simple_java_class_name(&entity.class_name).to_owned();
        let registry_name = entity.registry_name.rsplit(':').next().unwrap_or(&entity.registry_name)
            .trim().to_ascii_lowercase();
        if let Some(existing) = minion_rules.iter_mut().find(|rule| rule.registry_name == registry_name) {
            existing.owner_reactive |= owner_reactive;
            existing.max_health_reactive |= max_health_reactive;
            if existing.maximum_lives <= 1 && maximum_lives > 1 { existing.maximum_lives = maximum_lives; }
            if existing.initial_lives <= 1 && initial_lives > 1 { existing.initial_lives = initial_lives; }
            existing.follows_owner |= follows_owner;
            if existing.mode_tag.is_none() { existing.mode_tag = mode_tag; }
        } else {
            minion_rules.push(NativeOwnerReactiveMinionRule {
                registry_name,
                entity_class: simple_class,
                owner_reactive,
                max_health_reactive,
                maximum_lives,
                initial_lives,
                follows_owner,
                mode_tag,
                standby_mode: 0,
                reactive_mode: 1,
                target_mode: 2,
                genocide_mode: 3,
                pose_count: 0,
                attack_divisor: 0,
                attack_cooldown_millis: 0,
                attack_speed: 0.0,
                genocide_radius: 0.0,
                attack_damage_classes: Vec::new(),
            });
        }
    }

    for item in items {
        let item_registry_name = item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase();
        if summon_rules.iter().any(|rule| rule.item_registry_name == item_registry_name) { continue; }
        let hierarchy = compiled_class_hierarchy(&item.class_name, class_files);
        if !compiled_hierarchy_implements(&hierarchy, "ISummon") { continue; }
        let Some((use_class, use_method)) = compiled_method_named(
            &hierarchy, &["func_77659_a", "onItemRightClick", "use", "useItem"]
        ) else {
            warnings.push(format!(
                "{} implements compiled ISummon but has no recoverable right-click method.",
                item.class_name
            ));
            continue;
        };
        let calls = compiled_method_member_calls(use_class, use_method);
        let has_owner = calls.iter().any(|(_, name, _)| {
            matches!(name.as_str(), "setOwner" | "setOwnerId")
        });
        let has_spawn = calls.iter().any(|(_, name, _)| {
            matches!(name.as_str(), "spawnEntity" | "func_72838_d" | "addFreshEntity")
        });
        if !has_owner || !has_spawn { continue; }

        let Some(code) = use_method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        let spawned_class = instructions.iter().find_map(|instruction| {
            if instruction.opcode != 0xbb || instruction.operands.len() < 2 { return None; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            use_class.class_name(index).map(simple_java_class_name).map(str::to_owned)
        });
        let Some(spawned_class) = spawned_class else { continue; };
        let Some(minion_index) = minion_rules.iter().position(|rule| rule.entity_class == spawned_class) else {
            continue;
        };

        let initial_lives = compiled_method_integer_argument(use_class, use_method, "setLives")
            .map(|value| value.max(0) as u32)
            .unwrap_or(minion_rules[minion_index].initial_lives)
            .min(minion_rules[minion_index].maximum_lives);
        let added_lives = compiled_method_integer_argument(use_class, use_method, "addLives")
            .map(|value| value.max(0) as u32)
            .unwrap_or(0)
            .min(minion_rules[minion_index].maximum_lives);
        let cooldown_millis = compiled_method_named(&hierarchy, &["getCooldown"])
            .and_then(|(class, method)| compiled_method_integer_return(class, method))
            .filter(|value| *value > 0)
            .map(|value| value as u64)
            .unwrap_or(5_000);
        let spawn_count = 1;
        minion_rules[minion_index].pose_count = minion_rules[minion_index].pose_count.max(spawn_count);
        summon_rules.push(NativeMinionSummonRule {
            item_registry_name,
            entity_registry_name: minion_rules[minion_index].registry_name.clone(),
            maximum_lives: minion_rules[minion_index].maximum_lives,
            initial_lives,
            added_lives,
            cooldown_millis,
            despawn_previous: calls.iter().any(|(_, name, _)| name == "despawnPrevious"),
            spawn_count,
            sets_pose: calls.iter().any(|(_, name, _)| name == "setPose"),
            tracks_item_stack: calls.iter().any(|(_, name, _)| name == "setTrackedItemStack"),
            sets_hand: calls.iter().any(|(_, name, _)| name == "setHand"),
            sets_last_slot: calls.iter().any(|(_, name, _)| name == "setLastSlot"),
        });
    }

    minion_rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    minion_rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    summon_rules.sort_by(|left, right| left.item_registry_name.cmp(&right.item_registry_name));
    summon_rules.dedup_by(|left, right| left.item_registry_name == right.item_registry_name);
    for rule in &minion_rules {
        if rule.owner_reactive && !summon_rules.iter().any(|summon| summon.entity_registry_name == rule.registry_name) {
            warnings.push(format!(
                "Owner-reactive minion '{}' was recovered, but no registered ISummon item creates it; owner UUID binding remains unavailable.",
                rule.registry_name
            ));
        }
    }
    warnings.sort();
    warnings.dedup();
    (minion_rules, summon_rules, warnings)
}

/// Recover multiple-life relay and mount routing contracts from registered entities.
pub fn discover_damage_redirect_rules(
    entities: &[NativeHeldItemReductionInput],
) -> (Vec<NativeDamageRedirectRule>, Vec<String>) {
    let mount_parent = Regex::new(
        r"(?is)\bextends\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?EntityMultipleLivesMount\b"
    ).unwrap();
    let relay_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIRelay\b"
    ).unwrap();
    let relay_parent = Regex::new(
        r"(?is)\bextends\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?EntityMultipleLivesRelay\s*<\s*([A-Za-z_$][A-Za-z0-9_$.]*)"
    ).unwrap();
    let relay_return = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$.]*)\s+getRelay\s*\(\s*\)"
    ).unwrap();
    let remove_one_life = Regex::new(r"(?is)\bremoveLives\s*\(\s*1\s*\)").unwrap();
    let life_depleted = Regex::new(r"(?is)\bgetLives\s*\(\s*\)\s*<=\s*0").unwrap();
    let discard = Regex::new(r"(?is)(?:func_70106_y|setDead|discard)\s*\(\s*\)").unwrap();
    let hit_missed = Regex::new(r"(?is)\b(?:setHitMissed|markMissed)\s*\(\s*\)").unwrap();
    let mut rules = Vec::new();
    let mut warnings = Vec::new();
    for entity in entities {
        let source = crate::source::java::strip_java_comments(&entity.source_text);
        if source.trim().is_empty() { continue; }
        let is_mount = mount_parent.is_match(&source);
        let is_relay = relay_interface.is_match(&source) || relay_parent.is_match(&source);
        if !is_mount && !is_relay { continue; }
        let methods = source_method_bodies(&source);
        let relay_target_class = relay_parent.captures(&source)
            .and_then(|capture| capture.get(1))
            .or_else(|| methods.iter().find(|(name, _)| name == "getRelay")
                .and_then(|_| relay_return.captures(&source).and_then(|capture| capture.get(1))))
            .map(|value| value.as_str().rsplit(['.', '/', '$']).next().unwrap_or(value.as_str()).to_owned());
        let driver_body = methods.iter().find(|(name, _)| name == "onDriverDamaged")
            .map(|(_, body)| body.as_str()).unwrap_or("");
        let driver_cancels_hit = hit_missed.is_match(driver_body);
        let driver_consumes_life = remove_one_life.is_match(driver_body)
            && life_depleted.is_match(driver_body) && discard.is_match(driver_body);
        let driver_maximum_lives = Regex::new(r"(?is)\bMAX_LIVES\s*=\s*(\d+)")
            .ok().and_then(|pattern| pattern.captures(&source))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .or_else(|| Regex::new(r"(?is)\bnumberOfLives\s*\([^)]*\)\s*\{[^}]*\breturn\s+(\d+)\s*;")
                .ok().and_then(|pattern| pattern.captures(&source))
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<u32>().ok()))
            .filter(|value| *value > 0 && *value <= 128).unwrap_or(1);
        if is_relay && relay_target_class.is_none() {
            warnings.push(format!(
                "{} implements IRelay but its relay target class could not be recovered.",
                entity.class_name
            ));
        }
        if is_mount && !driver_body.trim().is_empty() && !driver_cancels_hit && !driver_consumes_life {
            warnings.push(format!(
                "{} overrides onDriverDamaged with behavior outside the currently recovered hit-cancel/life-consumption patterns.",
                entity.class_name
            ));
        }
        let relay_target_registry_name = relay_target_class.as_deref().and_then(|target_class| {
            entities.iter().find(|candidate| {
                candidate.class_name.rsplit(['.', '/', '$']).next().unwrap_or(&candidate.class_name)
                    == target_class
            }).map(|candidate| candidate.registry_name.rsplit(':').next()
                .unwrap_or(&candidate.registry_name).trim().to_ascii_lowercase())
        });
        rules.push(NativeDamageRedirectRule {
            registry_name: entity.registry_name.rsplit(':').next().unwrap_or(&entity.registry_name)
                .trim().to_ascii_lowercase(),
            entity_class: entity.class_name.rsplit(['.', '/', '$']).next()
                .unwrap_or(&entity.class_name).to_owned(),
            is_mount,
            is_relay,
            relay_target_class,
            relay_target_registry_name,
            driver_cancels_hit,
            driver_consumes_life,
            driver_maximum_lives,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    warnings.sort();
    warnings.dedup();
    (rules, warnings)
}

/// Recover IHotbarHit callbacks that retarget a player's owned summon minions
/// from the entity that just damaged them. Projectile shooter resolution is
/// preserved, as in the legacy EntityThrowable / EntityArrow callback.
pub fn discover_hotbar_minion_target_reactions(
    items: &[NativeHeldItemReductionInput],
    minions: &[NativeOwnerReactiveMinionRule],
) -> (Vec<NativeHotbarMinionTargetRule>, Vec<String>) {
    let hotbar_interface = Regex::new(r"(?is)\bimplements\b[^;{]*\bIHotbarHit\b").unwrap();
    let target_entity = Regex::new(r"(?is)\binstanceof\s+(Entity[A-Za-z0-9_$]*)").unwrap();
    let mode_tag = Regex::new(r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#).unwrap();
    let enum_decl = Regex::new(r"(?is)\benum\s+[A-Za-z_$][A-Za-z0-9_$]*Mode\s*\{([^}]*)\}").unwrap();
    let mut rules = Vec::new();
    let mut warnings = Vec::new();
    for item in items {
        let source = crate::source::java::strip_java_comments(
            &crate::conversion::items::lore::filter_legacy_registry_variant(&item.source_text, &item.registry_name)
                .unwrap_or_else(|| item.source_text.clone())
        );
        if !hotbar_interface.is_match(&source) { continue; }
        let callback = source_method_bodies(&source).into_iter()
            .find(|(name, _)| name == "hitReaction");
        let has_hit_reaction = Regex::new(r"(?is)\bhitReaction\s*\(")
            .unwrap().is_match(&source);
        if !has_hit_reaction {
            warnings.push(format!("{} implements IHotbarHit but its hitReaction callback could not be located.", item.class_name));
            continue;
        }
        let body = callback.as_ref().map(|(_, body)| body.as_str()).unwrap_or(&source);
        if !body.contains("getCurrentMinion") || !body.contains("setTarget") {
            warnings.push(format!("{} implements IHotbarHit but its callback is not a recovered minion target-selection hook.", item.class_name));
            continue;
        }
        let minion = target_entity.captures_iter(&body).filter_map(|capture| {
            let class_name = capture.get(1)?.as_str();
            minions.iter().find(|minion| minion.entity_class == class_name)
        }).next();
        let Some(minion) = minion else {
            warnings.push(format!("{} IHotbarHit target type does not match a recovered registered minion.", item.class_name));
            continue;
        };
        let item_methods = source_method_bodies(&source);
        let mode_getter = item_methods.iter().find(|(name, _)| name == "getMode")
            .map(|(_, getter)| getter.as_str()).unwrap_or(&source);
        let Some(tag) = mode_tag.captures(mode_getter).or_else(|| mode_tag.captures(&source))
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().to_owned()) else {
            warnings.push(format!("{} IHotbarHit mode check has no readable mode NBT tag.", item.class_name));
            continue;
        };
        let enum_constants = enum_decl.captures(&source)
            .and_then(|capture| capture.get(1)).map(|capture| capture.as_str().split([';', ','])
                .filter_map(|part| Regex::new(r"\b([A-Z][A-Z0-9_]*)\b").ok()?
                    .captures(part).and_then(|capture| capture.get(1))
                    .map(|capture| capture.as_str().to_owned()))
                .collect::<Vec<_>>()).unwrap_or_default();
        let reactive_mode = enum_constants.iter().position(|constant| constant == "REACTIVE")
            .map(|value| value as i32).unwrap_or(1);
        let throwable_owner = (
            (body.contains("EntityThrowable") || source.contains("EntityThrowable"))
                && (body.contains("func_85052_h") || body.contains("getThrower")
                    || source.contains("func_85052_h") || source.contains("getThrower"))
        );
        let arrow_owner = (
            (body.contains("EntityArrow") || source.contains("EntityArrow"))
                && (body.contains("field_70250_c") || body.contains("shootingEntity")
                    || source.contains("field_70250_c") || source.contains("shootingEntity"))
        );
        let fireball_owner = (
            ["EntityFireball", "EntityLargeFireball", "EntitySmallFireball", "EntityWitherSkull"]
                .iter().any(|kind| body.contains(kind) || source.contains(kind))
                && ["shootingEntity", "field_70235_a", "field_70234_an", "getShooter", "getOwner"]
                    .iter().any(|marker| body.contains(marker) || source.contains(marker))
        );
        let modern_projectile_owner = (
            (body.contains("Projectile") || source.contains("Projectile"))
                && (body.contains("getOwner") || source.contains("getOwner"))
        );
        let unwrap_projectile_owner =
            throwable_owner || arrow_owner || fireball_owner || modern_projectile_owner;
        if !unwrap_projectile_owner {
            warnings.push(format!("{} IHotbarHit does not expose a recognized projectile-shooter unwrap path.", item.class_name));
            continue;
        }
        rules.push(NativeHotbarMinionTargetRule {
            item_registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            minion_registry_name: minion.registry_name.clone(),
            mode_tag: tag,
            reactive_mode,
            unwrap_projectile_owner,
        });
    }
    rules.sort_by(|left, right| left.item_registry_name.cmp(&right.item_registry_name));
    rules.dedup_by(|left, right| left.item_registry_name == right.item_registry_name);
    warnings.sort();
    warnings.dedup();
    (rules, warnings)
}

/// Recover source-backed IHitReactive handlers whose effects can be represented
/// generically by the NeoForge runtime. Unsupported callback bodies are surfaced
/// as warnings instead of being silently treated as complete.
pub fn discover_max_attack_item_hit_reactions(
    items: &[NativeHeldItemReductionInput],
) -> (
    Vec<NativeProjectileWardHitReactionRule>,
    Vec<NativeCooldownAccelerationHitReactionRule>,
    Vec<String>,
) {
    let implements_hit_reactive = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIHitReactive\b"
    ).unwrap();
    let implements_hotbar_hit = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIHotbarHit\b"
    ).unwrap();
    let implements_cooldown = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bICooldown\b"
    ).unwrap();
    let class_parent = Regex::new(
        r"(?is)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*\s+extends\s+([A-Za-z_$][A-Za-z0-9_$.]*)"
    ).unwrap();
    let projectile_bounds = Regex::new(
        r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*\)"
    ).unwrap();
    let mode_tag_pattern = Regex::new(
        r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).unwrap();
    let mode_value_pattern = Regex::new(
        r"(?is)\bgetMode\s*\(\s*stack\s*\)\s*==\s*(-?\d+)"
    ).unwrap();
    let paired_class_pattern = Regex::new(
        r"(?is)\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).unwrap();
    let cooldown_factor_pattern = Regex::new(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*[^;]*\boriginalCD\s*\*\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)"
    ).unwrap();
    let cooldown_duration_pattern = Regex::new(
        r"(?is)\breturn\s+(\d+)\s*;"
    ).unwrap();
    let mut projectile_rules = Vec::new();
    let mut cooldown_rules = Vec::new();
    let mut warnings = Vec::new();

    // Build an input-independent ICooldown class closure from interface and base
    // class contracts. This also finds registered subclasses of ItemCooldown.
    let mut cooldown_classes = BTreeSet::from(["ItemCooldown".to_owned()]);
    for item in items {
        let source = crate::source::java::strip_java_comments(&item.source_text);
        if implements_cooldown.is_match(&source) {
            cooldown_classes.insert(item.class_name.rsplit(['.', '/', '$']).next()
                .unwrap_or(&item.class_name).to_owned());
        }
    }
    loop {
        let before = cooldown_classes.len();
        for item in items {
            let source = crate::source::java::strip_java_comments(&item.source_text);
            if let Some(parent) = class_parent.captures(&source).and_then(|capture| capture.get(1)) {
                let parent = parent.as_str().rsplit(['.', '/', '$']).next().unwrap_or(parent.as_str());
                if cooldown_classes.contains(parent) {
                    cooldown_classes.insert(item.class_name.rsplit(['.', '/', '$']).next()
                        .unwrap_or(&item.class_name).to_owned());
                }
            }
        }
        if cooldown_classes.len() == before { break; }
    }

    let mut cooldown_item_rules = Vec::new();
    for item in items {
        let class_name = item.class_name.rsplit(['.', '/', '$']).next().unwrap_or(&item.class_name);
        if !cooldown_classes.contains(class_name) { continue; }
        let source = crate::source::java::strip_java_comments(&item.source_text);
        let methods = source_method_bodies(&source);
        let complex = methods.iter().find(|(name, _)| name == "hasSimpleCooldown")
            .is_some_and(|(_, body)| Regex::new(r"(?is)\breturn\s+false\s*;")
                .unwrap().is_match(body));
        let duration = if complex {
            Some(0)
        } else {
            methods.iter().find(|(name, _)| name == "getCooldown")
                .and_then(|(_, body)| cooldown_duration_pattern.captures(body))
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<u64>().ok())
                .or(Some(5_000))
        };
        if let Some(cooldown_millis) = duration {
            cooldown_item_rules.push(NativeCooldownItemRule {
                registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                    .trim().to_ascii_lowercase(),
                cooldown_millis,
                complex_cooldown: complex,
            });
        }
    }
    cooldown_item_rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    cooldown_item_rules.dedup_by(|left, right| left.registry_name == right.registry_name);

    for item in items {
        let filtered = crate::conversion::items::lore::filter_legacy_registry_variant(
            &item.source_text, &item.registry_name
        ).unwrap_or_else(|| item.source_text.clone());
        let source = crate::source::java::strip_java_comments(&filtered);
        if source.trim().is_empty() { continue; }
        let methods = source_method_bodies(&source);
        let is_hit_reactive = implements_hit_reactive.is_match(&source);
        let is_hotbar_hit = implements_hotbar_hit.is_match(&source);
        if !is_hit_reactive && !is_hotbar_hit { continue; }

        let hit_body = methods.iter().find(|(name, _)| name == "hitReaction")
            .map(|(_, body)| body.as_str());
        let mut recovered_any = false;
        if is_hit_reactive {
            if let Some(body) = hit_body {
                let projectile_helper = methods.iter().find(|(name, _)| name == "isProjectile")
                    .map(|(_, body)| body.as_str()).unwrap_or("");
                let removes_projectiles = (projectile_helper.contains("EntityThrowable")
                    || projectile_helper.contains("EntityArrow")
                    || projectile_helper.contains("EntityFireball")
                    || projectile_helper.contains("EntityShulkerBullet"))
                    && (body.contains("func_70106_y") || body.contains(".discard("))
                    && (body.contains("getEntities") || body.contains("func_72872_a"));
                if removes_projectiles {
                    let bounds = projectile_bounds.captures(body);
                    let mode_tag = methods.iter().find(|(name, _)| name == "getMode")
                        .and_then(|(_, getter)| mode_tag_pattern.captures(getter))
                        .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned());
                    let required_mode = mode_value_pattern.captures(body)
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().parse::<i32>().ok());
                    let paired_class = methods.iter().find(|(name, _)| name == "isPaired")
                        .and_then(|(_, paired)| paired_class_pattern.captures(paired))
                        .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned());
                    let paired_item = paired_class.as_deref().and_then(|class| {
                        items.iter().find(|candidate| {
                            candidate.class_name.rsplit(['.', '/', '$']).next().unwrap_or(&candidate.class_name) == class
                        })
                    });
                    let radii = bounds.and_then(|capture| Some((
                        capture.get(1)?.as_str().parse::<f64>().ok()?,
                        capture.get(2)?.as_str().parse::<f64>().ok()?,
                        capture.get(3)?.as_str().parse::<f64>().ok()?,
                    )));
                    if let (Some(mode_tag), Some(required_mode), Some(paired_item), Some((radius_x, radius_y, radius_z))) =
                        (mode_tag, required_mode, paired_item, radii)
                    {
                        if (radius_x.is_finite() && radius_y.is_finite() && radius_z.is_finite()
                            && radius_x > 0.0 && radius_y > 0.0 && radius_z > 0.0
                            && radius_x <= 256.0 && radius_y <= 256.0 && radius_z <= 256.0)
                            && (body.contains("OFF_HAND") || body.contains("getHeldItemOffhand") || body.contains("getOffhandItem"))
                            && body.contains("== stack")
                            && body.contains("isPaired")
                        {
                            projectile_rules.push(NativeProjectileWardHitReactionRule {
                                registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                                    .trim().to_ascii_lowercase(),
                                paired_item_registry_name: paired_item.registry_name.rsplit(':').next()
                                    .unwrap_or(&paired_item.registry_name).trim().to_ascii_lowercase(),
                                mode_tag,
                                required_mode,
                                radius_x,
                                radius_y,
                                radius_z,
                            });
                            recovered_any = true;
                        }
                    }
                }

                // Recover the ICooldown "advance every hotbar cooldown" reaction:
                // the source derives the cooldown length from lastUse/bar progress,
                // then moves the timestamp backwards by a fixed fraction.
                let advances_cooldowns = body.contains("ICooldown")
                    && body.contains("getDurabilityForDisplay")
                    && body.contains("lastUse")
                    && (body.contains("putLong") || body.contains("func_74772_a"));
                if advances_cooldowns {
                    if let Some(factor) = cooldown_factor_pattern.captures(body)
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().parse::<f32>().ok())
                        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1.0)
                    {
                        if !cooldown_item_rules.is_empty() {
                            cooldown_rules.push(NativeCooldownAccelerationHitReactionRule {
                                registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                                    .trim().to_ascii_lowercase(),
                                acceleration_fraction: factor,
                                cooldown_items: cooldown_item_rules.clone(),
                            });
                            recovered_any = true;
                        }
                    }
                }
            }
            if !recovered_any {
                warnings.push(format!(
                    "{} implements IHitReactive, but its hitReaction is not a recognized generic projectile-ward or hotbar-cooldown callback.",
                    item.class_name
                ));
            }
        }
        if is_hotbar_hit {
            warnings.push(format!(
                "{} implements IHotbarHit; its callback requires owner/minion target state and remains unsupported by this adapter.",
                item.class_name
            ));
        }
    }
    projectile_rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    projectile_rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    cooldown_rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    cooldown_rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    warnings.sort();
    warnings.dedup();
    (projectile_rules, cooldown_rules, warnings)
}

/// Recover source-backed IPotionReactive add callbacks which remove a random harmful
/// effect when a harmful effect is applied. The adapter is deliberately limited to
/// this recognized behavior shape; other IPotionReactive methods remain warnings.
pub fn discover_potion_add_reactions(
    items: &[NativeHeldItemReductionInput],
) -> (Vec<NativePotionAddReactionRule>, Vec<String>) {
    let implements_reactive = Regex::new(r"(?is)\bimplements\b[^;{]*\bIPotionReactive\b").unwrap();
    let class_type = Regex::new(r"(?is)\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$]*)").unwrap();
    let mode_tag_pattern = Regex::new(
        r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).unwrap();
    let mode_value_pattern = Regex::new(
        r"(?is)\bgetMode\s*\(\s*stack\s*\)\s*==\s*(-?\d+)"
    ).unwrap();
    let hand_off_pattern = Regex::new(
        r"(?is)\bhand\s*==\s*(?:EnumHand\s*\.\s*)?OFF_HAND"
    ).unwrap();
    let active_effects_pattern = Regex::new(
        r"(?is)(?:func_70651_bq|getActivePotionEffects|getActiveEffects)\s*\("
    ).unwrap();
    let random_pick_pattern = Regex::new(
        r"(?is)nextInt\s*\(\s*removed\s*\.\s*size\s*\(\s*\)\s*\)"
    ).unwrap();
    let remove_effect_pattern = Regex::new(
        r"(?is)(?:func_184589_d|removePotionEffect|removeEffect)\s*\(\s*removed\s*\.\s*get\s*\("
    ).unwrap();
    let incoming_negative_pattern = Regex::new(
        r"(?is)isBadPotion\s*\(\s*newPotion\s*\)"
    ).unwrap();
    let collected_negative_pattern = Regex::new(
        r"(?is)isBadPotion\s*\(\s*potion\s*\)"
    ).unwrap();
    let append_removed_pattern = Regex::new(
        r"(?is)removed\s*\.\s*add\s*\(\s*potion\s*\)"
    ).unwrap();
    let paired_main_pattern = Regex::new(
        r"(?is)isPaired\s*\(\s*player\s*,\s*(?:EnumHand\s*\.\s*)?MAIN_HAND\s*\)"
    ).unwrap();
    let mut rules = Vec::new();
    let mut warnings = Vec::new();

    for item in items {
        let filtered = crate::conversion::items::lore::filter_legacy_registry_variant(
            &item.source_text, &item.registry_name
        ).unwrap_or_else(|| item.source_text.clone());
        let source = crate::source::java::strip_java_comments(&filtered);
        if source.trim().is_empty() || !implements_reactive.is_match(&source) { continue; }
        let methods = source_method_bodies(&source);
        let callback = methods.iter().find(|(name, _)| name == "potionAddReaction")
            .map(|(_, body)| body.as_str());
        let Some(body) = callback else {
            warnings.push(format!("{} implements IPotionReactive but has no recoverable potionAddReaction body.", item.class_name));
            continue;
        };
        let mode_tag = methods.iter().find(|(name, _)| name == "getMode")
            .and_then(|(_, getter)| mode_tag_pattern.captures(getter))
            .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned());
        let required_mode = mode_value_pattern.captures(body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<i32>().ok());
        let paired_class = methods.iter().find(|(name, _)| name == "isPaired")
            .and_then(|(_, paired)| class_type.captures(paired))
            .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned());
        let paired_item = paired_class.as_deref().and_then(|class| items.iter().find(|candidate| {
            candidate.class_name.rsplit(['.', '/']).next().unwrap_or(&candidate.class_name) == class
        }));
        
        let negative_helper = methods.iter().find(|(name, _)| name == "isBadPotion")
            .map(|(_, helper)| helper.as_str()).unwrap_or("");
        let recognizes_negative = negative_helper.contains("isBadEffect")
            || negative_helper.contains("func_76398_f")
            || negative_helper.contains("negativeLostEffect");
        let filters_incoming = incoming_negative_pattern.is_match(body);
        let collects_existing = active_effects_pattern.is_match(body)
            && collected_negative_pattern.is_match(body)
            && append_removed_pattern.is_match(body);
        let removes_random = random_pick_pattern.is_match(body) && remove_effect_pattern.is_match(body);
        let supported = mode_tag.is_some() && required_mode.is_some() && paired_item.is_some()
            && recognizes_negative && filters_incoming && collects_existing && removes_random
            && hand_off_pattern.is_match(body) && paired_main_pattern.is_match(body);
        if !supported {
            warnings.push(format!(
                "{} implements IPotionReactive, but potionAddReaction is not the supported paired offhand random-negative-effect cleanup pattern.",
                item.class_name
            ));
            continue;
        }
        let paired_item = paired_item.unwrap();
        rules.push(NativePotionAddReactionRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            paired_item_registry_name: paired_item.registry_name.rsplit(':').next()
                .unwrap_or(&paired_item.registry_name).trim().to_ascii_lowercase(),
            mode_tag: mode_tag.unwrap(),
            required_mode: required_mode.unwrap(),
            requires_offhand: true,
            incoming_effect_must_be_negative: true,
            remove_random_negative_effect: true,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    warnings.sort();
    warnings.dedup();
    (rules, warnings)
}

/// This remains separate from max-health attacks because ordinary melee weapons
/// can apply effects without calling the converter's IMaxAttack API.
pub fn discover_melee_potion_effect_items(
    items: &[NativeHeldItemReductionInput],
    effect_fields: &BTreeMap<String, String>,
) -> Vec<NativeMeleePotionEffectRule> {
    let application = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:addPotionEffect|addEffect|func_70690_d)\s*\(\s*new\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(\d+)\s*(?:,\s*(\d+)\s*)?"
    ).unwrap();
    let living_declaration = Regex::new(
        r"(?is)\b(?:EntityLivingBase|LivingEntity)\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).unwrap();
    let mut rules = Vec::new();
    for item in items {
        if item.source_text.trim().is_empty() { continue; }
        let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
            &item.source_text, &item.registry_name
        ).unwrap_or_else(|| item.source_text.clone());
        let source = crate::source::java::strip_java_comments(&variant_source);
        let living_names = living_declaration.captures_iter(&source)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        if living_names.is_empty() { continue; }
        for (method_name, body) in source_method_bodies(&source) {
            if !is_legacy_hit_hook(&method_name) { continue; }
            if body.contains("dealTrueDamage") {
                let removals = Regex::new(
                    r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:func_184589_d|removePotionEffect|removeEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"
                ).unwrap();
                for removal in removals.captures_iter(&body) {
                    let Some(receiver) = removal.get(1).map(|value| value.as_str()) else { continue; };
                    if !living_names.contains(receiver) { continue; }
                    let Some(field) = removal.get(2).map(|value| value.as_str()) else { continue; };
                    let Some(effect_registry_name) = effect_fields.get(field) else { continue; };
                    let level_pattern = Regex::new(&format!(
                        r"(?is)\b(?:int|float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70660_b|getActivePotionEffect|getEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*\)\s*\.\s*(?:func_76458_c|getAmplifier)\s*\(\s*\)\s*\+\s*1",
                        regex::escape(field)
                    ));
                    let Some(level_variable) = level_pattern.ok()
                        .and_then(|pattern| pattern.captures(&body))
                        .and_then(|capture| capture.get(1))
                        .map(|value| value.as_str().to_owned()) else { continue; };
                    let Some(call) = Regex::new(r"(?is)\bdealTrueDamage\s*\(").ok()
                        .and_then(|pattern| pattern.find(&body)) else { continue; };
                    let Some(open) = call.end().checked_sub(1) else { continue; };
                    let Ok((arguments, _)) = crate::source::java::extract_balanced(&body, open, '(', ')') else { continue; };
                    let arguments = crate::source::java::split_top_level(&arguments, ',');
                    let Some(amount) = arguments.get(2) else { continue; };
                    if !amount.contains(&level_variable) { continue; }
                    let Some(denominator) = Regex::new(
                        r"(?is)(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(\d+(?:\.\d+)?)"
                    ).ok().and_then(|pattern| pattern.captures(amount))
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().parse::<f32>().ok())
                        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1000.0) else { continue; };
                    rules.push(NativeMeleePotionEffectRule {
                        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                            .trim().to_ascii_lowercase(),
                        effect_registry_name: effect_registry_name.clone(),
                        duration_ticks: 0,
                        amplifier: 0,
                        consumes_effect: true,
                        true_damage_per_effect_level: Some(1.0 / denominator),
                    });
                }
            }
            for capture in application.captures_iter(&body) {
                let Some(receiver) = capture.get(1).map(|value| value.as_str()) else { continue; };
                if !living_names.contains(receiver) { continue; }
                let Some(field) = capture.get(2).map(|value| value.as_str()) else { continue; };
                let Some(effect_registry_name) = effect_fields.get(field) else { continue; };
                let Some(duration_ticks) = capture.get(3).and_then(|value| value.as_str().parse::<u32>().ok()) else { continue; };
                let amplifier = capture.get(4)
                    .and_then(|value| value.as_str().parse::<u32>().ok()).unwrap_or(0);
                if duration_ticks == 0 || duration_ticks > 20 * 60 * 60 * 24 {
                    continue;
                }
                rules.push(NativeMeleePotionEffectRule {
                    registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                        .trim().to_ascii_lowercase(),
                    effect_registry_name: effect_registry_name.clone(),
                    duration_ticks,
                    amplifier: amplifier.min(255),
                    consumes_effect: false,
                    true_damage_per_effect_level: None,
                });
            }
        }
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name)
        .then(left.effect_registry_name.cmp(&right.effect_registry_name)));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name
        && left.effect_registry_name == right.effect_registry_name);
    rules
}

/// Read a color/variant-specific max-health percentage and health threshold
/// from the filtered tooltip text. The values are generic and can drive any
/// source-discovered weapon action that has this tooltip convention.
pub(crate) fn source_tooltip_max_health_attack_profile(
    variant_source: &str,
) -> Option<(f32, NativeMaxHealthAttackHealthConditions)> {
    let damage_percent = Regex::new(
        r"(?is)Deal\s+(\d+(?:\.\d+)?)\s*%\s+Max\s+Health\s+Damage"
    ).ok()?.captures(variant_source).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 500.0)?;
    let mut conditions = NativeMaxHealthAttackHealthConditions::default();
    let patterns = [
        (r"(?is)While\s+Above\s+(\d+(?:\.\d+)?)\s*%\s+Life", 0u8),
        (r"(?is)While\s+Below\s+(\d+(?:\.\d+)?)\s*%\s+Life", 1u8),
        (r"(?is)To\s+Targets\s+Above\s+(\d+(?:\.\d+)?)\s*%\s+Health", 2u8),
        (r"(?is)To\s+Targets\s+Below\s+(\d+(?:\.\d+)?)\s*%\s+Health", 3u8),
    ];
    for (pattern, kind) in patterns {
        if let Some(value) = Regex::new(pattern).ok()?.captures(variant_source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && (0.0..=100.0).contains(value))
        {
            let fraction = value / 100.0;
            match kind {
                0 => conditions.attacker_health_min_fraction = Some(fraction),
                1 => conditions.attacker_health_max_fraction = Some(fraction),
                2 => conditions.target_health_min_fraction = Some(fraction),
                3 => conditions.target_health_max_fraction = Some(fraction),
                _ => {}
            }
        }
    }
    Some((damage_percent, conditions))
}

fn source_right_click_effect_level_profile(
    source: &str,
    damage_source: &str,
    effect_registry_names: &BTreeMap<String, String>,
) -> Option<(String, i32, i32, u32)> {
    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?.find(damage_source)?;
    let open = damage_call.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(damage_source, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    let multiplier_expression = arguments.get(3)?.trim();
    let variable = Regex::new(
        r"(?is)^(?:\(\s*(?:float|double|int)\s*\)\s*)?([A-Za-z_$][A-Za-z0-9_$]*)$"
    ).ok()?.captures(multiplier_expression)?.get(1)?.as_str().to_owned();

    let field_assignment = Regex::new(&format!(
        r"(?is)\b{}\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70660_b|getActivePotionEffect|getEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\.\s*(?:func_76458_c|getAmplifier)\s*\(\s*\)\s*\+\s*(\d+)",
        regex::escape(&variable)
    )).ok()?;
    let assignment = field_assignment.captures(source)?;
    let field = assignment.get(1)?.as_str();
    let offset = assignment.get(2)?.as_str().parse::<i32>().ok()
        .filter(|value| (-32..=32).contains(value))?;
    let effect_id = effect_registry_names.get(field)?.clone();

    let initial_level = Regex::new(&format!(
        r"(?is)\b(?:int|Integer)\s+{}\s*=\s*(\d+)\s*;",
        regex::escape(&variable)
    )).ok()?.captures(source)?
        .get(1)?.as_str().parse::<i32>().ok()
        .filter(|value| (0..=255).contains(value))?;

    let effect_check = Regex::new(&format!(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70644_a|isPotionActive|hasEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*\)",
        regex::escape(field)
    )).ok()?;
    if !effect_check.is_match(source) { return None; }

    let effect_apply = Regex::new(&format!(
        r"(?is)\bnew\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*,\s*(\d+)\s*,\s*{}\s*\)",
        regex::escape(field), regex::escape(&variable)
    )).ok()?;
    let duration = effect_apply.captures(source)?.get(1)?.as_str().parse::<u32>().ok()
        .filter(|value| (1..=72_000).contains(value))?;
    Some((effect_id, offset, initial_level, duration))
}

pub(crate) fn source_right_click_max_health_rule(
    item: &NativeHeldItemReductionInput,
    effect_registry_names: &BTreeMap<String, String>,
) -> Option<NativeRightClickMaxHealthRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, use_body) = methods.iter()
        .find(|(name, _)| is_legacy_item_use_hook(name))?;
    let trace_pattern = Regex::new(r"(?is)\b(?:standardFXTrace|entityTrace)\s*\(").ok()?;
    let trace = trace_pattern.find(use_body)?;
    let open = trace.end().checked_sub(1)?;
    let (trace_args, _) = crate::source::java::extract_balanced(use_body, open, '(', ')').ok()?;
    let trace_args = crate::source::java::split_top_level(&trace_args, ',');
    let range = trace_args.get(2)?.trim().parse::<f32>().ok()?;
    if !range.is_finite() || range <= 0.0 || range > 4096.0 { return None; }

    let damage_source = if Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?.is_match(use_body) {
        use_body.as_str()
    } else {
        let helper_name = Regex::new(
            r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\("
        ).ok()?.captures_iter(use_body).find_map(|capture| {
            let name = capture.get(1)?.as_str();
            methods.iter().any(|(method, body)| {
                method == name && Regex::new(r"(?is)\bdealMaxHealth\s*\(")
                    .is_ok_and(|pattern| pattern.is_match(body))
            }).then_some(name)
        })?;
        methods.iter().find(|(name, _)| name == helper_name)?.1.as_str()
    };

    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let mut divisor = None;
    for call in damage_call.find_iter(damage_source) {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(damage_source, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        divisor = arguments.get(2).and_then(|value| value.trim().parse::<u32>().ok())
            .filter(|value| *value > 0);
        if divisor.is_some() { break; }
    }
    let divisor = divisor?;
    let target_effect_count_multiplier = source_max_health_attack_uses_target_effect_count(damage_source);
    let effect_level_profile = source_right_click_effect_level_profile(
        &source, damage_source, effect_registry_names
    );

    let mode_tag = source_stack_boolean_tag(&source, use_body);
    let require_bar_hidden = Regex::new(
        r"(?is)!\s*(?:this\s*\.\s*)?showDurabilityBar\s*\("
    ).ok()?.is_match(use_body);
    let required_stack_boolean_value = mode_tag.as_ref().and_then(|_| {
        let negated = Regex::new(
            r"(?is)!\s*(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
        ).ok()?;
        let positive = Regex::new(
            r"(?is)(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
        ).ok()?;
        if negated.is_match(use_body) { Some(false) }
        else if positive.is_match(use_body) { Some(true) }
        else { None }
    });

    // Match call sites independently. A greedy argument pattern can consume
    // several adjacent calls in a condition or statement and skip the actual
    // helper which builds the chained-target search volume.
    let chain_helper = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\("
    ).ok()?.captures_iter(use_body).find_map(|capture| {
        let name = capture.get(1)?.as_str();
        methods.iter().any(|(method, body)| {
            method == name && Regex::new(r"(?is)func_177982_a|inflate\s*\(")
                .is_ok_and(|pattern| pattern.is_match(body))
        }).then_some(name)
    });
    let (chain_extra_targets, chain_radius) = if let Some(helper) = chain_helper {
        let body = methods.iter().find(|(name, _)| name == helper)?.1.as_str();
        let count = Regex::new(r"(?is)<\s*(\d+)\s*;\s*\+\+")
            .ok()?.captures(body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0 && *value <= 32)?;
        let radius = Regex::new(
            r"(?is)func_177982_a\s*\(\s*-\s*(\d+)\s*,\s*-\s*(\d+)\s*,\s*-\s*(\d+)\s*\)"
        ).ok()?.captures(body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 128.0)
            .unwrap_or(10.0);
        (count, radius)
    } else {
        (0, 0.0)
    };

    let cooldown_millis = Regex::new(
        r"(?is)\bprotected\s+int\s+getCooldown\s*\(\s*\)\s*\{"
    ).ok()?.captures(&source).and_then(|capture| {
        let full = capture.get(0)?;
        let open = full.end().checked_sub(1)?;
        let (body, _) = crate::source::java::extract_balanced(&source, open, '{', '}').ok()?;
        Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()?
            .captures(&body)?.get(1)?.as_str().parse::<u32>().ok()
    }).unwrap_or(0);
    let cooldown_ticks = cooldown_millis.saturating_add(49) / 50;
    let lives_pattern = Regex::new(r"(?is)\btakeawayNumLives\s*\(\s*(\d+)\s*\)").ok()?;
    let target_lives_to_remove = [use_body.as_str(), damage_source].into_iter()
        .find_map(|body| lives_pattern.captures_iter(body).last()
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| (1..=100).contains(value)));
    let (tooltip_percent, health_conditions) =
        source_tooltip_max_health_attack_profile(&source)
            .unwrap_or((0.0, NativeMaxHealthAttackHealthConditions::default()));
    let (divisor, damage_multiplier) = if effect_level_profile.is_some() {
        (divisor, 1.0)
    } else if tooltip_percent > 0.0 {
        (100, tooltip_percent)
    } else {
        (divisor, 1.0)
    };
    Some(NativeRightClickMaxHealthRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        divisor,
        damage_multiplier,
        health_conditions,
        range,
        cooldown_ticks,
        target_effect_count_multiplier,
        required_stack_boolean_tag: mode_tag,
        required_stack_boolean_value,
        chain_extra_targets,
        chain_radius,
        require_not_sneaking: use_body.contains("func_70093_af") || use_body.contains("isShiftKeyDown"),
        require_block_target: false,
        require_bar_hidden,
        area_radius: 0.0,
        target_effect: effect_level_profile.as_ref().map(|profile| profile.0.clone()),
        effect_level_offset: effect_level_profile.as_ref().map(|profile| profile.1),
        effect_base_level: effect_level_profile.as_ref().map(|profile| profile.2),
        apply_target_effect_duration: effect_level_profile.as_ref().map(|profile| profile.3),
        apply_effect_level_from_multiplier: effect_level_profile.is_some(),
        name_prefix_group_tag: None,
        name_prefix_patterns: Vec::new(),
        target_lives_to_remove,
    })
}


fn compact_legacy_identifier(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase()).collect()
}

fn legacy_vanilla_block_registry_id(field: &str) -> Option<&'static str> {
    match field {
        "field_150482_ag" | "DIAMOND_ORE" => Some("diamond_ore"),
        "field_150412_bA" | "EMERALD_ORE" => Some("emerald_ore"),
        "field_150449_bY" | "QUARTZ_ORE" => Some("nether_quartz_ore"),
        "field_150366_p" | "IRON_ORE" => Some("iron_ore"),
        "field_150450_ax" | "field_150439_ay" | "REDSTONE_ORE" | "LIT_REDSTONE_ORE" => Some("redstone_ore"),
        _ => None,
    }
}

/// Recover tool-specific extra drops from legacy global harvest event handlers.
/// Item/tool/block IDs, random chance and stack quantity are extracted from the
/// handler; the algorithm does not depend on a particular mod's names.
pub fn discover_mining_bonus_drops(
    roots: &[PathBuf],
    registered_items: &[NativeHeldItemReductionInput],
) -> Vec<NativeMiningBonusDropRule> {
    let Ok(drop_pattern) = Regex::new(
        r"(?is)\bgetDrops\s*\(\s*\)\s*\.add\s*\(\s*new\s+ItemStack\s*\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ) else { return Vec::new(); };
    let Ok(tool_pattern) = Regex::new(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*==\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ) else { return Vec::new(); };
    let Ok(chance_pattern) = Regex::new(
        r"(?is)\bnextInt\s*\(\s*(\d+)\s*\)\s*==\s*(\d+)"
    ) else { return Vec::new(); };
    let Ok(block_pattern) = Regex::new(
        r"(?is)\bgetState\s*\(\s*\)\s*\.\s*(?:func_177230_c|getBlock)\s*\(\s*\)\s*(==|!=)\s*Blocks\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ) else { return Vec::new(); };
    let Ok(quantity_pattern) = Regex::new(
        r"(?is)new\s+ItemStack\s*\(\s*ItemInit\.[A-Za-z_$][A-Za-z0-9_$]*\s*,\s*(\d+)"
    ) else { return Vec::new(); };

    let resolve_item = |field: &str| -> Option<String> {
        let key = compact_legacy_identifier(field);
        registered_items.iter()
            .find(|item| {
                let registry_path = item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name);
                compact_legacy_identifier(registry_path) == key
                    || compact_legacy_identifier(item.class_name.strip_prefix("Item").unwrap_or(&item.class_name)) == key
            })
            .map(|item| item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name).to_owned())
    };

    let mut rules = Vec::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            {
                continue;
            }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            if !source.contains("HarvestDropsEvent") { continue; }
            let source = crate::source::java::strip_java_comments(&source);

            for (_method_name, body) in source_method_bodies(&source) {
                if !body.contains("getDrops") { continue; }
                let drops = drop_pattern.captures_iter(&body).collect::<Vec<_>>();
                for (index, drop_match) in drops.iter().enumerate() {
                    let Some(drop_field) = drop_match.get(1).map(|value| value.as_str()) else { continue; };
                    let Some(drop_id) = resolve_item(drop_field) else { continue; };
                    let Some(drop_match_text) = drop_match.get(0).map(|value| value.as_str()) else { continue; };
                    let Some(drop_start) = drop_match.get(0).map(|value| value.start()) else { continue; };
                    let previous_drop_end = if index == 0 { 0 } else {
                        drops[index - 1].get(0).map(|value| value.end()).unwrap_or(0)
                    };
                    let segment = &body[previous_drop_end.min(drop_start)..drop_start];

                    let Some(tool_field) = tool_pattern.captures_iter(segment)
                        .last().and_then(|capture| capture.get(1))
                        .map(|value| value.as_str()) else { continue; };
                    let Some(tool_id) = resolve_item(tool_field) else { continue; };

                    let Some((denominator, numerator)) = chance_pattern.captures_iter(segment)
                        .last().and_then(|capture| {
                            let denominator = capture.get(1)?.as_str().parse::<u32>().ok()?;
                            let numerator = capture.get(2)?.as_str().parse::<u32>().ok()?;
                            (denominator > 0 && numerator < denominator).then_some((denominator, numerator))
                        }) else { continue; };

                    let mut block_names = block_pattern.captures_iter(segment)
                        .filter_map(|capture| {
                            if capture.get(1)?.as_str() != "==" { return None; }
                            legacy_vanilla_block_registry_id(capture.get(2)?.as_str())
                                .map(|name| format!("minecraft:{name}"))
                        })
                        .collect::<Vec<_>>();
                    // A final else branch often represents the complement of
                    // explicit != block exclusions (such as normal and lit ore).
                    if block_names.is_empty() {
                        block_names = block_pattern.captures_iter(&body[..drop_start])
                            .filter_map(|capture| {
                                if capture.get(1)?.as_str() != "!=" { return None; }
                                legacy_vanilla_block_registry_id(capture.get(2)?.as_str())
                                    .map(|name| format!("minecraft:{name}"))
                            })
                            .collect::<Vec<_>>();
                    }
                    block_names.sort();
                    block_names.dedup();
                    if block_names.is_empty() { continue; }

                    let quantity = quantity_pattern.captures(drop_match_text)
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().parse::<u32>().ok())
                        .filter(|value| *value > 0)
                        .unwrap_or(1);

                    rules.push(NativeMiningBonusDropRule {
                        tool_registry_name: tool_id,
                        block_registry_names: block_names,
                        drop_registry_name: drop_id,
                        chance_denominator: denominator,
                        chance_numerator: numerator,
                        quantity,
                    });
                }
            }
        }
    }
    rules.sort_by(|left, right| {
        left.tool_registry_name.cmp(&right.tool_registry_name)
            .then_with(|| left.drop_registry_name.cmp(&right.drop_registry_name))
            .then_with(|| left.block_registry_names.cmp(&right.block_registry_names))
    });
    rules.dedup_by(|left, right| {
        left.tool_registry_name == right.tool_registry_name
            && left.drop_registry_name == right.drop_registry_name
            && left.block_registry_names == right.block_registry_names
    });
    rules
}

/// Recover direct and chained potion-scaled max-health attacks from legacy use
/// handlers. Chain target limits and stack mode gates remain portable rule data.
pub fn discover_right_click_max_health_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeRightClickMaxHealthRule> {
    discover_right_click_max_health_items_with_effects(items, &BTreeMap::new())
}


/// Recover compiled right-click selection shots from their control flow, range,
/// cooldown, damage call, NBT group key, and regex constants.
pub fn discover_compiled_sniper_selection_items_with_classes(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeRightClickMaxHealthRule> {
    let mut rules = Vec::new();
    for item in items {
        let class_key = item.class_name.rsplit(|ch| ch == '/' || ch == '.')
            .next().unwrap_or(&item.class_name);
        let Some(path) = class_files.get(class_key) else { continue; };
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let Some(use_method) = class.methods.iter().find(|method| is_legacy_item_use_hook(&method.name)) else {
            continue;
        };
        let Some(code) = use_method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };

        let member_calls = instructions.iter().filter_map(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
                || instruction.operands.len() < 2 { return None; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index)
        }).collect::<Vec<_>>();
        let calls = member_calls.iter().map(|(_, name, _)| name.as_str()).collect::<BTreeSet<_>>();
        let has_selection_trace = member_calls.iter().any(|(_, name, descriptor)| {
            name == "standardFXTrace" && descriptor.contains("EntityLivingBase")
                && descriptor.contains('I')
        });
        let has_regex_filter = calls.contains("regexMatch");
        let has_max_health_damage = member_calls.iter().any(|(_, name, descriptor)| {
            name == "dealMaxHealth" && descriptor.contains("IF")
        });
        let group_tag = class.constant_pool.iter().enumerate().find_map(|(index, _)| {
            class.string_constant(index as u16)
                .filter(|value| *value == "characters_data")
                .map(str::to_owned)
        });
        let has_life_target = calls.contains("takeawayNumLives");
        let life_call = instructions.iter().enumerate().find(|(_, instruction)| {
            if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
                || instruction.operands.len() < 2 { return false; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(_, name, descriptor)| {
                name == "takeawayNumLives" && descriptor.contains('I')
            })
        });
        let target_lives_to_remove = life_call.and_then(|(index, _)| {
            instructions[..index].iter().rev().take(8)
                .find_map(|instruction| compiled_attack_integer(&class, instruction))
        }).and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=100).contains(value));
        if !(has_selection_trace && has_regex_filter && has_max_health_damage && has_life_target
            && group_tag.is_some() && target_lives_to_remove.is_some()) {
            continue;
        }

        let trace_index = instructions.iter().position(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(_, name, _)| name == "standardFXTrace")
        });
        let Some(trace_index) = trace_index else { continue; };
        let range = instructions[..trace_index].iter().rev().take(10)
            .find_map(|instruction| compiled_attack_integer(&class, instruction))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=4096).contains(value));
        let Some(range) = range else { continue; };

        let damage_index = instructions.iter().position(|instruction| {
            if instruction.opcode != 0xb8 || instruction.operands.len() < 2 { return false; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(_, name, descriptor)| {
                name == "dealMaxHealth" && descriptor.contains("IF")
            })
        });
        let Some(damage_index) = damage_index else { continue; };
        let divisor = instructions[..damage_index].iter().rev().take(14)
            .find_map(|instruction| compiled_attack_integer(&class, instruction))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| *value > 0);
        let multiplier = instructions[..damage_index].iter().rev().take(14)
            .find_map(|instruction| compiled_attack_float(&class, instruction))
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0);
        let (Some(divisor), Some(multiplier)) = (divisor, multiplier) else { continue; };

        let mut patterns = class.constant_pool.iter().enumerate().filter_map(|(index, _)| {
            class.string_constant(index as u16).filter(|value| {
                let chars = value.trim_start_matches('[').trim_end_matches(']');
                value.starts_with('[') && value.ends_with(']')
                    && chars.contains('-') && chars.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
            }).map(str::to_owned)
        }).collect::<Vec<_>>();
        patterns.dedup();
        if patterns.len() != 4 { continue; }

        let cooldown_millis = class.methods.iter()
            .find(|method| method.name == "getCooldown" && method.descriptor == "()I")
            .and_then(|method| {
                let code = method.code.as_ref()?;
                let decoded = decode_instructions(&code.code).ok()?;
                decoded.iter().rev().find_map(|instruction| compiled_attack_integer(&class, instruction))
            })
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| *value > 0);
        let Some(cooldown_millis) = cooldown_millis else { continue; };

        // The cooldown base's display predicate is explicitly consulted in the
        // use hook, so the shot must wait until that bar is hidden.
        let require_bar_hidden = calls.contains("showDurabilityBar");
        rules.push(NativeRightClickMaxHealthRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            divisor,
            damage_multiplier: multiplier,
            health_conditions: NativeMaxHealthAttackHealthConditions::default(),
            range: range as f32,
            cooldown_ticks: cooldown_millis.saturating_add(49) / 50,
            target_effect_count_multiplier: false,
            required_stack_boolean_tag: None,
            required_stack_boolean_value: None,
            chain_extra_targets: 0,
            chain_radius: 0.0,
            require_not_sneaking: false,
            require_block_target: false,
            require_bar_hidden,
            area_radius: 0.0,
            target_effect: None,
            effect_level_offset: None,
            effect_base_level: None,
            apply_target_effect_duration: None,
            apply_effect_level_from_multiplier: false,
            name_prefix_group_tag: group_tag,
            name_prefix_patterns: patterns,
            target_lives_to_remove,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn discover_right_click_max_health_items_with_effects(
    items: &[NativeHeldItemReductionInput],
    effect_registry_names: &BTreeMap<String, String>,
) -> Vec<NativeRightClickMaxHealthRule> {
    let mut rules = items.iter()
        .filter_map(|item| source_right_click_max_health_rule(item, effect_registry_names))
        .collect::<Vec<_>>();
    rules.extend(items.iter().filter_map(source_right_click_block_area_rule));
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_right_click_block_area_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeRightClickMaxHealthRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, use_body) = methods.iter()
        .find(|(name, _)| is_legacy_item_use_hook(name))?;
    if !use_body.contains("showDurabilityBar") {
        return None;
    }
    let ray_helper = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*worldIn\s*,\s*playerIn\s*,\s*true\s*\)"
    ).ok()?.captures(use_body).and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str().to_owned())
        .or_else(|| {
            Regex::new(r"(?is)\b(func_77621_a|getPlayerPOVHitResult)\s*\(").ok()?
                .captures(use_body).and_then(|capture| capture.get(1))
                .map(|capture| capture.as_str().to_owned())
        })?;
    let ray_body = methods.iter().find(|(name, _)| name == &ray_helper)?.1.as_str();
    let range = Regex::new(
        r"(?is)\bdouble\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*\(double\)\s*(\d+(?:\.\d+)?)[fFdD]?"
    ).ok()?.captures(ray_body).and_then(|capture| capture.get(1))
        .and_then(|capture| capture.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4096.0)?;
    if !Regex::new(r"(?is)(?:Type\s*\.\s*BLOCK|HitResult\s*\.\s*Type\s*\.\s*BLOCK)")
        .ok()?.is_match(use_body) {
        return None;
    }
    let radius = Regex::new(
        r"(?is)\bfunc_177982_a\s*\(\s*-\s*(\d+)\s*,\s*-\s*(\d+)\s*,\s*-\s*(\d+)\s*\)"
    ).ok()?.captures(use_body).and_then(|capture| {
        let x = capture.get(1)?.as_str().parse::<f32>().ok()?;
        let y = capture.get(2)?.as_str().parse::<f32>().ok()?;
        let z = capture.get(3)?.as_str().parse::<f32>().ok()?;
        ((x - y).abs() < 0.0001 && (x - z).abs() < 0.0001).then_some(x)
    }).or_else(|| {
        Regex::new(r"(?is)\.inflate\s*\(\s*(\d+(?:\.\d+)?)[fFdD]?")
            .ok()?.captures(use_body).and_then(|capture| capture.get(1))
            .and_then(|capture| capture.as_str().parse::<f32>().ok())
    }).filter(|value| value.is_finite() && *value > 0.0 && *value <= 128.0)?;
    if !Regex::new(r"(?is)\bnew\s+AxisAlignedBB\b|\bAABB\b").ok()?.is_match(use_body)
        || !Regex::new(r"(?is)\bfor\s*\(\s*(?:EntityLivingBase|LivingEntity)\s+")
            .ok()?.is_match(use_body) {
        return None;
    }
    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let call = damage_call.find(use_body)?;
    let open = call.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(use_body, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    let divisor = arguments.get(2)?.trim().parse::<u32>().ok()
        .filter(|value| *value > 0)?;
    let cooldown_seconds = methods.iter().find(|(name, _)| name == "showDurabilityBar")
        .and_then(|(_, body)| Regex::new(
            r"(?is)TimeUnit\s*\.\s*SECONDS\s*\.\s*toMillis\s*\(\s*(\d+)L?\s*\)"
        ).ok()?.captures(body)?.get(1)?.as_str().parse::<u32>().ok())
        .unwrap_or(0);
    let (tooltip_percent, health_conditions) =
        source_tooltip_max_health_attack_profile(&source)
            .unwrap_or((0.0, NativeMaxHealthAttackHealthConditions::default()));
    let (divisor, damage_multiplier) = if tooltip_percent > 0.0 {
        (100, tooltip_percent)
    } else {
        (divisor, 1.0)
    };
    Some(NativeRightClickMaxHealthRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        divisor,
        damage_multiplier,
        health_conditions,
        range,
        cooldown_ticks: cooldown_seconds.saturating_mul(20),
        target_effect_count_multiplier: false,
        required_stack_boolean_tag: None,
        required_stack_boolean_value: None,
        chain_extra_targets: 0,
        chain_radius: 0.0,
        require_not_sneaking: false,
        require_block_target: true,
        require_bar_hidden: Regex::new(
            r"(?is)!\s*(?:this\s*\.\s*)?showDurabilityBar\s*\("
        ).ok()?.is_match(use_body),
        area_radius: radius,
        target_effect: None,
        effect_level_offset: None,
        effect_base_level: None,
        apply_target_effect_duration: None,
        apply_effect_level_from_multiplier: false,
        name_prefix_group_tag: None,
        name_prefix_patterns: Vec::new(),
        target_lives_to_remove: None,
    })
}

fn source_phantom_blade_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativePhantomBladeRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, use_body) = methods.iter()
        .find(|(name, _)| is_legacy_item_use_hook(name))?;

    let trace_call = Regex::new(r"(?is)\bcomplexTrace\s*\(").ok()?.find(use_body)?;
    let trace_open = trace_call.end().checked_sub(1)?;
    let (trace_args, _) = crate::source::java::extract_balanced(use_body, trace_open, '(', ')').ok()?;
    let trace_args = crate::source::java::split_top_level(&trace_args, ',');
    let range = trace_args.get(2)?.trim().trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
        .parse::<f32>().ok()?;
    if !range.is_finite() || range <= 0.0 || range > 4096.0 { return None; }
    let tolerance = trace_args.last()
        .and_then(|value| value.trim().trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D')).parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)
        .unwrap_or(0.3);

    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let mut divisor = None;
    let mut effect_count_variable = None;
    for call in damage_call.find_iter(use_body) {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(use_body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        divisor = arguments.get(2).and_then(|value| value.trim().parse::<u32>().ok())
            .filter(|value| *value > 0);
        effect_count_variable = arguments.get(3).and_then(|value| {
            Regex::new(r"(?is)\(\s*float\s*\)\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*size\s*\(\s*\)")
                .ok()?.captures(value).and_then(|capture| capture.get(1))
                .map(|capture| capture.as_str().to_owned())
        });
        if divisor.is_some() && effect_count_variable.is_some() { break; }
    }
    let divisor = divisor?;
    let effect_count_variable = effect_count_variable?;
    let list_declaration = Regex::new(&format!(
        r"(?is)\bList\s*<\s*PotionEffect\s*>\s*{}\s*=\s*new\s+ArrayList",
        regex::escape(&effect_count_variable)
    )).ok()?;
    let effect_iteration = Regex::new(r"(?is)\bfor\s*\(\s*PotionEffect\s+[A-Za-z_$][A-Za-z0-9_$]*\s*:").ok()?;
    let negative_effect = Regex::new(r"(?is)(?:isBadEffect|negativeLostEffect|func_76398_f)\s*\(").ok()?;
    let effect_transfer = Regex::new(r"(?is)(?:addPotionEffect|addEffect|func_70690_d)\s*\(").ok()?;
    let player_teleport = Regex::new(r"(?is)(?:func_70634_a|teleportTo|teleportTowards)\s*\(").ok()?;
    if !list_declaration.is_match(use_body)
        || !effect_iteration.is_match(use_body)
        || !negative_effect.is_match(use_body)
        || !effect_transfer.is_match(use_body)
        || !player_teleport.is_match(use_body)
    {
        return None;
    }

    let cooldown_millis = methods.iter().find(|(name, _)| name == "getCooldown")
        .and_then(|(_, body)| Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()?
            .captures(body)?.get(1)?.as_str().parse::<u32>().ok())
        .unwrap_or(0);
    Some(NativePhantomBladeRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        range,
        ray_tolerance: tolerance,
        cooldown_ticks: cooldown_millis.saturating_add(49) / 50,
        damage_divisor: divisor,
    })
}

/// Recover entity-targeted teleport-and-effect-transfer abilities from a use
/// hook. All values are read from source; the generated adapter is not item-name keyed.
pub fn discover_phantom_blade_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativePhantomBladeRule> {
    let mut rules = items.iter().filter_map(source_phantom_blade_rule).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

/// Recover player-targeted true-damage ray attacks from legacy right-click
/// handlers. The registry id, range, damage multiplier and cooldown are data.
fn source_multiversal_ghost_strike_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeRightClickTrueDamageRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, use_body) = methods.iter()
        .find(|(name, _)| is_legacy_item_use_hook(name))?;

    // The multiversal strike traces a living target and creates a player-copy
    // ghost; the tooltip supplies the true-damage fraction used by that strike.
    let trace_call = Regex::new(r"(?is)\bcomplexTrace\s*\(").ok()?.find(use_body)?;
    let trace_open = trace_call.end().checked_sub(1)?;
    let (trace_args, _) = crate::source::java::extract_balanced(use_body, trace_open, '(', ')').ok()?;
    let trace_args = crate::source::java::split_top_level(&trace_args, ',');
    let range = trace_args.get(2)?.trim()
        .trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
        .parse::<f32>().ok()?;
    if !range.is_finite() || range <= 0.0 || range > 4096.0 { return None; }

    let lower_use = use_body.to_ascii_lowercase();
    if !Regex::new(r"(?is)\bnew\s+[A-Za-z_$][A-Za-z0-9_$.]*ghost\s*\(").ok()?.is_match(&lower_use)
        || !lower_use.contains("setcopied") {
        return None;
    }
    let ghost_entity_class_name = Regex::new(
        r"(?is)\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*ghost)\s*\("
    ).ok()?.captures(use_body).and_then(|capture| capture.get(1))
        .map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str()).to_owned())?;
    let percent = Regex::new(
        r"(?is)(\d+(?:\.\d+)?)\s*%\s*(?:of\s*)?(?:the\s*)?(?:target(?:'s)?\s*)?(?:max(?:imum)?\s*)?health\s+true\s+damage"
    ).ok()?.captures(&source).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0)?;
    let cooldown_millis = methods.iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("getCooldown"))
        .and_then(|(_, body)| Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()
            .and_then(|pattern| pattern.captures(body))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok()))
        .unwrap_or(0);
    let tolerance = trace_args.last()
        .and_then(|value| value.trim().trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D')).parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)
        .unwrap_or(0.3);

    Some(NativeRightClickTrueDamageRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        max_health_multiplier: percent / 100.0,
        range,
        ray_tolerance: tolerance,
        cooldown_ticks: cooldown_millis.saturating_add(49) / 50,
        target_players_only: false,
        track_players_while_held: false,
        ghost_entity_class_name: Some(ghost_entity_class_name),
        ghost_entity_registry_name: None,
    })
}

fn compiled_multiversal_ghost_strike_rule(
    item: &NativeHeldItemReductionInput,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<NativeRightClickTrueDamageRule> {
    let simple_name = item.class_name.rsplit(['/', '.']).next().unwrap_or(&item.class_name);
    let path = class_files.get(simple_name).or_else(|| {
        class_files.iter().find(|(name, path)| {
            name.rsplit(['/', '.']).next() == Some(simple_name)
                || path.file_stem().and_then(|stem| stem.to_str()) == Some(simple_name)
        }).map(|(_, path)| path)
    })?;
    let bytes = fs::read(path).ok()?;
    let class = ClassFile::parse(&bytes).ok()?;
    let use_method = class.methods.iter()
        .find(|method| is_legacy_item_use_hook(&method.name))?;
    let use_code = use_method.code.as_ref()?;
    let instructions = decode_instructions(&use_code.code).ok()?;

    let mut trace_index = None;
    let mut creates_ghost = false;
    let mut ghost_entity_class_name = None;
    let mut copies_player = false;
    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode == 0xbb && instruction.operands.len() >= 2 {
            let class_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            if let Some(name) = class.class_name(class_index) {
                let simple = name.rsplit('/').next().unwrap_or(&name);
                if simple.to_ascii_lowercase().contains("multiverseghost") {
                    creates_ghost = true;
                    ghost_entity_class_name = Some(simple.to_owned());
                }
            }
        }
        if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) && instruction.operands.len() >= 2 {
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            if let Some((_, name, _)) = class.member_reference(reference) {
                if name == "complexTrace" { trace_index = Some(index); }
                if name.to_ascii_lowercase().contains("setcopied") { copies_player = true; }
            }
        }
    }
    if trace_index.is_none() || !creates_ghost || !copies_player {
        return None;
    }

    // The range is the first non-flag integer passed after the world and player
    // arguments. Search only the argument-loading window immediately before the
    // trace invocation, ignoring the trailing 0/1 boolean and enum constants.
    let trace_index = trace_index?;
    let range = instructions[..trace_index].iter().rev().take(24)
        .filter_map(|instruction| compiled_attack_integer(&class, instruction))
        .find(|value| (4..=4096).contains(value))? as f32;

    let mut cooldown_millis = class.methods.iter()
        .find(|method| method.name.eq_ignore_ascii_case("getCooldown"))
        .and_then(|method| method.code.as_ref())
        .and_then(|code| decode_instructions(&code.code).ok())
        .and_then(|instructions| instructions.iter().rev()
            .find_map(|instruction| compiled_attack_integer(&class, instruction)))
        .filter(|value| *value > 0)
        .map(|value| value as u32);
    if cooldown_millis.is_none() {
        let mut parent_name = class.super_name().map(str::to_owned);
        let mut visited = BTreeSet::new();
        for _ in 0..12 {
            let Some(name) = parent_name.take() else { break; };
            if !visited.insert(name.clone()) { break; }
            let simple = name.rsplit('/').next().unwrap_or(&name);
            let Some(parent_path) = class_files.iter().find(|(key, path)| {
                *key == &name
                    || key.rsplit('/').next() == Some(simple)
                    || path.file_stem().and_then(|stem| stem.to_str()) == Some(simple)
            }).map(|(_, path)| path) else { break; };
            let Ok(parent_bytes) = fs::read(parent_path) else { break; };
            let Ok(parent) = ClassFile::parse(&parent_bytes) else { break; };
            cooldown_millis = parent.methods.iter()
                .find(|method| method.name.eq_ignore_ascii_case("getCooldown"))
                .and_then(|method| method.code.as_ref())
                .and_then(|code| decode_instructions(&code.code).ok())
                .and_then(|instructions| instructions.iter().rev()
                    .find_map(|instruction| compiled_attack_integer(&parent, instruction)))
                .filter(|value| *value > 0)
                .map(|value| value as u32);
            if cooldown_millis.is_some() { break; }
            parent_name = parent.super_name().map(str::to_owned);
        }
    }
    let cooldown_millis = cooldown_millis.unwrap_or(0);

    let all_strings = class.methods.iter()
        .flat_map(|method| compiled_method_strings(&class, method))
        .collect::<Vec<_>>();
    let percent = Regex::new(
        r"(?is)(\d+(?:\.\d+)?)\s*%\s*(?:of\s*)?(?:the\s*)?(?:target(?:'s)?\s*)?(?:max(?:imum)?\s*)?health\s+true\s+damage"
    ).ok()?.captures_iter(&all_strings.join("\n"))
        .find_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0)?;

    Some(NativeRightClickTrueDamageRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        max_health_multiplier: percent / 100.0,
        range,
        ray_tolerance: 0.3,
        cooldown_ticks: cooldown_millis.saturating_add(49) / 50,
        target_players_only: false,
        track_players_while_held: false,
        ghost_entity_class_name,
        ghost_entity_registry_name: None,
    })
}

fn compiled_method_member_calls(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Vec<(String, String, String)> {
    let Some(code) = method.code.as_ref() else { return Vec::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new(); };
    instructions.iter().filter_map(|instruction| {
        if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
            || instruction.operands.len() < 2 { return None; }
        class.member_reference(u16::from_be_bytes([
            instruction.operands[0], instruction.operands[1]
        ]))
    }).collect()
}

/// Recognize the low-health execute as a complete secondary ability from its
/// method shape. It is deliberately not inferred from an item name or tooltip:
/// the legacy class must trace living targets, gate on the offhand, teleport,
/// heal, and invoke current-health true damage in the same right-click hook.
pub fn discover_hyper_knuckle_execute_items_with_classes(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeHyperKnuckleExecuteRule> {
    let mut rules = Vec::new();
    for item in items {
        let key = item.class_name.rsplit(|ch| ch == '/' || ch == '.').next().unwrap_or(&item.class_name);
        let Some(path) = class_files.get(key) else { continue; };
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let Some(use_method) = class.methods.iter().find(|method| is_legacy_item_use_hook(&method.name)) else {
            continue;
        };
        let Some(code) = use_method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        let calls = compiled_method_member_calls(&class, use_method);
        let call_names = calls.iter().map(|(_, name, _)| name.as_str()).collect::<BTreeSet<_>>();
        let has_entity_trace = calls.iter().any(|(owner, name, descriptor)| {
            name == "entityTrace" && descriptor.contains("EntityLivingBase")
                && descriptor.contains("I") && owner.contains("Item")
        });
        let has_true_damage = call_names.contains("dealTrueDamage");
        let has_current_health_damage = call_names.contains("func_110143_aJ")
            || call_names.contains("getHealth");
        let has_max_health_gate = call_names.contains("func_110138_aP")
            || call_names.contains("getMaxHealth");
        let has_teleport = call_names.contains("func_70634_a")
            || call_names.contains("setPositionAndUpdate")
            || call_names.contains("teleportTo");
        let has_full_heal = call_names.contains("func_70691_i") || call_names.contains("heal");
        let offhand_gate = calls.iter().any(|(owner, name, descriptor)| {
            matches!(name.as_str(), "func_184592_cb" | "getOffhandItem")
                || (name == "func_184586_b" && descriptor.contains("EnumHand"))
                || (owner.ends_with("EntityLivingBase") && name.contains("Offhand"))
        });
        let main_hand_gate = class.constant_pool.iter().enumerate().any(|(index, entry)| {
            matches!(entry, Some(crate::bytecode::ConstantPoolEntry::Fieldref { .. }))
                && class.member_reference(index as u16).is_some_and(|(owner, name, _)| {
                    owner.ends_with("EnumHand") && name == "MAIN_HAND"
                })
        });
        let has_damage_math = instructions.iter().any(|instruction| instruction.opcode == 0x6a)
            && instructions.iter().any(|instruction| {
                (instruction.opcode == 0x0d
                    || compiled_attack_float(&class, instruction).is_some_and(|value| (value - 2.0).abs() < 0.0001))
            });
        let has_threshold_division = instructions.iter().any(|instruction| {
            matches!(instruction.opcode, 0x6c | 0x6e)
        }) && instructions.iter().any(|instruction| {
            compiled_attack_float(&class, instruction)
                .is_some_and(|value| (value - 3.0).abs() < 0.0001)
        });
        if !(has_entity_trace && has_true_damage && has_current_health_damage
            && has_max_health_gate && has_teleport && has_full_heal && offhand_gate
            && main_hand_gate && has_damage_math && has_threshold_division) {
            continue;
        }

        let trace_index = instructions.iter().position(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, _)| name == "entityTrace")
        });
        let Some(trace_index) = trace_index else { continue; };
        let range = instructions[..trace_index].iter().rev().take(8)
            .find_map(|instruction| compiled_attack_integer(&class, instruction))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=128).contains(value));
        let Some(range) = range else { continue; };

        let member = |instruction: &crate::bytecode::Instruction| {
            if instruction.operands.len() < 2 { return None; }
            class.member_reference(u16::from_be_bytes([
                instruction.operands[0], instruction.operands[1]
            ]))
        };
        let static_fields = instructions.iter()
            .filter(|instruction| instruction.opcode == 0xb2)
            .filter_map(|instruction| member(instruction))
            .collect::<Vec<_>>();
        let sound_registry_name = static_fields.iter()
            .find(|(_, _, descriptor)| descriptor.contains("SoundEvent"))
            .map(|(_, field, _)| field.to_ascii_lowercase());
        let sound_category = static_fields.iter()
            .find(|(_, _, descriptor)| descriptor.contains("SoundCategory"))
            .map(|(_, field, _)| field.clone())
            .unwrap_or_else(|| "PLAYERS".to_owned());
        let sound_call_index = instructions.iter().position(|instruction| {
            member(instruction).is_some_and(|(_, name, descriptor)| {
                matches!(name.as_str(), "func_184133_a" | "playSound")
                    && descriptor.contains("SoundEvent")
            })
        });
        let random_pitch_index = sound_call_index.and_then(|call_index| {
            instructions[..call_index].iter().rposition(|instruction| {
                member(instruction).is_some_and(|(_, name, _)| name == "nextFloat")
            })
        });
        let (sound_volume, sound_pitch_base, sound_pitch_random_range) =
            if let (Some(call_index), Some(random_index)) = (sound_call_index, random_pitch_index) {
                let before_random = instructions[..random_index].iter()
                    .filter_map(|instruction| compiled_attack_float(&class, instruction))
                    .collect::<Vec<_>>();
                let after_random = instructions[random_index + 1..call_index].iter()
                    .rev().find_map(|instruction| compiled_attack_float(&class, instruction))
                    .unwrap_or(0.0);
                (
                    before_random.get(before_random.len().saturating_sub(2)).copied().unwrap_or(1.0),
                    before_random.last().copied().unwrap_or(1.0),
                    after_random,
                )
            } else {
                (1.0, 1.0, 0.0)
            };

        let particle_registry_name = static_fields.iter()
            .find(|(_, _, descriptor)| descriptor.contains("EnumParticleTypes")
                || descriptor.contains("ParticleType"))
            .map(|(_, field, _)| field.to_ascii_lowercase());
        let spread_call_index = instructions.iter().position(|instruction| {
            member(instruction).is_some_and(|(_, name, descriptor)| {
                name == "setSpread" && descriptor.starts_with("(DDD)")
            })
        });
        let mut particle_spread_values = spread_call_index.map(|index| {
            instructions[..index].iter().rev()
                .filter_map(|instruction| compiled_attack_double(&class, instruction))
                .take(3).collect::<Vec<_>>()
        }).unwrap_or_default();
        particle_spread_values.reverse();
        let particle_spread = if particle_spread_values.len() == 3 {
            [particle_spread_values[0], particle_spread_values[1], particle_spread_values[2]]
        } else {
            [0.0, 0.0, 0.0]
        };
        let particle_count = instructions.iter().enumerate().find_map(|(index, instruction)| {
            if !member(instruction).is_some_and(|(_, name, descriptor)| {
                name == "setCount" && descriptor.starts_with("(I")
            }) { return None; }
            instructions[..index].iter().rev()
                .find_map(|candidate| compiled_attack_integer(&class, candidate))
                .and_then(|value| u32::try_from(value).ok())
        }).unwrap_or(0);
        let particle_ignore_range = instructions.iter().enumerate().find_map(|(index, instruction)| {
            if !member(instruction).is_some_and(|(_, name, descriptor)| {
                name == "setIgnoreRange" && descriptor.starts_with("(Z")
            }) { return None; }
            instructions[..index].iter().rev()
                .find_map(|candidate| compiled_attack_integer(&class, candidate))
                .map(|value| value != 0)
        }).unwrap_or(false);

        let offhand_classes = instructions.iter().filter_map(|instruction| {
            if instruction.opcode != 0xc1 || instruction.operands.len() < 2 { return None; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.class_name(index).map(str::to_owned)
        }).collect::<BTreeSet<_>>();
        let mut offhand_item_registry_names = items.iter().filter_map(|candidate| {
            let class_name = candidate.class_name.rsplit(|ch| ch == '/' || ch == '.')
                .next().unwrap_or(&candidate.class_name);
            offhand_classes.iter().any(|offhand_class| {
                simple_java_class_name(offhand_class) == class_name
            }).then(|| {
                candidate.registry_name.rsplit(':').next().unwrap_or(&candidate.registry_name)
                    .trim().to_ascii_lowercase()
            })
        }).collect::<Vec<_>>();
        offhand_item_registry_names.sort();
        offhand_item_registry_names.dedup();
        if offhand_item_registry_names.is_empty() { continue; }

        let cooldown_ticks = class.methods.iter()
            .find(|method| method.name == "getCooldown" && method.descriptor == "()I")
            .and_then(|method| {
                let code = method.code.as_ref()?;
                let decoded = decode_instructions(&code.code).ok()?;
                decoded.iter().rev().find_map(|instruction| {
                    compiled_attack_integer(&class, instruction)
                })
            })
            .and_then(|value| u32::try_from(value).ok())
            .map(|millis| millis.saturating_add(49) / 50)
            .unwrap_or(10);
        rules.push(NativeHyperKnuckleExecuteRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            offhand_item_registry_names,
            range: range as f32,
            cooldown_ticks,
            target_health_fraction: 1.0 / 3.0,
            current_health_damage_multiplier: 2.0,
            teleport_to_target: true,
            heal_to_full: true,
            sound_registry_name,
            sound_category,
            sound_volume,
            sound_pitch_base,
            sound_pitch_random_range,
            particle_registry_name,
            particle_spread,
            particle_count,
            particle_ignore_range,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn discover_right_click_true_damage_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeRightClickTrueDamageRule> {
    discover_right_click_true_damage_items_with_classes(items, &BTreeMap::new())
}

pub fn discover_right_click_true_damage_items_with_classes(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeRightClickTrueDamageRule> {
    let mut rules = items.iter().filter_map(|item| {
        source_right_click_true_damage_rule(item)
            .or_else(|| source_multiversal_ghost_strike_rule(item))
            .or_else(|| compiled_multiversal_ghost_strike_rule(item, class_files))
    }).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_health_exchange_parameters(body: &str) -> Option<bool> {
    let rounded_health = Regex::new(
        r"(?is)Math\s*\.\s*round\s*\(\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:func_110143_aJ|getHealth)\s*\(\s*\)\s*/\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*\*\s*100(?:\.0)?[fFdD]?\s*\)"
    ).ok()?;
    let mut has_attacker_fraction = false;
    let mut has_target_fraction = false;
    for capture in rounded_health.captures_iter(body) {
        let (Some(health_subject), Some(maximum_subject)) = (capture.get(1), capture.get(2)) else {
            continue;
        };
        if health_subject.as_str() != maximum_subject.as_str() { continue; }
        match health_subject.as_str() {
            "attacker" => has_attacker_fraction = true,
            "target" => has_target_fraction = true,
            _ => {}
        }
    }
    if !has_attacker_fraction || !has_target_fraction { return None; }

    // A percentage exchange writes both participants' health from the other
    // participant's saved percentage. Require two health mutations in the
    // same hit hook so ordinary health snapshots are not misclassified.
    let health_writes = Regex::new(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:setHealth|func_70606_j)\s*\("
    ).ok()?;
    let maximum_health_reads = Regex::new(
        r"(?is)\b(?:func_110138_aP|getMaxHealth)\s*\("
    ).ok()?;
    if health_writes.find_iter(body).count() < 2
        || maximum_health_reads.find_iter(body).count() < 4 {
        return None;
    }
    let player_only = Regex::new(
        r"(?is)\btarget\s+instanceof\s+(?:EntityPlayer|ServerPlayer|Player)\b"
    ).ok()?.is_match(body);
    Some(player_only)
}

fn source_hit_hook_constant_return(body: &str) -> Option<bool> {
    let returns = Regex::new(r"(?is)\breturn\s+(true|false)\s*;").ok()?;
    returns.captures_iter(body).last()
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().eq_ignore_ascii_case("true"))
}

fn compiled_attack_integer(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some((instruction.opcode - 0x03) as i32),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 => Some(i16::from_be_bytes([
            instruction.operands[0], instruction.operands[1]
        ]) as i32),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_max_health_post_hit_effects(
    class: &ClassFile,
    effect_fields: &BTreeMap<String, String>,
) -> Vec<NativeMaxHealthAttackPostEffect> {
    let mut effects = BTreeMap::<String, NativeMaxHealthAttackPostEffect>::new();
    for method in class.methods.iter().filter(|method| {
        is_legacy_hit_hook(&method.name) && method.descriptor.ends_with(")Z")
    }) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };

        let Some(hit_result_index) = instructions.iter().position(|instruction| {
            if instruction.opcode != 0xb6 && instruction.opcode != 0xb8 {
                return false;
            }
            if instruction.operands.len() < 2 { return false; }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, _)| name == "didSuccessfulHit")
        }) else { continue; };

        let reads_existing_level = instructions.iter().any(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "func_70660_b" | "getActivePotionEffect" | "getEffect")
            })
        }) && instructions.iter().any(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "func_76458_c" | "getAmplifier")
            })
        });

        for (apply_index, _apply) in instructions.iter().enumerate().filter(|(_, instruction)| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, descriptor)| {
                matches!(name.as_str(), "func_70690_d" | "addPotionEffect" | "addEffect")
                    && (descriptor.contains("PotionEffect") || descriptor.contains("MobEffectInstance"))
                    && descriptor.ends_with(")V")
            })
        }) {
            // The custom effect is applied only when the preceding successful-hit
            // result is followed by a conditional branch guarding this application.
            let has_success_gate = instructions.iter().enumerate().any(|(index, instruction)| {
                index > hit_result_index && index < apply_index
                    && matches!(instruction.opcode, 0x99..=0xa6 | 0xc6 | 0xc7)
            });
            if !has_success_gate { continue; }

            let Some(constructor_index) = (hit_result_index + 1..apply_index).rev().find(|index| {
                let instruction = &instructions[*index];
                if instruction.opcode != 0xb7 || instruction.operands.len() < 2 {
                    return false;
                }
                let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                class.member_reference(reference).is_some_and(|(_, name, descriptor)| {
                    name == "<init>"
                        && (descriptor.contains("Potion;II)V")
                            || descriptor.contains("Potion;I)V")
                            || descriptor.contains("MobEffect;II)V")
                            || descriptor.contains("MobEffect;I)V"))
                })
            }) else { continue; };

            let Some((_, constructor_name, constructor_descriptor)) = class.member_reference(
                u16::from_be_bytes([
                    instructions[constructor_index].operands[0],
                    instructions[constructor_index].operands[1],
                ])
            ) else { continue; };
            if constructor_name != "<init>" { continue; }
            let takes_amplifier = constructor_descriptor.contains(";II)V");

            let Some((effect_field_index, registry_name)) = (hit_result_index + 1..constructor_index).rev()
                .filter_map(|index| {
                    let instruction = &instructions[index];
                    if instruction.opcode != 0xb2 || instruction.operands.len() < 2 {
                        return None;
                    }
                    let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let (_, field_name, descriptor) = class.member_reference(reference)?;
                    if !descriptor.contains("Potion") && !descriptor.contains("MobEffect") && !descriptor.contains("Effect") {
                        return None;
                    }
                    effect_fields.get(&field_name).cloned().map(|registry_name| (index, registry_name))
                }).next() else { continue; };

            let Some(duration_ticks) = instructions[effect_field_index + 1..constructor_index].iter()
                .find_map(|instruction| compiled_attack_integer(class, instruction))
                .and_then(|value| u32::try_from(value).ok()) else { continue; };

            let maximum_amplifier = if takes_amplifier {
                instructions[effect_field_index + 1..constructor_index].iter().enumerate()
                    .filter_map(|(offset, instruction)| {
                        if !matches!(instruction.opcode, 0xb8 | 0xb6) || instruction.operands.len() < 2 {
                            return None;
                        }
                        let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        let (_, name, descriptor) = class.member_reference(reference)?;
                        if name != "min" || !descriptor.ends_with("(II)I") {
                            return None;
                        }
                        instructions[effect_field_index + 1..effect_field_index + 1 + offset].iter()
                            .rev().take(4).find_map(|candidate| compiled_attack_integer(class, candidate))
                            .and_then(|value| u32::try_from(value).ok())
                    }).next()
            } else {
                None
            };

            let rule = NativeMaxHealthAttackPostEffect {
                effect_registry_name: registry_name.clone(),
                duration_ticks,
                increment_existing: reads_existing_level,
                maximum_amplifier,
            };
            effects.entry(registry_name)
                .and_modify(|existing| {
                    if rule.maximum_amplifier.is_some() {
                        existing.maximum_amplifier = rule.maximum_amplifier;
                    }
                    existing.increment_existing |= rule.increment_existing;
                    existing.duration_ticks = existing.duration_ticks.max(rule.duration_ticks);
                })
                .or_insert(rule);
        }
    }
    effects.into_values().collect()
}

fn compiled_max_health_post_hit_effects_in_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
    effect_fields: &BTreeMap<String, String>,
) -> Vec<NativeMaxHealthAttackPostEffect> {
    let mut current = simple_java_class_name(class_name).to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..16 {
        if !visited.insert(current.clone()) { break; }
        let Some(path) = class_files.get(&current) else { break; };
        let Ok(bytes) = fs::read(path) else { break; };
        let Ok(class) = ClassFile::parse(&bytes) else { break; };
        if compiled_max_health_attack_divisor(&class).is_some() {
            return compiled_max_health_post_hit_effects(&class, effect_fields);
        }
        if compiled_class_declares_legacy_hit_hook(&class) { break; }
        let Some(super_name) = class.super_name() else { break; };
        current = simple_java_class_name(super_name).to_owned();
    }
    Vec::new()
}

fn compiled_class_declares_legacy_hit_hook(class: &ClassFile) -> bool {
    class.methods.iter().any(|method| {
        is_legacy_hit_hook(&method.name) && method.descriptor.ends_with(")Z")
    })
}

fn compiled_max_health_attack_parameters_in_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<(u32, f32)> {
    let mut current = simple_java_class_name(class_name).to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..16 {
        if !visited.insert(current.clone()) {
            break;
        }
        let path = class_files.get(&current)?;
        let bytes = fs::read(path).ok()?;
        let class = ClassFile::parse(&bytes).ok()?;
        if let Some(parameters) = compiled_max_health_attack_parameters(&class) {
            return Some(parameters);
        }
        // An overriding hit hook replaces the parent implementation. Do not
        // accidentally apply a parent's max-health attack to an override that
        // intentionally uses ordinary damage.
        if compiled_class_declares_legacy_hit_hook(&class) {
            return None;
        }
        current = simple_java_class_name(class.super_name()?).to_owned();
    }
    None
}

fn compiled_max_health_attack_divisor_in_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<u32> {
    compiled_max_health_attack_parameters_in_hierarchy(class_name, class_files)
        .map(|(divisor, _)| divisor)
}

fn compiled_max_health_attack_return_value(class: &ClassFile) -> Option<bool> {
    for method in class.methods.iter().filter(|method| {
        is_legacy_hit_hook(&method.name) && method.descriptor.ends_with(")Z")
    }) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for window in instructions.windows(2).rev() {
            if window[1].opcode != 0xac {
                continue;
            }
            if let Some(value) = compiled_attack_integer(class, &window[0]) {
                if value == 0 { return Some(false); }
                if value == 1 { return Some(true); }
            }
        }
    }
    None
}

fn compiled_max_health_attack_return_value_in_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<bool> {
    let mut current = simple_java_class_name(class_name).to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..16 {
        if !visited.insert(current.clone()) {
            break;
        }
        let path = class_files.get(&current)?;
        let bytes = fs::read(path).ok()?;
        let class = ClassFile::parse(&bytes).ok()?;
        if compiled_max_health_attack_divisor(&class).is_some() {
            return compiled_max_health_attack_return_value(&class);
        }
        if compiled_class_declares_legacy_hit_hook(&class) {
            return None;
        }
        current = simple_java_class_name(class.super_name()?).to_owned();
    }
    None
}

fn compiled_attack_float(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<f32> {
    match instruction.opcode {
        0x0b => Some(0.0),
        0x0c => Some(1.0),
        0x0d => Some(2.0),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value),
                _ => None,
            }
        }
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_attack_double(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<f64> {
    match instruction.opcode {
        0x0b => Some(0.0),
        0x0c => Some(1.0),
        0x0d => Some(2.0),
        0x0e => Some(0.0),
        0x0f => Some(1.0),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value as f64),
                _ => None,
            }
        }
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value as f64),
                _ => None,
            }
        }
        0x14 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Double(value) => Some(value),
                ConstantValue::Float(value) => Some(value as f64),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_max_health_attack_parameters(class: &ClassFile) -> Option<(u32, f32)> {
    for method in class.methods.iter().filter(|method| {
        is_legacy_hit_hook(&method.name) && method.descriptor.ends_with(")Z")
    }) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            if instruction.opcode != 0xb8 || instruction.operands.len() < 2 {
                continue;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let Some((_, name, descriptor)) = class.member_reference(reference) else { continue; };
            let argument_descriptor = descriptor.split(')').next().unwrap_or("");
            if name != "dealMaxHealth" || !argument_descriptor.contains('I') {
                continue;
            }
            let mut preceding = instructions.iter().take(index).rev().take(12);
            let divisor = preceding.clone()
                .find_map(|candidate| compiled_attack_integer(class, candidate))
                .filter(|value| *value > 0)
                .map(|value| value as u32);
            let Some(divisor) = divisor else { continue; };
            let multiplier = if argument_descriptor.contains('F') {
                preceding.find_map(|candidate| compiled_attack_float(class, candidate))
                    .filter(|value| value.is_finite() && *value >= 0.0)
                    .unwrap_or(1.0)
            } else {
                1.0
            };
            return Some((divisor, multiplier));
        }
    }
    None
}

fn compiled_max_health_attack_divisor(class: &ClassFile) -> Option<u32> {
    compiled_max_health_attack_parameters(class).map(|(divisor, _)| divisor)
}

/// Detect item hit hooks that delegate to a max-health damage API. The attack
/// amount is retained as a divisor so the generated runtime does not assume a
/// fixed percentage or any Lost Infinity-specific registry names.
pub(crate) fn discover_successful_hit_effects(
    hit_body: &str,
    effect_fields: &BTreeMap<String, String>,
) -> Vec<NativeMaxHealthAttackPostEffect> {
    let successful_hit = Regex::new(
        r"(?is)if\s*\([^{}]*\bdidSuccessfulHit\s*\(\s*\)[^{}]*\)\s*\{"
    ).unwrap();
    let effect_check = Regex::new(
        r"(?is)\bif\s*\(\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:hasEffect|isPotionActive|func_70644_a)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\)\s*\{"
    ).unwrap();
    let effect_apply = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:addEffect|addPotionEffect|func_70690_d)\s*\(\s*new\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(\d+)"
    ).unwrap();
    let level_increment = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:getActivePotionEffect|func_70660_b)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\.\s*(?:getAmplifier|func_76458_c)\s*\(\s*\)\s*\+\s*1\b"
    ).unwrap();
    let maximum = Regex::new(
        r"(?is)Math\s*\.\s*min\s*\(\s*(\d+)\s*,\s*(?:level|amplifier)\s*\)"
    ).unwrap();

    let mut effects = Vec::new();
    for capture in successful_hit.captures_iter(hit_body) {
        let Some(full) = capture.get(0) else { continue; };
        let open = full.end().saturating_sub(1);
        let Ok((success_body, _)) =
            crate::source::java::extract_balanced(hit_body, open, '{', '}')
        else { continue; };

        for check in effect_check.captures_iter(&success_body) {
            let (Some(check_full), Some(target), Some(field)) =
                (check.get(0), check.get(1), check.get(2))
            else { continue; };
            let Some(registry_name) = effect_fields.get(field.as_str()) else { continue; };
            let Some(duration_ticks) = effect_apply.captures_iter(&success_body).find_map(|apply| {
                let receiver = apply.get(1)?.as_str();
                let applied_field = apply.get(2)?.as_str();
                if receiver != target.as_str() || applied_field != field.as_str() {
                    return None;
                }
                apply.get(3)?.as_str().parse::<u32>().ok()
            }) else { continue; };

            let check_open = check_full.end().saturating_sub(1);
            let existing_body = crate::source::java::extract_balanced(
                &success_body, check_open, '{', '}'
            ).map(|(body, _)| body).unwrap_or_default();
            let increments_existing = level_increment.captures(&existing_body).is_some_and(|level| {
                level.get(1).is_some_and(|receiver| receiver.as_str() == target.as_str())
                    && level.get(2).is_some_and(|name| name.as_str() == field.as_str())
            });
            let maximum_amplifier = maximum.captures(&existing_body)
                .and_then(|maximum| maximum.get(1))
                .and_then(|value| value.as_str().parse::<u32>().ok());

            effects.push(NativeMaxHealthAttackPostEffect {
                effect_registry_name: registry_name.clone(),
                duration_ticks,
                increment_existing: increments_existing,
                maximum_amplifier,
            });
        }
    }
    effects.sort_by(|left, right| left.effect_registry_name.cmp(&right.effect_registry_name));
    effects.dedup_by(|left, right| left.effect_registry_name == right.effect_registry_name);
    effects
}


fn source_selection_sound_profile(
    body: &str,
    default_category: &str,
) -> Option<NativeSelectionSoundCue> {
    let pattern = Regex::new(
        r"(?is)SoundInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:SoundCategory\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*)?([+-]?(?:\d+(?:\.\d*)?|\.\d+))[fFdD]?\s*,\s*([+-]?(?:\d+(?:\.\d*)?|\.\d+))[fFdD]?(?:\s*\+\s*[^,;]*?nextFloat\s*\(\s*\)\s*\*\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?)?"
    ).ok()?;
    let capture = pattern.captures(body)?;
    Some(NativeSelectionSoundCue {
        registry_name: capture.get(1)?.as_str().to_ascii_lowercase(),
        category: capture.get(2).map(|value| value.as_str().to_owned())
            .unwrap_or_else(|| default_category.to_owned()),
        volume: capture.get(3)?.as_str().parse::<f32>().ok()?,
        pitch_base: capture.get(4)?.as_str().parse::<f32>().ok()?,
        pitch_random_range: capture.get(5)
            .and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(0.0),
    })
}

fn source_name_selection_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeNameSelectionRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (hit_name, hit_body) = methods.iter().find(|(name, body)| {
        (is_legacy_hit_hook(name) || is_legacy_item_use_hook(name))
            && Regex::new(r"(?is)\bregexMatch\s*\(").is_ok_and(|pattern| pattern.is_match(body))
            && Regex::new(r"(?is)\bdealMaxHealth\s*\(").is_ok_and(|pattern| pattern.is_match(body))
    })?;

    let group_tag = Regex::new(
        r#"(?is)(?:func_74762_e|getInt|getInteger)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(hit_body).and_then(|capture| capture.get(1))?.as_str().to_owned();
    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let mut damage_divisor = None;
    let mut damage_multiplier = None;
    for call in damage_call.find_iter(hit_body) {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(hit_body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        damage_divisor = arguments.get(2)
            .and_then(|value| value.trim().parse::<u32>().ok())
            .filter(|value| *value > 0);
        damage_multiplier = arguments.get(3)
            .and_then(|value| value.trim().trim_end_matches('F').trim_end_matches('f').parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0);
        if damage_divisor.is_some() && damage_multiplier.is_some() { break; }
    }
    let damage_divisor = damage_divisor?;
    let damage_multiplier = damage_multiplier?;

    let regex_method = methods.iter().find(|(name, _)| name == "regexMatch")?.1.as_str();
    let referenced_patterns = Regex::new(
        r"(?is)return\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*matcher\s*\("
    ).ok()?.captures_iter(regex_method)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    if referenced_patterns.len() < 2 { return None; }
    let pattern_fields = Regex::new(
        r#"(?is)\bPattern\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*Pattern\s*\.\s*compile\s*\(\s*"((?:\\.|[^"])*)"\s*\)"#
    ).ok()?;
    let pattern_map = pattern_fields.captures_iter(&source).filter_map(|capture| {
        let name = capture.get(1)?.as_str().to_owned();
        let pattern = crate::conversion::items::lore::decode_java_string(capture.get(2)?.as_str());
        Some((name, pattern))
    }).collect::<BTreeMap<_, _>>();
    let group_patterns = referenced_patterns.iter().filter_map(|name| pattern_map.get(name).cloned())
        .collect::<Vec<_>>();
    if group_patterns.len() != referenced_patterns.len() || group_patterns.len() > 16 {
        return None;
    }

    let mode_body = methods.iter()
        .find(|(name, _)| name == "modeUpdate")
        .map(|(_, body)| body.as_str())
        .or_else(|| {
            // Some legacy selection items initialize and toggle their cycling
            // flag directly in the right-click hook instead of using modeUpdate.
            let setter = Regex::new(
                r#"(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
            ).ok()?;
            let getter = Regex::new(
                r#"(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
            ).ok()?;
            methods.iter().find_map(|(_, body)| {
                setter.captures_iter(body).find_map(|capture| {
                    let tag = capture.get(1)?.as_str();
                    getter.captures_iter(body)
                        .any(|read| read.get(1).is_some_and(|value| value.as_str() == tag))
                        .then_some(body.as_str())
                })
            })
        })?;
    let cycling_tag = Regex::new(
        r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
    ).ok()?.captures_iter(mode_body).find_map(|capture| {
        let tag = capture.get(1)?.as_str();
        let getter = Regex::new(
            &format!(r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"{}"\s*\)"#, regex::escape(tag))
        ).ok()?;
        getter.is_match(mode_body).then_some(tag.to_owned())
    }).or_else(|| source_mode_switch_tag(&source, mode_body))?;
    let held_tick = methods.iter().find(|(name, _)| name == "heldTick")?.1.as_str();
    let cycle_interval_ticks = Regex::new(
        r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)\s*==\s*0"
    ).ok()?.captures(held_tick).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value > 0 && *value <= 1200)?;
    if !held_tick.contains(&group_tag) || !held_tick.contains(&cycling_tag) {
        return None;
    }
    let cycle_sound = source_selection_sound_profile(held_tick, "MASTER");
    let _ = hit_name;
    Some(NativeNameSelectionRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        group_tag,
        cycling_tag,
        cycle_interval_ticks,
        damage_divisor,
        damage_multiplier,
        group_patterns,
        cycle_sound,
    })
}

fn compiled_selection_instruction_member(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<(String, String, String)> {
    if !matches!(instruction.opcode, 0xb2..=0xb9) || instruction.operands.len() < 2 {
        return None;
    }
    class.member_reference(u16::from_be_bytes([
        instruction.operands[0], instruction.operands[1]
    ]))
}

fn compiled_selection_instruction_string(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<String> {
    let index = match instruction.opcode {
        0x12 => *instruction.operands.first()? as u16,
        0x13 | 0x14 if instruction.operands.len() >= 2 =>
            u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]),
        _ => return None,
    };
    match class.constant(index)? {
        ConstantValue::String(value) => Some(value),
        _ => None,
    }
}

fn compiled_selection_string_before(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    call_index: usize,
) -> Option<String> {
    instructions.iter().take(call_index).rev().take(10)
        .find_map(|instruction| compiled_selection_instruction_string(class, instruction))
}

fn compiled_selection_method_key_set(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    call_names: &[&str],
) -> BTreeSet<String> {
    let Some(code) = method.code.as_ref() else { return BTreeSet::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return BTreeSet::new(); };
    instructions.iter().enumerate().filter_map(|(index, instruction)| {
        let (_, name, _) = compiled_selection_instruction_member(class, instruction)?;
        call_names.contains(&name.as_str())
            .then(|| compiled_selection_string_before(class, &instructions, index))
            .flatten()
    }).collect()
}

fn compiled_name_selection_patterns(class: &ClassFile) -> Option<Vec<String>> {
    let initializer = class.methods.iter().find(|method| method.name == "<clinit>")?;
    let code = initializer.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let class_name = class.this_name()?;
    let mut field_patterns = BTreeMap::<String, String>::new();

    for (index, instruction) in instructions.iter().enumerate() {
        let Some((_, name, _)) = compiled_selection_instruction_member(class, instruction) else {
            continue;
        };
        if name != "compile" { continue; }
        let Some(pattern) = compiled_selection_string_before(class, &instructions, index) else {
            continue;
        };
        let Some(field) = instructions.iter().skip(index + 1).take(6).find_map(|candidate| {
            if candidate.opcode != 0xb3 { return None; }
            let (owner, name, descriptor) = compiled_selection_instruction_member(class, candidate)?;
            (owner == class_name && descriptor == "Ljava/util/regex/Pattern;")
                .then_some(name)
        }) else { continue; };
        field_patterns.insert(field, pattern);
    }

    let matcher = class.methods.iter().find(|method| method.name == "regexMatch")?;
    let matcher_code = matcher.code.as_ref()?;
    let matcher_instructions = decode_instructions(&matcher_code.code).ok()?;
    let mut ordered_patterns = Vec::new();
    let mut seen_fields = BTreeSet::new();
    for instruction in matcher_instructions.iter().filter(|instruction| instruction.opcode == 0xb2) {
        let Some((owner, field, descriptor)) =
            compiled_selection_instruction_member(class, instruction) else { continue; };
        if owner != class_name || descriptor != "Ljava/util/regex/Pattern;"
            || !seen_fields.insert(field.clone()) {
            continue;
        }
        if let Some(pattern) = field_patterns.get(&field) {
            ordered_patterns.push(pattern.clone());
        }
    }
    (ordered_patterns.len() >= 2 && ordered_patterns.len() <= 16)
        .then_some(ordered_patterns)
}

fn compiled_selection_sound_profile(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<NativeSelectionSoundCue> {
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let call_index = instructions.iter().position(|instruction| {
        compiled_selection_instruction_member(class, instruction)
            .is_some_and(|(_, name, descriptor)| {
                matches!(name.as_str(), "func_184133_a" | "func_184185_a" | "playSound")
                    && descriptor.contains("SoundEvent")
            })
    })?;
    let (_, call_name, _) = compiled_selection_instruction_member(class, &instructions[call_index])?;
    let (sound_owner, sound_field, _) = instructions[..call_index].iter().rev()
        .filter(|instruction| instruction.opcode == 0xb2)
        .find_map(|instruction| {
            let (owner, field, descriptor) = compiled_selection_instruction_member(class, instruction)?;
            descriptor.contains("SoundEvent").then_some((owner, field, descriptor))
        })?;
    let category = instructions[..call_index].iter().rev()
        .filter(|instruction| instruction.opcode == 0xb2)
        .find_map(|instruction| {
            let (_, field, descriptor) = compiled_selection_instruction_member(class, instruction)?;
            descriptor.contains("SoundCategory").then_some(field)
        })
        .unwrap_or_else(|| if call_name == "func_184185_a" {
            "PLAYERS".to_owned()
        } else {
            "MASTER".to_owned()
        });
    let random_index = instructions[..call_index].iter().rposition(|instruction| {
        compiled_selection_instruction_member(class, instruction)
            .is_some_and(|(_, name, _)| name == "nextFloat")
    });
    let constants = instructions[..call_index].iter().enumerate()
        .filter_map(|(index, instruction)| {
            compiled_attack_float(class, instruction).map(|value| (index, value))
        }).collect::<Vec<_>>();
    let (volume, pitch_base, pitch_random_range) = if let Some(random_index) = random_index {
        let before = constants.iter().filter(|(index, _)| *index < random_index)
            .map(|(_, value)| *value).collect::<Vec<_>>();
        let range = instructions[random_index + 1..call_index].iter().rev()
            .find_map(|instruction| compiled_attack_float(class, instruction)).unwrap_or(0.0);
        (
            before.get(before.len().saturating_sub(2)).copied().unwrap_or(1.0),
            before.last().copied().unwrap_or(1.0),
            range,
        )
    } else {
        (
            constants.get(constants.len().saturating_sub(2)).map(|(_, value)| *value).unwrap_or(1.0),
            constants.last().map(|(_, value)| *value).unwrap_or(1.0),
            0.0,
        )
    };
    Some(NativeSelectionSoundCue {
        registry_name: sound_field.to_ascii_lowercase(),
        category,
        volume,
        pitch_base,
        pitch_random_range,
    })
}

fn compiled_name_selection_rule(
    item: &NativeHeldItemReductionInput,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<NativeNameSelectionRule> {
    let class_key = simple_java_class_name(&item.class_name);
    let path = class_files.get(class_key)?;
    let bytes = fs::read(path).ok()?;
    let class = ClassFile::parse(&bytes).ok()?;

    let use_method = class.methods.iter().find(|method| {
        is_legacy_item_use_hook(&method.name)
    })?;
    let use_code = use_method.code.as_ref()?;
    let use_instructions = decode_instructions(&use_code.code).ok()?;
    let regex_match_indices = use_instructions.iter().enumerate().filter_map(|(index, instruction)| {
        let (_, name, _) = compiled_selection_instruction_member(&class, instruction)?;
        (name == "regexMatch").then_some(index)
    }).collect::<Vec<_>>();
    if regex_match_indices.is_empty() { return None; }
    let has_damage = use_instructions.iter().any(|instruction| {
        compiled_selection_instruction_member(&class, instruction)
            .is_some_and(|(_, name, _)| name == "dealMaxHealth")
    });
    if !has_damage { return None; }

    let group_tag = use_instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (_, name, _) = compiled_selection_instruction_member(&class, instruction)?;
        if !matches!(name.as_str(), "func_74762_e" | "getInt" | "getInteger") {
            return None;
        }
        let next_regex_call = regex_match_indices.iter()
            .any(|regex_index| *regex_index > index && *regex_index <= index + 14);
        next_regex_call.then(|| compiled_selection_string_before(&class, &use_instructions, index))
            .flatten()
    })?;

    let damage_call = use_instructions.iter().enumerate().find(|(_, instruction)| {
        compiled_selection_instruction_member(&class, instruction)
            .is_some_and(|(_, name, _)| name == "dealMaxHealth")
    })?;
    let damage_window = use_instructions.iter().take(damage_call.0).rev().take(18)
        .collect::<Vec<_>>();
    let damage_divisor = damage_window.iter()
        .find_map(|instruction| {
            compiled_attack_integer(&class, instruction).filter(|value| *value > 0)
        })
        .and_then(|value| u32::try_from(value).ok())?;
    let damage_multiplier = damage_window.iter()
        .find_map(|instruction| {
            compiled_attack_float(&class, instruction)
                .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0)
        })
        .unwrap_or(1.0);

    let mode_method = class.methods.iter().find(|method| method.name == "modeUpdate")?;
    let boolean_writes = compiled_selection_method_key_set(
        &class, mode_method, &["func_74757_a", "putBoolean", "setBoolean"]
    );
    let boolean_reads = compiled_selection_method_key_set(
        &class, mode_method, &["func_74767_n", "getBoolean"]
    );
    let cycling_tag = boolean_writes.intersection(&boolean_reads)
        .next()?.to_owned();

    let held_tick = class.methods.iter().find(|method| method.name == "heldTick")?;
    let held_booleans = compiled_selection_method_key_set(
        &class, held_tick, &["func_74767_n", "getBoolean"]
    );
    let held_integers = compiled_selection_method_key_set(
        &class, held_tick, &["func_74762_e", "getInt", "getInteger"]
    );
    if !held_booleans.contains(&cycling_tag) || !held_integers.contains(&group_tag) {
        return None;
    }
    let held_code = held_tick.code.as_ref()?;
    let held_instructions = decode_instructions(&held_code.code).ok()?;
    let reads_entity_age = held_instructions.iter().any(|instruction| {
        compiled_selection_instruction_member(&class, instruction)
            .is_some_and(|(_, name, descriptor)| {
                matches!(name.as_str(), "field_70173_aa" | "ticksExisted" | "tickCount")
                    && descriptor == "I"
            })
    });
    if !reads_entity_age { return None; }
    let cycle_sound = compiled_selection_sound_profile(&class, held_tick);
    let cycle_interval_ticks = held_instructions.iter().enumerate().find_map(|(index, instruction)| {
        if instruction.opcode != 0x70 { return None; } // irem
        held_instructions.iter().take(index).rev().take(8)
            .find_map(|candidate| compiled_attack_integer(&class, candidate))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=1200).contains(value))
    })?;

    Some(NativeNameSelectionRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        group_tag,
        cycling_tag,
        cycle_interval_ticks,
        damage_divisor,
        damage_multiplier,
        group_patterns: compiled_name_selection_patterns(&class)?,
        cycle_sound,
    })
}

/// Recover name-prefix selection attacks from source or compiled classes. The
/// bytecode path retains pattern field order and the original NBT toggle keys.
pub fn discover_name_selection_items_with_classes(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeNameSelectionRule> {
    let mut rules = items.iter().filter_map(|item| {
        source_name_selection_rule(item)
            .or_else(|| compiled_name_selection_rule(item, class_files))
    }).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

/// Source-only compatibility wrapper for focused parser tests and callers that
/// do not have compiled class metadata.
pub fn discover_name_selection_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeNameSelectionRule> {
    let mut rules = items.iter().filter_map(source_name_selection_rule).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_mode_switch_tag(source: &str, hit_body: &str) -> Option<String> {
    let methods = source_method_bodies(source);
    // modeUpdate helpers use the ItemStack as their first argument, regardless
    // of whether the decompiler named it stack, heldStack, or p_77644_1_.
    let calls_with_stack = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*(?:\s*,|\s*\))"
    ).ok()?;
    let setter_pattern = Regex::new(
        r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
    ).ok()?;
    let getter_pattern = Regex::new(
        r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?;
    let mut queue = calls_with_stack.captures_iter(hit_body)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    let mut visited = BTreeSet::new();
    for _depth in 0..4 {
        let mut next = Vec::new();
        for method_name in queue {
            if !visited.insert(method_name.clone()) { continue; }
            let Some((_, body)) = methods.iter().find(|(name, _)| name == &method_name) else {
                continue;
            };
            if let Some(tag) = setter_pattern.captures(body).and_then(|capture| capture.get(1)) {
                let tag = tag.as_str();
                let has_reader = methods.iter().any(|(_, method_body)| {
                    getter_pattern.captures_iter(method_body)
                        .any(|capture| capture.get(1).is_some_and(|read| read.as_str() == tag))
                });
                if has_reader { return Some(tag.to_owned()); }
            }
            next.extend(calls_with_stack.captures_iter(body)
                .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        }
        queue = next;
        if queue.is_empty() { break; }
    }
    None
}


fn source_forbidden_blade_area_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeForbiddenBladeAreaRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, hit_body) = methods.iter().find(|(name, _)| is_legacy_hit_hook(name))?;
    if !(hit_body.contains("setHealth") || hit_body.contains("func_70606_j")) || !hit_body.contains("lowestHP") {
        return None;
    }
    let mode_tag = Regex::new(
        r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(hit_body).and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())?;
    let (_, mode_body) = methods.iter().find(|(name, _)| name == "modeUpdate")?;
    let int_setter = Regex::new(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"([^"]+)"\s*,\s*([01])\s*\)"#
    ).ok()?;
    let mode_values = int_setter.captures_iter(mode_body)
        .filter(|capture| capture.get(1).is_some_and(|value| value.as_str() == mode_tag.as_str()))
        .filter_map(|capture| capture.get(2)?.as_str().parse::<u8>().ok())
        .collect::<BTreeSet<_>>();
    if !mode_values.contains(&0) || !mode_values.contains(&1) {
        return None;
    }

    let radius = Regex::new(
        r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?([\d.]+)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?([\d.]+)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?([\d.]+)\s*[fFdD]?\s*\)"
    ).ok()?.captures(hit_body)?;
    let radius_x = radius.get(1)?.as_str().parse::<f32>().ok()?;
    let radius_y = radius.get(2)?.as_str().parse::<f32>().ok()?;
    let radius_z = radius.get(3)?.as_str().parse::<f32>().ok()?;
    if ![radius_x, radius_y, radius_z].iter().all(|value| value.is_finite() && *value > 0.0 && *value <= 128.0) {
        return None;
    }

    let health_loss_assignment = Regex::new(
        r"(?is)(?:int|float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:MathHelper\s*\.\s*func_76141_d|Math\s*\.\s*floor)\s*\(\s*([^;]+?)\s*\)\s*;"
    ).ok()?;
    let (multiplier_name, expression) = health_loss_assignment.captures(hit_body).and_then(|capture| {
        let name = capture.get(1)?.as_str().to_owned();
        let expr = capture.get(2)?.as_str().to_owned();
        (expr.contains("func_110143_aJ") || expr.contains("getHealth"))
            .then_some((name, expr))
    })?;
    let numbers = Regex::new(r"\d+(?:\.\d+)?").ok()?
        .captures_iter(&expression)
        .filter_map(|capture| capture.get(0)?.as_str().parse::<f32>().ok())
        .collect::<Vec<_>>();
    if numbers.len() < 3 { return None; }
    let missing_health_base = numbers[0];
    let missing_health_coefficient = numbers[1];
    let missing_health_divisor = *numbers.last()?;
    if ![missing_health_base, missing_health_coefficient, missing_health_divisor]
        .iter().all(|value| value.is_finite() && *value > 0.0) {
        return None;
    }

    let sound_pattern = Regex::new(
        r"(?is)SoundInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*SoundCategory\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*\+\s*[^,;]*?nextFloat\s*\(\s*\)\s*\*\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).ok()?;
    let sounds = sound_pattern.captures_iter(hit_body).collect::<Vec<_>>();
    let purple_sound_registry_name = sounds.first()
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_lowercase());
    let red_sound_registry_name = sounds.get(1)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_lowercase());
    let sound_category = sounds.first()
        .and_then(|capture| capture.get(2))
        .map(|value| value.as_str().to_owned())
        .unwrap_or_else(|| "PLAYERS".to_owned());
    let sound_volume = sounds.first()
        .and_then(|capture| capture.get(3))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .unwrap_or(1.0);
    let sound_pitch_base = sounds.first()
        .and_then(|capture| capture.get(4))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .unwrap_or(1.0);
    let sound_pitch_random_range = sounds.first()
        .and_then(|capture| capture.get(5))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .unwrap_or(0.0);

    let particle_pattern = Regex::new(
        r"(?is)setParticle\s*\(\s*ParticleInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\.\s*setSpread\s*\(\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*\)\s*\.\s*setCount\s*\(\s*(\d+)\s*\)\s*\.\s*setIgnoreRange\s*\(\s*(true|false)\s*\)"
    ).ok()?;
    let particle = particle_pattern.captures(hit_body);
    let particle_registry_name = particle.as_ref()
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_lowercase());
    let particle_spread = [
        particle.as_ref().and_then(|capture| capture.get(2))
            .and_then(|value| value.as_str().parse::<f64>().ok()).unwrap_or(0.0),
        particle.as_ref().and_then(|capture| capture.get(3))
            .and_then(|value| value.as_str().parse::<f64>().ok()).unwrap_or(0.0),
        particle.as_ref().and_then(|capture| capture.get(4))
            .and_then(|value| value.as_str().parse::<f64>().ok()).unwrap_or(0.0),
    ];
    let particle_count = particle.as_ref().and_then(|capture| capture.get(5))
        .and_then(|value| value.as_str().parse::<u32>().ok()).unwrap_or(0);
    let particle_ignore_range = particle.as_ref().and_then(|capture| capture.get(6))
        .is_some_and(|value| value.as_str().eq_ignore_ascii_case("true"));

    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let max_health_divisor = damage_call.find_iter(hit_body).find_map(|call| {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(hit_body, open, '(', ')').ok()?;
        let parts = crate::source::java::split_top_level(&arguments, ',');
        let divisor = parts.get(2)?.trim().parse::<u32>().ok()?;
        let multiplier = parts.get(3)?.trim();
        (divisor > 0 && multiplier.contains(&multiplier_name)).then_some(divisor)
    })?;
    Some(NativeForbiddenBladeAreaRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        mode_tag,
        radius_x,
        radius_y,
        radius_z,
        max_health_divisor: max_health_divisor,
        missing_health_base,
        missing_health_coefficient,
        missing_health_divisor,
        purple_sound_registry_name,
        red_sound_registry_name,
        sound_category,
        sound_volume,
        sound_pitch_base,
        sound_pitch_random_range,
        particle_registry_name,
        particle_spread,
        particle_count,
        particle_ignore_range,
    })
}

/// Recover the Forbidden Blade's two mode-driven area effects without relying on
/// the item's localized name: health equalization in one mode, and missing-health
/// scaled max-health damage in the other.
pub fn discover_forbidden_blade_area_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeForbiddenBladeAreaRule> {
    let mut rules = items.iter()
        .filter_map(source_forbidden_blade_area_rule)
        .collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_mode_switch_melee_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeModeSwitchMeleeRule> {
    let filtered = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&filtered);
    let methods = source_method_bodies(&source);
    for (name, body) in methods.iter().filter(|(name, _)| is_legacy_hit_hook(name)) {
        let Some(mode_tag) = source_stack_boolean_tag(&source, body)
            .or_else(|| source_mode_switch_tag(&source, body)) else { continue; };
        let Some(toggle_tag) = source_mode_switch_tag(&source, body) else { continue; };
        if toggle_tag != mode_tag { continue; }
        let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
        let mut divisor = None;
        let mut target_y_min = None;
        for call in damage_call.find_iter(body) {
            let open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(body, open, '(', ')').ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            let Some(entity) = arguments.get(1).map(|value| value.trim()) else { continue; };
            let Some(value) = arguments.get(2).and_then(|value| value.trim().parse::<u32>().ok()) else { continue; };
            if value == 0 { continue; }
            let y_pattern = Regex::new(&format!(
                r"(?is)\b{}\s*\.\s*(?:field_70163_u|getY\s*\(\s*\))\s*>\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?",
                regex::escape(entity)
            )).ok()?;
            target_y_min = y_pattern.captures(body).and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f64>().ok())
                .filter(|value| value.is_finite() && *value >= -4096.0 && *value <= 4096.0);
            divisor = Some(value);
            break;
        }
        let Some(divisor) = divisor else { continue; };
        let toggle_called = source_mode_switch_tag(&source, body).is_some();
        if !toggle_called { continue; }
        let radius_pattern = Regex::new(
            r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*\)"
        ).ok()?;
        let area_radius = radius_pattern.captures(body).and_then(|capture| {
            let x = capture.get(1)?.as_str().parse::<f32>().ok()?;
            let y = capture.get(2)?.as_str().parse::<f32>().ok()?;
            let z = capture.get(3)?.as_str().parse::<f32>().ok()?;
            (x.is_finite() && y.is_finite() && z.is_finite()
                && x > 0.0 && y > 0.0 && z > 0.0
                && (x-y).abs() < 0.001 && (x-z).abs() < 0.001)
                .then_some(x)
        });
        let Some(launch_velocity_y) = Regex::new(
            r"(?is)(?:field_70181_x\s*=|setDeltaMovement\s*\([^,]+,)\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?"
        ).ok().and_then(|pattern| pattern.captures(body))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 64.0) else { continue; };
        let has_launch = Regex::new(r"(?is)field_70181_x\s*=|setDeltaMovement\s*\(")
            .ok()?.is_match(body);
        if !has_launch { continue; }
        let launch_area_radius = area_radius.filter(|_| {
            Regex::new(r"(?is)for\s*\(\s*EntityLivingBase\s+[A-Za-z_$][A-Za-z0-9_$]*\s*:")
                .ok().is_some_and(|pattern| pattern.is_match(body))
        });
        let mut player_variables = BTreeSet::<String>::new();
        let typed_player = Regex::new(
            r"(?i)\b(?:EntityPlayerMP|EntityPlayer|ServerPlayer|Player)\s+([A-Za-z_$][A-Za-z0-9_$]*)"
        ).ok()?;
        player_variables.extend(typed_player.captures_iter(&source)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        // Some handlers accept EntityLivingBase and narrow the player variable at runtime.
        let narrowed_player = Regex::new(
            r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s+instanceof\s+(?:EntityPlayerMP|EntityPlayer|ServerPlayer|Player)\b"
        ).ok()?;
        player_variables.extend(narrowed_player.captures_iter(body)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        let launch_attacker = player_variables.iter().any(|variable| {
            Regex::new(&format!(
                r"(?is)\b{}\s*\.\s*(?:field_70181_x|setDeltaMovement)",
                regex::escape(variable)
            )).ok().is_some_and(|pattern| pattern.is_match(body))
        });
        return Some(NativeModeSwitchMeleeRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            mode_tag,
            max_health_divisor: divisor,
            target_y_min,
            area_radius,
            launch_velocity_y,
            launch_area_radius,
            launch_attacker,
        });
    }
    None
}

/// Recover paired mode-switch melee behavior when a hit both toggles a boolean
/// stack tag and chooses between a max-health execution and a launch effect.
pub fn discover_mode_switch_melee_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeModeSwitchMeleeRule> {
    let mut rules = items.iter().filter_map(source_mode_switch_melee_rule).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn discover_max_health_attack_items(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
    roots: &[PathBuf],
) -> Vec<NativeMaxHealthAttackItemRule> {
    let effect_fields = discover_potion_field_registry_names(roots, class_files);
    let mut rules = Vec::new();
    for item in items {
        if source_mode_switch_melee_rule(item).is_some()
            || source_name_selection_rule(item).is_some()
        {
            continue;
        }
        let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
            &item.source_text, &item.registry_name
        ).unwrap_or_else(|| item.source_text.clone());
        let source = crate::source::java::strip_java_comments(&variant_source);
        let source_methods = source_method_bodies(&source);
        let hit_hooks = source_methods.iter()
            .filter(|(name, _)| is_legacy_hit_hook(name))
            .cloned()
            .collect::<Vec<_>>();
        if let Some((_, player_only)) = hit_hooks.iter()
            .find_map(|(_, body)| source_health_exchange_parameters(body).map(|player_only| (body, player_only))) {
            rules.push(NativeMaxHealthAttackItemRule {
                registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                    .trim().to_ascii_lowercase(),
                divisor: 1,
                multiplier: 0.0,
                hit_return_value: Some(true),
                post_hit_effects: Vec::new(),
                health_conditions: NativeMaxHealthAttackHealthConditions::default(),
                health_exchange: true,
                health_exchange_target_players_only: player_only,
                target_effect_count_multiplier: false,
                required_stack_boolean_tag: None,
                mode_toggle_tag: None,
                lifesteal_on_hit: false,
                cooldown_true_damage: None,
            });
            continue;
        }
        let source_hit_hook = hit_hooks.into_iter()
            .find_map(|(_, body)| source_max_health_attack_parameters(&body).map(|parameters| (parameters, body)));
        let health_conditions = source_hit_hook.as_ref()
            .map(|(_, body)| source_max_health_attack_health_conditions(body))
            .unwrap_or_default();
        let target_effect_count_multiplier = source_hit_hook.as_ref()
            .is_some_and(|(_, body)| source_max_health_attack_uses_target_effect_count(body));
        let required_stack_boolean_tag = source_hit_hook.as_ref()
            .and_then(|(_, body)| source_stack_boolean_tag(&source, body));
        let mode_toggle_tag = source_mode_toggle_tag(&source);
        let cooldown_true_damage = source_hit_hook.as_ref().and_then(|(_, body)| {
            source_cooldown_gated_true_damage_branch(body, &source_methods)
        });
        let source_parameters = source_hit_hook.as_ref().map(|(parameters, _)| *parameters);
        let source_divisor = source_parameters.map(|(divisor, _)| divisor);
        let mut post_hit_effects = source_hit_hook.as_ref()
            .map(|(_, body)| discover_successful_hit_effects(body, &effect_fields))
            .unwrap_or_default();
        if post_hit_effects.is_empty() {
            post_hit_effects = compiled_max_health_post_hit_effects_in_hierarchy(
                &item.class_name, class_files, &effect_fields
            );
        }
        let source_return_value = source_hit_hook.as_ref()
            .and_then(|(_, body)| source_hit_hook_constant_return(body));

        let compiled_parameters = if source_parameters.is_none() {
            compiled_max_health_attack_parameters_in_hierarchy(&item.class_name, class_files)
        } else {
            None
        };
        let compiled_return_value = if source_parameters.is_none() {
            compiled_max_health_attack_return_value_in_hierarchy(&item.class_name, class_files)
        } else {
            None
        };
        let Some((divisor, multiplier)) = source_parameters.or(compiled_parameters) else { continue; };
        rules.push(NativeMaxHealthAttackItemRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            divisor,
            multiplier,
            hit_return_value: source_return_value.or(compiled_return_value),
            post_hit_effects,
            health_conditions,
            health_exchange: false,
            health_exchange_target_players_only: false,
            target_effect_count_multiplier,
            required_stack_boolean_tag,
            mode_toggle_tag,
            lifesteal_on_hit: source_hit_hook.as_ref().is_some_and(|(_, body)| {
                source_max_health_attack_has_lifesteal(body)
            }),
            cooldown_true_damage,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn enhanced_class_returns_true(
    class_name: &str,
    method_name: &str,
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> bool {
    let simple_name = class_name.rsplit('/').next().unwrap_or(class_name);
    let class_decl = Regex::new(&format!(
        r"(?is)\bclass\s+{}\b[^{{]*\{{",
        regex::escape(simple_name)
    )).unwrap();
    let returns_true = Regex::new(r"(?is)\breturn\s+true\s*;").unwrap();

    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let source = crate::source::java::strip_java_comments(&source);
            let Some(class_match) = class_decl.find(&source) else { continue; };
            let open = class_match.end().saturating_sub(1);
            let Ok((class_body, _)) = crate::source::java::extract_balanced(&source, open, '{', '}') else { continue; };
            if source_method_bodies(&class_body).iter().any(|(name, body)| {
                name == method_name && returns_true.is_match(body)
            }) {
                return true;
            }
        }
    }

    // Compiled-only input: recognize a boolean marker method that returns true.
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        if class.this_name().is_none_or(|name| name.rsplit('/').next() != Some(simple_name)) {
            continue;
        }
        for method in class.methods.iter().filter(|method| method.name == method_name && method.descriptor.ends_with(")Z")) {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            if instructions.windows(2).any(|window| window[0].opcode == 0x04 && window[1].opcode == 0xac) {
                return true;
            }
        }
    }
    false
}

/// Recover a source mod's equipment multiplier from a method that iterates armor,
/// applies a complete-set branch, and clamps the multiplier. No source method,
/// armor class, registry prefix, or mod namespace is assumed.
/// Recover simple IMaxReducible item hooks as multiplier rules. This deliberately
/// skips cooldown/NBT side-effect methods until their state adapters are available.
#[derive(Debug, Clone)]
struct NativeHeldItemDamageChargeProfile {
    tag: String,
    maximum: u32,
    charge_per_max_health_percent: f32,
    attack_threshold: u32,
    player_target_divisor: u32,
    other_target_divisor: u32,
    multiplier_divisor: u32,
}

/// Recover a held item's normalized incoming-damage charge and its charged melee
/// release. The tag, cap, charge rate, thresholds and target divisors all come
/// from source; no registry name or Lost Infinity class name is required.
fn source_held_item_damage_charge_profile(
    source: &str,
) -> Option<NativeHeldItemDamageChargeProfile> {
    let source = crate::source::java::strip_java_comments(source);
    let methods = source_method_bodies(&source);
    let (_, reduction_body) = methods.iter()
        .find(|(name, _)| name == "reduceMaxDamage")?;

    let charge_rate = Regex::new(
        r"(?is)Math\s*\.\s*round\s*\(\s*damage\s*/\s*player\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*\*\s*(\d+(?:\.\d+)?)"
    ).ok()?.captures(reduction_body)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 10000.0)?;
    let tag = Regex::new(
        r#"(?is)(?:func_74762_e|getInteger)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(reduction_body)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())?;
    let tag_pattern = regex::escape(&tag);
    let write_pattern = Regex::new(&format!(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{tag_pattern}"\s*,"#
    )).ok()?;
    if !write_pattern.is_match(reduction_body) {
        return None;
    }
    if !Regex::new(r"(?is)newChargeTotal\s*=\s*[^;]*(?:getInteger|func_74762_e)\s*\(")
        .ok()?.is_match(reduction_body) {
        return None;
    }
    let maximum = Regex::new(
        r"(?is)if\s*\(\s*newChargeTotal\s*>\s*(\d+)\s*\)"
    ).ok()?.captures(reduction_body)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value > 0 && *value <= 1_000_000)?;
    if !Regex::new(r"(?is)newChargeTotal\s*=\s*\d+\s*;")
        .ok()?.is_match(reduction_body) {
        return None;
    }

    let (_, hit_body) = methods.iter().find(|(name, _)| {
        name.eq_ignore_ascii_case("func_77644_a")
            || name.eq_ignore_ascii_case("hitEntity")
            || name.eq_ignore_ascii_case("hurtEnemy")
    })?;
    if !write_pattern.is_match(hit_body) {
        return None;
    }
    let charge_read = Regex::new(&format!(
        r#"(?is)(?:int|Integer)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*(?:func_74762_e|getInteger)\s*\(\s*"{tag_pattern}"\s*\)"#
    )).ok()?.captures(hit_body)?;
    let charge_variable = charge_read.get(1)?.as_str();
    let threshold = Regex::new(&format!(
        r"(?is)\b{}\s*>=\s*(\d+)",
        regex::escape(charge_variable)
    )).ok()?.captures(hit_body)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value > 0)?;
    let multiplier = Regex::new(&format!(
        r"(?is)(?:int|float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*Math\s*\.\s*floorDiv\s*\(\s*{}\s*,\s*(\d+)\s*\)",
        regex::escape(charge_variable)
    )).ok()?.captures(hit_body)?;
    let multiplier_variable = multiplier.get(1)?.as_str();
    let multiplier_divisor = multiplier.get(2)?.as_str().parse::<u32>().ok()
        .filter(|value| *value > 0)?;

    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let call = damage_call.find(hit_body)?;
    let open = call.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(hit_body, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    if arguments.len() < 4 {
        return None;
    }
    let divisor_variable = arguments.get(2)?.trim();
    let multiplier_argument = arguments.get(3)?.trim();
    if !Regex::new(&format!(r"(?is)\b{}\b", regex::escape(multiplier_variable)))
        .ok()?.is_match(multiplier_argument) {
        return None;
    }
    let divisor_declaration = Regex::new(&format!(
        r"(?is)(?:int|Integer)\s+{}\s*=\s*(\d+)",
        regex::escape(divisor_variable)
    )).ok()?.captures(hit_body)?;
    let player_target_divisor = divisor_declaration.get(1)?.as_str().parse::<u32>().ok()
        .filter(|value| *value > 0)?;
    if !Regex::new(r"(?is)\btarget\s+instanceof\s+(?:EntityPlayer|Player|ServerPlayer)\b")
        .ok()?.is_match(hit_body) {
        return None;
    }
    let other_target_divisor = Regex::new(&format!(
        r"(?is)\b{}\s*=\s*(\d+)",
        regex::escape(divisor_variable)
    )).ok()?.captures_iter(hit_body).filter_map(|capture| {
        capture.get(1)?.as_str().parse::<u32>().ok()
    }).find(|value| *value != player_target_divisor)
        .filter(|value| *value > 0)?;
    if !Regex::new(&format!(
            r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{tag_pattern}"\s*,\s*0\s*\)"#
        )).ok()?.is_match(hit_body) {
        return None;
    }

    Some(NativeHeldItemDamageChargeProfile {
        tag,
        maximum,
        charge_per_max_health_percent: charge_rate,
        attack_threshold: threshold,
        player_target_divisor,
        other_target_divisor,
        multiplier_divisor,
    })
}

fn source_tooltip_damage_type_immunities(source: &str) -> Vec<String> {
    let source = crate::source::java::strip_java_comments(source);
    let methods = source_method_bodies(&source);
    let tooltip_methods = ["func_77624_a", "addInformation", "appendHoverText", "appendTooltip"];
    let string_literal = Regex::new(r#""((?:\\.|[^"\\])*)""#)
        .expect("Java string literal regex");
    let sonic_immunity = Regex::new(
        r"(?i)\b(?:immune|immunity)\b.{0,40}\bsonic\b|\bsonic\b.{0,40}\b(?:immune|immunity)\b"
    ).expect("sonic immunity description regex");
    let negated_immunity = Regex::new(
        r"(?i)\b(?:not|never|no)\b.{0,24}\b(?:immune|immunity)\b|\b(?:immune|immunity)\b.{0,24}\b(?:not|no)\b"
    ).expect("negative immunity description regex");

    let mut immunities = BTreeSet::new();
    for (_, body) in methods.iter().filter(|(name, _)| tooltip_methods.contains(&name.as_str())) {
        for capture in string_literal.captures_iter(body) {
            let Some(value) = capture.get(1).map(|value| value.as_str()) else { continue; };
            let value = value.replace("\\n", " ").replace("\\t", " ");
            if sonic_immunity.is_match(&value) && !negated_immunity.is_match(&value) {
                immunities.insert("minecraft:sonic_boom".to_owned());
            }
        }
    }
    immunities.into_iter().collect()
}

pub fn discover_held_item_reductions(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeHeldItemReductionRule> {
    let class_implements = Regex::new(
        r"(?is)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*[^{]*\bimplements\b[^{]*\bIMaxReducible\b"
    ).unwrap();
    let reduction = Regex::new(
        r"(?is)(?:newMulti\s*=\s*)?reductionMultiplier\s*-\s*(\d+(?:\.\d+)?)[fFdD]?"
    ).unwrap();
    let health_threshold = Regex::new(
        r"(?is)(?:getHealth|func_110143_aJ)\s*\(\s*\)\s*>\s*[^;{}]*(?:getMaxHealth|func_110138_aP)\s*\(\s*\)\s*/\s*(\d+(?:\.\d+)?)"
    ).unwrap();

    let mut rules = Vec::new();
    for item in items {
        if item.source_text.is_empty() || !class_implements.is_match(&item.source_text) {
            continue;
        }
        let bodies = source_method_bodies(&item.source_text);
        let Some((_, body)) = bodies.iter().find(|(name, _)| name == "reduceMaxDamage") else {
            continue;
        };
        if body.contains("showDurabilityBar") || body.contains("getTagCompound") || body.contains("lastUse") {
            continue;
        }
        let amounts = reduction.captures_iter(body)
            .filter_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value < 1.0)
            .collect::<Vec<_>>();
        if amounts.is_empty() || amounts.len() > 2 || !body.contains("return") {
            continue;
        }
        let threshold = health_threshold.captures(body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0);
        if amounts.len() == 2 && threshold.is_none() {
            continue;
        }
        if amounts.len() == 1 && threshold.is_some() {
            continue;
        }

        let charge = source_held_item_damage_charge_profile(&item.source_text);
        rules.push(NativeHeldItemReductionRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            health_threshold_fraction: threshold.map(|divisor| 1.0 / divisor),
            above_threshold_reduction: amounts[0],
            at_or_below_threshold_reduction: amounts.get(1).copied().unwrap_or(amounts[0]),
            charge_tag: charge.as_ref().map(|profile| profile.tag.clone()),
            charge_maximum: charge.as_ref().map(|profile| profile.maximum).unwrap_or(0),
            charge_per_max_health_percent: charge.as_ref()
                .map(|profile| profile.charge_per_max_health_percent).unwrap_or(0.0),
            charge_attack_threshold: charge.as_ref().map(|profile| profile.attack_threshold).unwrap_or(0),
            charge_player_target_divisor: charge.as_ref().map(|profile| profile.player_target_divisor).unwrap_or(0),
            charge_other_target_divisor: charge.as_ref().map(|profile| profile.other_target_divisor).unwrap_or(0),
            charge_multiplier_divisor: charge.as_ref().map(|profile| profile.multiplier_divisor).unwrap_or(0),
            true_damage_reduction: bodies.iter()
                .find(|(name, _)| name == "trueReduceMaxDamage")
                .and_then(|(_, body)| {
                    let values = reduction.captures_iter(body)
                        .filter_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
                        .filter(|value| value.is_finite() && *value > 0.0 && *value < 1.0)
                        .collect::<Vec<_>>();
                    (values.len() == 1
                        && body.matches("return").count() == 1
                        && !body.contains("if")
                        && !body.contains("getTagCompound")
                        && !body.contains("lastUse"))
                        .then_some(values[0])
                }),
            damage_type_immunities: source_tooltip_damage_type_immunities(&item.source_text),
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

/// Keep held-item rules even when the source mod has no recoverable custom armor set.
/// Some combat systems derive mitigation entirely from the items a player is holding.
/// Recover the source-backed reflection pattern independently for the normal and
/// true-damage IMaxNullable callbacks. More stateful callback bodies remain excluded.
pub fn discover_held_item_reactions(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeHeldItemReactionRule> {
    let implements_nullable = Regex::new(
        r"(?is)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*[^{]*\bimplements\b[^{]*\bIMaxNullable\b"
    ).unwrap();
    let radius_pattern = Regex::new(
        r"(?is)(?:func_72314_?b\s*\(\s*(?:\(double\)\s*)?|inflate\s*\(\s*)(\d+(?:\.\d+)?)"
    ).unwrap();
    let delta = Regex::new(
        r"(?is)\b(?:float|double)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*originalDamage\s*-\s*newDamage"
    ).unwrap();
    let excludes_self = Regex::new(
        r"(?is)(?:func_110124_au|getUUID)\s*\(\s*\)\s*\.equals\s*\("
    ).unwrap();
    let living_entities = Regex::new(
        r"(?is)(?:EntityLivingBase|LivingEntity)\s*\.class"
    ).unwrap();
    let returns_new_damage = Regex::new(r"(?is)\breturn\s+newDamage\s*;").unwrap();
    let reflection_call = Regex::new(
        r"(?is)\bdealTrueDamage\s*\([^,]+,\s*[A-Za-z_$][A-Za-z0-9_$]*,\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
    ).unwrap();

    let reflected_radius = |source: &str, method_name: &str| -> Option<f32> {
        let (_, body) = source_method_bodies(source).into_iter()
            .find(|(name, _)| name == method_name)?;
        if !delta.is_match(&body)
            || !excludes_self.is_match(&body)
            || !living_entities.is_match(&body)
            || !returns_new_damage.is_match(&body)
            || !reflection_call.is_match(&body)
        {
            return None;
        }
        let value = radius_pattern.captures(&body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())?;
        (value.is_finite() && value > 0.0 && value <= 256.0).then_some(value)
    };

    let mut rules = Vec::new();
    for item in items {
        if item.source_text.is_empty() || !implements_nullable.is_match(&item.source_text) {
            continue;
        }
        let normal_radius = reflected_radius(&item.source_text, "nullableReaction");
        let true_radius = reflected_radius(&item.source_text, "trueNullableReaction");
        if normal_radius.is_none() && true_radius.is_none() {
            continue;
        }
        rules.push(NativeHeldItemReactionRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            reflected_damage_radius: normal_radius.unwrap_or(0.0),
            true_damage_reflected_damage_radius: true_radius,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn merge_held_item_reactions(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeHeldItemReactionRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() {
        return plan;
    }
    let mut plan = plan.unwrap_or_default();
    plan.held_item_reactions.append(&mut rules);
    plan.held_item_reactions.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    plan.held_item_reactions.dedup_by(|left, right| left.registry_name == right.registry_name);
    Some(plan)
}

/// Recover expiring entity bindings stored on held items and used by custom
/// max-health damage to reject attacks from a bound attacker. The source must
/// show entity-id capture, timestamp capture, and a matching expiry comparison.
pub fn discover_bound_target_damage_restrictions(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeBoundTargetDamageRestrictionRule> {
    let entity_id_local = Regex::new(
        r"(?is)\b(?:int|var)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*(?:func_145782_y|getId)\s*\(\s*\)\s*;"
    ).unwrap();
    let id_write = Regex::new(
        r#"(?is)(?:func_74768_a|putInt)\s*\(\s*["']([^"']+)["']\s*,\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"#
    ).unwrap();
    let time_write = Regex::new(
        r#"(?is)(?:func_74772_a|putLong)\s*\(\s*["']([^"']+)["']\s*,\s*System\.currentTimeMillis\s*\(\s*\)\s*\)"#
    ).unwrap();
    let expiry_check = Regex::new(
        r#"(?is)System\.currentTimeMillis\s*\(\s*\)\s*<\s*[A-Za-z_$][A-Za-z0-9_$]*\.(?:func_74763_f|getLong)\s*\(\s*["']([^"']+)["']\s*\)\s*\+\s*(\d+)(?:L|l)?"#
    ).unwrap();

    let mut rules = Vec::new();
    for item in items {
        let source = item.source_text.as_str();
        if source.trim().is_empty() { continue; }
        let id_locals = entity_id_local.captures_iter(source)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        if id_locals.is_empty() { continue; }
        let id_tags = id_write.captures_iter(source)
            .filter(|capture| capture.get(2).is_some_and(|value| id_locals.contains(value.as_str())))
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        let time_tags = time_write.captures_iter(source)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        let expiries = expiry_check.captures_iter(source)
            .filter_map(|capture| Some((
                capture.get(1)?.as_str().to_owned(),
                capture.get(2)?.as_str().parse::<u64>().ok()?,
            )))
            .collect::<BTreeMap<_, _>>();
        let mut paired_ids = Vec::new();
        let mut paired_times = Vec::new();
        for id_tag in id_tags {
            let Some(suffix) = id_tag.strip_prefix("id") else { continue; };
            let time_tag = format!("time{suffix}");
            if time_tags.contains(&time_tag) {
                paired_ids.push(id_tag);
                paired_times.push(time_tag);
            }
        }
        let windows = expiries.iter()
            .filter(|(tag, _)| time_tags.contains(*tag))
            .map(|(_, window)| *window)
            .collect::<BTreeSet<_>>();
        if paired_ids.is_empty() || windows.len() != 1 { continue; }
        let Some(expiry_millis) = windows.first().copied().filter(|value| *value > 0) else { continue; };
        rules.push(NativeBoundTargetDamageRestrictionRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            entity_id_tags: paired_ids,
            timestamp_tags: paired_times,
            expiry_millis,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn merge_bound_target_damage_restrictions(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeBoundTargetDamageRestrictionRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() { return plan; }
    let mut plan = plan.unwrap_or_default();
    plan.bound_target_restrictions.append(&mut rules);
    plan.bound_target_restrictions.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    plan.bound_target_restrictions.dedup_by(|left, right| left.registry_name == right.registry_name);
    Some(plan)
}

pub fn merge_held_item_reductions(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeHeldItemReductionRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() {
        return plan;
    }
    let mut plan = plan.unwrap_or_default();
    plan.held_item_reductions.append(&mut rules);
    plan.held_item_reductions.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    plan.held_item_reductions.dedup_by(|left, right| left.registry_name == right.registry_name);
    Some(plan)
}

fn simple_java_class_name(value: &str) -> &str {
    value.rsplit(['/', '.']).next().unwrap_or(value)
}

fn class_is_derived_from(
    class_name: &str,
    base_class: &str,
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> bool {
    let target = simple_java_class_name(base_class);
    let child = simple_java_class_name(class_name);
    if child == target { return true; }

    let parents = class_parent_map(roots, class_files);

    let mut current = child.to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..32 {
        if !visited.insert(current.clone()) { break; }
        let Some(parent) = parents.get(&current) else { break; };
        if parent == target { return true; }
        current = parent.clone();
    }
    false
}

fn class_parent_map(
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> std::sync::Arc<BTreeMap<String, String>> {
    use std::hash::{Hash, Hasher};
    use std::sync::{Arc, Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<std::collections::HashMap<u64, Arc<BTreeMap<String, String>>>>> = OnceLock::new();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    roots.hash(&mut hasher);
    for (name, path) in class_files { name.hash(&mut hasher); path.hash(&mut hasher); }
    let key = hasher.finish();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(found) = cache.lock().unwrap().get(&key) { return found.clone(); }
    let declaration = Regex::new(
        r"(?is)\bclass\s+([A-Za-z_$][A-Za-z0-9_$]*)(?:\s+extends\s+([A-Za-z0-9_$.]+))?"
    ).unwrap();
    let mut parents = BTreeMap::<String, String>::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let source = crate::source::java::strip_java_comments(&source);
            for capture in declaration.captures_iter(&source) {
                let (Some(class_name), Some(parent_name)) = (capture.get(1), capture.get(2)) else { continue; };
                parents.insert(
                    class_name.as_str().to_owned(),
                    simple_java_class_name(parent_name.as_str()).to_owned(),
                );
            }
        }
    }

    // Compiled-only classes expose their direct superclass in the class-file header.
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let (Some(name), Some(parent)) = (class.this_name(), class.super_name()) else { continue; };
        parents.insert(
            simple_java_class_name(name).to_owned(),
            simple_java_class_name(parent).to_owned(),
        );
    }

    let parents = Arc::new(parents);
    cache.lock().unwrap().insert(key, parents.clone());
    parents
}

fn compiled_equipment_reduction_candidate(
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<(f32, f32, f32, f32, f32, String, Option<String>)> {
    let mut best = None::<(f32, f32, f32, f32, f32, String, Option<String>)>;
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            let mut calls = Vec::<(String, String, String)>::new();
            let mut instance_types = Vec::<String>::new();
            let mut float_constants = Vec::<(usize, f32)>::new();
            let mut max_call_offsets = BTreeSet::new();

            for instruction in &instructions {
                match instruction.opcode {
                    0xb6..=0xb9 if instruction.operands.len() >= 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let Some(reference) = class.member_reference(index) {
                            if reference.0 == "java/lang/Math" && reference.1 == "max" {
                                max_call_offsets.insert(instruction.offset);
                            }
                            calls.push(reference);
                        }
                    }
                    0xc1 if instruction.operands.len() == 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let Some(name) = class.class_name(index) {
                            instance_types.push(name.rsplit('/').next().unwrap_or(name).to_owned());
                        }
                    }
                    0x12 if instruction.operands.len() == 1 => {
                        if let Some(crate::bytecode::ConstantValue::Float(value)) = class.constant(instruction.operands[0] as u16) {
                            float_constants.push((instruction.offset, value));
                        }
                    }
                    0x13 if instruction.operands.len() == 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let Some(crate::bytecode::ConstantValue::Float(value)) = class.constant(index) {
                            float_constants.push((instruction.offset, value));
                        }
                    }
                    0x0b => float_constants.push((instruction.offset, 0.0)),
                    0x0c => float_constants.push((instruction.offset, 1.0)),
                    0x0d => float_constants.push((instruction.offset, 2.0)),
                    _ => {}
                }
            }

            let has_armor_inventory = calls.iter().any(|(_, name, _)| {
                matches!(name.as_str(), "getArmorInventoryList" | "getArmorSlots" | "func_184193_aE" | "armorSlots")
            });
            let has_complete_set = calls.iter().any(|(_, name, _)| {
                matches!(name.as_str(), "isWearingAnySet" | "isWearingFullSet" | "hasFullSet" | "hasCompleteSet" | "isFullSet")
            });
            let Some(base_class) = instance_types.first().cloned() else { continue; };
            if !has_armor_inventory || !has_complete_set || max_call_offsets.is_empty() { continue; }

            let mut reductions = Vec::new();
            for (offset, value) in &float_constants {
                if !value.is_finite() || *value <= 0.0 || *value >= 1.0 { continue; }
                let Some(index) = instructions.iter().position(|instruction| instruction.offset == *offset) else { continue; };
                if instructions.iter().skip(index + 1).take(3).any(|instruction| instruction.opcode == 0x66) {
                    reductions.push(*value);
                }
            }
            reductions.sort_by(f32::total_cmp);
            reductions.dedup_by(|left, right| (*left - *right).abs() < 0.000001);
            if reductions.len() < 2 { continue; }

            let Some(minimum) = float_constants.iter().find_map(|(offset, value)| {
                if (*value - 0.2).abs() > 0.0001 { return None; }
                max_call_offsets.iter().any(|call_offset| call_offset > offset && call_offset - offset <= 16)
                    .then_some(*value)
            }) else { continue; };

            let enhanced_method = calls.iter().find_map(|(_, name, _)| {
                let lower = name.to_ascii_lowercase();
                ["prime", "enhanced", "upgraded", "elite", "advanced"]
                    .iter().any(|marker| lower.contains(marker))
                    .then(|| name.clone())
            });
            let score = reductions.len() as f32 + if enhanced_method.is_some() { 2.0 } else { 0.0 };
            if best.as_ref().is_none_or(|(old_score, ..)| score > *old_score) {
                best = Some((
                    score, reductions[0], reductions[1],
                    *reductions.last().unwrap_or(&reductions[1]),
                    minimum, base_class, enhanced_method
                ));
            }
        }
    }
    best.map(|(score, per_piece, normal_bonus, enhanced_bonus, minimum, base_class, method)| {
        (score, per_piece, normal_bonus, enhanced_bonus, minimum, base_class, method)
    })
}

/// Recover a source mod's equipment multiplier from a method that iterates armor,
/// checks a custom armor base type, applies a complete-set branch, and clamps the
/// result. Registry names and the base class are both discovered from source/bytecode.
pub fn discover_equipment_damage_reduction(
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
    sets: &[NativeArmorSetReductionInput],
) -> Option<NativeEquipmentReductionPlan> {
    let armor_inventory = Regex::new(
        r"(?i)(?:getArmorInventoryList|getArmorSlots|func_184193_aE|armorSlots)"
    ).unwrap();
    let complete_set = Regex::new(
        r"(?i)(?:isWearingAnySet|isWearingFullSet|hasFullSet|hasCompleteSet|isFullSet)"
    ).unwrap();
    let armor_base_type = Regex::new(r"(?i)\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$.]*)").unwrap();
    let subtract = Regex::new(r"(?i)-=\s*(\d+(?:\.\d+)?)[fFdD]?").unwrap();
    let floor = Regex::new(
        r"(?is)Math\s*\.\s*max\s*\(\s*[^,]+,\s*(\d*\.\d+)\s*[fF]?\s*\)"
    ).unwrap();
    let method_call = Regex::new(r"(?i)\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\(").unwrap();

    let mut candidate: Option<(f32, f32, f32, f32, f32, String, Option<String>)> = None;
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            for (_, body) in source_method_bodies(&source) {
                if !armor_inventory.is_match(&body)
                    || !complete_set.is_match(&body)
                { continue; }
                let Some(base_class) = armor_base_type.captures(&body)
                    .and_then(|capture| capture.get(1))
                    .map(|value| value.as_str().to_owned())
                else { continue; };
                let Some(minimum) = floor.captures(&body)
                    .and_then(|capture| capture.get(1))
                    .and_then(|value| value.as_str().parse::<f32>().ok())
                else { continue; };

                let mut reductions = subtract.captures_iter(&body)
                    .filter_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
                    .filter(|value| value.is_finite() && *value > 0.0 && *value < 1.0)
                    .collect::<Vec<_>>();
                reductions.sort_by(f32::total_cmp);
                reductions.dedup_by(|left, right| (*left - *right).abs() < 0.000001);
                if reductions.len() < 2 { continue; }

                let per_piece = reductions[0];
                let normal_bonus = reductions.get(1).copied().unwrap_or(per_piece);
                let enhanced_bonus = reductions.last().copied().unwrap_or(normal_bonus);
                let enhanced_method = method_call.captures_iter(&body).find_map(|capture| {
                    let name = capture.get(1)?.as_str();
                    let lower = name.to_ascii_lowercase();
                    ["prime", "enhanced", "upgraded", "elite", "advanced"]
                        .iter().any(|marker| lower.contains(marker))
                        .then(|| name.to_owned())
                });
                let score = reductions.len() as f32 + if enhanced_method.is_some() { 2.0 } else { 0.0 };
                if candidate.as_ref().is_none_or(|(old_score, ..)| score > *old_score) {
                    candidate = Some((
                        score, per_piece, normal_bonus, enhanced_bonus, minimum,
                        base_class, enhanced_method
                    ));
                }
            }
        }
    }

    let candidate = candidate.or_else(|| compiled_equipment_reduction_candidate(class_files));
    let (_, per_piece_reduction, normal_set_bonus, enhanced_set_bonus, minimum_multiplier, base_class, enhanced_method) =
        candidate?;

    let mut armor_piece_ids = BTreeSet::new();
    let mut enhanced_piece_ids = BTreeSet::new();
    let mut armor_sets = Vec::new();
    for set in sets {
        let mut valid_pieces = Vec::<(String, String)>::new();
        for (registry_name, piece_class) in set.registry_names.iter().zip(set.piece_classes.iter()) {
            if !class_is_derived_from(piece_class, &base_class, roots, class_files) { continue; }
            let id = registry_name.rsplit(':').next().unwrap_or(registry_name)
                .trim().to_ascii_lowercase();
            if id.is_empty() { continue; }
            armor_piece_ids.insert(id.clone());
            if enhanced_method.as_deref().is_some_and(|method| {
                enhanced_class_returns_true(piece_class, method, roots, class_files)
            }) {
                enhanced_piece_ids.insert(id.clone());
            }
            valid_pieces.push((id, piece_class.clone()));
        }
        let mut registry_names = valid_pieces.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>();
        registry_names.sort();
        registry_names.dedup();
        if registry_names.len() == 4 {
            armor_sets.push(NativeArmorSetReductionRule { registry_names });
        }
    }

    if armor_piece_ids.is_empty() || armor_sets.is_empty() { return None; }
    Some(NativeEquipmentReductionPlan {
        per_piece_reduction,
        normal_set_bonus,
        enhanced_set_bonus,
        minimum_multiplier,
        armor_piece_ids: armor_piece_ids.into_iter().collect(),
        enhanced_piece_ids: enhanced_piece_ids.into_iter().collect(),
        armor_sets,
        held_item_reductions: Vec::new(),
        held_item_reactions: Vec::new(),
        nullable_projectile_reactions: Vec::new(),
        bound_target_restrictions: Vec::new(),
        armor_set_auras: Vec::new(),
    })
}

fn aura_health_fractions(expression: &str) -> Option<(f32, Option<f32>)> {
    let regex = Regex::new(
        r"(?is)(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(?:\(float\)\s*)?\(?\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\?\s*)?(\d+(?:\.\d+)?)(?:\s*:\s*(\d+(?:\.\d+)?))?"
    ).ok()?;
    let capture = regex.captures(expression)?;
    let low = capture.get(1)?.as_str().parse::<f32>().ok()?;
    if let Some(high) = capture.get(2).and_then(|value| value.as_str().parse::<f32>().ok()) {
        (low > 0.0 && high > 0.0).then_some((1.0 / high, Some(1.0 / low)))
    } else {
        (low > 0.0).then_some((1.0 / low, None))
    }
}

fn aura_damage_divisors(expression: &str) -> Option<(u32, Option<u32>)> {
    let regex = Regex::new(r"(?is)\?\s*(\d+)\s*:\s*(\d+)").ok()?;
    if let Some(capture) = regex.captures(expression) {
        let low = capture.get(1)?.as_str().parse::<u32>().ok()?;
        let high = capture.get(2)?.as_str().parse::<u32>().ok()?;
        return (low > 0 && high > 0).then_some((high, Some(low)));
    }
    let regex = Regex::new(r"^\s*(\d+)\s*$").ok()?;
    let value = regex.captures(expression)?.get(1)?.as_str().parse::<u32>().ok()?;
    (value > 0).then_some((value, None))
}

fn recover_armor_set_aura(source: &str, registry_names: &[String]) -> Option<NativeArmorSetAuraRule> {
    let source = crate::source::java::strip_java_comments(source);
    let interval = Regex::new(r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)\s*==\s*0").ok()?;
    let radius = Regex::new(
        r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*\)"
    ).ok()?;
    let threshold = Regex::new(
        r"(?is)(?:func_110143_aJ|getHealth)\s*\(\s*\)\s*<=\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(?:\(float\)\s*)?(\d+(?:\.\d+)?)"
    ).ok()?;
    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let heal_call = Regex::new(r"(?is)Math\s*\.\s*min\s*\(").ok()?;
    let players_only = Regex::new(
        r"(?is)\bfor\s*\(\s*(?:EntityPlayer|ServerPlayer|Player)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*:"
    ).ok()?;

    for (_, body) in source_method_bodies(&source) {
        if !damage_call.is_match(&body) { continue; }
        let Some(ticks) = interval.captures(&body)
            .and_then(|c| c.get(1)).and_then(|v| v.as_str().parse::<u32>().ok())
            .filter(|v| *v > 0 && *v <= 1200) else { continue; };
        let Some(r) = radius.captures(&body) else { continue; };
        let (Some(x),Some(y),Some(z)) = (r.get(1),r.get(2),r.get(3)) else { continue; };
        let (Ok(x),Ok(y),Ok(z)) = (x.as_str().parse::<f32>(),y.as_str().parse::<f32>(),z.as_str().parse::<f32>()) else { continue; };
        if [x,y,z].iter().any(|v| !v.is_finite() || *v <= 0.0 || *v > 256.0) { continue; }

        let mut damage_expr = None;
        for call in damage_call.find_iter(&body) {
            let open = call.end().checked_sub(1)?;
            let (args,_) = crate::source::java::extract_balanced(&body,open,'(',')').ok()?;
            let args = crate::source::java::split_top_level(&args,',');
            if args.len() >= 3 { damage_expr = args.last().map(|v| v.trim().to_owned()); break; }
        }
        let Some(damage_expr) = damage_expr else { continue; };
        let (damage_high,damage_low) = aura_damage_divisors(&damage_expr)?;
        let threshold = threshold.captures(&body).and_then(|c| c.get(1))
            .and_then(|v| v.as_str().parse::<f32>().ok())
            .and_then(|v| (v > 0.0).then_some(1.0/v));
        if damage_low.is_some() && threshold.is_none() { continue; }

        let Some(heal) = heal_call.find(&body) else { continue; };
        let open = heal.end().checked_sub(1)?;
        let (heal_body,_) = crate::source::java::extract_balanced(&body,open,'(',')').ok()?;
        let args = crate::source::java::split_top_level(&heal_body,',');
        if args.len() != 2 { continue; }
        let Some((heal_high,heal_low)) = aura_health_fractions(&args[0]) else { continue; };
        let Some((cap_high,cap_low)) = aura_health_fractions(&args[1]) else { continue; };
        if heal_low.is_some() != threshold.is_some() || cap_low.is_some() != threshold.is_some() { continue; }

        let mut ids = registry_names.iter().map(|v| v.rsplit(':').next().unwrap_or(v).trim().to_ascii_lowercase())
            .filter(|v| !v.is_empty()).collect::<Vec<_>>();
        ids.sort(); ids.dedup();
        if ids.len() != 4 { continue; }
        return Some(NativeArmorSetAuraRule {
            registry_names: ids,
            interval_ticks: ticks,
            radius_x: x, radius_y: y, radius_z: z,
            target_players_only: players_only.is_match(&body),
            damage_divisor_above_threshold: damage_high,
            damage_divisor_below_threshold: damage_low,
            health_threshold_fraction: threshold,
            heal_per_target_above_fraction: heal_high,
            heal_per_target_below_fraction: heal_low,
            heal_cap_above_fraction: cap_high,
            heal_cap_below_fraction: cap_low,
        });
    }
    None
}

/// Recover full-set aura handlers from armor piece source; runtime set identity is
/// determined by all four registered item IDs, not by the original class name.
pub fn discover_armor_set_auras(inputs: &[NativeArmorSetAuraInput]) -> Vec<NativeArmorSetAuraRule> {
    let mut output = Vec::new();
    for input in inputs {
        let mut seen = BTreeSet::new();
        for source in &input.source_texts {
            if source.trim().is_empty() || !seen.insert(source) { continue; }
            if let Some(rule) = recover_armor_set_aura(source,&input.registry_names) {
                output.push(rule);
                break;
            }
        }
    }
    output.sort_by(|a,b| a.registry_names.cmp(&b.registry_names));
    output.dedup_by(|a,b| a.registry_names == b.registry_names);
    output
}

pub fn merge_armor_set_auras(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeArmorSetAuraRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() { return plan; }
    let mut plan = plan.unwrap_or_default();
    plan.armor_set_auras.append(&mut rules);
    plan.armor_set_auras.sort_by(|a,b| a.registry_names.cmp(&b.registry_names));
    plan.armor_set_auras.dedup_by(|a,b| a.registry_names == b.registry_names);
    Some(plan)
}
]).next().unwrap_or(&candidate.class_name) == class
        }));
        let negative_helper = methods.iter().find(|(name, _)| name == "isBadPotion")
            .map(|(_, helper)| helper.as_str()).unwrap_or("");
        let recognizes_negative = negative_helper.contains("isBadEffect")
            || negative_helper.contains("func_76398_f")
            || negative_helper.contains("negativeLostEffect");
        let filters_incoming = incoming_negative_pattern.is_match(body);
        let collects_existing = active_effects_pattern.is_match(body)
            && collected_negative_pattern.is_match(body)
            && append_removed_pattern.is_match(body);
        let removes_random = random_pick_pattern.is_match(body) && remove_effect_pattern.is_match(body);
        let supported = mode_tag.is_some() && required_mode.is_some() && paired_item.is_some()
            && recognizes_negative && filters_incoming && collects_existing && removes_random
            && hand_off_pattern.is_match(body) && paired_main_pattern.is_match(body);
        if !supported {
            warnings.push(format!(
                "{} implements IPotionReactive, but potionAddReaction is not the supported paired offhand random-negative-effect cleanup pattern.",
                item.class_name
            ));
            continue;
        }
        let paired_item = paired_item.unwrap();
        rules.push(NativePotionAddReactionRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            paired_item_registry_name: paired_item.registry_name.rsplit(':').next()
                .unwrap_or(&paired_item.registry_name).trim().to_ascii_lowercase(),
            mode_tag: mode_tag.unwrap(),
            required_mode: required_mode.unwrap(),
            requires_offhand: true,
            incoming_effect_must_be_negative: true,
            remove_random_negative_effect: true,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    warnings.sort();
    warnings.dedup();
    (rules, warnings)
}

/// Recover potion effects applied directly by registered melee item hit hooks.
/// This remains separate from max-health attacks because ordinary melee weapons
/// can apply effects without calling the converter's IMaxAttack API.
pub fn discover_melee_potion_effect_items(
    items: &[NativeHeldItemReductionInput],
    effect_fields: &BTreeMap<String, String>,
) -> Vec<NativeMeleePotionEffectRule> {
    let application = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:addPotionEffect|addEffect|func_70690_d)\s*\(\s*new\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(\d+)\s*(?:,\s*(\d+)\s*)?"
    ).unwrap();
    let living_declaration = Regex::new(
        r"(?is)\b(?:EntityLivingBase|LivingEntity)\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).unwrap();
    let mut rules = Vec::new();
    for item in items {
        if item.source_text.trim().is_empty() { continue; }
        let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
            &item.source_text, &item.registry_name
        ).unwrap_or_else(|| item.source_text.clone());
        let source = crate::source::java::strip_java_comments(&variant_source);
        let living_names = living_declaration.captures_iter(&source)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        if living_names.is_empty() { continue; }
        for (method_name, body) in source_method_bodies(&source) {
            if !is_legacy_hit_hook(&method_name) { continue; }
            if body.contains("dealTrueDamage") {
                let removals = Regex::new(
                    r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:func_184589_d|removePotionEffect|removeEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"
                ).unwrap();
                for removal in removals.captures_iter(&body) {
                    let Some(receiver) = removal.get(1).map(|value| value.as_str()) else { continue; };
                    if !living_names.contains(receiver) { continue; }
                    let Some(field) = removal.get(2).map(|value| value.as_str()) else { continue; };
                    let Some(effect_registry_name) = effect_fields.get(field) else { continue; };
                    let level_pattern = Regex::new(&format!(
                        r"(?is)\b(?:int|float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70660_b|getActivePotionEffect|getEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*\)\s*\.\s*(?:func_76458_c|getAmplifier)\s*\(\s*\)\s*\+\s*1",
                        regex::escape(field)
                    ));
                    let Some(level_variable) = level_pattern.ok()
                        .and_then(|pattern| pattern.captures(&body))
                        .and_then(|capture| capture.get(1))
                        .map(|value| value.as_str().to_owned()) else { continue; };
                    let Some(call) = Regex::new(r"(?is)\bdealTrueDamage\s*\(").ok()
                        .and_then(|pattern| pattern.find(&body)) else { continue; };
                    let Some(open) = call.end().checked_sub(1) else { continue; };
                    let Ok((arguments, _)) = crate::source::java::extract_balanced(&body, open, '(', ')') else { continue; };
                    let arguments = crate::source::java::split_top_level(&arguments, ',');
                    let Some(amount) = arguments.get(2) else { continue; };
                    if !amount.contains(&level_variable) { continue; }
                    let Some(denominator) = Regex::new(
                        r"(?is)(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(\d+(?:\.\d+)?)"
                    ).ok().and_then(|pattern| pattern.captures(amount))
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().parse::<f32>().ok())
                        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1000.0) else { continue; };
                    rules.push(NativeMeleePotionEffectRule {
                        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                            .trim().to_ascii_lowercase(),
                        effect_registry_name: effect_registry_name.clone(),
                        duration_ticks: 0,
                        amplifier: 0,
                        consumes_effect: true,
                        true_damage_per_effect_level: Some(1.0 / denominator),
                    });
                }
            }
            for capture in application.captures_iter(&body) {
                let Some(receiver) = capture.get(1).map(|value| value.as_str()) else { continue; };
                if !living_names.contains(receiver) { continue; }
                let Some(field) = capture.get(2).map(|value| value.as_str()) else { continue; };
                let Some(effect_registry_name) = effect_fields.get(field) else { continue; };
                let Some(duration_ticks) = capture.get(3).and_then(|value| value.as_str().parse::<u32>().ok()) else { continue; };
                let amplifier = capture.get(4)
                    .and_then(|value| value.as_str().parse::<u32>().ok()).unwrap_or(0);
                if duration_ticks == 0 || duration_ticks > 20 * 60 * 60 * 24 {
                    continue;
                }
                rules.push(NativeMeleePotionEffectRule {
                    registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                        .trim().to_ascii_lowercase(),
                    effect_registry_name: effect_registry_name.clone(),
                    duration_ticks,
                    amplifier: amplifier.min(255),
                    consumes_effect: false,
                    true_damage_per_effect_level: None,
                });
            }
        }
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name)
        .then(left.effect_registry_name.cmp(&right.effect_registry_name)));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name
        && left.effect_registry_name == right.effect_registry_name);
    rules
}

/// Read a color/variant-specific max-health percentage and health threshold
/// from the filtered tooltip text. The values are generic and can drive any
/// source-discovered weapon action that has this tooltip convention.
pub(crate) fn source_tooltip_max_health_attack_profile(
    variant_source: &str,
) -> Option<(f32, NativeMaxHealthAttackHealthConditions)> {
    let damage_percent = Regex::new(
        r"(?is)Deal\s+(\d+(?:\.\d+)?)\s*%\s+Max\s+Health\s+Damage"
    ).ok()?.captures(variant_source).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 500.0)?;
    let mut conditions = NativeMaxHealthAttackHealthConditions::default();
    let patterns = [
        (r"(?is)While\s+Above\s+(\d+(?:\.\d+)?)\s*%\s+Life", 0u8),
        (r"(?is)While\s+Below\s+(\d+(?:\.\d+)?)\s*%\s+Life", 1u8),
        (r"(?is)To\s+Targets\s+Above\s+(\d+(?:\.\d+)?)\s*%\s+Health", 2u8),
        (r"(?is)To\s+Targets\s+Below\s+(\d+(?:\.\d+)?)\s*%\s+Health", 3u8),
    ];
    for (pattern, kind) in patterns {
        if let Some(value) = Regex::new(pattern).ok()?.captures(variant_source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && (0.0..=100.0).contains(value))
        {
            let fraction = value / 100.0;
            match kind {
                0 => conditions.attacker_health_min_fraction = Some(fraction),
                1 => conditions.attacker_health_max_fraction = Some(fraction),
                2 => conditions.target_health_min_fraction = Some(fraction),
                3 => conditions.target_health_max_fraction = Some(fraction),
                _ => {}
            }
        }
    }
    Some((damage_percent, conditions))
}

fn source_right_click_effect_level_profile(
    source: &str,
    damage_source: &str,
    effect_registry_names: &BTreeMap<String, String>,
) -> Option<(String, i32, i32, u32)> {
    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?.find(damage_source)?;
    let open = damage_call.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(damage_source, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    let multiplier_expression = arguments.get(3)?.trim();
    let variable = Regex::new(
        r"(?is)^(?:\(\s*(?:float|double|int)\s*\)\s*)?([A-Za-z_$][A-Za-z0-9_$]*)$"
    ).ok()?.captures(multiplier_expression)?.get(1)?.as_str().to_owned();

    let field_assignment = Regex::new(&format!(
        r"(?is)\b{}\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70660_b|getActivePotionEffect|getEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\.\s*(?:func_76458_c|getAmplifier)\s*\(\s*\)\s*\+\s*(\d+)",
        regex::escape(&variable)
    )).ok()?;
    let assignment = field_assignment.captures(source)?;
    let field = assignment.get(1)?.as_str();
    let offset = assignment.get(2)?.as_str().parse::<i32>().ok()
        .filter(|value| (-32..=32).contains(value))?;
    let effect_id = effect_registry_names.get(field)?.clone();

    let initial_level = Regex::new(&format!(
        r"(?is)\b(?:int|Integer)\s+{}\s*=\s*(\d+)\s*;",
        regex::escape(&variable)
    )).ok()?.captures(source)?
        .get(1)?.as_str().parse::<i32>().ok()
        .filter(|value| (0..=255).contains(value))?;

    let effect_check = Regex::new(&format!(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70644_a|isPotionActive|hasEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*\)",
        regex::escape(field)
    )).ok()?;
    if !effect_check.is_match(source) { return None; }

    let effect_apply = Regex::new(&format!(
        r"(?is)\bnew\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*,\s*(\d+)\s*,\s*{}\s*\)",
        regex::escape(field), regex::escape(&variable)
    )).ok()?;
    let duration = effect_apply.captures(source)?.get(1)?.as_str().parse::<u32>().ok()
        .filter(|value| (1..=72_000).contains(value))?;
    Some((effect_id, offset, initial_level, duration))
}

pub(crate) fn source_right_click_max_health_rule(
    item: &NativeHeldItemReductionInput,
    effect_registry_names: &BTreeMap<String, String>,
) -> Option<NativeRightClickMaxHealthRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, use_body) = methods.iter()
        .find(|(name, _)| is_legacy_item_use_hook(name))?;
    let trace_pattern = Regex::new(r"(?is)\b(?:standardFXTrace|entityTrace)\s*\(").ok()?;
    let trace = trace_pattern.find(use_body)?;
    let open = trace.end().checked_sub(1)?;
    let (trace_args, _) = crate::source::java::extract_balanced(use_body, open, '(', ')').ok()?;
    let trace_args = crate::source::java::split_top_level(&trace_args, ',');
    let range = trace_args.get(2)?.trim().parse::<f32>().ok()?;
    if !range.is_finite() || range <= 0.0 || range > 4096.0 { return None; }

    let damage_source = if Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?.is_match(use_body) {
        use_body.as_str()
    } else {
        let helper_name = Regex::new(
            r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\("
        ).ok()?.captures_iter(use_body).find_map(|capture| {
            let name = capture.get(1)?.as_str();
            methods.iter().any(|(method, body)| {
                method == name && Regex::new(r"(?is)\bdealMaxHealth\s*\(")
                    .is_ok_and(|pattern| pattern.is_match(body))
            }).then_some(name)
        })?;
        methods.iter().find(|(name, _)| name == helper_name)?.1.as_str()
    };

    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let mut divisor = None;
    for call in damage_call.find_iter(damage_source) {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(damage_source, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        divisor = arguments.get(2).and_then(|value| value.trim().parse::<u32>().ok())
            .filter(|value| *value > 0);
        if divisor.is_some() { break; }
    }
    let divisor = divisor?;
    let target_effect_count_multiplier = source_max_health_attack_uses_target_effect_count(damage_source);
    let effect_level_profile = source_right_click_effect_level_profile(
        &source, damage_source, effect_registry_names
    );

    let mode_tag = source_stack_boolean_tag(&source, use_body);
    let require_bar_hidden = Regex::new(
        r"(?is)!\s*(?:this\s*\.\s*)?showDurabilityBar\s*\("
    ).ok()?.is_match(use_body);
    let required_stack_boolean_value = mode_tag.as_ref().and_then(|_| {
        let negated = Regex::new(
            r"(?is)!\s*(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
        ).ok()?;
        let positive = Regex::new(
            r"(?is)(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
        ).ok()?;
        if negated.is_match(use_body) { Some(false) }
        else if positive.is_match(use_body) { Some(true) }
        else { None }
    });

    // Match call sites independently. A greedy argument pattern can consume
    // several adjacent calls in a condition or statement and skip the actual
    // helper which builds the chained-target search volume.
    let chain_helper = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\("
    ).ok()?.captures_iter(use_body).find_map(|capture| {
        let name = capture.get(1)?.as_str();
        methods.iter().any(|(method, body)| {
            method == name && Regex::new(r"(?is)func_177982_a|inflate\s*\(")
                .is_ok_and(|pattern| pattern.is_match(body))
        }).then_some(name)
    });
    let (chain_extra_targets, chain_radius) = if let Some(helper) = chain_helper {
        let body = methods.iter().find(|(name, _)| name == helper)?.1.as_str();
        let count = Regex::new(r"(?is)<\s*(\d+)\s*;\s*\+\+")
            .ok()?.captures(body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0 && *value <= 32)?;
        let radius = Regex::new(
            r"(?is)func_177982_a\s*\(\s*-\s*(\d+)\s*,\s*-\s*(\d+)\s*,\s*-\s*(\d+)\s*\)"
        ).ok()?.captures(body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 128.0)
            .unwrap_or(10.0);
        (count, radius)
    } else {
        (0, 0.0)
    };

    let cooldown_millis = Regex::new(
        r"(?is)\bprotected\s+int\s+getCooldown\s*\(\s*\)\s*\{"
    ).ok()?.captures(&source).and_then(|capture| {
        let full = capture.get(0)?;
        let open = full.end().checked_sub(1)?;
        let (body, _) = crate::source::java::extract_balanced(&source, open, '{', '}').ok()?;
        Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()?
            .captures(&body)?.get(1)?.as_str().parse::<u32>().ok()
    }).unwrap_or(0);
    let cooldown_ticks = cooldown_millis.saturating_add(49) / 50;
    let lives_pattern = Regex::new(r"(?is)\btakeawayNumLives\s*\(\s*(\d+)\s*\)").ok()?;
    let target_lives_to_remove = [use_body.as_str(), damage_source].into_iter()
        .find_map(|body| lives_pattern.captures_iter(body).last()
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| (1..=100).contains(value)));
    let (tooltip_percent, health_conditions) =
        source_tooltip_max_health_attack_profile(&source)
            .unwrap_or((0.0, NativeMaxHealthAttackHealthConditions::default()));
    let (divisor, damage_multiplier) = if effect_level_profile.is_some() {
        (divisor, 1.0)
    } else if tooltip_percent > 0.0 {
        (100, tooltip_percent)
    } else {
        (divisor, 1.0)
    };
    Some(NativeRightClickMaxHealthRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        divisor,
        damage_multiplier,
        health_conditions,
        range,
        cooldown_ticks,
        target_effect_count_multiplier,
        required_stack_boolean_tag: mode_tag,
        required_stack_boolean_value,
        chain_extra_targets,
        chain_radius,
        require_not_sneaking: use_body.contains("func_70093_af") || use_body.contains("isShiftKeyDown"),
        require_block_target: false,
        require_bar_hidden,
        area_radius: 0.0,
        target_effect: effect_level_profile.as_ref().map(|profile| profile.0.clone()),
        effect_level_offset: effect_level_profile.as_ref().map(|profile| profile.1),
        effect_base_level: effect_level_profile.as_ref().map(|profile| profile.2),
        apply_target_effect_duration: effect_level_profile.as_ref().map(|profile| profile.3),
        apply_effect_level_from_multiplier: effect_level_profile.is_some(),
        name_prefix_group_tag: None,
        name_prefix_patterns: Vec::new(),
        target_lives_to_remove,
    })
}


fn compact_legacy_identifier(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase()).collect()
}

fn legacy_vanilla_block_registry_id(field: &str) -> Option<&'static str> {
    match field {
        "field_150482_ag" | "DIAMOND_ORE" => Some("diamond_ore"),
        "field_150412_bA" | "EMERALD_ORE" => Some("emerald_ore"),
        "field_150449_bY" | "QUARTZ_ORE" => Some("nether_quartz_ore"),
        "field_150366_p" | "IRON_ORE" => Some("iron_ore"),
        "field_150450_ax" | "field_150439_ay" | "REDSTONE_ORE" | "LIT_REDSTONE_ORE" => Some("redstone_ore"),
        _ => None,
    }
}

/// Recover tool-specific extra drops from legacy global harvest event handlers.
/// Item/tool/block IDs, random chance and stack quantity are extracted from the
/// handler; the algorithm does not depend on a particular mod's names.
pub fn discover_mining_bonus_drops(
    roots: &[PathBuf],
    registered_items: &[NativeHeldItemReductionInput],
) -> Vec<NativeMiningBonusDropRule> {
    let Ok(drop_pattern) = Regex::new(
        r"(?is)\bgetDrops\s*\(\s*\)\s*\.add\s*\(\s*new\s+ItemStack\s*\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ) else { return Vec::new(); };
    let Ok(tool_pattern) = Regex::new(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*==\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ) else { return Vec::new(); };
    let Ok(chance_pattern) = Regex::new(
        r"(?is)\bnextInt\s*\(\s*(\d+)\s*\)\s*==\s*(\d+)"
    ) else { return Vec::new(); };
    let Ok(block_pattern) = Regex::new(
        r"(?is)\bgetState\s*\(\s*\)\s*\.\s*(?:func_177230_c|getBlock)\s*\(\s*\)\s*(==|!=)\s*Blocks\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ) else { return Vec::new(); };
    let Ok(quantity_pattern) = Regex::new(
        r"(?is)new\s+ItemStack\s*\(\s*ItemInit\.[A-Za-z_$][A-Za-z0-9_$]*\s*,\s*(\d+)"
    ) else { return Vec::new(); };

    let resolve_item = |field: &str| -> Option<String> {
        let key = compact_legacy_identifier(field);
        registered_items.iter()
            .find(|item| {
                let registry_path = item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name);
                compact_legacy_identifier(registry_path) == key
                    || compact_legacy_identifier(item.class_name.strip_prefix("Item").unwrap_or(&item.class_name)) == key
            })
            .map(|item| item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name).to_owned())
    };

    let mut rules = Vec::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            {
                continue;
            }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            if !source.contains("HarvestDropsEvent") { continue; }
            let source = crate::source::java::strip_java_comments(&source);

            for (_method_name, body) in source_method_bodies(&source) {
                if !body.contains("getDrops") { continue; }
                let drops = drop_pattern.captures_iter(&body).collect::<Vec<_>>();
                for (index, drop_match) in drops.iter().enumerate() {
                    let Some(drop_field) = drop_match.get(1).map(|value| value.as_str()) else { continue; };
                    let Some(drop_id) = resolve_item(drop_field) else { continue; };
                    let Some(drop_match_text) = drop_match.get(0).map(|value| value.as_str()) else { continue; };
                    let Some(drop_start) = drop_match.get(0).map(|value| value.start()) else { continue; };
                    let previous_drop_end = if index == 0 { 0 } else {
                        drops[index - 1].get(0).map(|value| value.end()).unwrap_or(0)
                    };
                    let segment = &body[previous_drop_end.min(drop_start)..drop_start];

                    let Some(tool_field) = tool_pattern.captures_iter(segment)
                        .last().and_then(|capture| capture.get(1))
                        .map(|value| value.as_str()) else { continue; };
                    let Some(tool_id) = resolve_item(tool_field) else { continue; };

                    let Some((denominator, numerator)) = chance_pattern.captures_iter(segment)
                        .last().and_then(|capture| {
                            let denominator = capture.get(1)?.as_str().parse::<u32>().ok()?;
                            let numerator = capture.get(2)?.as_str().parse::<u32>().ok()?;
                            (denominator > 0 && numerator < denominator).then_some((denominator, numerator))
                        }) else { continue; };

                    let mut block_names = block_pattern.captures_iter(segment)
                        .filter_map(|capture| {
                            if capture.get(1)?.as_str() != "==" { return None; }
                            legacy_vanilla_block_registry_id(capture.get(2)?.as_str())
                                .map(|name| format!("minecraft:{name}"))
                        })
                        .collect::<Vec<_>>();
                    // A final else branch often represents the complement of
                    // explicit != block exclusions (such as normal and lit ore).
                    if block_names.is_empty() {
                        block_names = block_pattern.captures_iter(&body[..drop_start])
                            .filter_map(|capture| {
                                if capture.get(1)?.as_str() != "!=" { return None; }
                                legacy_vanilla_block_registry_id(capture.get(2)?.as_str())
                                    .map(|name| format!("minecraft:{name}"))
                            })
                            .collect::<Vec<_>>();
                    }
                    block_names.sort();
                    block_names.dedup();
                    if block_names.is_empty() { continue; }

                    let quantity = quantity_pattern.captures(drop_match_text)
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().parse::<u32>().ok())
                        .filter(|value| *value > 0)
                        .unwrap_or(1);

                    rules.push(NativeMiningBonusDropRule {
                        tool_registry_name: tool_id,
                        block_registry_names: block_names,
                        drop_registry_name: drop_id,
                        chance_denominator: denominator,
                        chance_numerator: numerator,
                        quantity,
                    });
                }
            }
        }
    }
    rules.sort_by(|left, right| {
        left.tool_registry_name.cmp(&right.tool_registry_name)
            .then_with(|| left.drop_registry_name.cmp(&right.drop_registry_name))
            .then_with(|| left.block_registry_names.cmp(&right.block_registry_names))
    });
    rules.dedup_by(|left, right| {
        left.tool_registry_name == right.tool_registry_name
            && left.drop_registry_name == right.drop_registry_name
            && left.block_registry_names == right.block_registry_names
    });
    rules
}

/// Recover direct and chained potion-scaled max-health attacks from legacy use
/// handlers. Chain target limits and stack mode gates remain portable rule data.
pub fn discover_right_click_max_health_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeRightClickMaxHealthRule> {
    discover_right_click_max_health_items_with_effects(items, &BTreeMap::new())
}


/// Recover compiled right-click selection shots from their control flow, range,
/// cooldown, damage call, NBT group key, and regex constants.
pub fn discover_compiled_sniper_selection_items_with_classes(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeRightClickMaxHealthRule> {
    let mut rules = Vec::new();
    for item in items {
        let class_key = item.class_name.rsplit(|ch| ch == '/' || ch == '.')
            .next().unwrap_or(&item.class_name);
        let Some(path) = class_files.get(class_key) else { continue; };
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let Some(use_method) = class.methods.iter().find(|method| is_legacy_item_use_hook(&method.name)) else {
            continue;
        };
        let Some(code) = use_method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };

        let member_calls = instructions.iter().filter_map(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
                || instruction.operands.len() < 2 { return None; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index)
        }).collect::<Vec<_>>();
        let calls = member_calls.iter().map(|(_, name, _)| name.as_str()).collect::<BTreeSet<_>>();
        let has_selection_trace = member_calls.iter().any(|(_, name, descriptor)| {
            name == "standardFXTrace" && descriptor.contains("EntityLivingBase")
                && descriptor.contains('I')
        });
        let has_regex_filter = calls.contains("regexMatch");
        let has_max_health_damage = member_calls.iter().any(|(_, name, descriptor)| {
            name == "dealMaxHealth" && descriptor.contains("IF")
        });
        let group_tag = class.constant_pool.iter().enumerate().find_map(|(index, _)| {
            class.string_constant(index as u16)
                .filter(|value| *value == "characters_data")
                .map(str::to_owned)
        });
        let has_life_target = calls.contains("takeawayNumLives");
        let life_call = instructions.iter().enumerate().find(|(_, instruction)| {
            if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
                || instruction.operands.len() < 2 { return false; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(_, name, descriptor)| {
                name == "takeawayNumLives" && descriptor.contains('I')
            })
        });
        let target_lives_to_remove = life_call.and_then(|(index, _)| {
            instructions[..index].iter().rev().take(8)
                .find_map(|instruction| compiled_attack_integer(&class, instruction))
        }).and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=100).contains(value));
        if !(has_selection_trace && has_regex_filter && has_max_health_damage && has_life_target
            && group_tag.is_some() && target_lives_to_remove.is_some()) {
            continue;
        }

        let trace_index = instructions.iter().position(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(_, name, _)| name == "standardFXTrace")
        });
        let Some(trace_index) = trace_index else { continue; };
        let range = instructions[..trace_index].iter().rev().take(10)
            .find_map(|instruction| compiled_attack_integer(&class, instruction))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=4096).contains(value));
        let Some(range) = range else { continue; };

        let damage_index = instructions.iter().position(|instruction| {
            if instruction.opcode != 0xb8 || instruction.operands.len() < 2 { return false; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(_, name, descriptor)| {
                name == "dealMaxHealth" && descriptor.contains("IF")
            })
        });
        let Some(damage_index) = damage_index else { continue; };
        let divisor = instructions[..damage_index].iter().rev().take(14)
            .find_map(|instruction| compiled_attack_integer(&class, instruction))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| *value > 0);
        let multiplier = instructions[..damage_index].iter().rev().take(14)
            .find_map(|instruction| compiled_attack_float(&class, instruction))
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0);
        let (Some(divisor), Some(multiplier)) = (divisor, multiplier) else { continue; };

        let mut patterns = class.constant_pool.iter().enumerate().filter_map(|(index, _)| {
            class.string_constant(index as u16).filter(|value| {
                let chars = value.trim_start_matches('[').trim_end_matches(']');
                value.starts_with('[') && value.ends_with(']')
                    && chars.contains('-') && chars.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
            }).map(str::to_owned)
        }).collect::<Vec<_>>();
        patterns.dedup();
        if patterns.len() != 4 { continue; }

        let cooldown_millis = class.methods.iter()
            .find(|method| method.name == "getCooldown" && method.descriptor == "()I")
            .and_then(|method| {
                let code = method.code.as_ref()?;
                let decoded = decode_instructions(&code.code).ok()?;
                decoded.iter().rev().find_map(|instruction| compiled_attack_integer(&class, instruction))
            })
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| *value > 0);
        let Some(cooldown_millis) = cooldown_millis else { continue; };

        // The cooldown base's display predicate is explicitly consulted in the
        // use hook, so the shot must wait until that bar is hidden.
        let require_bar_hidden = calls.contains("showDurabilityBar");
        rules.push(NativeRightClickMaxHealthRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            divisor,
            damage_multiplier: multiplier,
            health_conditions: NativeMaxHealthAttackHealthConditions::default(),
            range: range as f32,
            cooldown_ticks: cooldown_millis.saturating_add(49) / 50,
            target_effect_count_multiplier: false,
            required_stack_boolean_tag: None,
            required_stack_boolean_value: None,
            chain_extra_targets: 0,
            chain_radius: 0.0,
            require_not_sneaking: false,
            require_block_target: false,
            require_bar_hidden,
            area_radius: 0.0,
            target_effect: None,
            effect_level_offset: None,
            effect_base_level: None,
            apply_target_effect_duration: None,
            apply_effect_level_from_multiplier: false,
            name_prefix_group_tag: group_tag,
            name_prefix_patterns: patterns,
            target_lives_to_remove,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn discover_right_click_max_health_items_with_effects(
    items: &[NativeHeldItemReductionInput],
    effect_registry_names: &BTreeMap<String, String>,
) -> Vec<NativeRightClickMaxHealthRule> {
    let mut rules = items.iter()
        .filter_map(|item| source_right_click_max_health_rule(item, effect_registry_names))
        .collect::<Vec<_>>();
    rules.extend(items.iter().filter_map(source_right_click_block_area_rule));
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_right_click_block_area_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeRightClickMaxHealthRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, use_body) = methods.iter()
        .find(|(name, _)| is_legacy_item_use_hook(name))?;
    if !use_body.contains("showDurabilityBar") {
        return None;
    }
    let ray_helper = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*worldIn\s*,\s*playerIn\s*,\s*true\s*\)"
    ).ok()?.captures(use_body).and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str().to_owned())
        .or_else(|| {
            Regex::new(r"(?is)\b(func_77621_a|getPlayerPOVHitResult)\s*\(").ok()?
                .captures(use_body).and_then(|capture| capture.get(1))
                .map(|capture| capture.as_str().to_owned())
        })?;
    let ray_body = methods.iter().find(|(name, _)| name == &ray_helper)?.1.as_str();
    let range = Regex::new(
        r"(?is)\bdouble\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*\(double\)\s*(\d+(?:\.\d+)?)[fFdD]?"
    ).ok()?.captures(ray_body).and_then(|capture| capture.get(1))
        .and_then(|capture| capture.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4096.0)?;
    if !Regex::new(r"(?is)(?:Type\s*\.\s*BLOCK|HitResult\s*\.\s*Type\s*\.\s*BLOCK)")
        .ok()?.is_match(use_body) {
        return None;
    }
    let radius = Regex::new(
        r"(?is)\bfunc_177982_a\s*\(\s*-\s*(\d+)\s*,\s*-\s*(\d+)\s*,\s*-\s*(\d+)\s*\)"
    ).ok()?.captures(use_body).and_then(|capture| {
        let x = capture.get(1)?.as_str().parse::<f32>().ok()?;
        let y = capture.get(2)?.as_str().parse::<f32>().ok()?;
        let z = capture.get(3)?.as_str().parse::<f32>().ok()?;
        ((x - y).abs() < 0.0001 && (x - z).abs() < 0.0001).then_some(x)
    }).or_else(|| {
        Regex::new(r"(?is)\.inflate\s*\(\s*(\d+(?:\.\d+)?)[fFdD]?")
            .ok()?.captures(use_body).and_then(|capture| capture.get(1))
            .and_then(|capture| capture.as_str().parse::<f32>().ok())
    }).filter(|value| value.is_finite() && *value > 0.0 && *value <= 128.0)?;
    if !Regex::new(r"(?is)\bnew\s+AxisAlignedBB\b|\bAABB\b").ok()?.is_match(use_body)
        || !Regex::new(r"(?is)\bfor\s*\(\s*(?:EntityLivingBase|LivingEntity)\s+")
            .ok()?.is_match(use_body) {
        return None;
    }
    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let call = damage_call.find(use_body)?;
    let open = call.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(use_body, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    let divisor = arguments.get(2)?.trim().parse::<u32>().ok()
        .filter(|value| *value > 0)?;
    let cooldown_seconds = methods.iter().find(|(name, _)| name == "showDurabilityBar")
        .and_then(|(_, body)| Regex::new(
            r"(?is)TimeUnit\s*\.\s*SECONDS\s*\.\s*toMillis\s*\(\s*(\d+)L?\s*\)"
        ).ok()?.captures(body)?.get(1)?.as_str().parse::<u32>().ok())
        .unwrap_or(0);
    let (tooltip_percent, health_conditions) =
        source_tooltip_max_health_attack_profile(&source)
            .unwrap_or((0.0, NativeMaxHealthAttackHealthConditions::default()));
    let (divisor, damage_multiplier) = if tooltip_percent > 0.0 {
        (100, tooltip_percent)
    } else {
        (divisor, 1.0)
    };
    Some(NativeRightClickMaxHealthRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        divisor,
        damage_multiplier,
        health_conditions,
        range,
        cooldown_ticks: cooldown_seconds.saturating_mul(20),
        target_effect_count_multiplier: false,
        required_stack_boolean_tag: None,
        required_stack_boolean_value: None,
        chain_extra_targets: 0,
        chain_radius: 0.0,
        require_not_sneaking: false,
        require_block_target: true,
        require_bar_hidden: Regex::new(
            r"(?is)!\s*(?:this\s*\.\s*)?showDurabilityBar\s*\("
        ).ok()?.is_match(use_body),
        area_radius: radius,
        target_effect: None,
        effect_level_offset: None,
        effect_base_level: None,
        apply_target_effect_duration: None,
        apply_effect_level_from_multiplier: false,
        name_prefix_group_tag: None,
        name_prefix_patterns: Vec::new(),
        target_lives_to_remove: None,
    })
}

fn source_phantom_blade_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativePhantomBladeRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, use_body) = methods.iter()
        .find(|(name, _)| is_legacy_item_use_hook(name))?;

    let trace_call = Regex::new(r"(?is)\bcomplexTrace\s*\(").ok()?.find(use_body)?;
    let trace_open = trace_call.end().checked_sub(1)?;
    let (trace_args, _) = crate::source::java::extract_balanced(use_body, trace_open, '(', ')').ok()?;
    let trace_args = crate::source::java::split_top_level(&trace_args, ',');
    let range = trace_args.get(2)?.trim().trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
        .parse::<f32>().ok()?;
    if !range.is_finite() || range <= 0.0 || range > 4096.0 { return None; }
    let tolerance = trace_args.last()
        .and_then(|value| value.trim().trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D')).parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)
        .unwrap_or(0.3);

    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let mut divisor = None;
    let mut effect_count_variable = None;
    for call in damage_call.find_iter(use_body) {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(use_body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        divisor = arguments.get(2).and_then(|value| value.trim().parse::<u32>().ok())
            .filter(|value| *value > 0);
        effect_count_variable = arguments.get(3).and_then(|value| {
            Regex::new(r"(?is)\(\s*float\s*\)\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*size\s*\(\s*\)")
                .ok()?.captures(value).and_then(|capture| capture.get(1))
                .map(|capture| capture.as_str().to_owned())
        });
        if divisor.is_some() && effect_count_variable.is_some() { break; }
    }
    let divisor = divisor?;
    let effect_count_variable = effect_count_variable?;
    let list_declaration = Regex::new(&format!(
        r"(?is)\bList\s*<\s*PotionEffect\s*>\s*{}\s*=\s*new\s+ArrayList",
        regex::escape(&effect_count_variable)
    )).ok()?;
    let effect_iteration = Regex::new(r"(?is)\bfor\s*\(\s*PotionEffect\s+[A-Za-z_$][A-Za-z0-9_$]*\s*:").ok()?;
    let negative_effect = Regex::new(r"(?is)(?:isBadEffect|negativeLostEffect|func_76398_f)\s*\(").ok()?;
    let effect_transfer = Regex::new(r"(?is)(?:addPotionEffect|addEffect|func_70690_d)\s*\(").ok()?;
    let player_teleport = Regex::new(r"(?is)(?:func_70634_a|teleportTo|teleportTowards)\s*\(").ok()?;
    if !list_declaration.is_match(use_body)
        || !effect_iteration.is_match(use_body)
        || !negative_effect.is_match(use_body)
        || !effect_transfer.is_match(use_body)
        || !player_teleport.is_match(use_body)
    {
        return None;
    }

    let cooldown_millis = methods.iter().find(|(name, _)| name == "getCooldown")
        .and_then(|(_, body)| Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()?
            .captures(body)?.get(1)?.as_str().parse::<u32>().ok())
        .unwrap_or(0);
    Some(NativePhantomBladeRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        range,
        ray_tolerance: tolerance,
        cooldown_ticks: cooldown_millis.saturating_add(49) / 50,
        damage_divisor: divisor,
    })
}

/// Recover entity-targeted teleport-and-effect-transfer abilities from a use
/// hook. All values are read from source; the generated adapter is not item-name keyed.
pub fn discover_phantom_blade_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativePhantomBladeRule> {
    let mut rules = items.iter().filter_map(source_phantom_blade_rule).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

/// Recover player-targeted true-damage ray attacks from legacy right-click
/// handlers. The registry id, range, damage multiplier and cooldown are data.
fn source_multiversal_ghost_strike_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeRightClickTrueDamageRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, use_body) = methods.iter()
        .find(|(name, _)| is_legacy_item_use_hook(name))?;

    // The multiversal strike traces a living target and creates a player-copy
    // ghost; the tooltip supplies the true-damage fraction used by that strike.
    let trace_call = Regex::new(r"(?is)\bcomplexTrace\s*\(").ok()?.find(use_body)?;
    let trace_open = trace_call.end().checked_sub(1)?;
    let (trace_args, _) = crate::source::java::extract_balanced(use_body, trace_open, '(', ')').ok()?;
    let trace_args = crate::source::java::split_top_level(&trace_args, ',');
    let range = trace_args.get(2)?.trim()
        .trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
        .parse::<f32>().ok()?;
    if !range.is_finite() || range <= 0.0 || range > 4096.0 { return None; }

    let lower_use = use_body.to_ascii_lowercase();
    if !Regex::new(r"(?is)\bnew\s+[A-Za-z_$][A-Za-z0-9_$.]*ghost\s*\(").ok()?.is_match(&lower_use)
        || !lower_use.contains("setcopied") {
        return None;
    }
    let ghost_entity_class_name = Regex::new(
        r"(?is)\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*ghost)\s*\("
    ).ok()?.captures(use_body).and_then(|capture| capture.get(1))
        .map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str()).to_owned())?;
    let percent = Regex::new(
        r"(?is)(\d+(?:\.\d+)?)\s*%\s*(?:of\s*)?(?:the\s*)?(?:target(?:'s)?\s*)?(?:max(?:imum)?\s*)?health\s+true\s+damage"
    ).ok()?.captures(&source).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0)?;
    let cooldown_millis = methods.iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("getCooldown"))
        .and_then(|(_, body)| Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()
            .and_then(|pattern| pattern.captures(body))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok()))
        .unwrap_or(0);
    let tolerance = trace_args.last()
        .and_then(|value| value.trim().trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D')).parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)
        .unwrap_or(0.3);

    Some(NativeRightClickTrueDamageRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        max_health_multiplier: percent / 100.0,
        range,
        ray_tolerance: tolerance,
        cooldown_ticks: cooldown_millis.saturating_add(49) / 50,
        target_players_only: false,
        track_players_while_held: false,
        ghost_entity_class_name: Some(ghost_entity_class_name),
        ghost_entity_registry_name: None,
    })
}

fn compiled_multiversal_ghost_strike_rule(
    item: &NativeHeldItemReductionInput,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<NativeRightClickTrueDamageRule> {
    let simple_name = item.class_name.rsplit(['/', '.']).next().unwrap_or(&item.class_name);
    let path = class_files.get(simple_name).or_else(|| {
        class_files.iter().find(|(name, path)| {
            name.rsplit(['/', '.']).next() == Some(simple_name)
                || path.file_stem().and_then(|stem| stem.to_str()) == Some(simple_name)
        }).map(|(_, path)| path)
    })?;
    let bytes = fs::read(path).ok()?;
    let class = ClassFile::parse(&bytes).ok()?;
    let use_method = class.methods.iter()
        .find(|method| is_legacy_item_use_hook(&method.name))?;
    let use_code = use_method.code.as_ref()?;
    let instructions = decode_instructions(&use_code.code).ok()?;

    let mut trace_index = None;
    let mut creates_ghost = false;
    let mut ghost_entity_class_name = None;
    let mut copies_player = false;
    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode == 0xbb && instruction.operands.len() >= 2 {
            let class_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            if let Some(name) = class.class_name(class_index) {
                let simple = name.rsplit('/').next().unwrap_or(&name);
                if simple.to_ascii_lowercase().contains("multiverseghost") {
                    creates_ghost = true;
                    ghost_entity_class_name = Some(simple.to_owned());
                }
            }
        }
        if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) && instruction.operands.len() >= 2 {
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            if let Some((_, name, _)) = class.member_reference(reference) {
                if name == "complexTrace" { trace_index = Some(index); }
                if name.to_ascii_lowercase().contains("setcopied") { copies_player = true; }
            }
        }
    }
    if trace_index.is_none() || !creates_ghost || !copies_player {
        return None;
    }

    // The range is the first non-flag integer passed after the world and player
    // arguments. Search only the argument-loading window immediately before the
    // trace invocation, ignoring the trailing 0/1 boolean and enum constants.
    let trace_index = trace_index?;
    let range = instructions[..trace_index].iter().rev().take(24)
        .filter_map(|instruction| compiled_attack_integer(&class, instruction))
        .find(|value| (4..=4096).contains(value))? as f32;

    let mut cooldown_millis = class.methods.iter()
        .find(|method| method.name.eq_ignore_ascii_case("getCooldown"))
        .and_then(|method| method.code.as_ref())
        .and_then(|code| decode_instructions(&code.code).ok())
        .and_then(|instructions| instructions.iter().rev()
            .find_map(|instruction| compiled_attack_integer(&class, instruction)))
        .filter(|value| *value > 0)
        .map(|value| value as u32);
    if cooldown_millis.is_none() {
        let mut parent_name = class.super_name().map(str::to_owned);
        let mut visited = BTreeSet::new();
        for _ in 0..12 {
            let Some(name) = parent_name.take() else { break; };
            if !visited.insert(name.clone()) { break; }
            let simple = name.rsplit('/').next().unwrap_or(&name);
            let Some(parent_path) = class_files.iter().find(|(key, path)| {
                *key == &name
                    || key.rsplit('/').next() == Some(simple)
                    || path.file_stem().and_then(|stem| stem.to_str()) == Some(simple)
            }).map(|(_, path)| path) else { break; };
            let Ok(parent_bytes) = fs::read(parent_path) else { break; };
            let Ok(parent) = ClassFile::parse(&parent_bytes) else { break; };
            cooldown_millis = parent.methods.iter()
                .find(|method| method.name.eq_ignore_ascii_case("getCooldown"))
                .and_then(|method| method.code.as_ref())
                .and_then(|code| decode_instructions(&code.code).ok())
                .and_then(|instructions| instructions.iter().rev()
                    .find_map(|instruction| compiled_attack_integer(&parent, instruction)))
                .filter(|value| *value > 0)
                .map(|value| value as u32);
            if cooldown_millis.is_some() { break; }
            parent_name = parent.super_name().map(str::to_owned);
        }
    }
    let cooldown_millis = cooldown_millis.unwrap_or(0);

    let all_strings = class.methods.iter()
        .flat_map(|method| compiled_method_strings(&class, method))
        .collect::<Vec<_>>();
    let percent = Regex::new(
        r"(?is)(\d+(?:\.\d+)?)\s*%\s*(?:of\s*)?(?:the\s*)?(?:target(?:'s)?\s*)?(?:max(?:imum)?\s*)?health\s+true\s+damage"
    ).ok()?.captures_iter(&all_strings.join("\n"))
        .find_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0)?;

    Some(NativeRightClickTrueDamageRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        max_health_multiplier: percent / 100.0,
        range,
        ray_tolerance: 0.3,
        cooldown_ticks: cooldown_millis.saturating_add(49) / 50,
        target_players_only: false,
        track_players_while_held: false,
        ghost_entity_class_name,
        ghost_entity_registry_name: None,
    })
}

fn compiled_method_member_calls(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Vec<(String, String, String)> {
    let Some(code) = method.code.as_ref() else { return Vec::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new(); };
    instructions.iter().filter_map(|instruction| {
        if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
            || instruction.operands.len() < 2 { return None; }
        class.member_reference(u16::from_be_bytes([
            instruction.operands[0], instruction.operands[1]
        ]))
    }).collect()
}

/// Recognize the low-health execute as a complete secondary ability from its
/// method shape. It is deliberately not inferred from an item name or tooltip:
/// the legacy class must trace living targets, gate on the offhand, teleport,
/// heal, and invoke current-health true damage in the same right-click hook.
pub fn discover_hyper_knuckle_execute_items_with_classes(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeHyperKnuckleExecuteRule> {
    let mut rules = Vec::new();
    for item in items {
        let key = item.class_name.rsplit(|ch| ch == '/' || ch == '.').next().unwrap_or(&item.class_name);
        let Some(path) = class_files.get(key) else { continue; };
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let Some(use_method) = class.methods.iter().find(|method| is_legacy_item_use_hook(&method.name)) else {
            continue;
        };
        let Some(code) = use_method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        let calls = compiled_method_member_calls(&class, use_method);
        let call_names = calls.iter().map(|(_, name, _)| name.as_str()).collect::<BTreeSet<_>>();
        let has_entity_trace = calls.iter().any(|(owner, name, descriptor)| {
            name == "entityTrace" && descriptor.contains("EntityLivingBase")
                && descriptor.contains("I") && owner.contains("Item")
        });
        let has_true_damage = call_names.contains("dealTrueDamage");
        let has_current_health_damage = call_names.contains("func_110143_aJ")
            || call_names.contains("getHealth");
        let has_max_health_gate = call_names.contains("func_110138_aP")
            || call_names.contains("getMaxHealth");
        let has_teleport = call_names.contains("func_70634_a")
            || call_names.contains("setPositionAndUpdate")
            || call_names.contains("teleportTo");
        let has_full_heal = call_names.contains("func_70691_i") || call_names.contains("heal");
        let offhand_gate = calls.iter().any(|(owner, name, descriptor)| {
            matches!(name.as_str(), "func_184592_cb" | "getOffhandItem")
                || (name == "func_184586_b" && descriptor.contains("EnumHand"))
                || (owner.ends_with("EntityLivingBase") && name.contains("Offhand"))
        });
        let main_hand_gate = class.constant_pool.iter().enumerate().any(|(index, entry)| {
            matches!(entry, Some(crate::bytecode::ConstantPoolEntry::Fieldref { .. }))
                && class.member_reference(index as u16).is_some_and(|(owner, name, _)| {
                    owner.ends_with("EnumHand") && name == "MAIN_HAND"
                })
        });
        let has_damage_math = instructions.iter().any(|instruction| instruction.opcode == 0x6a)
            && instructions.iter().any(|instruction| {
                (instruction.opcode == 0x0d
                    || compiled_attack_float(&class, instruction).is_some_and(|value| (value - 2.0).abs() < 0.0001))
            });
        let has_threshold_division = instructions.iter().any(|instruction| {
            matches!(instruction.opcode, 0x6c | 0x6e)
        }) && instructions.iter().any(|instruction| {
            compiled_attack_float(&class, instruction)
                .is_some_and(|value| (value - 3.0).abs() < 0.0001)
        });
        if !(has_entity_trace && has_true_damage && has_current_health_damage
            && has_max_health_gate && has_teleport && has_full_heal && offhand_gate
            && main_hand_gate && has_damage_math && has_threshold_division) {
            continue;
        }

        let trace_index = instructions.iter().position(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, _)| name == "entityTrace")
        });
        let Some(trace_index) = trace_index else { continue; };
        let range = instructions[..trace_index].iter().rev().take(8)
            .find_map(|instruction| compiled_attack_integer(&class, instruction))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=128).contains(value));
        let Some(range) = range else { continue; };

        let member = |instruction: &crate::bytecode::Instruction| {
            if instruction.operands.len() < 2 { return None; }
            class.member_reference(u16::from_be_bytes([
                instruction.operands[0], instruction.operands[1]
            ]))
        };
        let static_fields = instructions.iter()
            .filter(|instruction| instruction.opcode == 0xb2)
            .filter_map(|instruction| member(instruction))
            .collect::<Vec<_>>();
        let sound_registry_name = static_fields.iter()
            .find(|(_, _, descriptor)| descriptor.contains("SoundEvent"))
            .map(|(_, field, _)| field.to_ascii_lowercase());
        let sound_category = static_fields.iter()
            .find(|(_, _, descriptor)| descriptor.contains("SoundCategory"))
            .map(|(_, field, _)| field.clone())
            .unwrap_or_else(|| "PLAYERS".to_owned());
        let sound_call_index = instructions.iter().position(|instruction| {
            member(instruction).is_some_and(|(_, name, descriptor)| {
                matches!(name.as_str(), "func_184133_a" | "playSound")
                    && descriptor.contains("SoundEvent")
            })
        });
        let random_pitch_index = sound_call_index.and_then(|call_index| {
            instructions[..call_index].iter().rposition(|instruction| {
                member(instruction).is_some_and(|(_, name, _)| name == "nextFloat")
            })
        });
        let (sound_volume, sound_pitch_base, sound_pitch_random_range) =
            if let (Some(call_index), Some(random_index)) = (sound_call_index, random_pitch_index) {
                let before_random = instructions[..random_index].iter()
                    .filter_map(|instruction| compiled_attack_float(&class, instruction))
                    .collect::<Vec<_>>();
                let after_random = instructions[random_index + 1..call_index].iter()
                    .rev().find_map(|instruction| compiled_attack_float(&class, instruction))
                    .unwrap_or(0.0);
                (
                    before_random.get(before_random.len().saturating_sub(2)).copied().unwrap_or(1.0),
                    before_random.last().copied().unwrap_or(1.0),
                    after_random,
                )
            } else {
                (1.0, 1.0, 0.0)
            };

        let particle_registry_name = static_fields.iter()
            .find(|(_, _, descriptor)| descriptor.contains("EnumParticleTypes")
                || descriptor.contains("ParticleType"))
            .map(|(_, field, _)| field.to_ascii_lowercase());
        let spread_call_index = instructions.iter().position(|instruction| {
            member(instruction).is_some_and(|(_, name, descriptor)| {
                name == "setSpread" && descriptor.starts_with("(DDD)")
            })
        });
        let mut particle_spread_values = spread_call_index.map(|index| {
            instructions[..index].iter().rev()
                .filter_map(|instruction| compiled_attack_double(&class, instruction))
                .take(3).collect::<Vec<_>>()
        }).unwrap_or_default();
        particle_spread_values.reverse();
        let particle_spread = if particle_spread_values.len() == 3 {
            [particle_spread_values[0], particle_spread_values[1], particle_spread_values[2]]
        } else {
            [0.0, 0.0, 0.0]
        };
        let particle_count = instructions.iter().enumerate().find_map(|(index, instruction)| {
            if !member(instruction).is_some_and(|(_, name, descriptor)| {
                name == "setCount" && descriptor.starts_with("(I")
            }) { return None; }
            instructions[..index].iter().rev()
                .find_map(|candidate| compiled_attack_integer(&class, candidate))
                .and_then(|value| u32::try_from(value).ok())
        }).unwrap_or(0);
        let particle_ignore_range = instructions.iter().enumerate().find_map(|(index, instruction)| {
            if !member(instruction).is_some_and(|(_, name, descriptor)| {
                name == "setIgnoreRange" && descriptor.starts_with("(Z")
            }) { return None; }
            instructions[..index].iter().rev()
                .find_map(|candidate| compiled_attack_integer(&class, candidate))
                .map(|value| value != 0)
        }).unwrap_or(false);

        let offhand_classes = instructions.iter().filter_map(|instruction| {
            if instruction.opcode != 0xc1 || instruction.operands.len() < 2 { return None; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.class_name(index).map(str::to_owned)
        }).collect::<BTreeSet<_>>();
        let mut offhand_item_registry_names = items.iter().filter_map(|candidate| {
            let class_name = candidate.class_name.rsplit(|ch| ch == '/' || ch == '.')
                .next().unwrap_or(&candidate.class_name);
            offhand_classes.iter().any(|offhand_class| {
                simple_java_class_name(offhand_class) == class_name
            }).then(|| {
                candidate.registry_name.rsplit(':').next().unwrap_or(&candidate.registry_name)
                    .trim().to_ascii_lowercase()
            })
        }).collect::<Vec<_>>();
        offhand_item_registry_names.sort();
        offhand_item_registry_names.dedup();
        if offhand_item_registry_names.is_empty() { continue; }

        let cooldown_ticks = class.methods.iter()
            .find(|method| method.name == "getCooldown" && method.descriptor == "()I")
            .and_then(|method| {
                let code = method.code.as_ref()?;
                let decoded = decode_instructions(&code.code).ok()?;
                decoded.iter().rev().find_map(|instruction| {
                    compiled_attack_integer(&class, instruction)
                })
            })
            .and_then(|value| u32::try_from(value).ok())
            .map(|millis| millis.saturating_add(49) / 50)
            .unwrap_or(10);
        rules.push(NativeHyperKnuckleExecuteRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            offhand_item_registry_names,
            range: range as f32,
            cooldown_ticks,
            target_health_fraction: 1.0 / 3.0,
            current_health_damage_multiplier: 2.0,
            teleport_to_target: true,
            heal_to_full: true,
            sound_registry_name,
            sound_category,
            sound_volume,
            sound_pitch_base,
            sound_pitch_random_range,
            particle_registry_name,
            particle_spread,
            particle_count,
            particle_ignore_range,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn discover_right_click_true_damage_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeRightClickTrueDamageRule> {
    discover_right_click_true_damage_items_with_classes(items, &BTreeMap::new())
}

pub fn discover_right_click_true_damage_items_with_classes(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeRightClickTrueDamageRule> {
    let mut rules = items.iter().filter_map(|item| {
        source_right_click_true_damage_rule(item)
            .or_else(|| source_multiversal_ghost_strike_rule(item))
            .or_else(|| compiled_multiversal_ghost_strike_rule(item, class_files))
    }).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_health_exchange_parameters(body: &str) -> Option<bool> {
    let rounded_health = Regex::new(
        r"(?is)Math\s*\.\s*round\s*\(\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:func_110143_aJ|getHealth)\s*\(\s*\)\s*/\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*\*\s*100(?:\.0)?[fFdD]?\s*\)"
    ).ok()?;
    let mut has_attacker_fraction = false;
    let mut has_target_fraction = false;
    for capture in rounded_health.captures_iter(body) {
        let (Some(health_subject), Some(maximum_subject)) = (capture.get(1), capture.get(2)) else {
            continue;
        };
        if health_subject.as_str() != maximum_subject.as_str() { continue; }
        match health_subject.as_str() {
            "attacker" => has_attacker_fraction = true,
            "target" => has_target_fraction = true,
            _ => {}
        }
    }
    if !has_attacker_fraction || !has_target_fraction { return None; }

    // A percentage exchange writes both participants' health from the other
    // participant's saved percentage. Require two health mutations in the
    // same hit hook so ordinary health snapshots are not misclassified.
    let health_writes = Regex::new(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:setHealth|func_70606_j)\s*\("
    ).ok()?;
    let maximum_health_reads = Regex::new(
        r"(?is)\b(?:func_110138_aP|getMaxHealth)\s*\("
    ).ok()?;
    if health_writes.find_iter(body).count() < 2
        || maximum_health_reads.find_iter(body).count() < 4 {
        return None;
    }
    let player_only = Regex::new(
        r"(?is)\btarget\s+instanceof\s+(?:EntityPlayer|ServerPlayer|Player)\b"
    ).ok()?.is_match(body);
    Some(player_only)
}

fn source_hit_hook_constant_return(body: &str) -> Option<bool> {
    let returns = Regex::new(r"(?is)\breturn\s+(true|false)\s*;").ok()?;
    returns.captures_iter(body).last()
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().eq_ignore_ascii_case("true"))
}

fn compiled_attack_integer(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some((instruction.opcode - 0x03) as i32),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 => Some(i16::from_be_bytes([
            instruction.operands[0], instruction.operands[1]
        ]) as i32),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_max_health_post_hit_effects(
    class: &ClassFile,
    effect_fields: &BTreeMap<String, String>,
) -> Vec<NativeMaxHealthAttackPostEffect> {
    let mut effects = BTreeMap::<String, NativeMaxHealthAttackPostEffect>::new();
    for method in class.methods.iter().filter(|method| {
        is_legacy_hit_hook(&method.name) && method.descriptor.ends_with(")Z")
    }) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };

        let Some(hit_result_index) = instructions.iter().position(|instruction| {
            if instruction.opcode != 0xb6 && instruction.opcode != 0xb8 {
                return false;
            }
            if instruction.operands.len() < 2 { return false; }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, _)| name == "didSuccessfulHit")
        }) else { continue; };

        let reads_existing_level = instructions.iter().any(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "func_70660_b" | "getActivePotionEffect" | "getEffect")
            })
        }) && instructions.iter().any(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "func_76458_c" | "getAmplifier")
            })
        });

        for (apply_index, _apply) in instructions.iter().enumerate().filter(|(_, instruction)| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, descriptor)| {
                matches!(name.as_str(), "func_70690_d" | "addPotionEffect" | "addEffect")
                    && (descriptor.contains("PotionEffect") || descriptor.contains("MobEffectInstance"))
                    && descriptor.ends_with(")V")
            })
        }) {
            // The custom effect is applied only when the preceding successful-hit
            // result is followed by a conditional branch guarding this application.
            let has_success_gate = instructions.iter().enumerate().any(|(index, instruction)| {
                index > hit_result_index && index < apply_index
                    && matches!(instruction.opcode, 0x99..=0xa6 | 0xc6 | 0xc7)
            });
            if !has_success_gate { continue; }

            let Some(constructor_index) = (hit_result_index + 1..apply_index).rev().find(|index| {
                let instruction = &instructions[*index];
                if instruction.opcode != 0xb7 || instruction.operands.len() < 2 {
                    return false;
                }
                let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                class.member_reference(reference).is_some_and(|(_, name, descriptor)| {
                    name == "<init>"
                        && (descriptor.contains("Potion;II)V")
                            || descriptor.contains("Potion;I)V")
                            || descriptor.contains("MobEffect;II)V")
                            || descriptor.contains("MobEffect;I)V"))
                })
            }) else { continue; };

            let Some((_, constructor_name, constructor_descriptor)) = class.member_reference(
                u16::from_be_bytes([
                    instructions[constructor_index].operands[0],
                    instructions[constructor_index].operands[1],
                ])
            ) else { continue; };
            if constructor_name != "<init>" { continue; }
            let takes_amplifier = constructor_descriptor.contains(";II)V");

            let Some((effect_field_index, registry_name)) = (hit_result_index + 1..constructor_index).rev()
                .filter_map(|index| {
                    let instruction = &instructions[index];
                    if instruction.opcode != 0xb2 || instruction.operands.len() < 2 {
                        return None;
                    }
                    let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let (_, field_name, descriptor) = class.member_reference(reference)?;
                    if !descriptor.contains("Potion") && !descriptor.contains("MobEffect") && !descriptor.contains("Effect") {
                        return None;
                    }
                    effect_fields.get(&field_name).cloned().map(|registry_name| (index, registry_name))
                }).next() else { continue; };

            let Some(duration_ticks) = instructions[effect_field_index + 1..constructor_index].iter()
                .find_map(|instruction| compiled_attack_integer(class, instruction))
                .and_then(|value| u32::try_from(value).ok()) else { continue; };

            let maximum_amplifier = if takes_amplifier {
                instructions[effect_field_index + 1..constructor_index].iter().enumerate()
                    .filter_map(|(offset, instruction)| {
                        if !matches!(instruction.opcode, 0xb8 | 0xb6) || instruction.operands.len() < 2 {
                            return None;
                        }
                        let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        let (_, name, descriptor) = class.member_reference(reference)?;
                        if name != "min" || !descriptor.ends_with("(II)I") {
                            return None;
                        }
                        instructions[effect_field_index + 1..effect_field_index + 1 + offset].iter()
                            .rev().take(4).find_map(|candidate| compiled_attack_integer(class, candidate))
                            .and_then(|value| u32::try_from(value).ok())
                    }).next()
            } else {
                None
            };

            let rule = NativeMaxHealthAttackPostEffect {
                effect_registry_name: registry_name.clone(),
                duration_ticks,
                increment_existing: reads_existing_level,
                maximum_amplifier,
            };
            effects.entry(registry_name)
                .and_modify(|existing| {
                    if rule.maximum_amplifier.is_some() {
                        existing.maximum_amplifier = rule.maximum_amplifier;
                    }
                    existing.increment_existing |= rule.increment_existing;
                    existing.duration_ticks = existing.duration_ticks.max(rule.duration_ticks);
                })
                .or_insert(rule);
        }
    }
    effects.into_values().collect()
}

fn compiled_max_health_post_hit_effects_in_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
    effect_fields: &BTreeMap<String, String>,
) -> Vec<NativeMaxHealthAttackPostEffect> {
    let mut current = simple_java_class_name(class_name).to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..16 {
        if !visited.insert(current.clone()) { break; }
        let Some(path) = class_files.get(&current) else { break; };
        let Ok(bytes) = fs::read(path) else { break; };
        let Ok(class) = ClassFile::parse(&bytes) else { break; };
        if compiled_max_health_attack_divisor(&class).is_some() {
            return compiled_max_health_post_hit_effects(&class, effect_fields);
        }
        if compiled_class_declares_legacy_hit_hook(&class) { break; }
        let Some(super_name) = class.super_name() else { break; };
        current = simple_java_class_name(super_name).to_owned();
    }
    Vec::new()
}

fn compiled_class_declares_legacy_hit_hook(class: &ClassFile) -> bool {
    class.methods.iter().any(|method| {
        is_legacy_hit_hook(&method.name) && method.descriptor.ends_with(")Z")
    })
}

fn compiled_max_health_attack_parameters_in_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<(u32, f32)> {
    let mut current = simple_java_class_name(class_name).to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..16 {
        if !visited.insert(current.clone()) {
            break;
        }
        let path = class_files.get(&current)?;
        let bytes = fs::read(path).ok()?;
        let class = ClassFile::parse(&bytes).ok()?;
        if let Some(parameters) = compiled_max_health_attack_parameters(&class) {
            return Some(parameters);
        }
        // An overriding hit hook replaces the parent implementation. Do not
        // accidentally apply a parent's max-health attack to an override that
        // intentionally uses ordinary damage.
        if compiled_class_declares_legacy_hit_hook(&class) {
            return None;
        }
        current = simple_java_class_name(class.super_name()?).to_owned();
    }
    None
}

fn compiled_max_health_attack_divisor_in_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<u32> {
    compiled_max_health_attack_parameters_in_hierarchy(class_name, class_files)
        .map(|(divisor, _)| divisor)
}

fn compiled_max_health_attack_return_value(class: &ClassFile) -> Option<bool> {
    for method in class.methods.iter().filter(|method| {
        is_legacy_hit_hook(&method.name) && method.descriptor.ends_with(")Z")
    }) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for window in instructions.windows(2).rev() {
            if window[1].opcode != 0xac {
                continue;
            }
            if let Some(value) = compiled_attack_integer(class, &window[0]) {
                if value == 0 { return Some(false); }
                if value == 1 { return Some(true); }
            }
        }
    }
    None
}

fn compiled_max_health_attack_return_value_in_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<bool> {
    let mut current = simple_java_class_name(class_name).to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..16 {
        if !visited.insert(current.clone()) {
            break;
        }
        let path = class_files.get(&current)?;
        let bytes = fs::read(path).ok()?;
        let class = ClassFile::parse(&bytes).ok()?;
        if compiled_max_health_attack_divisor(&class).is_some() {
            return compiled_max_health_attack_return_value(&class);
        }
        if compiled_class_declares_legacy_hit_hook(&class) {
            return None;
        }
        current = simple_java_class_name(class.super_name()?).to_owned();
    }
    None
}

fn compiled_attack_float(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<f32> {
    match instruction.opcode {
        0x0b => Some(0.0),
        0x0c => Some(1.0),
        0x0d => Some(2.0),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value),
                _ => None,
            }
        }
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_attack_double(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<f64> {
    match instruction.opcode {
        0x0b => Some(0.0),
        0x0c => Some(1.0),
        0x0d => Some(2.0),
        0x0e => Some(0.0),
        0x0f => Some(1.0),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value as f64),
                _ => None,
            }
        }
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value as f64),
                _ => None,
            }
        }
        0x14 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Double(value) => Some(value),
                ConstantValue::Float(value) => Some(value as f64),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_max_health_attack_parameters(class: &ClassFile) -> Option<(u32, f32)> {
    for method in class.methods.iter().filter(|method| {
        is_legacy_hit_hook(&method.name) && method.descriptor.ends_with(")Z")
    }) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            if instruction.opcode != 0xb8 || instruction.operands.len() < 2 {
                continue;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let Some((_, name, descriptor)) = class.member_reference(reference) else { continue; };
            let argument_descriptor = descriptor.split(')').next().unwrap_or("");
            if name != "dealMaxHealth" || !argument_descriptor.contains('I') {
                continue;
            }
            let mut preceding = instructions.iter().take(index).rev().take(12);
            let divisor = preceding.clone()
                .find_map(|candidate| compiled_attack_integer(class, candidate))
                .filter(|value| *value > 0)
                .map(|value| value as u32);
            let Some(divisor) = divisor else { continue; };
            let multiplier = if argument_descriptor.contains('F') {
                preceding.find_map(|candidate| compiled_attack_float(class, candidate))
                    .filter(|value| value.is_finite() && *value >= 0.0)
                    .unwrap_or(1.0)
            } else {
                1.0
            };
            return Some((divisor, multiplier));
        }
    }
    None
}

fn compiled_max_health_attack_divisor(class: &ClassFile) -> Option<u32> {
    compiled_max_health_attack_parameters(class).map(|(divisor, _)| divisor)
}

/// Detect item hit hooks that delegate to a max-health damage API. The attack
/// amount is retained as a divisor so the generated runtime does not assume a
/// fixed percentage or any Lost Infinity-specific registry names.
pub(crate) fn discover_successful_hit_effects(
    hit_body: &str,
    effect_fields: &BTreeMap<String, String>,
) -> Vec<NativeMaxHealthAttackPostEffect> {
    let successful_hit = Regex::new(
        r"(?is)if\s*\([^{}]*\bdidSuccessfulHit\s*\(\s*\)[^{}]*\)\s*\{"
    ).unwrap();
    let effect_check = Regex::new(
        r"(?is)\bif\s*\(\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:hasEffect|isPotionActive|func_70644_a)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\)\s*\{"
    ).unwrap();
    let effect_apply = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:addEffect|addPotionEffect|func_70690_d)\s*\(\s*new\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(\d+)"
    ).unwrap();
    let level_increment = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:getActivePotionEffect|func_70660_b)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\.\s*(?:getAmplifier|func_76458_c)\s*\(\s*\)\s*\+\s*1\b"
    ).unwrap();
    let maximum = Regex::new(
        r"(?is)Math\s*\.\s*min\s*\(\s*(\d+)\s*,\s*(?:level|amplifier)\s*\)"
    ).unwrap();

    let mut effects = Vec::new();
    for capture in successful_hit.captures_iter(hit_body) {
        let Some(full) = capture.get(0) else { continue; };
        let open = full.end().saturating_sub(1);
        let Ok((success_body, _)) =
            crate::source::java::extract_balanced(hit_body, open, '{', '}')
        else { continue; };

        for check in effect_check.captures_iter(&success_body) {
            let (Some(check_full), Some(target), Some(field)) =
                (check.get(0), check.get(1), check.get(2))
            else { continue; };
            let Some(registry_name) = effect_fields.get(field.as_str()) else { continue; };
            let Some(duration_ticks) = effect_apply.captures_iter(&success_body).find_map(|apply| {
                let receiver = apply.get(1)?.as_str();
                let applied_field = apply.get(2)?.as_str();
                if receiver != target.as_str() || applied_field != field.as_str() {
                    return None;
                }
                apply.get(3)?.as_str().parse::<u32>().ok()
            }) else { continue; };

            let check_open = check_full.end().saturating_sub(1);
            let existing_body = crate::source::java::extract_balanced(
                &success_body, check_open, '{', '}'
            ).map(|(body, _)| body).unwrap_or_default();
            let increments_existing = level_increment.captures(&existing_body).is_some_and(|level| {
                level.get(1).is_some_and(|receiver| receiver.as_str() == target.as_str())
                    && level.get(2).is_some_and(|name| name.as_str() == field.as_str())
            });
            let maximum_amplifier = maximum.captures(&existing_body)
                .and_then(|maximum| maximum.get(1))
                .and_then(|value| value.as_str().parse::<u32>().ok());

            effects.push(NativeMaxHealthAttackPostEffect {
                effect_registry_name: registry_name.clone(),
                duration_ticks,
                increment_existing: increments_existing,
                maximum_amplifier,
            });
        }
    }
    effects.sort_by(|left, right| left.effect_registry_name.cmp(&right.effect_registry_name));
    effects.dedup_by(|left, right| left.effect_registry_name == right.effect_registry_name);
    effects
}


fn source_selection_sound_profile(
    body: &str,
    default_category: &str,
) -> Option<NativeSelectionSoundCue> {
    let pattern = Regex::new(
        r"(?is)SoundInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:SoundCategory\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*)?([+-]?(?:\d+(?:\.\d*)?|\.\d+))[fFdD]?\s*,\s*([+-]?(?:\d+(?:\.\d*)?|\.\d+))[fFdD]?(?:\s*\+\s*[^,;]*?nextFloat\s*\(\s*\)\s*\*\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?)?"
    ).ok()?;
    let capture = pattern.captures(body)?;
    Some(NativeSelectionSoundCue {
        registry_name: capture.get(1)?.as_str().to_ascii_lowercase(),
        category: capture.get(2).map(|value| value.as_str().to_owned())
            .unwrap_or_else(|| default_category.to_owned()),
        volume: capture.get(3)?.as_str().parse::<f32>().ok()?,
        pitch_base: capture.get(4)?.as_str().parse::<f32>().ok()?,
        pitch_random_range: capture.get(5)
            .and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(0.0),
    })
}

fn source_name_selection_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeNameSelectionRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (hit_name, hit_body) = methods.iter().find(|(name, body)| {
        (is_legacy_hit_hook(name) || is_legacy_item_use_hook(name))
            && Regex::new(r"(?is)\bregexMatch\s*\(").is_ok_and(|pattern| pattern.is_match(body))
            && Regex::new(r"(?is)\bdealMaxHealth\s*\(").is_ok_and(|pattern| pattern.is_match(body))
    })?;

    let group_tag = Regex::new(
        r#"(?is)(?:func_74762_e|getInt|getInteger)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(hit_body).and_then(|capture| capture.get(1))?.as_str().to_owned();
    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let mut damage_divisor = None;
    let mut damage_multiplier = None;
    for call in damage_call.find_iter(hit_body) {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(hit_body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        damage_divisor = arguments.get(2)
            .and_then(|value| value.trim().parse::<u32>().ok())
            .filter(|value| *value > 0);
        damage_multiplier = arguments.get(3)
            .and_then(|value| value.trim().trim_end_matches('F').trim_end_matches('f').parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0);
        if damage_divisor.is_some() && damage_multiplier.is_some() { break; }
    }
    let damage_divisor = damage_divisor?;
    let damage_multiplier = damage_multiplier?;

    let regex_method = methods.iter().find(|(name, _)| name == "regexMatch")?.1.as_str();
    let referenced_patterns = Regex::new(
        r"(?is)return\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*matcher\s*\("
    ).ok()?.captures_iter(regex_method)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    if referenced_patterns.len() < 2 { return None; }
    let pattern_fields = Regex::new(
        r#"(?is)\bPattern\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*Pattern\s*\.\s*compile\s*\(\s*"((?:\\.|[^"])*)"\s*\)"#
    ).ok()?;
    let pattern_map = pattern_fields.captures_iter(&source).filter_map(|capture| {
        let name = capture.get(1)?.as_str().to_owned();
        let pattern = crate::conversion::items::lore::decode_java_string(capture.get(2)?.as_str());
        Some((name, pattern))
    }).collect::<BTreeMap<_, _>>();
    let group_patterns = referenced_patterns.iter().filter_map(|name| pattern_map.get(name).cloned())
        .collect::<Vec<_>>();
    if group_patterns.len() != referenced_patterns.len() || group_patterns.len() > 16 {
        return None;
    }

    let mode_body = methods.iter()
        .find(|(name, _)| name == "modeUpdate")
        .map(|(_, body)| body.as_str())
        .or_else(|| {
            // Some legacy selection items initialize and toggle their cycling
            // flag directly in the right-click hook instead of using modeUpdate.
            let setter = Regex::new(
                r#"(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
            ).ok()?;
            let getter = Regex::new(
                r#"(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
            ).ok()?;
            methods.iter().find_map(|(_, body)| {
                setter.captures_iter(body).find_map(|capture| {
                    let tag = capture.get(1)?.as_str();
                    getter.captures_iter(body)
                        .any(|read| read.get(1).is_some_and(|value| value.as_str() == tag))
                        .then_some(body.as_str())
                })
            })
        })?;
    let cycling_tag = Regex::new(
        r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
    ).ok()?.captures_iter(mode_body).find_map(|capture| {
        let tag = capture.get(1)?.as_str();
        let getter = Regex::new(
            &format!(r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"{}"\s*\)"#, regex::escape(tag))
        ).ok()?;
        getter.is_match(mode_body).then_some(tag.to_owned())
    }).or_else(|| source_mode_switch_tag(&source, mode_body))?;
    let held_tick = methods.iter().find(|(name, _)| name == "heldTick")?.1.as_str();
    let cycle_interval_ticks = Regex::new(
        r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)\s*==\s*0"
    ).ok()?.captures(held_tick).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value > 0 && *value <= 1200)?;
    if !held_tick.contains(&group_tag) || !held_tick.contains(&cycling_tag) {
        return None;
    }
    let cycle_sound = source_selection_sound_profile(held_tick, "MASTER");
    let _ = hit_name;
    Some(NativeNameSelectionRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        group_tag,
        cycling_tag,
        cycle_interval_ticks,
        damage_divisor,
        damage_multiplier,
        group_patterns,
        cycle_sound,
    })
}

fn compiled_selection_instruction_member(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<(String, String, String)> {
    if !matches!(instruction.opcode, 0xb2..=0xb9) || instruction.operands.len() < 2 {
        return None;
    }
    class.member_reference(u16::from_be_bytes([
        instruction.operands[0], instruction.operands[1]
    ]))
}

fn compiled_selection_instruction_string(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<String> {
    let index = match instruction.opcode {
        0x12 => *instruction.operands.first()? as u16,
        0x13 | 0x14 if instruction.operands.len() >= 2 =>
            u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]),
        _ => return None,
    };
    match class.constant(index)? {
        ConstantValue::String(value) => Some(value),
        _ => None,
    }
}

fn compiled_selection_string_before(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    call_index: usize,
) -> Option<String> {
    instructions.iter().take(call_index).rev().take(10)
        .find_map(|instruction| compiled_selection_instruction_string(class, instruction))
}

fn compiled_selection_method_key_set(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    call_names: &[&str],
) -> BTreeSet<String> {
    let Some(code) = method.code.as_ref() else { return BTreeSet::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return BTreeSet::new(); };
    instructions.iter().enumerate().filter_map(|(index, instruction)| {
        let (_, name, _) = compiled_selection_instruction_member(class, instruction)?;
        call_names.contains(&name.as_str())
            .then(|| compiled_selection_string_before(class, &instructions, index))
            .flatten()
    }).collect()
}

fn compiled_name_selection_patterns(class: &ClassFile) -> Option<Vec<String>> {
    let initializer = class.methods.iter().find(|method| method.name == "<clinit>")?;
    let code = initializer.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let class_name = class.this_name()?;
    let mut field_patterns = BTreeMap::<String, String>::new();

    for (index, instruction) in instructions.iter().enumerate() {
        let Some((_, name, _)) = compiled_selection_instruction_member(class, instruction) else {
            continue;
        };
        if name != "compile" { continue; }
        let Some(pattern) = compiled_selection_string_before(class, &instructions, index) else {
            continue;
        };
        let Some(field) = instructions.iter().skip(index + 1).take(6).find_map(|candidate| {
            if candidate.opcode != 0xb3 { return None; }
            let (owner, name, descriptor) = compiled_selection_instruction_member(class, candidate)?;
            (owner == class_name && descriptor == "Ljava/util/regex/Pattern;")
                .then_some(name)
        }) else { continue; };
        field_patterns.insert(field, pattern);
    }

    let matcher = class.methods.iter().find(|method| method.name == "regexMatch")?;
    let matcher_code = matcher.code.as_ref()?;
    let matcher_instructions = decode_instructions(&matcher_code.code).ok()?;
    let mut ordered_patterns = Vec::new();
    let mut seen_fields = BTreeSet::new();
    for instruction in matcher_instructions.iter().filter(|instruction| instruction.opcode == 0xb2) {
        let Some((owner, field, descriptor)) =
            compiled_selection_instruction_member(class, instruction) else { continue; };
        if owner != class_name || descriptor != "Ljava/util/regex/Pattern;"
            || !seen_fields.insert(field.clone()) {
            continue;
        }
        if let Some(pattern) = field_patterns.get(&field) {
            ordered_patterns.push(pattern.clone());
        }
    }
    (ordered_patterns.len() >= 2 && ordered_patterns.len() <= 16)
        .then_some(ordered_patterns)
}

fn compiled_selection_sound_profile(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<NativeSelectionSoundCue> {
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let call_index = instructions.iter().position(|instruction| {
        compiled_selection_instruction_member(class, instruction)
            .is_some_and(|(_, name, descriptor)| {
                matches!(name.as_str(), "func_184133_a" | "func_184185_a" | "playSound")
                    && descriptor.contains("SoundEvent")
            })
    })?;
    let (_, call_name, _) = compiled_selection_instruction_member(class, &instructions[call_index])?;
    let (sound_owner, sound_field, _) = instructions[..call_index].iter().rev()
        .filter(|instruction| instruction.opcode == 0xb2)
        .find_map(|instruction| {
            let (owner, field, descriptor) = compiled_selection_instruction_member(class, instruction)?;
            descriptor.contains("SoundEvent").then_some((owner, field, descriptor))
        })?;
    let category = instructions[..call_index].iter().rev()
        .filter(|instruction| instruction.opcode == 0xb2)
        .find_map(|instruction| {
            let (_, field, descriptor) = compiled_selection_instruction_member(class, instruction)?;
            descriptor.contains("SoundCategory").then_some(field)
        })
        .unwrap_or_else(|| if call_name == "func_184185_a" {
            "PLAYERS".to_owned()
        } else {
            "MASTER".to_owned()
        });
    let random_index = instructions[..call_index].iter().rposition(|instruction| {
        compiled_selection_instruction_member(class, instruction)
            .is_some_and(|(_, name, _)| name == "nextFloat")
    });
    let constants = instructions[..call_index].iter().enumerate()
        .filter_map(|(index, instruction)| {
            compiled_attack_float(class, instruction).map(|value| (index, value))
        }).collect::<Vec<_>>();
    let (volume, pitch_base, pitch_random_range) = if let Some(random_index) = random_index {
        let before = constants.iter().filter(|(index, _)| *index < random_index)
            .map(|(_, value)| *value).collect::<Vec<_>>();
        let range = instructions[random_index + 1..call_index].iter().rev()
            .find_map(|instruction| compiled_attack_float(class, instruction)).unwrap_or(0.0);
        (
            before.get(before.len().saturating_sub(2)).copied().unwrap_or(1.0),
            before.last().copied().unwrap_or(1.0),
            range,
        )
    } else {
        (
            constants.get(constants.len().saturating_sub(2)).map(|(_, value)| *value).unwrap_or(1.0),
            constants.last().map(|(_, value)| *value).unwrap_or(1.0),
            0.0,
        )
    };
    Some(NativeSelectionSoundCue {
        registry_name: sound_field.to_ascii_lowercase(),
        category,
        volume,
        pitch_base,
        pitch_random_range,
    })
}

fn compiled_name_selection_rule(
    item: &NativeHeldItemReductionInput,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<NativeNameSelectionRule> {
    let class_key = simple_java_class_name(&item.class_name);
    let path = class_files.get(class_key)?;
    let bytes = fs::read(path).ok()?;
    let class = ClassFile::parse(&bytes).ok()?;

    let use_method = class.methods.iter().find(|method| {
        is_legacy_item_use_hook(&method.name)
    })?;
    let use_code = use_method.code.as_ref()?;
    let use_instructions = decode_instructions(&use_code.code).ok()?;
    let regex_match_indices = use_instructions.iter().enumerate().filter_map(|(index, instruction)| {
        let (_, name, _) = compiled_selection_instruction_member(&class, instruction)?;
        (name == "regexMatch").then_some(index)
    }).collect::<Vec<_>>();
    if regex_match_indices.is_empty() { return None; }
    let has_damage = use_instructions.iter().any(|instruction| {
        compiled_selection_instruction_member(&class, instruction)
            .is_some_and(|(_, name, _)| name == "dealMaxHealth")
    });
    if !has_damage { return None; }

    let group_tag = use_instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (_, name, _) = compiled_selection_instruction_member(&class, instruction)?;
        if !matches!(name.as_str(), "func_74762_e" | "getInt" | "getInteger") {
            return None;
        }
        let next_regex_call = regex_match_indices.iter()
            .any(|regex_index| *regex_index > index && *regex_index <= index + 14);
        next_regex_call.then(|| compiled_selection_string_before(&class, &use_instructions, index))
            .flatten()
    })?;

    let damage_call = use_instructions.iter().enumerate().find(|(_, instruction)| {
        compiled_selection_instruction_member(&class, instruction)
            .is_some_and(|(_, name, _)| name == "dealMaxHealth")
    })?;
    let damage_window = use_instructions.iter().take(damage_call.0).rev().take(18)
        .collect::<Vec<_>>();
    let damage_divisor = damage_window.iter()
        .find_map(|instruction| {
            compiled_attack_integer(&class, instruction).filter(|value| *value > 0)
        })
        .and_then(|value| u32::try_from(value).ok())?;
    let damage_multiplier = damage_window.iter()
        .find_map(|instruction| {
            compiled_attack_float(&class, instruction)
                .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0)
        })
        .unwrap_or(1.0);

    let mode_method = class.methods.iter().find(|method| method.name == "modeUpdate")?;
    let boolean_writes = compiled_selection_method_key_set(
        &class, mode_method, &["func_74757_a", "putBoolean", "setBoolean"]
    );
    let boolean_reads = compiled_selection_method_key_set(
        &class, mode_method, &["func_74767_n", "getBoolean"]
    );
    let cycling_tag = boolean_writes.intersection(&boolean_reads)
        .next()?.to_owned();

    let held_tick = class.methods.iter().find(|method| method.name == "heldTick")?;
    let held_booleans = compiled_selection_method_key_set(
        &class, held_tick, &["func_74767_n", "getBoolean"]
    );
    let held_integers = compiled_selection_method_key_set(
        &class, held_tick, &["func_74762_e", "getInt", "getInteger"]
    );
    if !held_booleans.contains(&cycling_tag) || !held_integers.contains(&group_tag) {
        return None;
    }
    let held_code = held_tick.code.as_ref()?;
    let held_instructions = decode_instructions(&held_code.code).ok()?;
    let reads_entity_age = held_instructions.iter().any(|instruction| {
        compiled_selection_instruction_member(&class, instruction)
            .is_some_and(|(_, name, descriptor)| {
                matches!(name.as_str(), "field_70173_aa" | "ticksExisted" | "tickCount")
                    && descriptor == "I"
            })
    });
    if !reads_entity_age { return None; }
    let cycle_sound = compiled_selection_sound_profile(&class, held_tick);
    let cycle_interval_ticks = held_instructions.iter().enumerate().find_map(|(index, instruction)| {
        if instruction.opcode != 0x70 { return None; } // irem
        held_instructions.iter().take(index).rev().take(8)
            .find_map(|candidate| compiled_attack_integer(&class, candidate))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=1200).contains(value))
    })?;

    Some(NativeNameSelectionRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        group_tag,
        cycling_tag,
        cycle_interval_ticks,
        damage_divisor,
        damage_multiplier,
        group_patterns: compiled_name_selection_patterns(&class)?,
        cycle_sound,
    })
}

/// Recover name-prefix selection attacks from source or compiled classes. The
/// bytecode path retains pattern field order and the original NBT toggle keys.
pub fn discover_name_selection_items_with_classes(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeNameSelectionRule> {
    let mut rules = items.iter().filter_map(|item| {
        source_name_selection_rule(item)
            .or_else(|| compiled_name_selection_rule(item, class_files))
    }).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

/// Source-only compatibility wrapper for focused parser tests and callers that
/// do not have compiled class metadata.
pub fn discover_name_selection_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeNameSelectionRule> {
    let mut rules = items.iter().filter_map(source_name_selection_rule).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_mode_switch_tag(source: &str, hit_body: &str) -> Option<String> {
    let methods = source_method_bodies(source);
    // modeUpdate helpers use the ItemStack as their first argument, regardless
    // of whether the decompiler named it stack, heldStack, or p_77644_1_.
    let calls_with_stack = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*(?:\s*,|\s*\))"
    ).ok()?;
    let setter_pattern = Regex::new(
        r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
    ).ok()?;
    let getter_pattern = Regex::new(
        r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?;
    let mut queue = calls_with_stack.captures_iter(hit_body)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    let mut visited = BTreeSet::new();
    for _depth in 0..4 {
        let mut next = Vec::new();
        for method_name in queue {
            if !visited.insert(method_name.clone()) { continue; }
            let Some((_, body)) = methods.iter().find(|(name, _)| name == &method_name) else {
                continue;
            };
            if let Some(tag) = setter_pattern.captures(body).and_then(|capture| capture.get(1)) {
                let tag = tag.as_str();
                let has_reader = methods.iter().any(|(_, method_body)| {
                    getter_pattern.captures_iter(method_body)
                        .any(|capture| capture.get(1).is_some_and(|read| read.as_str() == tag))
                });
                if has_reader { return Some(tag.to_owned()); }
            }
            next.extend(calls_with_stack.captures_iter(body)
                .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        }
        queue = next;
        if queue.is_empty() { break; }
    }
    None
}


fn source_forbidden_blade_area_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeForbiddenBladeAreaRule> {
    let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, hit_body) = methods.iter().find(|(name, _)| is_legacy_hit_hook(name))?;
    if !(hit_body.contains("setHealth") || hit_body.contains("func_70606_j")) || !hit_body.contains("lowestHP") {
        return None;
    }
    let mode_tag = Regex::new(
        r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(hit_body).and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())?;
    let (_, mode_body) = methods.iter().find(|(name, _)| name == "modeUpdate")?;
    let int_setter = Regex::new(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"([^"]+)"\s*,\s*([01])\s*\)"#
    ).ok()?;
    let mode_values = int_setter.captures_iter(mode_body)
        .filter(|capture| capture.get(1).is_some_and(|value| value.as_str() == mode_tag.as_str()))
        .filter_map(|capture| capture.get(2)?.as_str().parse::<u8>().ok())
        .collect::<BTreeSet<_>>();
    if !mode_values.contains(&0) || !mode_values.contains(&1) {
        return None;
    }

    let radius = Regex::new(
        r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?([\d.]+)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?([\d.]+)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?([\d.]+)\s*[fFdD]?\s*\)"
    ).ok()?.captures(hit_body)?;
    let radius_x = radius.get(1)?.as_str().parse::<f32>().ok()?;
    let radius_y = radius.get(2)?.as_str().parse::<f32>().ok()?;
    let radius_z = radius.get(3)?.as_str().parse::<f32>().ok()?;
    if ![radius_x, radius_y, radius_z].iter().all(|value| value.is_finite() && *value > 0.0 && *value <= 128.0) {
        return None;
    }

    let health_loss_assignment = Regex::new(
        r"(?is)(?:int|float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:MathHelper\s*\.\s*func_76141_d|Math\s*\.\s*floor)\s*\(\s*([^;]+?)\s*\)\s*;"
    ).ok()?;
    let (multiplier_name, expression) = health_loss_assignment.captures(hit_body).and_then(|capture| {
        let name = capture.get(1)?.as_str().to_owned();
        let expr = capture.get(2)?.as_str().to_owned();
        (expr.contains("func_110143_aJ") || expr.contains("getHealth"))
            .then_some((name, expr))
    })?;
    let numbers = Regex::new(r"\d+(?:\.\d+)?").ok()?
        .captures_iter(&expression)
        .filter_map(|capture| capture.get(0)?.as_str().parse::<f32>().ok())
        .collect::<Vec<_>>();
    if numbers.len() < 3 { return None; }
    let missing_health_base = numbers[0];
    let missing_health_coefficient = numbers[1];
    let missing_health_divisor = *numbers.last()?;
    if ![missing_health_base, missing_health_coefficient, missing_health_divisor]
        .iter().all(|value| value.is_finite() && *value > 0.0) {
        return None;
    }

    let sound_pattern = Regex::new(
        r"(?is)SoundInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*SoundCategory\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*\+\s*[^,;]*?nextFloat\s*\(\s*\)\s*\*\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).ok()?;
    let sounds = sound_pattern.captures_iter(hit_body).collect::<Vec<_>>();
    let purple_sound_registry_name = sounds.first()
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_lowercase());
    let red_sound_registry_name = sounds.get(1)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_lowercase());
    let sound_category = sounds.first()
        .and_then(|capture| capture.get(2))
        .map(|value| value.as_str().to_owned())
        .unwrap_or_else(|| "PLAYERS".to_owned());
    let sound_volume = sounds.first()
        .and_then(|capture| capture.get(3))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .unwrap_or(1.0);
    let sound_pitch_base = sounds.first()
        .and_then(|capture| capture.get(4))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .unwrap_or(1.0);
    let sound_pitch_random_range = sounds.first()
        .and_then(|capture| capture.get(5))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .unwrap_or(0.0);

    let particle_pattern = Regex::new(
        r"(?is)setParticle\s*\(\s*ParticleInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\.\s*setSpread\s*\(\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*\)\s*\.\s*setCount\s*\(\s*(\d+)\s*\)\s*\.\s*setIgnoreRange\s*\(\s*(true|false)\s*\)"
    ).ok()?;
    let particle = particle_pattern.captures(hit_body);
    let particle_registry_name = particle.as_ref()
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_lowercase());
    let particle_spread = [
        particle.as_ref().and_then(|capture| capture.get(2))
            .and_then(|value| value.as_str().parse::<f64>().ok()).unwrap_or(0.0),
        particle.as_ref().and_then(|capture| capture.get(3))
            .and_then(|value| value.as_str().parse::<f64>().ok()).unwrap_or(0.0),
        particle.as_ref().and_then(|capture| capture.get(4))
            .and_then(|value| value.as_str().parse::<f64>().ok()).unwrap_or(0.0),
    ];
    let particle_count = particle.as_ref().and_then(|capture| capture.get(5))
        .and_then(|value| value.as_str().parse::<u32>().ok()).unwrap_or(0);
    let particle_ignore_range = particle.as_ref().and_then(|capture| capture.get(6))
        .is_some_and(|value| value.as_str().eq_ignore_ascii_case("true"));

    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let max_health_divisor = damage_call.find_iter(hit_body).find_map(|call| {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(hit_body, open, '(', ')').ok()?;
        let parts = crate::source::java::split_top_level(&arguments, ',');
        let divisor = parts.get(2)?.trim().parse::<u32>().ok()?;
        let multiplier = parts.get(3)?.trim();
        (divisor > 0 && multiplier.contains(&multiplier_name)).then_some(divisor)
    })?;
    Some(NativeForbiddenBladeAreaRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        mode_tag,
        radius_x,
        radius_y,
        radius_z,
        max_health_divisor: max_health_divisor,
        missing_health_base,
        missing_health_coefficient,
        missing_health_divisor,
        purple_sound_registry_name,
        red_sound_registry_name,
        sound_category,
        sound_volume,
        sound_pitch_base,
        sound_pitch_random_range,
        particle_registry_name,
        particle_spread,
        particle_count,
        particle_ignore_range,
    })
}

/// Recover the Forbidden Blade's two mode-driven area effects without relying on
/// the item's localized name: health equalization in one mode, and missing-health
/// scaled max-health damage in the other.
pub fn discover_forbidden_blade_area_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeForbiddenBladeAreaRule> {
    let mut rules = items.iter()
        .filter_map(source_forbidden_blade_area_rule)
        .collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_mode_switch_melee_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeModeSwitchMeleeRule> {
    let filtered = crate::conversion::items::lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&filtered);
    let methods = source_method_bodies(&source);
    for (name, body) in methods.iter().filter(|(name, _)| is_legacy_hit_hook(name)) {
        let Some(mode_tag) = source_stack_boolean_tag(&source, body)
            .or_else(|| source_mode_switch_tag(&source, body)) else { continue; };
        let Some(toggle_tag) = source_mode_switch_tag(&source, body) else { continue; };
        if toggle_tag != mode_tag { continue; }
        let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
        let mut divisor = None;
        let mut target_y_min = None;
        for call in damage_call.find_iter(body) {
            let open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(body, open, '(', ')').ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            let Some(entity) = arguments.get(1).map(|value| value.trim()) else { continue; };
            let Some(value) = arguments.get(2).and_then(|value| value.trim().parse::<u32>().ok()) else { continue; };
            if value == 0 { continue; }
            let y_pattern = Regex::new(&format!(
                r"(?is)\b{}\s*\.\s*(?:field_70163_u|getY\s*\(\s*\))\s*>\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?",
                regex::escape(entity)
            )).ok()?;
            target_y_min = y_pattern.captures(body).and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f64>().ok())
                .filter(|value| value.is_finite() && *value >= -4096.0 && *value <= 4096.0);
            divisor = Some(value);
            break;
        }
        let Some(divisor) = divisor else { continue; };
        let toggle_called = source_mode_switch_tag(&source, body).is_some();
        if !toggle_called { continue; }
        let radius_pattern = Regex::new(
            r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*\)"
        ).ok()?;
        let area_radius = radius_pattern.captures(body).and_then(|capture| {
            let x = capture.get(1)?.as_str().parse::<f32>().ok()?;
            let y = capture.get(2)?.as_str().parse::<f32>().ok()?;
            let z = capture.get(3)?.as_str().parse::<f32>().ok()?;
            (x.is_finite() && y.is_finite() && z.is_finite()
                && x > 0.0 && y > 0.0 && z > 0.0
                && (x-y).abs() < 0.001 && (x-z).abs() < 0.001)
                .then_some(x)
        });
        let Some(launch_velocity_y) = Regex::new(
            r"(?is)(?:field_70181_x\s*=|setDeltaMovement\s*\([^,]+,)\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?"
        ).ok().and_then(|pattern| pattern.captures(body))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 64.0) else { continue; };
        let has_launch = Regex::new(r"(?is)field_70181_x\s*=|setDeltaMovement\s*\(")
            .ok()?.is_match(body);
        if !has_launch { continue; }
        let launch_area_radius = area_radius.filter(|_| {
            Regex::new(r"(?is)for\s*\(\s*EntityLivingBase\s+[A-Za-z_$][A-Za-z0-9_$]*\s*:")
                .ok().is_some_and(|pattern| pattern.is_match(body))
        });
        let mut player_variables = BTreeSet::<String>::new();
        let typed_player = Regex::new(
            r"(?i)\b(?:EntityPlayerMP|EntityPlayer|ServerPlayer|Player)\s+([A-Za-z_$][A-Za-z0-9_$]*)"
        ).ok()?;
        player_variables.extend(typed_player.captures_iter(&source)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        // Some handlers accept EntityLivingBase and narrow the player variable at runtime.
        let narrowed_player = Regex::new(
            r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s+instanceof\s+(?:EntityPlayerMP|EntityPlayer|ServerPlayer|Player)\b"
        ).ok()?;
        player_variables.extend(narrowed_player.captures_iter(body)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        let launch_attacker = player_variables.iter().any(|variable| {
            Regex::new(&format!(
                r"(?is)\b{}\s*\.\s*(?:field_70181_x|setDeltaMovement)",
                regex::escape(variable)
            )).ok().is_some_and(|pattern| pattern.is_match(body))
        });
        return Some(NativeModeSwitchMeleeRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            mode_tag,
            max_health_divisor: divisor,
            target_y_min,
            area_radius,
            launch_velocity_y,
            launch_area_radius,
            launch_attacker,
        });
    }
    None
}

/// Recover paired mode-switch melee behavior when a hit both toggles a boolean
/// stack tag and chooses between a max-health execution and a launch effect.
pub fn discover_mode_switch_melee_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeModeSwitchMeleeRule> {
    let mut rules = items.iter().filter_map(source_mode_switch_melee_rule).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn discover_max_health_attack_items(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
    roots: &[PathBuf],
) -> Vec<NativeMaxHealthAttackItemRule> {
    let effect_fields = discover_potion_field_registry_names(roots, class_files);
    let mut rules = Vec::new();
    for item in items {
        if source_mode_switch_melee_rule(item).is_some()
            || source_name_selection_rule(item).is_some()
        {
            continue;
        }
        let variant_source = crate::conversion::items::lore::filter_legacy_registry_variant(
            &item.source_text, &item.registry_name
        ).unwrap_or_else(|| item.source_text.clone());
        let source = crate::source::java::strip_java_comments(&variant_source);
        let source_methods = source_method_bodies(&source);
        let hit_hooks = source_methods.iter()
            .filter(|(name, _)| is_legacy_hit_hook(name))
            .cloned()
            .collect::<Vec<_>>();
        if let Some((_, player_only)) = hit_hooks.iter()
            .find_map(|(_, body)| source_health_exchange_parameters(body).map(|player_only| (body, player_only))) {
            rules.push(NativeMaxHealthAttackItemRule {
                registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                    .trim().to_ascii_lowercase(),
                divisor: 1,
                multiplier: 0.0,
                hit_return_value: Some(true),
                post_hit_effects: Vec::new(),
                health_conditions: NativeMaxHealthAttackHealthConditions::default(),
                health_exchange: true,
                health_exchange_target_players_only: player_only,
                target_effect_count_multiplier: false,
                required_stack_boolean_tag: None,
                mode_toggle_tag: None,
                lifesteal_on_hit: false,
                cooldown_true_damage: None,
            });
            continue;
        }
        let source_hit_hook = hit_hooks.into_iter()
            .find_map(|(_, body)| source_max_health_attack_parameters(&body).map(|parameters| (parameters, body)));
        let health_conditions = source_hit_hook.as_ref()
            .map(|(_, body)| source_max_health_attack_health_conditions(body))
            .unwrap_or_default();
        let target_effect_count_multiplier = source_hit_hook.as_ref()
            .is_some_and(|(_, body)| source_max_health_attack_uses_target_effect_count(body));
        let required_stack_boolean_tag = source_hit_hook.as_ref()
            .and_then(|(_, body)| source_stack_boolean_tag(&source, body));
        let mode_toggle_tag = source_mode_toggle_tag(&source);
        let cooldown_true_damage = source_hit_hook.as_ref().and_then(|(_, body)| {
            source_cooldown_gated_true_damage_branch(body, &source_methods)
        });
        let source_parameters = source_hit_hook.as_ref().map(|(parameters, _)| *parameters);
        let source_divisor = source_parameters.map(|(divisor, _)| divisor);
        let mut post_hit_effects = source_hit_hook.as_ref()
            .map(|(_, body)| discover_successful_hit_effects(body, &effect_fields))
            .unwrap_or_default();
        if post_hit_effects.is_empty() {
            post_hit_effects = compiled_max_health_post_hit_effects_in_hierarchy(
                &item.class_name, class_files, &effect_fields
            );
        }
        let source_return_value = source_hit_hook.as_ref()
            .and_then(|(_, body)| source_hit_hook_constant_return(body));

        let compiled_parameters = if source_parameters.is_none() {
            compiled_max_health_attack_parameters_in_hierarchy(&item.class_name, class_files)
        } else {
            None
        };
        let compiled_return_value = if source_parameters.is_none() {
            compiled_max_health_attack_return_value_in_hierarchy(&item.class_name, class_files)
        } else {
            None
        };
        let Some((divisor, multiplier)) = source_parameters.or(compiled_parameters) else { continue; };
        rules.push(NativeMaxHealthAttackItemRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            divisor,
            multiplier,
            hit_return_value: source_return_value.or(compiled_return_value),
            post_hit_effects,
            health_conditions,
            health_exchange: false,
            health_exchange_target_players_only: false,
            target_effect_count_multiplier,
            required_stack_boolean_tag,
            mode_toggle_tag,
            lifesteal_on_hit: source_hit_hook.as_ref().is_some_and(|(_, body)| {
                source_max_health_attack_has_lifesteal(body)
            }),
            cooldown_true_damage,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn enhanced_class_returns_true(
    class_name: &str,
    method_name: &str,
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> bool {
    let simple_name = class_name.rsplit('/').next().unwrap_or(class_name);
    let class_decl = Regex::new(&format!(
        r"(?is)\bclass\s+{}\b[^{{]*\{{",
        regex::escape(simple_name)
    )).unwrap();
    let returns_true = Regex::new(r"(?is)\breturn\s+true\s*;").unwrap();

    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let source = crate::source::java::strip_java_comments(&source);
            let Some(class_match) = class_decl.find(&source) else { continue; };
            let open = class_match.end().saturating_sub(1);
            let Ok((class_body, _)) = crate::source::java::extract_balanced(&source, open, '{', '}') else { continue; };
            if source_method_bodies(&class_body).iter().any(|(name, body)| {
                name == method_name && returns_true.is_match(body)
            }) {
                return true;
            }
        }
    }

    // Compiled-only input: recognize a boolean marker method that returns true.
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        if class.this_name().is_none_or(|name| name.rsplit('/').next() != Some(simple_name)) {
            continue;
        }
        for method in class.methods.iter().filter(|method| method.name == method_name && method.descriptor.ends_with(")Z")) {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            if instructions.windows(2).any(|window| window[0].opcode == 0x04 && window[1].opcode == 0xac) {
                return true;
            }
        }
    }
    false
}

/// Recover a source mod's equipment multiplier from a method that iterates armor,
/// applies a complete-set branch, and clamps the multiplier. No source method,
/// armor class, registry prefix, or mod namespace is assumed.
/// Recover simple IMaxReducible item hooks as multiplier rules. This deliberately
/// skips cooldown/NBT side-effect methods until their state adapters are available.
#[derive(Debug, Clone)]
struct NativeHeldItemDamageChargeProfile {
    tag: String,
    maximum: u32,
    charge_per_max_health_percent: f32,
    attack_threshold: u32,
    player_target_divisor: u32,
    other_target_divisor: u32,
    multiplier_divisor: u32,
}

/// Recover a held item's normalized incoming-damage charge and its charged melee
/// release. The tag, cap, charge rate, thresholds and target divisors all come
/// from source; no registry name or Lost Infinity class name is required.
fn source_held_item_damage_charge_profile(
    source: &str,
) -> Option<NativeHeldItemDamageChargeProfile> {
    let source = crate::source::java::strip_java_comments(source);
    let methods = source_method_bodies(&source);
    let (_, reduction_body) = methods.iter()
        .find(|(name, _)| name == "reduceMaxDamage")?;

    let charge_rate = Regex::new(
        r"(?is)Math\s*\.\s*round\s*\(\s*damage\s*/\s*player\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*\*\s*(\d+(?:\.\d+)?)"
    ).ok()?.captures(reduction_body)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 10000.0)?;
    let tag = Regex::new(
        r#"(?is)(?:func_74762_e|getInteger)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(reduction_body)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())?;
    let tag_pattern = regex::escape(&tag);
    let write_pattern = Regex::new(&format!(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{tag_pattern}"\s*,"#
    )).ok()?;
    if !write_pattern.is_match(reduction_body) {
        return None;
    }
    if !Regex::new(r"(?is)newChargeTotal\s*=\s*[^;]*(?:getInteger|func_74762_e)\s*\(")
        .ok()?.is_match(reduction_body) {
        return None;
    }
    let maximum = Regex::new(
        r"(?is)if\s*\(\s*newChargeTotal\s*>\s*(\d+)\s*\)"
    ).ok()?.captures(reduction_body)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value > 0 && *value <= 1_000_000)?;
    if !Regex::new(r"(?is)newChargeTotal\s*=\s*\d+\s*;")
        .ok()?.is_match(reduction_body) {
        return None;
    }

    let (_, hit_body) = methods.iter().find(|(name, _)| {
        name.eq_ignore_ascii_case("func_77644_a")
            || name.eq_ignore_ascii_case("hitEntity")
            || name.eq_ignore_ascii_case("hurtEnemy")
    })?;
    if !write_pattern.is_match(hit_body) {
        return None;
    }
    let charge_read = Regex::new(&format!(
        r#"(?is)(?:int|Integer)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*(?:func_74762_e|getInteger)\s*\(\s*"{tag_pattern}"\s*\)"#
    )).ok()?.captures(hit_body)?;
    let charge_variable = charge_read.get(1)?.as_str();
    let threshold = Regex::new(&format!(
        r"(?is)\b{}\s*>=\s*(\d+)",
        regex::escape(charge_variable)
    )).ok()?.captures(hit_body)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value > 0)?;
    let multiplier = Regex::new(&format!(
        r"(?is)(?:int|float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*Math\s*\.\s*floorDiv\s*\(\s*{}\s*,\s*(\d+)\s*\)",
        regex::escape(charge_variable)
    )).ok()?.captures(hit_body)?;
    let multiplier_variable = multiplier.get(1)?.as_str();
    let multiplier_divisor = multiplier.get(2)?.as_str().parse::<u32>().ok()
        .filter(|value| *value > 0)?;

    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let call = damage_call.find(hit_body)?;
    let open = call.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(hit_body, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    if arguments.len() < 4 {
        return None;
    }
    let divisor_variable = arguments.get(2)?.trim();
    let multiplier_argument = arguments.get(3)?.trim();
    if !Regex::new(&format!(r"(?is)\b{}\b", regex::escape(multiplier_variable)))
        .ok()?.is_match(multiplier_argument) {
        return None;
    }
    let divisor_declaration = Regex::new(&format!(
        r"(?is)(?:int|Integer)\s+{}\s*=\s*(\d+)",
        regex::escape(divisor_variable)
    )).ok()?.captures(hit_body)?;
    let player_target_divisor = divisor_declaration.get(1)?.as_str().parse::<u32>().ok()
        .filter(|value| *value > 0)?;
    if !Regex::new(r"(?is)\btarget\s+instanceof\s+(?:EntityPlayer|Player|ServerPlayer)\b")
        .ok()?.is_match(hit_body) {
        return None;
    }
    let other_target_divisor = Regex::new(&format!(
        r"(?is)\b{}\s*=\s*(\d+)",
        regex::escape(divisor_variable)
    )).ok()?.captures_iter(hit_body).filter_map(|capture| {
        capture.get(1)?.as_str().parse::<u32>().ok()
    }).find(|value| *value != player_target_divisor)
        .filter(|value| *value > 0)?;
    if !Regex::new(&format!(
            r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{tag_pattern}"\s*,\s*0\s*\)"#
        )).ok()?.is_match(hit_body) {
        return None;
    }

    Some(NativeHeldItemDamageChargeProfile {
        tag,
        maximum,
        charge_per_max_health_percent: charge_rate,
        attack_threshold: threshold,
        player_target_divisor,
        other_target_divisor,
        multiplier_divisor,
    })
}

fn source_tooltip_damage_type_immunities(source: &str) -> Vec<String> {
    let source = crate::source::java::strip_java_comments(source);
    let methods = source_method_bodies(&source);
    let tooltip_methods = ["func_77624_a", "addInformation", "appendHoverText", "appendTooltip"];
    let string_literal = Regex::new(r#""((?:\\.|[^"\\])*)""#)
        .expect("Java string literal regex");
    let sonic_immunity = Regex::new(
        r"(?i)\b(?:immune|immunity)\b.{0,40}\bsonic\b|\bsonic\b.{0,40}\b(?:immune|immunity)\b"
    ).expect("sonic immunity description regex");
    let negated_immunity = Regex::new(
        r"(?i)\b(?:not|never|no)\b.{0,24}\b(?:immune|immunity)\b|\b(?:immune|immunity)\b.{0,24}\b(?:not|no)\b"
    ).expect("negative immunity description regex");

    let mut immunities = BTreeSet::new();
    for (_, body) in methods.iter().filter(|(name, _)| tooltip_methods.contains(&name.as_str())) {
        for capture in string_literal.captures_iter(body) {
            let Some(value) = capture.get(1).map(|value| value.as_str()) else { continue; };
            let value = value.replace("\\n", " ").replace("\\t", " ");
            if sonic_immunity.is_match(&value) && !negated_immunity.is_match(&value) {
                immunities.insert("minecraft:sonic_boom".to_owned());
            }
        }
    }
    immunities.into_iter().collect()
}

pub fn discover_held_item_reductions(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeHeldItemReductionRule> {
    let class_implements = Regex::new(
        r"(?is)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*[^{]*\bimplements\b[^{]*\bIMaxReducible\b"
    ).unwrap();
    let reduction = Regex::new(
        r"(?is)(?:newMulti\s*=\s*)?reductionMultiplier\s*-\s*(\d+(?:\.\d+)?)[fFdD]?"
    ).unwrap();
    let health_threshold = Regex::new(
        r"(?is)(?:getHealth|func_110143_aJ)\s*\(\s*\)\s*>\s*[^;{}]*(?:getMaxHealth|func_110138_aP)\s*\(\s*\)\s*/\s*(\d+(?:\.\d+)?)"
    ).unwrap();

    let mut rules = Vec::new();
    for item in items {
        if item.source_text.is_empty() || !class_implements.is_match(&item.source_text) {
            continue;
        }
        let bodies = source_method_bodies(&item.source_text);
        let Some((_, body)) = bodies.iter().find(|(name, _)| name == "reduceMaxDamage") else {
            continue;
        };
        if body.contains("showDurabilityBar") || body.contains("getTagCompound") || body.contains("lastUse") {
            continue;
        }
        let amounts = reduction.captures_iter(body)
            .filter_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value < 1.0)
            .collect::<Vec<_>>();
        if amounts.is_empty() || amounts.len() > 2 || !body.contains("return") {
            continue;
        }
        let threshold = health_threshold.captures(body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0);
        if amounts.len() == 2 && threshold.is_none() {
            continue;
        }
        if amounts.len() == 1 && threshold.is_some() {
            continue;
        }

        let charge = source_held_item_damage_charge_profile(&item.source_text);
        rules.push(NativeHeldItemReductionRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            health_threshold_fraction: threshold.map(|divisor| 1.0 / divisor),
            above_threshold_reduction: amounts[0],
            at_or_below_threshold_reduction: amounts.get(1).copied().unwrap_or(amounts[0]),
            charge_tag: charge.as_ref().map(|profile| profile.tag.clone()),
            charge_maximum: charge.as_ref().map(|profile| profile.maximum).unwrap_or(0),
            charge_per_max_health_percent: charge.as_ref()
                .map(|profile| profile.charge_per_max_health_percent).unwrap_or(0.0),
            charge_attack_threshold: charge.as_ref().map(|profile| profile.attack_threshold).unwrap_or(0),
            charge_player_target_divisor: charge.as_ref().map(|profile| profile.player_target_divisor).unwrap_or(0),
            charge_other_target_divisor: charge.as_ref().map(|profile| profile.other_target_divisor).unwrap_or(0),
            charge_multiplier_divisor: charge.as_ref().map(|profile| profile.multiplier_divisor).unwrap_or(0),
            true_damage_reduction: bodies.iter()
                .find(|(name, _)| name == "trueReduceMaxDamage")
                .and_then(|(_, body)| {
                    let values = reduction.captures_iter(body)
                        .filter_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
                        .filter(|value| value.is_finite() && *value > 0.0 && *value < 1.0)
                        .collect::<Vec<_>>();
                    (values.len() == 1
                        && body.matches("return").count() == 1
                        && !body.contains("if")
                        && !body.contains("getTagCompound")
                        && !body.contains("lastUse"))
                        .then_some(values[0])
                }),
            damage_type_immunities: source_tooltip_damage_type_immunities(&item.source_text),
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

/// Keep held-item rules even when the source mod has no recoverable custom armor set.
/// Some combat systems derive mitigation entirely from the items a player is holding.
/// Recover the source-backed reflection pattern independently for the normal and
/// true-damage IMaxNullable callbacks. More stateful callback bodies remain excluded.
pub fn discover_held_item_reactions(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeHeldItemReactionRule> {
    let implements_nullable = Regex::new(
        r"(?is)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*[^{]*\bimplements\b[^{]*\bIMaxNullable\b"
    ).unwrap();
    let radius_pattern = Regex::new(
        r"(?is)(?:func_72314_?b\s*\(\s*(?:\(double\)\s*)?|inflate\s*\(\s*)(\d+(?:\.\d+)?)"
    ).unwrap();
    let delta = Regex::new(
        r"(?is)\b(?:float|double)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*originalDamage\s*-\s*newDamage"
    ).unwrap();
    let excludes_self = Regex::new(
        r"(?is)(?:func_110124_au|getUUID)\s*\(\s*\)\s*\.equals\s*\("
    ).unwrap();
    let living_entities = Regex::new(
        r"(?is)(?:EntityLivingBase|LivingEntity)\s*\.class"
    ).unwrap();
    let returns_new_damage = Regex::new(r"(?is)\breturn\s+newDamage\s*;").unwrap();
    let reflection_call = Regex::new(
        r"(?is)\bdealTrueDamage\s*\([^,]+,\s*[A-Za-z_$][A-Za-z0-9_$]*,\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
    ).unwrap();

    let reflected_radius = |source: &str, method_name: &str| -> Option<f32> {
        let (_, body) = source_method_bodies(source).into_iter()
            .find(|(name, _)| name == method_name)?;
        if !delta.is_match(&body)
            || !excludes_self.is_match(&body)
            || !living_entities.is_match(&body)
            || !returns_new_damage.is_match(&body)
            || !reflection_call.is_match(&body)
        {
            return None;
        }
        let value = radius_pattern.captures(&body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())?;
        (value.is_finite() && value > 0.0 && value <= 256.0).then_some(value)
    };

    let mut rules = Vec::new();
    for item in items {
        if item.source_text.is_empty() || !implements_nullable.is_match(&item.source_text) {
            continue;
        }
        let normal_radius = reflected_radius(&item.source_text, "nullableReaction");
        let true_radius = reflected_radius(&item.source_text, "trueNullableReaction");
        if normal_radius.is_none() && true_radius.is_none() {
            continue;
        }
        rules.push(NativeHeldItemReactionRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            reflected_damage_radius: normal_radius.unwrap_or(0.0),
            true_damage_reflected_damage_radius: true_radius,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn merge_held_item_reactions(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeHeldItemReactionRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() {
        return plan;
    }
    let mut plan = plan.unwrap_or_default();
    plan.held_item_reactions.append(&mut rules);
    plan.held_item_reactions.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    plan.held_item_reactions.dedup_by(|left, right| left.registry_name == right.registry_name);
    Some(plan)
}

/// Recover expiring entity bindings stored on held items and used by custom
/// max-health damage to reject attacks from a bound attacker. The source must
/// show entity-id capture, timestamp capture, and a matching expiry comparison.
pub fn discover_bound_target_damage_restrictions(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeBoundTargetDamageRestrictionRule> {
    let entity_id_local = Regex::new(
        r"(?is)\b(?:int|var)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*(?:func_145782_y|getId)\s*\(\s*\)\s*;"
    ).unwrap();
    let id_write = Regex::new(
        r#"(?is)(?:func_74768_a|putInt)\s*\(\s*["']([^"']+)["']\s*,\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"#
    ).unwrap();
    let time_write = Regex::new(
        r#"(?is)(?:func_74772_a|putLong)\s*\(\s*["']([^"']+)["']\s*,\s*System\.currentTimeMillis\s*\(\s*\)\s*\)"#
    ).unwrap();
    let expiry_check = Regex::new(
        r#"(?is)System\.currentTimeMillis\s*\(\s*\)\s*<\s*[A-Za-z_$][A-Za-z0-9_$]*\.(?:func_74763_f|getLong)\s*\(\s*["']([^"']+)["']\s*\)\s*\+\s*(\d+)(?:L|l)?"#
    ).unwrap();

    let mut rules = Vec::new();
    for item in items {
        let source = item.source_text.as_str();
        if source.trim().is_empty() { continue; }
        let id_locals = entity_id_local.captures_iter(source)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        if id_locals.is_empty() { continue; }
        let id_tags = id_write.captures_iter(source)
            .filter(|capture| capture.get(2).is_some_and(|value| id_locals.contains(value.as_str())))
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        let time_tags = time_write.captures_iter(source)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        let expiries = expiry_check.captures_iter(source)
            .filter_map(|capture| Some((
                capture.get(1)?.as_str().to_owned(),
                capture.get(2)?.as_str().parse::<u64>().ok()?,
            )))
            .collect::<BTreeMap<_, _>>();
        let mut paired_ids = Vec::new();
        let mut paired_times = Vec::new();
        for id_tag in id_tags {
            let Some(suffix) = id_tag.strip_prefix("id") else { continue; };
            let time_tag = format!("time{suffix}");
            if time_tags.contains(&time_tag) {
                paired_ids.push(id_tag);
                paired_times.push(time_tag);
            }
        }
        let windows = expiries.iter()
            .filter(|(tag, _)| time_tags.contains(*tag))
            .map(|(_, window)| *window)
            .collect::<BTreeSet<_>>();
        if paired_ids.is_empty() || windows.len() != 1 { continue; }
        let Some(expiry_millis) = windows.first().copied().filter(|value| *value > 0) else { continue; };
        rules.push(NativeBoundTargetDamageRestrictionRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            entity_id_tags: paired_ids,
            timestamp_tags: paired_times,
            expiry_millis,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn merge_bound_target_damage_restrictions(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeBoundTargetDamageRestrictionRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() { return plan; }
    let mut plan = plan.unwrap_or_default();
    plan.bound_target_restrictions.append(&mut rules);
    plan.bound_target_restrictions.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    plan.bound_target_restrictions.dedup_by(|left, right| left.registry_name == right.registry_name);
    Some(plan)
}

pub fn merge_held_item_reductions(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeHeldItemReductionRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() {
        return plan;
    }
    let mut plan = plan.unwrap_or_default();
    plan.held_item_reductions.append(&mut rules);
    plan.held_item_reductions.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    plan.held_item_reductions.dedup_by(|left, right| left.registry_name == right.registry_name);
    Some(plan)
}

fn simple_java_class_name(value: &str) -> &str {
    value.rsplit(['/', '.']).next().unwrap_or(value)
}

fn class_is_derived_from(
    class_name: &str,
    base_class: &str,
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> bool {
    let target = simple_java_class_name(base_class);
    let child = simple_java_class_name(class_name);
    if child == target { return true; }

    let parents = class_parent_map(roots, class_files);

    let mut current = child.to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..32 {
        if !visited.insert(current.clone()) { break; }
        let Some(parent) = parents.get(&current) else { break; };
        if parent == target { return true; }
        current = parent.clone();
    }
    false
}

fn class_parent_map(
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> std::sync::Arc<BTreeMap<String, String>> {
    use std::hash::{Hash, Hasher};
    use std::sync::{Arc, Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<std::collections::HashMap<u64, Arc<BTreeMap<String, String>>>>> = OnceLock::new();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    roots.hash(&mut hasher);
    for (name, path) in class_files { name.hash(&mut hasher); path.hash(&mut hasher); }
    let key = hasher.finish();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(found) = cache.lock().unwrap().get(&key) { return found.clone(); }
    let declaration = Regex::new(
        r"(?is)\bclass\s+([A-Za-z_$][A-Za-z0-9_$]*)(?:\s+extends\s+([A-Za-z0-9_$.]+))?"
    ).unwrap();
    let mut parents = BTreeMap::<String, String>::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let source = crate::source::java::strip_java_comments(&source);
            for capture in declaration.captures_iter(&source) {
                let (Some(class_name), Some(parent_name)) = (capture.get(1), capture.get(2)) else { continue; };
                parents.insert(
                    class_name.as_str().to_owned(),
                    simple_java_class_name(parent_name.as_str()).to_owned(),
                );
            }
        }
    }

    // Compiled-only classes expose their direct superclass in the class-file header.
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let (Some(name), Some(parent)) = (class.this_name(), class.super_name()) else { continue; };
        parents.insert(
            simple_java_class_name(name).to_owned(),
            simple_java_class_name(parent).to_owned(),
        );
    }

    let parents = Arc::new(parents);
    cache.lock().unwrap().insert(key, parents.clone());
    parents
}

fn compiled_equipment_reduction_candidate(
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<(f32, f32, f32, f32, f32, String, Option<String>)> {
    let mut best = None::<(f32, f32, f32, f32, f32, String, Option<String>)>;
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            let mut calls = Vec::<(String, String, String)>::new();
            let mut instance_types = Vec::<String>::new();
            let mut float_constants = Vec::<(usize, f32)>::new();
            let mut max_call_offsets = BTreeSet::new();

            for instruction in &instructions {
                match instruction.opcode {
                    0xb6..=0xb9 if instruction.operands.len() >= 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let Some(reference) = class.member_reference(index) {
                            if reference.0 == "java/lang/Math" && reference.1 == "max" {
                                max_call_offsets.insert(instruction.offset);
                            }
                            calls.push(reference);
                        }
                    }
                    0xc1 if instruction.operands.len() == 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let Some(name) = class.class_name(index) {
                            instance_types.push(name.rsplit('/').next().unwrap_or(name).to_owned());
                        }
                    }
                    0x12 if instruction.operands.len() == 1 => {
                        if let Some(crate::bytecode::ConstantValue::Float(value)) = class.constant(instruction.operands[0] as u16) {
                            float_constants.push((instruction.offset, value));
                        }
                    }
                    0x13 if instruction.operands.len() == 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let Some(crate::bytecode::ConstantValue::Float(value)) = class.constant(index) {
                            float_constants.push((instruction.offset, value));
                        }
                    }
                    0x0b => float_constants.push((instruction.offset, 0.0)),
                    0x0c => float_constants.push((instruction.offset, 1.0)),
                    0x0d => float_constants.push((instruction.offset, 2.0)),
                    _ => {}
                }
            }

            let has_armor_inventory = calls.iter().any(|(_, name, _)| {
                matches!(name.as_str(), "getArmorInventoryList" | "getArmorSlots" | "func_184193_aE" | "armorSlots")
            });
            let has_complete_set = calls.iter().any(|(_, name, _)| {
                matches!(name.as_str(), "isWearingAnySet" | "isWearingFullSet" | "hasFullSet" | "hasCompleteSet" | "isFullSet")
            });
            let Some(base_class) = instance_types.first().cloned() else { continue; };
            if !has_armor_inventory || !has_complete_set || max_call_offsets.is_empty() { continue; }

            let mut reductions = Vec::new();
            for (offset, value) in &float_constants {
                if !value.is_finite() || *value <= 0.0 || *value >= 1.0 { continue; }
                let Some(index) = instructions.iter().position(|instruction| instruction.offset == *offset) else { continue; };
                if instructions.iter().skip(index + 1).take(3).any(|instruction| instruction.opcode == 0x66) {
                    reductions.push(*value);
                }
            }
            reductions.sort_by(f32::total_cmp);
            reductions.dedup_by(|left, right| (*left - *right).abs() < 0.000001);
            if reductions.len() < 2 { continue; }

            let Some(minimum) = float_constants.iter().find_map(|(offset, value)| {
                if (*value - 0.2).abs() > 0.0001 { return None; }
                max_call_offsets.iter().any(|call_offset| call_offset > offset && call_offset - offset <= 16)
                    .then_some(*value)
            }) else { continue; };

            let enhanced_method = calls.iter().find_map(|(_, name, _)| {
                let lower = name.to_ascii_lowercase();
                ["prime", "enhanced", "upgraded", "elite", "advanced"]
                    .iter().any(|marker| lower.contains(marker))
                    .then(|| name.clone())
            });
            let score = reductions.len() as f32 + if enhanced_method.is_some() { 2.0 } else { 0.0 };
            if best.as_ref().is_none_or(|(old_score, ..)| score > *old_score) {
                best = Some((
                    score, reductions[0], reductions[1],
                    *reductions.last().unwrap_or(&reductions[1]),
                    minimum, base_class, enhanced_method
                ));
            }
        }
    }
    best.map(|(score, per_piece, normal_bonus, enhanced_bonus, minimum, base_class, method)| {
        (score, per_piece, normal_bonus, enhanced_bonus, minimum, base_class, method)
    })
}

/// Recover a source mod's equipment multiplier from a method that iterates armor,
/// checks a custom armor base type, applies a complete-set branch, and clamps the
/// result. Registry names and the base class are both discovered from source/bytecode.
pub fn discover_equipment_damage_reduction(
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
    sets: &[NativeArmorSetReductionInput],
) -> Option<NativeEquipmentReductionPlan> {
    let armor_inventory = Regex::new(
        r"(?i)(?:getArmorInventoryList|getArmorSlots|func_184193_aE|armorSlots)"
    ).unwrap();
    let complete_set = Regex::new(
        r"(?i)(?:isWearingAnySet|isWearingFullSet|hasFullSet|hasCompleteSet|isFullSet)"
    ).unwrap();
    let armor_base_type = Regex::new(r"(?i)\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$.]*)").unwrap();
    let subtract = Regex::new(r"(?i)-=\s*(\d+(?:\.\d+)?)[fFdD]?").unwrap();
    let floor = Regex::new(
        r"(?is)Math\s*\.\s*max\s*\(\s*[^,]+,\s*(\d*\.\d+)\s*[fF]?\s*\)"
    ).unwrap();
    let method_call = Regex::new(r"(?i)\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\(").unwrap();

    let mut candidate: Option<(f32, f32, f32, f32, f32, String, Option<String>)> = None;
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            for (_, body) in source_method_bodies(&source) {
                if !armor_inventory.is_match(&body)
                    || !complete_set.is_match(&body)
                { continue; }
                let Some(base_class) = armor_base_type.captures(&body)
                    .and_then(|capture| capture.get(1))
                    .map(|value| value.as_str().to_owned())
                else { continue; };
                let Some(minimum) = floor.captures(&body)
                    .and_then(|capture| capture.get(1))
                    .and_then(|value| value.as_str().parse::<f32>().ok())
                else { continue; };

                let mut reductions = subtract.captures_iter(&body)
                    .filter_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
                    .filter(|value| value.is_finite() && *value > 0.0 && *value < 1.0)
                    .collect::<Vec<_>>();
                reductions.sort_by(f32::total_cmp);
                reductions.dedup_by(|left, right| (*left - *right).abs() < 0.000001);
                if reductions.len() < 2 { continue; }

                let per_piece = reductions[0];
                let normal_bonus = reductions.get(1).copied().unwrap_or(per_piece);
                let enhanced_bonus = reductions.last().copied().unwrap_or(normal_bonus);
                let enhanced_method = method_call.captures_iter(&body).find_map(|capture| {
                    let name = capture.get(1)?.as_str();
                    let lower = name.to_ascii_lowercase();
                    ["prime", "enhanced", "upgraded", "elite", "advanced"]
                        .iter().any(|marker| lower.contains(marker))
                        .then(|| name.to_owned())
                });
                let score = reductions.len() as f32 + if enhanced_method.is_some() { 2.0 } else { 0.0 };
                if candidate.as_ref().is_none_or(|(old_score, ..)| score > *old_score) {
                    candidate = Some((
                        score, per_piece, normal_bonus, enhanced_bonus, minimum,
                        base_class, enhanced_method
                    ));
                }
            }
        }
    }

    let candidate = candidate.or_else(|| compiled_equipment_reduction_candidate(class_files));
    let (_, per_piece_reduction, normal_set_bonus, enhanced_set_bonus, minimum_multiplier, base_class, enhanced_method) =
        candidate?;

    let mut armor_piece_ids = BTreeSet::new();
    let mut enhanced_piece_ids = BTreeSet::new();
    let mut armor_sets = Vec::new();
    for set in sets {
        let mut valid_pieces = Vec::<(String, String)>::new();
        for (registry_name, piece_class) in set.registry_names.iter().zip(set.piece_classes.iter()) {
            if !class_is_derived_from(piece_class, &base_class, roots, class_files) { continue; }
            let id = registry_name.rsplit(':').next().unwrap_or(registry_name)
                .trim().to_ascii_lowercase();
            if id.is_empty() { continue; }
            armor_piece_ids.insert(id.clone());
            if enhanced_method.as_deref().is_some_and(|method| {
                enhanced_class_returns_true(piece_class, method, roots, class_files)
            }) {
                enhanced_piece_ids.insert(id.clone());
            }
            valid_pieces.push((id, piece_class.clone()));
        }
        let mut registry_names = valid_pieces.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>();
        registry_names.sort();
        registry_names.dedup();
        if registry_names.len() == 4 {
            armor_sets.push(NativeArmorSetReductionRule { registry_names });
        }
    }

    if armor_piece_ids.is_empty() || armor_sets.is_empty() { return None; }
    Some(NativeEquipmentReductionPlan {
        per_piece_reduction,
        normal_set_bonus,
        enhanced_set_bonus,
        minimum_multiplier,
        armor_piece_ids: armor_piece_ids.into_iter().collect(),
        enhanced_piece_ids: enhanced_piece_ids.into_iter().collect(),
        armor_sets,
        held_item_reductions: Vec::new(),
        held_item_reactions: Vec::new(),
        nullable_projectile_reactions: Vec::new(),
        bound_target_restrictions: Vec::new(),
        armor_set_auras: Vec::new(),
    })
}

fn aura_health_fractions(expression: &str) -> Option<(f32, Option<f32>)> {
    let regex = Regex::new(
        r"(?is)(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(?:\(float\)\s*)?\(?\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\?\s*)?(\d+(?:\.\d+)?)(?:\s*:\s*(\d+(?:\.\d+)?))?"
    ).ok()?;
    let capture = regex.captures(expression)?;
    let low = capture.get(1)?.as_str().parse::<f32>().ok()?;
    if let Some(high) = capture.get(2).and_then(|value| value.as_str().parse::<f32>().ok()) {
        (low > 0.0 && high > 0.0).then_some((1.0 / high, Some(1.0 / low)))
    } else {
        (low > 0.0).then_some((1.0 / low, None))
    }
}

fn aura_damage_divisors(expression: &str) -> Option<(u32, Option<u32>)> {
    let regex = Regex::new(r"(?is)\?\s*(\d+)\s*:\s*(\d+)").ok()?;
    if let Some(capture) = regex.captures(expression) {
        let low = capture.get(1)?.as_str().parse::<u32>().ok()?;
        let high = capture.get(2)?.as_str().parse::<u32>().ok()?;
        return (low > 0 && high > 0).then_some((high, Some(low)));
    }
    let regex = Regex::new(r"^\s*(\d+)\s*$").ok()?;
    let value = regex.captures(expression)?.get(1)?.as_str().parse::<u32>().ok()?;
    (value > 0).then_some((value, None))
}

fn recover_armor_set_aura(source: &str, registry_names: &[String]) -> Option<NativeArmorSetAuraRule> {
    let source = crate::source::java::strip_java_comments(source);
    let interval = Regex::new(r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)\s*==\s*0").ok()?;
    let radius = Regex::new(
        r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*\)"
    ).ok()?;
    let threshold = Regex::new(
        r"(?is)(?:func_110143_aJ|getHealth)\s*\(\s*\)\s*<=\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(?:\(float\)\s*)?(\d+(?:\.\d+)?)"
    ).ok()?;
    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let heal_call = Regex::new(r"(?is)Math\s*\.\s*min\s*\(").ok()?;
    let players_only = Regex::new(
        r"(?is)\bfor\s*\(\s*(?:EntityPlayer|ServerPlayer|Player)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*:"
    ).ok()?;

    for (_, body) in source_method_bodies(&source) {
        if !damage_call.is_match(&body) { continue; }
        let Some(ticks) = interval.captures(&body)
            .and_then(|c| c.get(1)).and_then(|v| v.as_str().parse::<u32>().ok())
            .filter(|v| *v > 0 && *v <= 1200) else { continue; };
        let Some(r) = radius.captures(&body) else { continue; };
        let (Some(x),Some(y),Some(z)) = (r.get(1),r.get(2),r.get(3)) else { continue; };
        let (Ok(x),Ok(y),Ok(z)) = (x.as_str().parse::<f32>(),y.as_str().parse::<f32>(),z.as_str().parse::<f32>()) else { continue; };
        if [x,y,z].iter().any(|v| !v.is_finite() || *v <= 0.0 || *v > 256.0) { continue; }

        let mut damage_expr = None;
        for call in damage_call.find_iter(&body) {
            let open = call.end().checked_sub(1)?;
            let (args,_) = crate::source::java::extract_balanced(&body,open,'(',')').ok()?;
            let args = crate::source::java::split_top_level(&args,',');
            if args.len() >= 3 { damage_expr = args.last().map(|v| v.trim().to_owned()); break; }
        }
        let Some(damage_expr) = damage_expr else { continue; };
        let (damage_high,damage_low) = aura_damage_divisors(&damage_expr)?;
        let threshold = threshold.captures(&body).and_then(|c| c.get(1))
            .and_then(|v| v.as_str().parse::<f32>().ok())
            .and_then(|v| (v > 0.0).then_some(1.0/v));
        if damage_low.is_some() && threshold.is_none() { continue; }

        let Some(heal) = heal_call.find(&body) else { continue; };
        let open = heal.end().checked_sub(1)?;
        let (heal_body,_) = crate::source::java::extract_balanced(&body,open,'(',')').ok()?;
        let args = crate::source::java::split_top_level(&heal_body,',');
        if args.len() != 2 { continue; }
        let Some((heal_high,heal_low)) = aura_health_fractions(&args[0]) else { continue; };
        let Some((cap_high,cap_low)) = aura_health_fractions(&args[1]) else { continue; };
        if heal_low.is_some() != threshold.is_some() || cap_low.is_some() != threshold.is_some() { continue; }

        let mut ids = registry_names.iter().map(|v| v.rsplit(':').next().unwrap_or(v).trim().to_ascii_lowercase())
            .filter(|v| !v.is_empty()).collect::<Vec<_>>();
        ids.sort(); ids.dedup();
        if ids.len() != 4 { continue; }
        return Some(NativeArmorSetAuraRule {
            registry_names: ids,
            interval_ticks: ticks,
            radius_x: x, radius_y: y, radius_z: z,
            target_players_only: players_only.is_match(&body),
            damage_divisor_above_threshold: damage_high,
            damage_divisor_below_threshold: damage_low,
            health_threshold_fraction: threshold,
            heal_per_target_above_fraction: heal_high,
            heal_per_target_below_fraction: heal_low,
            heal_cap_above_fraction: cap_high,
            heal_cap_below_fraction: cap_low,
        });
    }
    None
}

/// Recover full-set aura handlers from armor piece source; runtime set identity is
/// determined by all four registered item IDs, not by the original class name.
pub fn discover_armor_set_auras(inputs: &[NativeArmorSetAuraInput]) -> Vec<NativeArmorSetAuraRule> {
    let mut output = Vec::new();
    for input in inputs {
        let mut seen = BTreeSet::new();
        for source in &input.source_texts {
            if source.trim().is_empty() || !seen.insert(source) { continue; }
            if let Some(rule) = recover_armor_set_aura(source,&input.registry_names) {
                output.push(rule);
                break;
            }
        }
    }
    output.sort_by(|a,b| a.registry_names.cmp(&b.registry_names));
    output.dedup_by(|a,b| a.registry_names == b.registry_names);
    output
}

pub fn merge_armor_set_auras(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeArmorSetAuraRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() { return plan; }
    let mut plan = plan.unwrap_or_default();
    plan.armor_set_auras.append(&mut rules);
    plan.armor_set_auras.sort_by(|a,b| a.registry_names.cmp(&b.registry_names));
    plan.armor_set_auras.dedup_by(|a,b| a.registry_names == b.registry_names);
    Some(plan)
}
