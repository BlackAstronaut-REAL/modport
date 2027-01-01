//! Food items whose effects are applied in `onFoodEaten` (`func_77849_c`) of an ItemFood subclass:
//! the effects are folded into each item's `FoodProperties` so eating them applies the potions.

use anyhow::Result;
use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const CLASSES: &[&str] = &["ItemSunFish", "ItemFireFish", "ItemGenericFish", "ItemLavaEel", "ItemSparkFish"];

fn effect_name(field: &str) -> Option<&'static str> {
    Some(match field {
        "field_76420_g" => "DAMAGE_BOOST", "field_76421_d" => "MOVEMENT_SLOWDOWN", "field_76424_c" => "MOVEMENT_SPEED",
        "field_76426_n" => "FIRE_RESISTANCE", "field_76428_l" => "REGENERATION", "field_76429_m" => "DAMAGE_RESISTANCE",
        "field_76430_j" => "JUMP", "field_76431_k" => "CONFUSION", "field_76436_u" => "POISON", "field_76437_t" => "WEAKNESS",
        "field_76438_s" => "HUNGER", "field_76440_q" => "BLINDNESS", "field_82731_v" => "WITHER",
        "field_76422_e" => "DIG_SLOWDOWN", "field_76419_f" => "DIG_SPEED", "field_76439_r" => "NIGHT_VISION",
        "field_76441_p" => "INVISIBILITY", "field_76427_o" => "WATER_BREATHING", "field_76433_i" => "HEAL", "field_76432_h" => "HARM",
        _ => return None,
    })
}

fn close_of(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in text[open..].char_indices() {
        match c { '{' => depth += 1, '}' => { depth -= 1; if depth == 0 { return Some(open + i); } } _ => {} }
    }
    None
}

/// (item restriction field or None, probability, effect, duration, amplifier)
fn parse_effects(source: &str) -> Vec<(Option<String>, f32, &'static str, u32, u32)> {
    let Some(start) = source.find("void func_77849_c(") else { return Vec::new() };
    let Some(open) = source[start..].find('{').map(|i| start + i) else { return Vec::new() };
    let Some(close) = close_of(source, open) else { return Vec::new() };
    let body = &source[open..=close];
    let effect = crate::parsing::regex_cache::cached_regex(r"new PotionEffect\(Potion\.(field_\w+)\.field_76415_H,\s*(\d+),\s*(\d+)\)").unwrap();
    let this_eq = crate::parsing::regex_cache::cached_regex(r"this == OreSpawnMain\.(\w+)").unwrap();
    let chance = crate::parsing::regex_cache::cached_regex(r"nextInt\((\d+)\) == 1").unwrap();
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(rel) = body[pos..].find("if (") {
        let at = pos + rel;
        let Some(block_open) = body[at..].find('{').map(|i| at + i) else { break };
        let Some(block_close) = close_of(body, block_open) else { break };
        let condition = &body[at..block_open];
        let item = this_eq.captures(condition).map(|c| c[1].to_owned());
        let probability = chance.captures(condition).and_then(|c| c[1].parse::<f32>().ok()).map_or(1.0, |n| 1.0 / n);
        for m in effect.captures_iter(&body[block_open..block_close]) {
            if let (Some(name), Ok(dur), Ok(amp)) = (effect_name(&m[1]), m[2].parse::<u32>(), m[3].parse::<u32>()) {
                out.push((item.clone(), probability, name, dur, amp));
            }
        }
        pos = block_close;
    }
    out
}

pub fn write(output_root: &Path, package: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<usize> {
    let Some(main_path) = java_files.get("OreSpawnMain") else { return Ok(0) };
    let Ok(main) = fs::read_to_string(main_path) else { return Ok(0) };
    let items_path = output_root.join("src/main/java").join(package.replace('.', "/")).join("registry/ModItems.java");
    let Ok(mut items) = fs::read_to_string(&items_path) else { return Ok(0) };
    // field -> registry name
    let register = crate::parsing::regex_cache::cached_regex(r#"registerItem\((\w+), "(\w+)"\)"#)?;
    let names: BTreeMap<String, String> = register.captures_iter(&main).map(|c| (c[1].to_owned(), c[2].to_ascii_lowercase())).collect();
    let mut patched = 0usize;
    for class in CLASSES {
        let Some(path) = java_files.get(*class) else { continue };
        let Ok(source) = fs::read_to_string(path) else { continue };
        let effects = parse_effects(&source);
        if effects.is_empty() { continue; }
        let construct = crate::parsing::regex_cache::cached_regex(&format!(r"(\w+) = \(*new {class}\("))?;
        for c in construct.captures_iter(&main) {
            let field = c[1].to_owned();
            let Some(name) = names.get(&field) else { continue };
            let wanted: Vec<_> = effects.iter().filter(|(item, ..)| item.as_ref().map_or(true, |f| *f == field)).collect();
            if wanted.is_empty() { continue; }
            let needle = format!("registerSimpleItem(\"{name}\"");
            let Some(line_start) = items.find(&needle) else { continue };
            let line_end = items[line_start..].find('\n').map_or(items.len(), |i| line_start + i);
            let line = items[line_start..line_end].to_owned();
            let Some(builder) = line.find("FoodProperties.Builder()") else { continue };
            let Some(build) = line[builder..].find(".build()").map(|i| builder + i) else { continue };
            if line.contains(".effect(") { continue; }
            let adds: String = wanted.iter().map(|(_, p, e, d, a)| format!(
                ".effect(() -> new net.minecraft.world.effect.MobEffectInstance(net.minecraft.world.effect.MobEffects.{}, {d}, {a}), {p:?}F)",
                effect_to_modern(e))).collect();
            let new_line = format!("{}{}{}", &line[..build], adds, &line[build..]);
            items.replace_range(line_start..line_end, &new_line);
            patched += 1;
        }
    }
    if patched > 0 { fs::write(&items_path, items)?; }
    Ok(patched)
}

fn effect_to_modern(name: &str) -> &'static str {
    match name {
        "DAMAGE_BOOST" => "DAMAGE_BOOST", "MOVEMENT_SLOWDOWN" => "MOVEMENT_SLOWDOWN", "MOVEMENT_SPEED" => "MOVEMENT_SPEED",
        "FIRE_RESISTANCE" => "FIRE_RESISTANCE", "REGENERATION" => "REGENERATION", "DAMAGE_RESISTANCE" => "DAMAGE_RESISTANCE",
        "JUMP" => "JUMP", "CONFUSION" => "CONFUSION", "POISON" => "POISON", "WEAKNESS" => "WEAKNESS", "HUNGER" => "HUNGER",
        "BLINDNESS" => "BLINDNESS", "WITHER" => "WITHER", "DIG_SLOWDOWN" => "DIG_SLOWDOWN", "DIG_SPEED" => "DIG_SPEED",
        "NIGHT_VISION" => "NIGHT_VISION", "INVISIBILITY" => "INVISIBILITY", "WATER_BREATHING" => "WATER_BREATHING",
        "HEAL" => "HEAL", "HARM" => "HARM", _ => "MOVEMENT_SPEED",
    }
}
