//! Source-side recovery of legacy item properties and food effects.
//!
//! This module normalizes legacy Item/ItemFood constructor and setter patterns
//! into target-independent item and food property records.

use crate::source::forge::common::items::source::EquipmentSource;

#[derive(Debug, Clone)]
pub(crate) struct FoodEffectRecord {
    pub(crate) effect: String,
    pub(crate) duration_ticks: u32,
    pub(crate) amplifier: u32,
    pub(crate) probability: f32,
}

#[derive(Debug, Clone)]
pub(crate) struct FoodRecord {
    pub(crate) nutrition: u32,
    pub(crate) saturation: f32,
    pub(crate) always_edible: bool,
    pub(crate) fast: bool,
    pub(crate) wolf_favorite_meat: bool,
    pub(crate) effects: Vec<FoodEffectRecord>,
}

pub(crate) fn recover_constant_getter(source_text: &str, method_name: &str) -> Option<f64> {
    let declaration = crate::regex_cache::cached_regex(&format!(
        r"(?i)\b{}\s*\(\s*\)\s*\{{",
        regex::escape(method_name)
    )).ok()?;
    let body_start = declaration.find(source_text)?.end();
    let body_end = source_text[body_start..].find('}')? + body_start;
    let body = &source_text[body_start..body_end];
    let returned = crate::regex_cache::cached_regex(r"(?is)\breturn\s+(-?\d+(?:\.\d+)?)[fFdD]?\s*;").ok()?;
    returned.captures(body)?.get(1)?.as_str().parse::<f64>().ok()
}

pub(crate) fn legacy_food_effect_name(expression: &str) -> Option<&'static str> {
    let numeric_id = crate::regex_cache::cached_regex(r"(?i)\bgetPotionById\s*\(\s*(\d+)\s*\)")
        .expect("static potion ID lookup regex")
        .captures(expression)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .or_else(|| expression.trim().parse::<u32>().ok());

    if let Some(id) = numeric_id {
        return Some(match id {
            1 => "MOVEMENT_SPEED",
            2 => "MOVEMENT_SLOWDOWN",
            3 => "DIG_SPEED",
            4 => "DIG_SLOWDOWN",
            5 => "DAMAGE_BOOST",
            6 => "HEAL",
            7 => "HARM",
            8 => "JUMP",
            9 => "CONFUSION",
            10 => "REGENERATION",
            11 => "DAMAGE_RESISTANCE",
            12 => "FIRE_RESISTANCE",
            13 => "WATER_BREATHING",
            14 => "INVISIBILITY",
            15 => "BLINDNESS",
            16 => "NIGHT_VISION",
            17 => "HUNGER",
            18 => "WEAKNESS",
            19 => "POISON",
            20 => "WITHER",
            21 => "HEALTH_BOOST",
            22 => "ABSORPTION",
            23 => "SATURATION",
            24 => "GLOWING",
            25 => "LEVITATION",
            26 => "LUCK",
            27 => "UNLUCK",
            _ => return None,
        });
    }

    let mut token = expression.trim().to_ascii_lowercase();
    token = token.trim_end_matches(".id").to_owned();
    if let Some((_, tail)) = token.rsplit_once('.') {
        token = tail.to_owned();
    }
    Some(match token.as_str() {
        "movespeed" | "movement_speed" | "speed" => "MOVEMENT_SPEED",
        "moveslowdown" | "movement_slowdown" | "slowness" => "MOVEMENT_SLOWDOWN",
        "digspeed" | "dig_speed" | "haste" => "DIG_SPEED",
        "digslowdown" | "dig_slowdown" | "mining_fatigue" => "DIG_SLOWDOWN",
        "damageboost" | "damage_boost" | "strength" => "DAMAGE_BOOST",
        "heal" | "instant_health" | "instanthealth" => "HEAL",
        "harm" | "instant_damage" | "instantdamage" => "HARM",
        "jump" | "jump_boost" | "jumpboost" => "JUMP",
        "confusion" | "nausea" => "CONFUSION",
        "regeneration" | "regen" => "REGENERATION",
        "damageresistance" | "damage_resistance" | "resistance" => "DAMAGE_RESISTANCE",
        "fireresistance" | "fire_resistance" => "FIRE_RESISTANCE",
        "waterbreathing" | "water_breathing" => "WATER_BREATHING",
        "invisibility" => "INVISIBILITY",
        "blindness" => "BLINDNESS",
        "nightvision" | "night_vision" => "NIGHT_VISION",
        "hunger" => "HUNGER",
        "weakness" => "WEAKNESS",
        "poison" => "POISON",
        "wither" => "WITHER",
        "healthboost" | "health_boost" => "HEALTH_BOOST",
        "absorption" => "ABSORPTION",
        "saturation" => "SATURATION",
        "glowing" => "GLOWING",
        "levitation" => "LEVITATION",
        "luck" => "LUCK",
        "unluck" => "UNLUCK",
        _ => return None,
    })
}

pub(crate) fn legacy_food_number(expression: &str) -> Option<f64> {
    let pattern = crate::regex_cache::cached_regex(
        r"(?i)^\s*(?:\(\s*(?:float|double|int)\s*\)\s*)?(-?\d+(?:\.\d+)?)[fFdD]?\s*$",
    ).expect("static food numeric literal regex");
    pattern.captures(expression)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f64>().ok())
        .filter(|value| value.is_finite())
}

pub(crate) fn recover_food_effects(source_text: &str) -> (Vec<FoodEffectRecord>, Vec<String>) {
    let setter = crate::regex_cache::cached_regex(r"(?i)\bsetPotionEffect\s*\(")
        .expect("static food effect setter regex");
    let mut effects = Vec::new();
    let mut warnings = Vec::new();

    for found in setter.find_iter(source_text) {
        let Some(open) = source_text[found.start()..found.end()].rfind('(')
            .map(|offset| offset + found.start()) else { continue };
        let Ok((raw_arguments, _)) =
            crate::source::java::extract_balanced(source_text, open, '(', ')') else {
                warnings.push("A setPotionEffect call had unbalanced arguments and was left unconverted.".to_owned());
                continue;
            };
        let arguments = crate::source::java::split_top_level(&raw_arguments, ',');
        if arguments.is_empty() {
            warnings.push("A setPotionEffect call did not contain a recoverable effect expression.".to_owned());
            continue;
        }

        // 1.12.2 passes a PotionEffect object and probability.
        // 1.7.10/1.8.9 pass potion ID, duration in seconds, amplifier, probability.
        let (effect_expression, duration_expression, amplifier_expression, probability_expression, seconds_duration) =
            if let Some(constructor) = crate::regex_cache::cached_regex(r"(?i)\bnew\s+PotionEffect\s*\(")
                .expect("static PotionEffect constructor regex")
                .find(&arguments[0]) {
                let Some(open) = arguments[0][constructor.start()..constructor.end()].rfind('(')
                    .map(|offset| offset + constructor.start()) else { continue };
                let Ok((effect_arguments, _)) =
                    crate::source::java::extract_balanced(&arguments[0], open, '(', ')') else {
                        warnings.push("A PotionEffect constructor had unbalanced arguments and was left unconverted.".to_owned());
                        continue;
                    };
                let parts = crate::source::java::split_top_level(&effect_arguments, ',');
                if parts.len() < 3 {
                    warnings.push("A PotionEffect constructor did not expose effect, duration, and amplifier arguments.".to_owned());
                    continue;
                }
                (
                    parts[0].trim().to_owned(),
                    parts[1].trim().to_owned(),
                    parts[2].trim().to_owned(),
                    arguments.get(1).map(|value| value.trim().to_owned()).unwrap_or_else(|| "1.0F".to_owned()),
                    false
                )
            } else if arguments.len() >= 4 {
                (
                    arguments[0].trim().to_owned(),
                    arguments[1].trim().to_owned(),
                    arguments[2].trim().to_owned(),
                    arguments[3].trim().to_owned(),
                    true
                )
            } else {
                warnings.push("A setPotionEffect call used an unsupported overload; its food effect was left unconverted.".to_owned());
                continue;
            };

        let Some(effect) = legacy_food_effect_name(&effect_expression) else {
            warnings.push(format!(
                "Food potion effect '{}' was not mapped to a known vanilla MobEffects constant and was left unconverted.",
                effect_expression
            ));
            continue;
        };
        let Some(mut duration) = legacy_food_number(&duration_expression) else {
            warnings.push(format!("Food effect '{}' has a non-constant duration and was left unconverted.", effect_expression));
            continue;
        };
        let Some(amplifier) = legacy_food_number(&amplifier_expression) else {
            warnings.push(format!("Food effect '{}' has a non-constant amplifier and was left unconverted.", effect_expression));
            continue;
        };
        let Some(probability) = legacy_food_number(&probability_expression) else {
            warnings.push(format!("Food effect '{}' has a non-constant probability and was left unconverted.", effect_expression));
            continue;
        };

        if seconds_duration {
            duration *= 20.0;
        }
        effects.push(FoodEffectRecord {
            effect: effect.to_owned(),
            duration_ticks: duration.round().clamp(1.0, 2_147_483_647.0) as u32,
            amplifier: amplifier.round().clamp(0.0, 255.0) as u32,
            probability: probability.clamp(0.0, 1.0) as f32,
        });
    }

    (effects, warnings)
}

pub(crate) fn recover_food_properties(source: &EquipmentSource, source_release: &str) -> Option<FoodRecord> {
    let identity = format!("{} {}", source.class_name, source.superclass).to_ascii_lowercase();
    if !identity.contains("itemfood") && !identity.contains("fooditem")
        && !source.source_text.to_ascii_lowercase().contains("foodproperties") {
        return None;
    }

    // Scope the superclass call to this class without constructing a brace-heavy
    // regex through format!, which can accidentally turn escaped braces into
    // malformed repetition operators.
    let class_marker = format!("class {}", source.class_name);
    let class_start = source.source_text.find(&class_marker).unwrap_or(0);
    let class_source = &source.source_text[class_start..];
    let super_call = crate::regex_cache::cached_regex(r"(?s)\bsuper\s*\(([^)]*)\)")
        .expect("static food superclass constructor regex");
    let args = super_call.captures(class_source)
        .and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str())
        .unwrap_or("");
    let constructor_arguments = crate::source::java::split_top_level(args, ',');
    let wolf_constructor_flag = constructor_arguments.last()
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("true"));
    let legacy_item_id_constructor = matches!(source_release, "1.7.10" | "1.8.9")
        || (source_release.is_empty() && constructor_arguments.len() >= 4);
    // 1.7.10/1.8.9 ItemFood constructors start with the numeric item ID.
    // 1.12.2 constructors start directly with nutrition.
    let nutrition_index = if legacy_item_id_constructor { 1 } else { 0 };
    let saturation_index = if legacy_item_id_constructor { 2 } else { 1 };
    let nutrition_argument = constructor_arguments.get(nutrition_index)
        .and_then(|value| legacy_food_number(value));
    let saturation_argument = constructor_arguments.get(saturation_index)
        .and_then(|value| legacy_food_number(value));

    let nutrition = recover_constant_getter(&source.source_text, "getHealAmount")
        .or(nutrition_argument)
        .unwrap_or(4.0).round().clamp(0.0, 40.0) as u32;
    let saturation = recover_constant_getter(&source.source_text, "getSaturationModifier")
        .or(saturation_argument)
        .unwrap_or(0.6).clamp(0.0, 20.0) as f32;
    let lower = source.source_text.to_ascii_lowercase();
    Some(FoodRecord {
        nutrition,
        saturation,
        always_edible: lower.contains("setalwaysedible") || lower.contains("alwaysedible"),
        fast: lower.contains("fastfood") || lower.contains("fast_eating") || lower.contains("fastfood()"),
        wolf_favorite_meat: lower.contains(".meat()")
            || wolf_constructor_flag
            || crate::regex_cache::cached_regex(r"(?is)\bisWolfsFavoriteMeat\s*\(\s*\)\s*\{[^}]*\breturn\s+true\s*;")
                .expect("static wolf-food override regex")
                .is_match(&source.source_text),
        effects: Vec::new(),
    })
}

#[derive(Debug, Clone, Default)]
pub(crate) struct RecoveredItemProperties {
    pub(crate) durability: Option<u32>,
    pub(crate) rarity: Option<String>,
    pub(crate) fire_resistant: bool,
    pub(crate) craft_remainder: Option<String>,
    pub(crate) no_repair: bool,
}

pub(crate) fn recover_item_properties(source: &EquipmentSource) -> RecoveredItemProperties {
    let text = &source.source_text;
    let durability = crate::regex_cache::cached_regex(r"(?i)(?:setMaxDamage|func_77656_e|\.durability)\s*\(\s*(\d+)")
        .expect("static item durability regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value > 0)
        .map(|value| value.min(100_000))
        .or_else(|| recover_constant_getter(text, "getMaxDamage")
            .filter(|value| value.is_finite() && *value > 0.0)
            .map(|value| value.round().clamp(1.0, 100_000.0) as u32));

    let rarity = crate::regex_cache::cached_regex(
        r"(?i)(?:setRarity|\.rarity)\s*\(\s*(?:(?:EnumRarity|Rarity)\s*\.\s*)?([A-Z_]+)"
    ).expect("static item rarity regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_uppercase())
        .filter(|value| matches!(value.as_str(), "COMMON" | "UNCOMMON" | "RARE" | "EPIC"));

    let fire_resistant = crate::regex_cache::cached_regex(r"(?i)(?:setFireResistant|fireResistant)\s*\(")
        .expect("static fire resistance regex")
        .is_match(text);

    let craft_remainder = crate::regex_cache::cached_regex(
        r"(?i)setContainerItem\s*\(\s*(?:net\.minecraft\.init\.)?Items\s*\.\s*([A-Za-z0-9_]+)"
    ).expect("static container item regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_uppercase());
    let no_repair = crate::regex_cache::cached_regex(r"(?i)setNoRepair\s*\(\s*\)")
        .expect("static no-repair regex")
        .is_match(text);

    RecoveredItemProperties { durability, rarity, fire_resistant, craft_remainder, no_repair }
}
