//! Legacy blocks whose grayscale textures were tinted at render time (BlockLeaves foliage colour,
//! grass-tinted AntBlock, fixed-colour crystal leaves) get matching colour handlers.

use anyhow::Result;
use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn write(output_root: &Path, package: &str, mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<usize> {
    let Some(main_path) = java_files.get("OreSpawnMain") else { return Ok(0) };
    let Ok(main) = fs::read_to_string(main_path) else { return Ok(0) };
    let register = crate::parsing::regex_cache::cached_regex(r#"registerBlock\((\w+), "(\w+)"\)"#)?;
    let names: BTreeMap<String, String> = register.captures_iter(&main).map(|c| (c[1].to_owned(), c[2].to_ascii_lowercase())).collect();

    // (kind, id): kind 0 = foliage, 1 = grass, 2 = fixed colour (value)
    let mut foliage = Vec::new();
    let mut grass = Vec::new();
    let mut fixed: Vec<(String, i64)> = Vec::new();
    for (class, source) in java_files.iter().filter_map(|(c, p)| fs::read_to_string(p).ok().map(|s| (c.clone(), s))) {
        let kind = if source.contains("extends BlockLeaves") || source.contains("extends BlockLeavesBase") { 0 }
            else if class == "AntBlock" || source.contains("ColorizerGrass.func_77480_a") { 1 } else { continue };
        let fixed_color = crate::parsing::regex_cache::cached_regex(r"func_149720_d\([^)]*\)\s*\{\s*return (\d+);")?.captures(&source).and_then(|c| c[1].parse::<i64>().ok());
        let construct = crate::parsing::regex_cache::cached_regex(&format!(r"(\w+) = \(*(?:\w+\))?\(*new {class}\("))?;
        for c in construct.captures_iter(&main) {
            let Some(name) = names.get(&c[1]) else { continue };
            match (fixed_color, kind) {
                (Some(color), _) => fixed.push((name.clone(), color)),
                (None, 0) => foliage.push(name.clone()),
                (None, _) => grass.push(name.clone()),
            }
        }
    }
    let total = foliage.len() + grass.len() + fixed.len();
    if total == 0 { return Ok(0) }
    let list = |ids: &[String]| ids.iter().map(|id| format!("\"{id}\"")).collect::<Vec<_>>().join(", ");
    let fixed_cases: String = fixed.iter().map(|(id, color)| format!("        FIXED.put(\"{id}\", {color});\n")).collect();
    let java = format!(r#"package {package}.client;

import java.util.HashMap;
import java.util.List;
import java.util.Map;
import net.minecraft.client.renderer.BiomeColors;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.level.FoliageColor;
import net.minecraft.world.level.GrassColor;
import net.minecraft.world.level.block.Block;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterColorHandlersEvent;

/** Render-time tints of legacy blocks (their textures are grayscale). */
@EventBusSubscriber(modid = "{mod_id}", bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class LegacyBlockTints {{
    private static final List<String> FOLIAGE = List.of({foliage});
    private static final List<String> GRASS = List.of({grass});
    private static final Map<String, Integer> FIXED = new HashMap<>();
    static {{
{fixed_cases}    }}

    private LegacyBlockTints() {{}}

    private static Block block(String id) {{
        return BuiltInRegistries.BLOCK.get(ResourceLocation.fromNamespaceAndPath("{mod_id}", id));
    }}

    @SubscribeEvent
    public static void blocks(RegisterColorHandlersEvent.Block event) {{
        for (String id : FOLIAGE) event.register((state, level, pos, index) ->
            level != null && pos != null ? BiomeColors.getAverageFoliageColor(level, pos) : FoliageColor.getDefaultColor(), block(id));
        for (String id : GRASS) event.register((state, level, pos, index) ->
            level != null && pos != null ? BiomeColors.getAverageGrassColor(level, pos) : GrassColor.getDefaultColor(), block(id));
        FIXED.forEach((id, color) -> event.register((state, level, pos, index) -> color, block(id)));
    }}

    @SubscribeEvent
    public static void items(RegisterColorHandlersEvent.Item event) {{
        for (String id : FOLIAGE) event.register((stack, index) -> FoliageColor.getDefaultColor(), block(id).asItem());
        for (String id : GRASS) event.register((stack, index) -> GrassColor.getDefaultColor(), block(id).asItem());
        FIXED.forEach((id, color) -> event.register((stack, index) -> color, block(id).asItem()));
    }}
}}
"#, foliage = list(&foliage), grass = list(&grass));
    let dir = output_root.join("src/main/java").join(package.replace('.', "/")).join("client");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("LegacyBlockTints.java"), java)?;
    Ok(total)
}
