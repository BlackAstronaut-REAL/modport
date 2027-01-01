//! Recovery of source-backed hotbar damage-charge systems into normalized combat rules.

use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::conversion::combat::java_source::source_method_bodies;
use crate::conversion::combat::legacy_patterns::source_max_health_attack_parameters;
use crate::targets::neoforge::v1_21_1::runtime::java::java_float_literal;
use crate::conversion::combat::plan::{
    NativeHeldItemReductionInput, NativeHotbarDamageChargeRule,
};

pub fn discover_hotbar_damage_charge_items(
    items: &[NativeHeldItemReductionInput],
    roots: &[PathBuf],
) -> Vec<NativeHotbarDamageChargeRule> {
    let hotbar_loop = crate::parsing::regex_cache::cached_regex(
        r"(?is)for\s*\(\s*int\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*(?:<=\s*8|<\s*9)\s*;"
    ).unwrap();
    let item_match = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_77973_b|getItem)\s*\(\s*\)\s*(?:\.equals\s*\(\s*|==\s*)(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)+([A-Za-z_$][A-Za-z0-9_$]*)(?:\s*\.\s*get\s*\(\s*\))?\s*\)?"
    ).unwrap();
    let charge_read = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\b(?:float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*?(?:getFloat|func_74760_g)\s*\(\s*"([^"]+)"\s*\)"#
    ).unwrap();
    let charge_write = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:putFloat|setFloat|func_74776_a)\s*\(\s*"([^"]+)"\s*,"#
    ).unwrap();
    let normalized_increment = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*/\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:getMaxHealth|func_110138_aP)\s*\(\s*\)\s*\*\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).unwrap();
    let add_existing = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\+=\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*;"
    ).unwrap();
    let charge_at_cap = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*>=\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).unwrap();
    let binding_tag = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:hasUniqueId|hasUUID|func_186855_b)\s*\(\s*"([^"]+)"\s*\)"#
    ).unwrap();

    let normalize = |value: &str| -> String {
        value.chars().filter(|ch| ch.is_ascii_alphanumeric())
            .flat_map(char::to_lowercase).collect()
    };
    let mut discovered = BTreeMap::<String, NativeHotbarDamageChargeRule>::new();

    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let source = crate::source::java::strip_java_comments(&source);
            for (_, body) in source_method_bodies(&source) {
                if !hotbar_loop.is_match(&body) { continue; }
                let Some(increment) = normalized_increment.captures(&body) else { continue; };
                let Some(percentage_var) = increment.get(1).map(|value| value.as_str()) else { continue; };
                let Some(per_health) = increment.get(2).and_then(|value| value.as_str().parse::<f32>().ok()) else { continue; };
                if !per_health.is_finite() || per_health <= 0.0 || per_health > 10_000.0 { continue; }
                let Some(maximum_charge) = charge_at_cap.captures_iter(&body)
                    .find_map(|capture| {
                        if capture.get(1)?.as_str() != percentage_var { return None; }
                        capture.get(2)?.as_str().parse::<f32>().ok()
                    })
                    .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1_000_000.0)
                else { continue; };
                let Some(item_field) = item_match.captures(&body)
                    .and_then(|capture| capture.get(1))
                    .map(|value| value.as_str())
                else { continue; };
                let field_key = normalize(item_field);
                let Some(item) = items.iter().find(|item| {
                    let id = item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name);
                    normalize(id) == field_key || normalize(&item.class_name) == field_key
                }) else { continue; };
                let id = item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                    .trim().to_ascii_lowercase();
                if id.is_empty() { continue; }

                // Tie the stored NBT key to the local charge value added to the
                // computed percentage, avoiding unrelated stored-damage fields.
                let mut matched_charge = None;
                for capture in charge_read.captures_iter(&body) {
                    let Some(charge_var) = capture.get(1).map(|value| value.as_str()) else { continue; };
                    let Some(tag_name) = capture.get(2).map(|value| value.as_str()) else { continue; };
                    let is_added_to_percentage = add_existing.captures_iter(&body).any(|addition| {
                        addition.get(1).is_some_and(|value| value.as_str() == percentage_var)
                            && addition.get(2).is_some_and(|value| value.as_str() == charge_var)
                    });
                    if !is_added_to_percentage { continue; }
                    let is_written_back = charge_write.captures_iter(&body)
                        .filter_map(|write| write.get(1))
                        .any(|tag| tag.as_str() == tag_name);
                    if is_written_back {
                        matched_charge = Some(tag_name.to_owned());
                        break;
                    }
                }
                let Some(charge_tag) = matched_charge else { continue; };
                let bound_target_tag = binding_tag.captures(&body)
                    .and_then(|capture| capture.get(1))
                    .map(|value| value.as_str().to_owned());

                let charge_key_pattern = regex::escape(&charge_tag);
                let maximum_literal = java_float_literal(maximum_charge);
                let full_charge_check = crate::parsing::regex_cache::cached_regex(&format!(
                    r#"(?is)(?:getFloat|func_74760_g)\s*\(\s*"{charge_key_pattern}"\s*\)\s*==\s*{}(?:\.0+)?[fF]?"#,
                    regex::escape(maximum_literal.trim_end_matches('F'))
                )).unwrap();
                let heal_pattern = crate::parsing::regex_cache::cached_regex(
                    r"(?is)(?:setHealth|func_70606_j)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:getMaxHealth|func_110138_aP)\s*\("
                ).unwrap();
                let radius_pattern = crate::parsing::regex_cache::cached_regex(
                    r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*\)"
                ).unwrap();
                let bind_target_write = crate::parsing::regex_cache::cached_regex(
                    r#"(?is)(?:putUniqueId|putUUID|func_186854_a)\s*\(\s*"([^"]+)"\s*,\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:getUniqueID|getUUID|func_110124_au)\s*\(\s*\)\s*\)"#
                ).unwrap();
                let name_write = crate::parsing::regex_cache::cached_regex(
                    r#"(?is)(?:putString|func_74778_a)\s*\(\s*"([^"]+)"\s*,\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:getDisplayNameString|getName)\s*\(\s*\)\s*(?:\.getString\s*\(\s*\))?\s*\)"#
                ).unwrap();
                let mut heal_to_full_on_use = false;
                let mut area_attack = None;
                let mut bind_target_on_attack = false;
                let mut bound_target_name_tag = None;
                for (method_name, method_body) in source_method_bodies(&item.source_text) {
                    let method_name_lower = method_name.to_ascii_lowercase();
                    if !full_charge_check.is_match(&method_body) { continue; }
                    let use_method = method_name_lower.contains("77659")
                        || method_name_lower == "use"
                        || method_name_lower.contains("itemuse");
                    if use_method {
                        if heal_pattern.is_match(&method_body) {
                            heal_to_full_on_use = true;
                        }
                        if method_body.contains("func_70093_af")
                            || method_body.contains("isShiftKeyDown")
                            || method_body.contains("isSneaking")
                        {
                            if let (Some((divisor, multiplier)), Some(radius)) = (
                                source_max_health_attack_parameters(&method_body),
                                radius_pattern.captures(&method_body),
                            ) {
                                let parsed_radius = [
                                    radius.get(1).and_then(|value| value.as_str().parse::<f32>().ok()),
                                    radius.get(2).and_then(|value| value.as_str().parse::<f32>().ok()),
                                    radius.get(3).and_then(|value| value.as_str().parse::<f32>().ok()),
                                ];
                                if let [Some(x), Some(y), Some(z)] = parsed_radius {
                                    if [x, y, z].iter().all(|value| value.is_finite() && *value >= 0.0 && *value <= 256.0) {
                                        area_attack = Some((divisor, multiplier, [x, y, z]));
                                    }
                                }
                            }
                        }
                    }
                    if method_name_lower.contains("leftclickentity")
                        || (bind_target_write.is_match(&method_body)
                            && (method_body.contains("hasUniqueId")
                                || method_body.contains("hasUUID")
                                || method_body.contains("func_186855_b"))
                            && method_body.contains(&charge_tag))
                    {
                        if let Some(capture) = bind_target_write.captures(&method_body) {
                            let key = capture.get(1).map(|value| value.as_str().to_owned());
                            if key.as_deref() == bound_target_tag.as_deref() {
                                bind_target_on_attack = true;
                                bound_target_name_tag = name_write.captures(&method_body)
                                    .and_then(|capture| capture.get(1))
                                    .map(|value| value.as_str().to_owned());
                            }
                        }
                    }
                }

                discovered.entry(id.clone()).or_insert(NativeHotbarDamageChargeRule {
                    registry_name: id,
                    charge_tag,
                    maximum_charge,
                    charge_per_max_health_percent: per_health,
                    bound_target_tag,
                    bound_target_name_tag,
                    heal_to_full_on_use,
                    area_attack_divisor: area_attack.map(|action| action.0),
                    area_attack_multiplier: area_attack.map(|action| action.1),
                    area_radius: area_attack.map(|action| action.2),
                    bind_target_on_attack,
                });
            }
        }
    }

    discovered.into_values().collect()
}
