//! Shared NeoForge port-side naming, identifier, and expression helpers.
//!
//! These helpers are consumed by the parent orchestrator and its feature stages;
//! they contain no source discovery or file-writing responsibilities.

use super::*;

pub(super) fn normalized_id(value: &str) -> String {
    let value = value.trim().trim_matches('"').trim_matches('\'');
    // 1.13+ resource paths only allow [a-z0-9/._-]; legacy names such as "apple cow" are
    // valid in 1.7.10 but make ResourceLocation throw on 1.21.
    value.rsplit(':').next().unwrap_or(value).trim_matches('/').to_ascii_lowercase().chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/') { c } else { '_' })
        .collect()
}

pub(super) fn normalized_block_id(value: &str) -> String {
    let value = value.trim().trim_matches('"').trim_matches('\'');
    value.rsplit(':').next().unwrap_or(value).trim_matches('/')
        .split('/')
        .map(snake_id)
        .collect::<Vec<_>>()
        .join("/")
}

/// Fallback lang name for an id with no source name: drops the mod prefix and splits run-together words
/// (`orespawn_butterflyplant` -> "Butterfly Plant").
pub(super) fn fallback_display_name(mod_id: &str, registry_id: &str) -> String {
    const SUFFIXES: [&str; 22] = [
        "plant", "tree", "seed", "seeds", "egg", "block", "ore", "stone", "planks", "wood", "leaves", "flower",
        "crystal", "ingot", "nugget", "scale", "apple", "fish", "brick", "bricks", "glass", "torch",
    ];
    let trimmed = registry_id.strip_prefix(&format!("{mod_id}_")).unwrap_or(registry_id);
    trimmed.split(['_', '-', '.', ' ']).filter(|part| !part.is_empty()).map(|part| {
        let lower = part.to_ascii_lowercase();
        let split = SUFFIXES.iter()
            .find(|suffix| lower.len() > suffix.len() + 2 && lower.ends_with(**suffix))
            .map(|suffix| format!("{} {}", &lower[..lower.len() - suffix.len()], suffix))
            .unwrap_or(lower);
        split.split(' ').map(|word| {
            let mut chars = word.chars();
            format!("{}{}", chars.next().unwrap_or_default().to_ascii_uppercase(), chars.as_str())
        }).collect::<Vec<_>>().join(" ")
    }).collect::<Vec<_>>().join(" ")
}

pub(super) fn display_name_from_id(value: &str) -> String {
    value.split(['_', '-', '.', ' ']).filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            format!("{}{}", chars.next().unwrap_or_default().to_ascii_uppercase(), chars.as_str())
        }).collect::<Vec<_>>().join(" ")
}

pub(super) fn source_unlocalized_name(source_text: &str) -> Option<String> {
    let pattern = crate::regex_cache::cached_regex(
        r#"(?i)\b(?:setUnlocalizedName|setBlockName|setTranslationKey|setDescriptionId)\s*\(\s*["']([^"']+)["']"#
    ).expect("static unlocalized name regex");
    let raw = pattern.captures(source_text)?.get(1)?.as_str().trim();
    let mut value = raw.rsplit(':').next().unwrap_or(raw).to_owned();
    for prefix in ["item.", "tile.", "block.", "entity."] {
        if value.to_ascii_lowercase().starts_with(prefix) {
            value = value[prefix.len()..].to_owned();
            break;
        }
    }
    (!value.trim().is_empty()).then_some(value)
}

pub(super) fn localize_generated_entry(
    localization: &mut Map<String, Value>,
    target_key: String,
    mod_id: &str,
    category: &str,
    registry_id: &str,
    source_text: &str,
) {
    if localization.contains_key(&target_key) { return; }
    if let Some(start) = source_text.rfind("// @name:") {
        if let Some(name) = source_text[start + "// @name:".len()..].lines().next() {
            if !name.trim().is_empty() {
                localization.insert(target_key, json!(name.trim()));
                return;
            }
        }
    }
    let translated = source_unlocalized_name(source_text).and_then(|name| {
        let alias = format!("{category}.{mod_id}.{name}");
        localization.get(&alias).cloned().or_else(|| {
            let short = format!("{category}.{name}");
            localization.get(&short).cloned()
        })
    });
    let value = translated.unwrap_or_else(|| json!(fallback_display_name(mod_id, registry_id)));
    localization.insert(target_key, value);
}


pub(super) fn compact(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

pub(super) fn java_field_name(value: &str, prefix: &str) -> String {
    let id = normalized_id(value);
    let mut name = String::new();
    let mut word_start = true;
    for ch in id.chars() {
        if ch.is_ascii_alphanumeric() {
            if word_start && !name.is_empty() {
                name.push('_');
            }
            name.push(ch.to_ascii_uppercase());
            word_start = false;
        } else {
            word_start = true;
        }
    }
    if name.is_empty() || name.as_bytes()[0].is_ascii_digit() {
        name.insert_str(0, "N_");
    }
    format!("{prefix}_{name}")
}

pub(super) fn food_properties_java(food: &FoodRecord) -> String {
    let mut builder = format!(
        "new FoodProperties.Builder().nutrition({}).saturationModifier({}F)",
        food.nutrition, food.saturation
    );
    if food.always_edible { builder.push_str(".alwaysEdible()"); }
    if food.fast { builder.push_str(".fast()"); }
    for effect in &food.effects {
        builder.push_str(&format!(
            ".effect(() -> new MobEffectInstance(MobEffects.{}, {}, {}), {}F)",
            effect.effect, effect.duration_ticks, effect.amplifier, effect.probability
        ));
    }
    builder.push_str(".build()");
    builder
}


pub(super) fn relative_to(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/")
}


pub(super) fn normalized_id_field(id: &str) -> String {
    java_field_name(id, "FIELD")
}
