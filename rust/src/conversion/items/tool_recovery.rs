//! Source-side recovery of legacy mining tool and weapon material properties.
//!
//! This module returns normalized tool records; NeoForge-specific tier-field
//! names and registration Java remain in the target layer.

use crate::conversion::items::lore::LegacyLanguageLoreIndex;
use crate::conversion::items::recovery::{
    collect_source_lore, has_dynamic_item_stack_limit, is_native_tool_kind,
    normalize_recovered_item_id, recover_item_stack_size,
};
use crate::source::forge::common::items::source::EquipmentSource;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ToolMaterialProperties {
    pub(crate) harvest_level: Option<i32>,
    pub(crate) uses: Option<i64>,
    pub(crate) efficiency: Option<f64>,
    pub(crate) damage: Option<f64>,
    pub(crate) enchantability: Option<i64>,
}

#[derive(Debug, Clone)]
pub(crate) struct RecoveredToolRecord {
    pub(crate) id: String,
    pub(crate) class_name: String,
    pub(crate) source_path: String,
    pub(crate) kind: String,
    pub(crate) harvest_level: i32,
    pub(crate) tag: String,
    pub(crate) uses: u32,
    pub(crate) efficiency: f32,
    pub(crate) damage_bonus: f32,
    pub(crate) enchantability: u32,
    pub(crate) attribute_damage: f32,
    pub(crate) attribute_speed: f32,
    pub(crate) durability: u32,
    pub(crate) unbreakable: bool,
    pub(crate) no_repair: bool,
    pub(crate) lore: Vec<String>,
    pub(crate) source_text: String,
    pub(crate) warnings: Vec<String>,
}

fn compact(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Recover legacy tool/weapon stats using optional source/compiled material
/// records. This deliberately does not calculate generated Java identifiers.
pub(crate) fn recover_tools(
    equipment: &[EquipmentSource],
    material_stats: &BTreeMap<String, ToolMaterialProperties>,
    language_lore: &LegacyLanguageLoreIndex,
    warnings: &mut Vec<String>,
) -> Vec<RecoveredToolRecord> {
    let numeric_field = |source: &str, names: &[&str]| -> Option<f64> {
        for name in names {
            let regex = crate::parsing::regex_cache::cached_regex(&format!(
                r"(?is)(?:this\s*\.\s*)?\b{}\s*=\s*(-?\d+(?:\.\d+)?)\s*[fFdD]?",
                regex::escape(name)
            )).ok()?;
            if let Some(value) = regex.captures(source).and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f64>().ok()) {
                if value.is_finite() { return Some(value); }
            }
        }
        None
    };
    let durability_call = crate::parsing::regex_cache::cached_regex(
        r"(?i)(?:setMaxDamage|func_77656_e|\.durability)\s*\(\s*(\d+)"
    ).expect("static durability regex");
    let mut tools = Vec::new();
    let mut seen = BTreeSet::new();

    for source in equipment {
        let Some(kind) = source.tool_type.as_deref().filter(|kind| is_native_tool_kind(kind)) else { continue };
        let id = normalize_recovered_item_id(&source.registry_name);
        if id.is_empty() || !seen.insert(id.clone()) {
            if id.is_empty() { warnings.push(format!("Skipped tool {} because its registry ID was empty.", source.class_name)); }
            continue;
        }

        let stats = material_stats.get(&compact(&id));
        let tiered = matches!(kind, "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe");
        let mut tool_warnings = Vec::new();
        let legacy_stack_size = recover_item_stack_size(&source.source_text, &source.source_path);
        if legacy_stack_size > 1 && legacy_stack_size != 64 {
            tool_warnings.push(format!(
                "Recovered legacy stack limit {legacy_stack_size}, but the generated damageable {kind} uses NeoForge durability, which locks max stack size to 1; the effective target limit remains 1."
            ));
        }
        if has_dynamic_item_stack_limit(&source.source_text, &source.source_path) {
            if crate::conversion::items::stack_size::recover_stack_limit_override(&source.source_text).is_some() {
                tool_warnings.push("The stack-sensitive getItemStackLimit(ItemStack) override is emitted as IItemExtension#getMaxStackSize(ItemStack); NeoForge durability still prevents damageable tool stacks from stacking.".to_owned());
            } else {
                tool_warnings.push("A runtime-dependent getItemStackLimit(ItemStack) override was detected on this damageable tool, but its source body references unsupported class state/helpers or is unavailable; the generated durability item remains subject to its target stacking rules.".to_owned());
            }
        }
        let source_durability = durability_call.captures(&source.source_text)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0);
        let default_durability = match kind {
            "Bow" => 384,
            "Fishing Rod" => 64,
            "Shears" => 238,
            _ => 250,
        };
        let material_uses = stats.and_then(|value| value.uses).filter(|value| *value > 0).map(|value| value as u32);
        let unbreakable = stats.and_then(|value| value.uses).is_some_and(|value| value <= 0)
            || crate::parsing::regex_cache::cached_regex(r"(?:setMaxDamage|func_77656_e)\s*\(\s*-\s*1\s*\)")
                .map(|regex| regex.is_match(&source.source_text)).unwrap_or(false);
        let no_repair = unbreakable
            || crate::parsing::regex_cache::cached_regex(r"\b(?:setNoRepair|func_77625_d)\s*\(")
                .map(|regex| regex.is_match(&source.source_text)).unwrap_or(false);
        let durability = source_durability.or(material_uses).unwrap_or(if unbreakable { 1561 } else { default_durability }).clamp(1, 100_000);

        if tiered && stats.is_none() {
            tool_warnings.push("No associated source/compiled tool material was recovered; used conservative iron-like Tier values.".to_owned());
        }
        if tiered && stats.and_then(|value| value.harvest_level).is_none() {
            tool_warnings.push("Tool harvest level was not recovered; assigned the iron-tool mining restriction tag.".to_owned());
        }
        if tiered {
            tool_warnings.push("Custom incorrect-block tags and repair ingredients are not yet reconstructed; the generated tier uses a vanilla mining tag and iron ingot repairs.".to_owned());
        }
        if matches!(kind, "Bow" | "Fishing Rod" | "Shears") {
            tool_warnings.push("The native vanilla item class preserves its core use mechanic, but custom legacy firing, fishing, shearing, durability, and event behavior is not ported.".to_owned());
        }

        let harvest_level = stats.and_then(|value| value.harvest_level).unwrap_or(2);
        let tag = if harvest_level >= 3 { "DIAMOND" }
            else if harvest_level == 2 { "IRON" } else { "STONE" };
        let uses = source_durability.or(material_uses).unwrap_or(if unbreakable { 1561 } else { 250 }).clamp(1, 100_000);
        let efficiency = stats.and_then(|value| value.efficiency).unwrap_or(4.0).clamp(0.0, 100.0) as f32;
        let damage_bonus = stats.and_then(|value| value.damage).unwrap_or(1.0).clamp(-20.0, 100.0) as f32;
        let enchantability = stats.and_then(|value| value.enchantability).unwrap_or(10).clamp(0, 100) as u32;
        let (attribute_damage, attribute_speed) = match kind {
            "Sword" => (3.0, -2.4),
            "Axe" => (6.0, -3.1),
            "Pickaxe" => (1.0, -2.8),
            "Shovel" => (1.5, -3.0),
            "Hoe" => (-3.0, 0.0),
            _ => (0.0, 0.0),
        };
        if tiered {
            if let Some(explicit) = numeric_field(&source.source_text, &["attackDamage", "weaponDamage", "damageVsEntity"]) {
                if (explicit - damage_bonus as f64).abs() > 0.05 {
                    tool_warnings.push(format!(
                        "Recovered explicit attack damage {explicit}, but the precise legacy attribute split is ambiguous; emitted the documented vanilla {} attack attribute baseline.",
                        kind.to_ascii_lowercase()
                    ));
                }
            }
        }

        tools.push(RecoveredToolRecord {
            id,
            class_name: source.class_name.clone(),
            source_path: source.source_path.clone(),
            kind: kind.to_owned(),
            harvest_level,
            tag: tag.to_owned(),
            uses,
            efficiency,
            damage_bonus,
            enchantability,
            attribute_damage,
            attribute_speed,
            durability,
            unbreakable,
            no_repair,
            lore: collect_source_lore(&source.source_path, &source.source_text, language_lore, &source.registry_name),
            source_text: source.source_text.clone(),
            warnings: tool_warnings,
        });
    }

    tools.sort_by(|left, right| left.id.cmp(&right.id));
    tools
}
