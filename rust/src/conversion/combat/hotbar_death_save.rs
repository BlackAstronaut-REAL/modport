//! Source recovery of legacy hotbar death-save item behavior.

use regex::Regex;
use std::collections::BTreeMap;

use crate::conversion::combat::java_source::source_method_bodies;
use crate::conversion::combat::plan::{
    NativeHeldItemReductionInput, NativeHotbarDeathSaveRule,
};
use crate::conversion::items::lore::filter_legacy_registry_variant;
use crate::source::java::strip_java_comments;

fn source_hotbar_death_save_rule(
    item: &NativeHeldItemReductionInput,
    effect_registry_names: &BTreeMap<String, String>,
) -> Option<NativeHotbarDeathSaveRule> {
    let variant_source = filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, death_body) = methods.iter().find(|(name, _)| name == "playedKilled")?;

    if !crate::parsing::regex_cache::cached_regex(r"(?is)!\s*(?:this\s*\.\s*)?showDurabilityBar\s*\(")
        .ok()?.is_match(death_body)
        || !death_body.contains("System.currentTimeMillis")
        || !death_body.contains("lastUse") {
        return None;
    }

    let cooldown_millis = methods.iter().find(|(name, _)| name == "getCooldown")
        .and_then(|(_, body)| crate::parsing::regex_cache::cached_regex(r"(?is)return\s+(\d+)\s*;").ok()?.captures(body))
        .and_then(|capture| capture.get(1)?.as_str().parse::<u64>().ok())
        .filter(|value| *value > 0 && *value <= 3_600_000)?;

    let heal_to_full = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_70691_i|heal)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\("
    ).ok()?.is_match(death_body);
    if !heal_to_full { return None; }

    let last_use_tag = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74772_a|putLong|setLong)\s*\(\s*"([^"]+)"\s*,\s*System\s*\.\s*currentTimeMillis"#
    ).ok()?.captures(death_body).and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())?;

    let damage_stack_tag = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"([^"]+)"\s*,"#
    ).ok()?.captures(death_body).and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned());
    let damage_stack_divisor = if let Some(tag) = damage_stack_tag.as_deref() {
        let reads_stack = crate::parsing::regex_cache::cached_regex(&format!(
            r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"{}"\s*\)"#,
            regex::escape(tag)
        )).ok()?.is_match(death_body);
        let max_health_divisor = crate::parsing::regex_cache::cached_regex(
            r"(?is)(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(\d+)\s*(?:\.0)?[fFdD]?"
        ).ok()?.captures(death_body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0);
        if reads_stack { max_health_divisor } else { None }
    } else {
        None
    };
    let damage_stack_maximum = damage_stack_tag.as_ref().and_then(|_| {
        crate::parsing::regex_cache::cached_regex(r"(?is)Math\s*\.\s*min\s*\([^,]+,\s*(\d+)\s*\)")
            .ok()?.captures(death_body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0)
    });

    let (potion_effect_registry_name, potion_duration_ticks) =
        crate::parsing::regex_cache::cached_regex(r"(?is)new\s+PotionEffect\s*\(\s*(?:PotionInit|Potion)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(\d+)")
            .ok()?.captures(death_body).and_then(|capture| {
                let field = capture.get(1)?.as_str();
                let effect = effect_registry_names.get(field)?.clone();
                let duration = capture.get(2)?.as_str().parse::<u32>().ok()?;
                Some((Some(effect), Some(duration)))
            }).unwrap_or((None, None));
    let sound = crate::parsing::regex_cache::cached_regex(
        r"(?is)SoundInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:SoundCategory|SoundSource)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).ok()?.captures(death_body);
    let sound_registry_name = sound.as_ref().and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_lowercase());
    let sound_category = sound.as_ref().and_then(|capture| capture.get(2))
        .map(|value| value.as_str().to_owned());
    let sound_volume = sound.as_ref().and_then(|capture| capture.get(3))
        .and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(1.0);
    let sound_pitch = sound.as_ref().and_then(|capture| capture.get(4))
        .and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(1.0);

    Some(NativeHotbarDeathSaveRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        last_use_tag,
        cooldown_millis,
        heal_to_full,
        damage_stack_tag: damage_stack_tag.filter(|_| damage_stack_divisor.is_some()),
        damage_stack_divisor,
        damage_stack_maximum,
        potion_effect_registry_name,
        potion_duration_ticks,
        sound_registry_name,
        sound_category,
        sound_volume,
        sound_pitch,
    })
}

/// Recover the IHotbarDeath contract used by max-health damage when a player would
/// otherwise be killed. Rules preserve the item's own cooldown, heal, stack, and
/// potion side effects rather than replacing the hook with a generic resurrection.
pub fn discover_hotbar_death_save_items(
    items: &[NativeHeldItemReductionInput],
    effect_registry_names: &BTreeMap<String, String>,
) -> Vec<NativeHotbarDeathSaveRule> {
    let mut rules = items.iter()
        .filter_map(|item| source_hotbar_death_save_rule(item, effect_registry_names))
        .collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}
