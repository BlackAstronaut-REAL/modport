//! Generic biome/fixed block tinting recovered from the legacy `colorMultiplier` override (or `BlockLeaves`
//! inheritance): tinted blocks get `tintindex` faces in their model and a client `BlockColor`/`ItemColor`.

use serde_json::{json, Value};

use super::records::BlockRecord;

pub(super) fn classify(source_text: &str, superclass: &str) -> Option<String> {
    if let Some(start) = source_text.find("func_149720_d(") {
        let body = &source_text[start..];
        let body = &body[..body.find("\n   }\n").unwrap_or(body.len())];
        if body.contains("func_150571_c") || body.contains("ColorizerFoliage") { return Some("foliage".to_owned()); }
        if body.contains("func_150558_b") || body.contains("ColorizerGrass") { return Some("grass".to_owned()); }
        let statements: Vec<&str> = body.lines().map(str::trim).filter(|line| line.starts_with("return ")).collect();
        if statements.len() == 1 {
            if let Some(number) = statements[0].strip_prefix("return ").and_then(|rest| rest.trim_end_matches(';').parse::<i64>().ok()) {
                return Some(format!("fixed:{number}"));
            }
        }
        return None;
    }
    (superclass.rsplit(['.', '/']).next() == Some("BlockLeaves")).then(|| "foliage".to_owned())
}

pub(super) fn tint_of(block: &BlockRecord) -> Option<&str> {
    block.properties.get("legacy_tint").and_then(Value::as_str)
}

/// Rewrites a plain cube model as explicit faces carrying `tintindex` 0; other model kinds are left alone.
pub(super) fn tint_cube_model(model: &Value, top_only: bool) -> Option<Value> {
    let textures = model.get("textures")?;
    let get = |key: &str| textures.get(key).cloned();
    let (down, up, side) = match model.get("parent")?.as_str()? {
        "minecraft:block/cube_all" => { let all = get("all")?; (all.clone(), all.clone(), all) }
        "minecraft:block/cube_column" => (get("end")?, get("end")?, get("side")?),
        "minecraft:block/cube_bottom_top" => (get("bottom")?, get("top")?, get("side")?),
        _ => return None,
    };
    let face = |name: &str| if top_only && name != "up" {
        json!({"texture": format!("#{name}"), "cullface": name})
    } else {
        json!({"texture": format!("#{name}"), "cullface": name, "tintindex": 0})
    };
    let mut result = json!({
        "parent": "minecraft:block/block",
        "textures": {"particle": side.clone(), "down": down, "up": up, "north": side.clone(), "south": side.clone(), "west": side.clone(), "east": side},
        "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": {
            "down": face("down"), "up": face("up"), "north": face("north"),
            "south": face("south"), "west": face("west"), "east": face("east")}}]
    });
    if let Some(kind) = model.get("render_type") { result["render_type"] = kind.clone(); }
    Some(result)
}

pub(super) fn legacy_tints_java(package: &str, mod_id: &str, blocks: &[BlockRecord], block_field: impl Fn(&BlockRecord) -> String) -> Option<String> {
    let mut registrations = String::new();
    let mut item_registrations = String::new();
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for block in blocks {
        let Some(tint) = tint_of(block) else { continue };
        let field = block_field(block);
        match groups.iter_mut().find(|(key, _)| key == tint) {
            Some((_, fields)) => fields.push(field),
            None => groups.push((tint.to_owned(), vec![field])),
        }
    }
    if groups.is_empty() { return None; }
    for (tint, fields) in &groups {
        let list = fields.iter().map(|field| format!("ModBlocks.{field}.get()")).collect::<Vec<_>>().join(", ");
        let (block_color, item_color) = match tint.as_str() {
            "foliage" => ("level != null && pos != null ? BiomeColors.getAverageFoliageColor(level, pos) : FoliageColor.getDefaultColor()".to_owned(), "FoliageColor.getDefaultColor()".to_owned()),
            "grass" => ("level != null && pos != null ? BiomeColors.getAverageGrassColor(level, pos) : GrassColor.get(0.5D, 1.0D)".to_owned(), "GrassColor.get(0.5D, 1.0D)".to_owned()),
            fixed => { let value = fixed.strip_prefix("fixed:").and_then(|n| n.parse::<i64>().ok()).unwrap_or(0xFFFFFF) & 0xFFFFFF; (format!("0x{value:06X}"), format!("0x{value:06X}")) }
        };
        registrations.push_str(&format!("        event.register((state, level, pos, index) -> {block_color}, {list});\n"));
        item_registrations.push_str(&format!("        event.register((stack, index) -> {item_color}, {list});\n"));
    }
    Some(format!(r#"package {package}.client;

import {package}.registry.ModBlocks;
import net.minecraft.client.renderer.BiomeColors;
import net.minecraft.world.level.FoliageColor;
import net.minecraft.world.level.GrassColor;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterColorHandlersEvent;

/** Biome and fixed tints recovered from the legacy colorMultiplier overrides. */
@EventBusSubscriber(modid = "{mod_id}", bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class LegacyTints {{
    private LegacyTints() {{}}

    @SubscribeEvent
    public static void registerBlockColors(RegisterColorHandlersEvent.Block event) {{
{registrations}    }}

    @SubscribeEvent
    public static void registerItemColors(RegisterColorHandlersEvent.Item event) {{
{item_registrations}    }}
}}
"#))
}
