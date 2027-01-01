//! Source recovery for legacy potion-based incoming and outgoing damage policies.

use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::conversion::combat::java_source::source_method_bodies;
use crate::conversion::combat::plan::NativePotionDamageRule;
use crate::conversion::combat::potion_effects::discover_potion_field_registry_names;

pub fn discover_potion_damage_rules(
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativePotionDamageRule> {
    let effect_fields = discover_potion_field_registry_names(roots, class_files);
    if effect_fields.is_empty() { return Vec::new(); }
    let effect_check = crate::parsing::regex_cache::cached_regex(
        r"(?is)if\s*\(\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\)[^{}]*?\)\s*\{"
    ).unwrap();
    let linear_a = crate::parsing::regex_cache::cached_regex(
        r"(?is)([0-9]+(?:\.[0-9]+)?)F?\s*([+-])\s*([0-9]+(?:\.[0-9]+)?)F?\s*\*\s*(?:\(float\)\s*)?(?:level|amp|amplifier)"
    ).unwrap();
    let linear_b = crate::parsing::regex_cache::cached_regex(
        r"(?is)([0-9]+(?:\.[0-9]+)?)F?\s*([+-])\s*(?:\(float\)\s*)?(?:level|amp|amplifier)\s*\*\s*([0-9]+(?:\.[0-9]+)?)F?"
    ).unwrap();
    let level_offset = crate::parsing::regex_cache::cached_regex(r"(?is)\bint\s+(?:level|amp|amplifier)\s*=\s*([0-9]+)\s*\+").unwrap();
    // Math.max(minimum, expression) is the common recovered clamp shape. Capture
    // the literal first argument without assuming the second argument is literal.
    let min_clamp_first = crate::parsing::regex_cache::cached_regex(r"(?is)Math\s*\.\s*max\s*\(\s*([0-9]+(?:\.[0-9]+)?)F?\s*,").unwrap();
    let min_clamp_second = crate::parsing::regex_cache::cached_regex(r"(?is)Math\s*\.\s*max\s*\(\s*[^,]+,\s*([0-9]+(?:\.[0-9]+)?)F?\s*\)").unwrap();
    let zero_damage = crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:newDmg|newDamage|postReducedDamage|damageAmount)\s*=\s*0(?:\.0+)?F?\s*;").unwrap();
    let random_boolean = crate::parsing::regex_cache::cached_regex(r"(?is)\bnextBoolean\s*\(\s*\)").unwrap();
    let random_integer = crate::parsing::regex_cache::cached_regex(r"(?is)\bnextInt\s*\(\s*(\d+)\s*\)\s*(<=|<)\s*(\d+)\s*\+\s*(\d+)\s*\*\s*(?:\(float\)\s*)?(?:level|amp|amplifier)").unwrap();
    let required_attacker_effect = crate::parsing::regex_cache::cached_regex(
        r"(?is)([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"
    ).unwrap();
    let required_damage_class = crate::parsing::regex_cache::cached_regex(
        r#"(?is)damageClass\s*\.\s*contains\s*\(\s*["']([^"']+)["']\s*\)"#
    ).unwrap();
    let absolute_assignment = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:newDmg|newDamage|postReducedDamage|damageAmount)\s*=\s*([^;]+);"
    ).unwrap();
    let source_damage_identifier = crate::parsing::regex_cache::cached_regex(
        r"(?i)\b(?:damage|effective_damage|originalDamage|original_damage|dmg|amount)\b"
    ).unwrap();
    let random_roll_assignment = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*?\bnextInt\s*\(\s*(\d+)\s*\)"
    ).unwrap();
    let secondary_call = crate::parsing::regex_cache::cached_regex(r"(?is)\bdealTrueDamage\s*\(").unwrap();
    let consume = crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:removePotionEffect|removeEffect|func_184589_d|func_184596_c)\s*\(").unwrap();
    let guard_health_check = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bdamage\s*/\s*2(?:\.0)?F?\s*>\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:getHealth|func_110143_aJ)\s*\("
    ).unwrap();
    let guard_charge_check = crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:amp|amplifier|level)\s*>\s*0\b").unwrap();
    let guard_restore = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:setHealth|func_70606_j)\s*\([^;]*(?:getMaxHealth|func_110138_aP)\s*\("
    ).unwrap();
    let guard_reapply = crate::parsing::regex_cache::cached_regex(
        r"(?is)new\s+(?:PotionEffect|MobEffectInstance)\s*\([^,]+,\s*(\d+)\s*,\s*(?:amp|amplifier|level)\s*-\s*1\s*\)"
    ).unwrap();

    let parse_a = |block: &str| -> Option<(f32, f32)> {
        linear_a.captures(block).and_then(|m| Some((
            m.get(1)?.as_str().parse::<f32>().ok()?,
            (if m.get(2)?.as_str() == "-" { -1.0 } else { 1.0 })
                * m.get(3)?.as_str().parse::<f32>().ok()?
        )))
    };
    let parse_b = |block: &str| -> Option<(f32, f32)> {
        linear_b.captures(block).and_then(|m| Some((
            m.get(1)?.as_str().parse::<f32>().ok()?,
            (if m.get(2)?.as_str() == "-" { -1.0 } else { 1.0 })
                * m.get(3)?.as_str().parse::<f32>().ok()?
        )))
    };

    let mut rules = Vec::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let source = crate::source::java::strip_java_comments(&source);
            for (method_name, method_body) in source_method_bodies(&source) {
                if !method_body.to_ascii_lowercase().contains("damage") {
                    continue;
                }
                let method_name_lower = method_name.to_ascii_lowercase();
                // LIS-style potion-check helpers are part of the max-health attack
                // calculation. Only methods that actually accept/apply potion damage
                // belong to the potion-only pipeline.
                let damage_channel = if method_name_lower.contains("potiondamage") {
                    "potion_damage"
                } else if method_name_lower.contains("true") {
                    "true_damage"
                } else {
                    "max_health_damage"
                };
                for capture in effect_check.captures_iter(&method_body) {
                    let Some(full) = capture.get(0) else { continue; };
                    let Some(entity_var) = capture.get(1).map(|v| v.as_str().to_ascii_lowercase()) else { continue; };
                    let Some(field) = capture.get(2).map(|v| v.as_str()) else { continue; };
                    let Some(registry_name) = effect_fields.get(field) else { continue; };
                    let open = full.end().saturating_sub(1);
                    let Ok((block, _)) = crate::source::java::extract_balanced(&method_body, open, '{', '}') else { continue; };
                    let condition_and_block = format!("{}\n{}", full.as_str(), block);
                    let lethal_guard = guard_health_check.is_match(&condition_and_block)
                        && guard_charge_check.is_match(&condition_and_block)
                        && guard_restore.is_match(&condition_and_block)
                        && consume.is_match(&condition_and_block)
                        && guard_reapply.is_match(&condition_and_block);
                    let applies_to_attacker = entity_var.contains("attacker") || entity_var.contains("source");
                    let applies_to_target = entity_var.contains("target") || entity_var.contains("victim")
                        || (lethal_guard && entity_var.contains("player"));
                    if !applies_to_attacker && !applies_to_target { continue; }
                    let offset = level_offset.captures(&block)
                        .and_then(|m| m.get(1))
                        .and_then(|v| v.as_str().parse::<f32>().ok())
                        .unwrap_or(0.0);
                    let policy_source = condition_and_block.as_str();
                    let linear = parse_a(&block).or_else(|| parse_b(&block));
                    let deny_damage = zero_damage.is_match(&block) && !lethal_guard;
                    let has_secondary_damage = secondary_call.is_match(&block);
                    let direct_random_chance = random_integer.captures(policy_source).and_then(|capture| {
                        let maximum = capture.get(1)?.as_str().parse::<f32>().ok()?;
                        let inclusive = capture.get(2)?.as_str() == "<=";
                        let threshold = capture.get(3)?.as_str().parse::<f32>().ok()?;
                        let per_level = capture.get(4)?.as_str().parse::<f32>().ok()?;
                        if maximum <= 0.0 { return None; }
                        let inclusive_offset = if inclusive { 1.0 } else { 0.0 };
                        Some(((threshold + inclusive_offset) / maximum * 100.0, per_level / maximum * 100.0))
                    });
                    let stored_random_chance = random_roll_assignment.captures_iter(policy_source).find_map(|roll| {
                        let variable = regex::escape(roll.get(1)?.as_str());
                        let maximum = roll.get(2)?.as_str().parse::<f32>().ok()?;
                        if maximum <= 0.0 { return None; }
                        let comparison = crate::parsing::regex_cache::cached_regex(&format!(
                            r"(?is)\b{variable}\s*(<=|<)\s*(\d+)\s*\+\s*(\d+)\s*\*\s*(?:\(float\)\s*)?(?:level|amp|amplifier)"
                        )).ok()?;
                        let capture = comparison.captures(policy_source)?;
                        let inclusive = capture.get(1)?.as_str() == "<=";
                        let threshold = capture.get(2)?.as_str().parse::<f32>().ok()?;
                        let per_level = capture.get(3)?.as_str().parse::<f32>().ok()?;
                        let inclusive_offset = if inclusive { 1.0 } else { 0.0 };
                        Some(((threshold + inclusive_offset) / maximum * 100.0, per_level / maximum * 100.0))
                    });
                    let random_chance = direct_random_chance.or(stored_random_chance)
                        .or_else(|| random_boolean.is_match(policy_source).then_some((50.0, 0.0)));
                    let required_attacker = required_attacker_effect.captures_iter(policy_source).find_map(|capture| {
                        let entity = capture.get(1)?.as_str().to_ascii_lowercase();
                        if !entity.contains("attacker") && !entity.contains("source") { return None; }
                        effect_fields.get(capture.get(2)?.as_str()).cloned()
                    });
                    let required_class = required_damage_class.captures(policy_source)
                        .and_then(|capture| capture.get(1))
                        .map(|value| value.as_str().to_owned());
                    let absolute_amount = absolute_assignment.captures(&block).is_some_and(|capture| {
                        capture.get(1).is_some_and(|expression| !source_damage_identifier.is_match(expression.as_str()))
                    });
                    if !deny_damage && linear.is_none() && !lethal_guard && random_chance.is_none() && required_class.is_none() {
                        continue;
                    }
                    if has_secondary_damage && !deny_damage { continue; }

                    let (base_multiplier, per_level_multiplier) = linear
                        .unwrap_or(if lethal_guard { (0.5, 0.0) } else { (0.0, 0.0) });
                    let lethal_guard_duration_ticks = guard_reapply.captures(&block)
                        .or_else(|| guard_reapply.captures(policy_source))
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().parse::<u32>().ok());
                    let minimum_multiplier = min_clamp_first.captures(&block)
                        .and_then(|capture| capture.get(1))
                        .or_else(|| min_clamp_second.captures(&block).and_then(|capture| capture.get(1)))
                        .and_then(|value| value.as_str().parse::<f32>().ok());
                    let secondary = if has_secondary_damage { parse_a(&block).or_else(|| parse_b(&block)) } else { None };
                    let offset = if linear.is_some() {
                        offset
                    } else {
                        0.0
                    };
                    rules.push(NativePotionDamageRule {
                        effect_registry_name: registry_name.clone(),
                        applies_to_attacker,
                        damage_channel: damage_channel.to_owned(),
                        base_multiplier,
                        per_level_multiplier,
                        effect_level_offset: offset,
                        minimum_multiplier,
                        deny_damage,
                        consume_effect: consume.is_match(&block),
                        lethal_guard,
                        lethal_guard_duration_ticks,
                        secondary_true_damage_base: secondary.map(|v| v.0),
                        secondary_true_damage_per_level: secondary.map(|v| v.1),
                        random_block_chance: random_chance.map(|value| value.0),
                        random_block_per_level: random_chance.map(|value| value.1),
                        absolute_amount,
                        required_attacker_effect: required_attacker,
                        required_damage_class: required_class,
                    });
                }
            }
        }
    }
    rules.sort_by_key(|rule| (
        rule.effect_registry_name.clone(),
        rule.applies_to_attacker,
        format!("{rule:?}"),
    ));
    rules.dedup_by(|left, right| format!("{left:?}") == format!("{right:?}"));
    rules
}
