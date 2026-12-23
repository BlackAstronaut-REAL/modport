//! Source-side recovery of legacy item properties and food effects.
//!
//! This module normalizes legacy Item/ItemFood constructor and setter patterns
//! into target-independent item and food property records.

use crate::source::forge::common::items::source::EquipmentSource;
use crate::conversion::items::lore::LegacyLanguageLoreIndex;
use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::Path;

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
    // Some Forge-era APIs (notably Item#getItemStackLimit) pass the current
    // ItemStack into the getter. Accept parameters, but only fold a method when
    // its body contains one unconditional numeric return.
    let declaration = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?i)\b{}\s*\([^;{{}}]*\)\s*\{{",
        regex::escape(method_name)
    )).ok()?;
    let matched = declaration.find(source_text)?;
    let open = matched.end().checked_sub(1)?;
    let (body, _) = crate::source::java::extract_balanced(source_text, open, '{', '}').ok()?;
    let control_flow = crate::parsing::regex_cache::cached_regex(
        r"(?i)\b(?:if|else|switch|case|for|while|do|try|catch)\b|\?|&&|\|\|"
    ).ok()?;
    if control_flow.is_match(&body) { return None; }

    let returned = crate::parsing::regex_cache::cached_regex(
        r"(?is)\breturn\s+(-?\d+(?:\.\d+)?)[fFdD]?\s*;"
    ).ok()?;
    let mut values = returned.captures_iter(&body);
    let value = values.next()?.get(1)?.as_str().parse::<f64>().ok()?;
    values.next().is_none().then_some(value)
}

/// Read a loose class file or a class entry from a jar/zip source path.
fn read_compiled_equipment_class(source_path: &str) -> Option<Vec<u8>> {
    if let Some((archive_path, entry_name)) = source_path.split_once("!/") {
        let file = fs::File::open(archive_path).ok()?;
        let mut archive = zip::ZipArchive::new(file).ok()?;
        let mut entry = archive.by_name(entry_name).ok()?;
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).ok()?;
        return Some(bytes);
    }
    let path = Path::new(source_path);
    path.extension()?.eq_ignore_ascii_case("class").then(|| fs::read(path).ok()).flatten()
}

fn stack_limit_bytecode_constant(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i64> {
    match instruction.opcode {
        0x02..=0x08 => Some(instruction.opcode as i64 - 3),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i64),
        0x11 => Some(i16::from_be_bytes([
            *instruction.operands.first()?, *instruction.operands.get(1)?
        ]) as i64),
        0x12..=0x14 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
            };
            match class.constant(index)? {
                crate::bytecode::ConstantValue::Integer(value) => Some(value as i64),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Evaluate simple straight-line integer methods used by legacy stack-limit
/// overrides. Branching methods are intentionally not guessed.
fn compiled_stack_limit_method_value(
    class: &crate::bytecode::ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<i64> {
    let code = method.code.as_ref()?;
    let instructions = crate::bytecode::decode_instructions(&code.code).ok()?;
    if instructions.iter().any(|instruction| {
        matches!(instruction.opcode, 0x99..=0xab | 0xc6 | 0xc7)
    }) {
        return None;
    }
    let mut stack = Vec::<Option<i64>>::new();
    for instruction in &instructions {
        let opcode = instruction.opcode;
        if matches!(opcode, 0x02..=0x14) {
            stack.push(stack_limit_bytecode_constant(class, instruction));
            continue;
        }
        match opcode {
            0x00 | 0x84 => {}
            0x15..=0x2d => stack.push(None),
            0x2e..=0x35 => { stack.pop(); stack.pop(); stack.push(None); }
            0x36..=0x4e | 0x57 => { stack.pop(); }
            0x4f..=0x56 => { stack.pop(); stack.pop(); stack.pop(); }
            0x59 => {
                let value = *stack.last()?;
                stack.push(value);
            }
            0x60 | 0x64 | 0x68 | 0x6c | 0x70 => {
                let right = stack.pop().flatten();
                let left = stack.pop().flatten();
                let result = match (left, right, opcode) {
                    (Some(left), Some(right), 0x60) => Some(left + right),
                    (Some(left), Some(right), 0x64) => Some(left - right),
                    (Some(left), Some(right), 0x68) => Some(left * right),
                    (Some(left), Some(right), 0x6c) if right != 0 => Some(left / right),
                    (Some(left), Some(right), 0x70) if right != 0 => Some(left % right),
                    _ => None,
                };
                stack.push(result);
            }
            0x74 => {
                let value = stack.pop().flatten().map(|value| -value);
                stack.push(value);
            }
            0xb2 => stack.push(None),
            0xb3 => { stack.pop(); }
            0xb4 => { stack.pop(); stack.push(None); }
            0xb5 => { stack.pop(); stack.pop(); }
            0xb6..=0xb9 => {
                let index = u16::from_be_bytes([
                    *instruction.operands.first()?, *instruction.operands.get(1)?
                ]);
                let (_, _, descriptor) = class.member_reference(index)?;
                let descriptor = crate::bytecode::parse_method_descriptor(&descriptor).ok()?;
                for _ in 0..descriptor.parameters.len() { stack.pop(); }
                if opcode != 0xb8 { stack.pop(); }
                if !matches!(descriptor.return_type, crate::bytecode::JvmType::Void) {
                    stack.push(None);
                }
            }
            0xac => return stack.pop().flatten(),
            0xad..=0xaf | 0xb0 | 0xb1 => return None,
            _ => {}
        }
    }
    None
}

/// Recover a stack limit from a compiled override or a constructor's
/// setMaxStackSize(int) call. This keeps compiled-only imports on the same path
/// as source/decompiled imports without guessing from unrelated constants.
fn compiled_item_stack_limit(source_path: &str) -> Option<u32> {
    let bytes = read_compiled_equipment_class(source_path)?;
    let class = crate::bytecode::ClassFile::parse(&bytes).ok()?;

    for method in &class.methods {
        if matches!(method.name.as_str(), "getItemStackLimit" | "func_77639_j") {
            if let Some(value) = compiled_stack_limit_method_value(&class, method) {
                if let Ok(value) = u32::try_from(value) {
                    if value > 0 { return Some(value.min(i32::MAX as u32)); }
                }
            }
        }
    }

    let setter_names = ["setMaxStackSize", "func_77625_d"];
    for constructor in class.methods.iter().filter(|method| method.name == "<init>") {
        let Some(code) = constructor.code.as_ref() else { continue };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue };
        if instructions.iter().any(|instruction| {
            matches!(instruction.opcode, 0x99..=0xab | 0xc6 | 0xc7)
        }) { continue; }
        let mut stack = Vec::<Option<i64>>::new();
        for instruction in &instructions {
            let opcode = instruction.opcode;
            if matches!(opcode, 0x02..=0x14) {
                stack.push(stack_limit_bytecode_constant(&class, instruction));
                continue;
            }
            match opcode {
                0x00 | 0x84 => {}
                0x15..=0x2d => stack.push(None),
                0x2e..=0x35 => { stack.pop(); stack.pop(); stack.push(None); }
                0x36..=0x4e | 0x57 => { stack.pop(); }
                0x4f..=0x56 => { stack.pop(); stack.pop(); stack.pop(); }
                0x59 => { let value = *stack.last().unwrap_or(&None); stack.push(value); }
                0x60 | 0x64 | 0x68 | 0x6c | 0x70 => {
                    let right = stack.pop().flatten();
                    let left = stack.pop().flatten();
                    let result = match (left, right, opcode) {
                        (Some(left), Some(right), 0x60) => Some(left + right),
                        (Some(left), Some(right), 0x64) => Some(left - right),
                        (Some(left), Some(right), 0x68) => Some(left * right),
                        (Some(left), Some(right), 0x6c) if right != 0 => Some(left / right),
                        (Some(left), Some(right), 0x70) if right != 0 => Some(left % right),
                        _ => None,
                    };
                    stack.push(result);
                }
                0x74 => { let value = stack.pop().flatten().map(|value| -value); stack.push(value); }
                0xb2 => stack.push(None),
                0xb3 => { stack.pop(); }
                0xb4 => { stack.pop(); stack.push(None); }
                0xb5 => { stack.pop(); stack.pop(); }
                0xb6..=0xb9 => {
                    let index = u16::from_be_bytes([
                        *instruction.operands.first()?, *instruction.operands.get(1)?
                    ]);
                    let (_owner, name, descriptor) = class.member_reference(index)?;
                    let parsed = crate::bytecode::parse_method_descriptor(&descriptor).ok()?;
                    let mut arguments = Vec::with_capacity(parsed.parameters.len());
                    for _ in &parsed.parameters { arguments.push(stack.pop().flatten()); }
                    arguments.reverse();
                    if setter_names.contains(&name.as_str()) && parsed.parameters.len() == 1 {
                        if let Some(value) = arguments.first().copied().flatten() {
                            if let Ok(value) = u32::try_from(value) {
                                if value > 0 { return Some(value.min(i32::MAX as u32)); }
                            }
                        }
                    }
                    if opcode != 0xb8 { stack.pop(); }
                    if !matches!(parsed.return_type, crate::bytecode::JvmType::Void) {
                        stack.push(None);
                    }
                }
                0xac..=0xb1 => break,
                _ => {}
            }
        }
    }
    None
}

fn recover_constant_item_stack_limit(source_text: &str) -> Option<f64> {
    recover_constant_getter(source_text, "getItemStackLimit")
        .or_else(|| recover_constant_getter(source_text, "func_77639_j"))
}

/// Recover the default count limit for a registered item. Static ItemStack-aware
/// getters are safe to fold into the item default; state-dependent getters are
/// left for a generated IItemExtension adapter and reported by the caller.
pub(crate) fn recover_item_stack_size(source_text: &str, source_path: &str) -> u32 {
    let setter = crate::parsing::regex_cache::cached_regex(
        r"(?i)(?:setMaxStackSize|func_77625_d|stacksTo)\s*\(\s*(\d+)"
    ).expect("static item stack-size setter regex");
    recover_constant_item_stack_limit(source_text)
        .filter(|value| value.is_finite() && *value > 0.0)
        .map(|value| value.round().clamp(1.0, i32::MAX as f64) as u32)
        .or_else(|| setter.captures(source_text).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u64>().ok())
            .filter(|value| *value > 0)
            .map(|value| value.min(i32::MAX as u64) as u32))
        .or_else(|| compiled_item_stack_limit(source_path))
        .unwrap_or(64)
        .clamp(1, i32::MAX as u32)
}

pub(crate) fn has_dynamic_item_stack_limit(source_text: &str, source_path: &str) -> bool {
    let declaration = crate::parsing::regex_cache::cached_regex(
        r"(?i)\b(?:getItemStackLimit|func_77639_j)\s*\([^;{}]*\)\s*\{"
    ).expect("static item stack-size getter regex");
    if declaration.is_match(source_text) {
        return recover_constant_item_stack_limit(source_text).is_none();
    }

    // Compiled-only inputs have no source text. Still surface a custom getter
    // when its bytecode is present but cannot be safely folded to one constant.
    let Some(bytes) = read_compiled_equipment_class(source_path) else { return false; };
    let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) else { return false; };
    class.methods.iter().any(|method| {
        matches!(method.name.as_str(), "getItemStackLimit" | "func_77639_j")
            && compiled_stack_limit_method_value(&class, method).is_none()
    })
}
pub(crate) fn legacy_food_effect_name(expression: &str) -> Option<&'static str> {
    let numeric_id = crate::parsing::regex_cache::cached_regex(r"(?i)\bgetPotionById\s*\(\s*(\d+)\s*\)")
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
    let pattern = crate::parsing::regex_cache::cached_regex(
        r"(?i)^\s*(?:\(\s*(?:float|double|int)\s*\)\s*)?(-?\d+(?:\.\d+)?)[fFdD]?\s*$",
    ).expect("static food numeric literal regex");
    pattern.captures(expression)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f64>().ok())
        .filter(|value| value.is_finite())
}

pub(crate) fn recover_food_effects(source_text: &str) -> (Vec<FoodEffectRecord>, Vec<String>) {
    let setter = crate::parsing::regex_cache::cached_regex(r"(?i)\bsetPotionEffect\s*\(")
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
            if let Some(constructor) = crate::parsing::regex_cache::cached_regex(r"(?i)\bnew\s+PotionEffect\s*\(")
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
    let super_call = crate::parsing::regex_cache::cached_regex(r"(?s)\bsuper\s*\(([^)]*)\)")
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
            || crate::parsing::regex_cache::cached_regex(r"(?is)\bisWolfsFavoriteMeat\s*\(\s*\)\s*\{[^}]*\breturn\s+true\s*;")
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
    let durability = crate::parsing::regex_cache::cached_regex(r"(?i)(?:setMaxDamage|func_77656_e|\.durability)\s*\(\s*(\d+)")
        .expect("static item durability regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value > 0)
        .map(|value| value.min(100_000))
        .or_else(|| recover_constant_getter(text, "getMaxDamage")
            .filter(|value| value.is_finite() && *value > 0.0)
            .map(|value| value.round().clamp(1.0, 100_000.0) as u32));

    let rarity = crate::parsing::regex_cache::cached_regex(
        r"(?i)(?:setRarity|\.rarity)\s*\(\s*(?:(?:EnumRarity|Rarity)\s*\.\s*)?([A-Z_]+)"
    ).expect("static item rarity regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_uppercase())
        .filter(|value| matches!(value.as_str(), "COMMON" | "UNCOMMON" | "RARE" | "EPIC"));

    let fire_resistant = crate::parsing::regex_cache::cached_regex(r"(?i)(?:setFireResistant|fireResistant)\s*\(")
        .expect("static fire resistance regex")
        .is_match(text);

    let craft_remainder = crate::parsing::regex_cache::cached_regex(
        r"(?i)setContainerItem\s*\(\s*(?:net\.minecraft\.init\.)?Items\s*\.\s*([A-Za-z0-9_]+)"
    ).expect("static container item regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_uppercase());
    let no_repair = crate::parsing::regex_cache::cached_regex(r"(?i)setNoRepair\s*\(\s*\)")
        .expect("static no-repair regex")
        .is_match(text);

    RecoveredItemProperties { durability, rarity, fire_resistant, craft_remainder, no_repair }
}

fn visible_lore_text(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut visible = String::with_capacity(line.len());
    let mut index = 0usize;
    while index < chars.len() {
        if matches!(chars[index], '\u{00a7}' | '&') && index + 1 < chars.len() {
            let code = chars[index + 1].to_ascii_lowercase();
            if matches!(code, '0'..='9' | 'a'..='f' | 'k'..='o' | 'r') {
                index += 2;
                continue;
            }
        }
        visible.push(chars[index]);
        index += 1;
    }
    visible
}

pub(crate) fn merge_compiled_lore_styles(selected_lore: &mut [String], compiled_lore: &[String]) {
    // Source switches identify the correct item variant, while bytecode can
    // retain a formatting constant that the source parser could not resolve.
    // Reuse compiled styling only when the visible text matches that selected
    // source line exactly; never append the other variants from the class.
    for source_line in selected_lore {
        let visible = visible_lore_text(source_line);
        if visible != source_line.as_str() {
            continue;
        }
        let matching_styles: Vec<&String> = compiled_lore.iter().filter(|candidate| {
            candidate.as_str() != source_line.as_str()
                && visible_lore_text(candidate.as_str()) == visible
                && visible_lore_text(candidate.as_str()) != candidate.as_str()
        }).collect();
        // A repeated sentence can occur in two item variants with different
        // colors. Only restore a compiled style when every match agrees.
        if let Some(first) = matching_styles.first() {
            if matching_styles.iter().all(|candidate| candidate.as_str() == first.as_str()) {
                *source_line = first.as_str().to_owned();
            }
        }
    }
}


pub(crate) fn collect_source_lore(
    source_path: &str,
    source_text: &str,
    language_lore: &LegacyLanguageLoreIndex,
    registry: &str,
) -> Vec<String> {
    let (mut lore, has_registry_variant) =
        crate::conversion::items::lore::extract_legacy_lore_for_registry(source_text, registry);
    let compiled_lore =
        crate::conversion::items::lore::extract_compiled_legacy_lore(Path::new(source_path));
    if has_registry_variant {
        merge_compiled_lore_styles(&mut lore, &compiled_lore);
    } else {
        for line in compiled_lore {
            if !lore.contains(&line) {
                lore.push(line);
            }
        }
    }
    for line in language_lore.for_registry(registry) {
        if !lore.contains(&line) {
            lore.push(line);
        }
    }
    lore
}


/// Source-neutral exclusions for registrations handled by the dedicated
/// armor and native-tool conversion paths.
#[derive(Debug, Clone, Default)]
pub(crate) struct ItemRecoveryExclusions {
    pub(crate) armor_class_names: BTreeSet<String>,
    pub(crate) armor_registry_aliases: BTreeSet<String>,
}

/// Normalized source-side item data. Target-specific projectile links and
/// generated Java expressions are deliberately added by the target adapter.
#[derive(Debug, Clone)]
pub(crate) struct RecoveredItemRecord {
    pub(crate) id: String,
    pub(crate) class_name: String,
    pub(crate) source_path: String,
    pub(crate) source_text: String,
    pub(crate) stack_size: u32,
    pub(crate) kind: String,
    pub(crate) lore: Vec<String>,
    pub(crate) food: Option<FoodRecord>,
    pub(crate) durability: Option<u32>,
    pub(crate) rarity: Option<String>,
    pub(crate) fire_resistant: bool,
    pub(crate) craft_remainder: Option<String>,
    pub(crate) no_repair: bool,
    pub(crate) warnings: Vec<String>,
}

pub(crate) fn is_native_tool_kind(kind: &str) -> bool {
    matches!(kind, "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe" | "Bow" | "Fishing Rod" | "Shears")
}

fn compact_item_class(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn compact_item_armor_alias(value: &str) -> String {
    let basename = value.rsplit(':').next().unwrap_or(value).rsplit('/').next().unwrap_or(value);
    let basename = basename.strip_suffix(".png").or_else(|| basename.strip_suffix(".PNG")).unwrap_or(basename);
    basename.chars().filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase).collect()
}

pub(crate) fn normalize_recovered_item_id(value: &str) -> String {
    let value = value.trim().trim_matches('"').trim_matches('\'');
    value.rsplit(':').next().unwrap_or(value).trim_matches('/').to_ascii_lowercase().chars()
        .map(|ch| if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '/') { ch } else { '_' })
        .collect()
}

pub(crate) fn recover_item_records(
    equipment: &[EquipmentSource],
    exclusions: &ItemRecoveryExclusions,
    language_lore: &LegacyLanguageLoreIndex,
    warnings: &mut Vec<String>,
    source_release: &str,
) -> Vec<RecoveredItemRecord> {
    let mut items = Vec::new();
    for source in equipment {
        // Armor is handled by the dedicated ArmorMaterial/ArmorItem path below;
        // do not accidentally register the same piece as a plain Item.
        if exclusions.armor_class_names.contains(&compact_item_class(&source.class_name))
            || exclusions.armor_registry_aliases.contains(&compact_item_armor_alias(&source.registry_name))
            || source.tool_type.as_deref().is_some_and(is_native_tool_kind)
        {
            continue;
        }
        let stack_size = recover_item_stack_size(&source.source_text, &source.source_path);
        let mut record_warnings = Vec::new();
        if source.element_type == "tool" || source.tool_type.is_some() {
            record_warnings.push("Tool/weapon registry recovered, but its legacy combat stats, mining rules, durability and use behavior are not yet transferred.".to_owned());
        }
        if has_dynamic_item_stack_limit(&source.source_text, &source.source_path)
            && crate::conversion::items::stack_size::recover_stack_limit_override(&source.source_text).is_none() {
            record_warnings.push("A stack-sensitive getItemStackLimit(ItemStack) override was detected, but its source body references unsupported class state/helpers or is unavailable. The recovered default remains a fallback; compiled-only dynamic getter bytecode is not yet decompiled into a runtime adapter.".to_owned());
        }
        let lore = collect_source_lore(&source.source_path, &source.source_text, language_lore, &source.registry_name);
        let mut food = recover_food_properties(source, source_release);
        let (food_effects, food_effect_warnings) = recover_food_effects(&source.source_text);
        if let Some(food) = food.as_mut() {
            food.effects = food_effects;
        }
        let item_properties = recover_item_properties(source);
        if lore.is_empty() && food.is_none() && item_properties.durability.is_none()
            && item_properties.rarity.is_none() && !item_properties.fire_resistant
            && item_properties.craft_remainder.is_none() {
            record_warnings.push("Non-tooltip custom item methods are not copied; this entry is emitted as a basic native Item.".to_owned());
        } else if !lore.is_empty() {
            record_warnings.push("Legacy formatted tooltip lore was reconstructed; other custom item methods remain unported.".to_owned());
        }
        record_warnings.extend(food_effect_warnings);
        if source.source_text.contains("addEffect") {
            record_warnings.push("Custom on-food effect callbacks were detected; only static ItemFood#setPotionEffect properties are converted. Callback timing, multiple conditional effects, and custom effect logic remain manual.".to_owned());
        }
        items.push(RecoveredItemRecord {
            id: normalize_recovered_item_id(&source.registry_name),
            class_name: source.class_name.clone(),
            source_path: source.source_path.clone(),
            source_text: source.source_text.clone(),
            stack_size,
            kind: source.tool_type.clone().unwrap_or_else(|| source.element_type.clone()),
            lore,
            food,
            durability: item_properties.durability,
            rarity: item_properties.rarity,
            fire_resistant: item_properties.fire_resistant,
            craft_remainder: item_properties.craft_remainder,
            no_repair: item_properties.no_repair,
            warnings: record_warnings,
        });
    }
    for item in &items {
        if item.id.is_empty() {
            warnings.push(format!("Skipped {} because its registry ID was empty.", item.class_name));
        }
    }
    items.retain(|item| !item.id.is_empty());
    items
}

