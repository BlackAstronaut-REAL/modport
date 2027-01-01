//! Natural spawning from `EntityRegistry.addSpawn(Mob.class, weight, min, max, type, biomes...)` in `OreSpawnMain`.
//!
//! Each call becomes a NeoForge `add_spawns` biome modifier (1.7.10 biomes mapped onto their 1.21 equivalents) and the mobs
//! get spawn placements so the game accepts them on the ground / in water.

use std::{collections::{BTreeMap, BTreeSet}, fs, path::{Path, PathBuf}};

use anyhow::Result;
use regex::Regex;

fn norm(s: &str) -> String { s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase() }

const BIOME_FIELDS: &[(&str, &str)] = &[
    ("field_150575_M", "deepOcean"),
    ("field_150576_N", "stoneBeach"),
    ("field_150578_U", "megaTaiga"),
    ("field_150579_T", "coldTaigaHills"),
    ("field_150580_W", "extremeHillsPlus"),
    ("field_150581_V", "megaTaigaHills"),
    ("field_150582_Q", "birchForestHills"),
    ("field_150583_P", "birchForest"),
    ("field_150584_S", "coldTaiga"),
    ("field_150585_R", "roofedForest"),
    ("field_150587_Y", "savannaPlateau"),
    ("field_150588_X", "savanna"),
    ("field_150589_Z", "mesa"),
    ("field_150607_aa", "mesaPlateau_F"),
    ("field_150608_ab", "mesaPlateau"),
    ("field_76767_f", "forest"),
    ("field_76768_g", "taiga"),
    ("field_76769_d", "desert"),
    ("field_76770_e", "extremeHills"),
    ("field_76771_b", "ocean"),
    ("field_76772_c", "plains"),
    ("field_76774_n", "icePlains"),
    ("field_76777_m", "frozenRiver"),
    ("field_76778_j", "hell"),
    ("field_76780_h", "swampland"),
    ("field_76781_i", "river"),
    ("field_76782_w", "jungle"),
    ("field_76783_v", "extremeHillsEdge"),
    ("field_76784_u", "taigaHills"),
    ("field_76785_t", "forestHills"),
    ("field_76787_r", "beach"),
    ("field_76789_p", "mushroomIsland"),
    ("field_76792_x", "jungleHills"),
];

/// MCP field name -> 1.21 biome ids.
fn biomes_for(name: &str) -> &'static [&'static str] {
    match name {
        "beach" => &["beach"],
        "deepOcean" => &["deep_ocean", "deep_cold_ocean", "deep_lukewarm_ocean"],
        "stoneBeach" => &["stony_shore"],
        "megaTaiga" | "megaTaigaHills" => &["old_growth_pine_taiga", "old_growth_spruce_taiga"],
        "coldTaiga" | "coldTaigaHills" => &["snowy_taiga"],
        "extremeHillsPlus" => &["windswept_forest"],
        "extremeHills" | "extremeHillsEdge" => &["windswept_hills", "windswept_gravelly_hills"],
        "birchForest" | "birchForestHills" => &["birch_forest", "old_growth_birch_forest"],
        "roofedForest" => &["dark_forest"],
        "savanna" => &["savanna"],
        "savannaPlateau" => &["savanna_plateau", "windswept_savanna"],
        "mesa" | "mesaPlateau" => &["badlands", "eroded_badlands"],
        "mesaPlateau_F" => &["wooded_badlands"],
        "forest" | "forestHills" => &["forest", "flower_forest"],
        "taiga" | "taigaHills" => &["taiga"],
        "desert" => &["desert"],
        "ocean" => &["ocean", "cold_ocean", "lukewarm_ocean", "warm_ocean"],
        "plains" => &["plains", "sunflower_plains"],
        "icePlains" => &["snowy_plains", "ice_spikes"],
        "frozenRiver" => &["frozen_river"],
        "hell" => &["nether_wastes"],
        "swampland" => &["swamp"],
        "river" => &["river"],
        "jungle" | "jungleHills" => &["jungle", "sparse_jungle", "bamboo_jungle"],
        "mushroomIsland" => &["mushroom_fields"],
        _ => &[],
    }
}

pub fn write(output_root: &Path, package: &str, mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<(usize, usize)> {
    let Some(main_path) = java_files.get("OreSpawnMain") else { return Ok((0, 0)) };
    let Ok(main) = fs::read_to_string(main_path) else { return Ok((0, 0)) };
    let field_names: BTreeMap<String, String> = BIOME_FIELDS.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect();

    let call = crate::parsing::regex_cache::cached_regex(r"addSpawn\((\w+)\.class,\s*(\d+),\s*(\d+),\s*(\d+),\s*EnumCreatureType\.(\w+),\s*new BiomeGenBase\[\]\{([^}]*)\}\)")?;
    // (class, weight, min, max) -> biomes
    let mut groups: BTreeMap<(String, u32, u32, u32), BTreeSet<&'static str>> = BTreeMap::new();
    for c in call.captures_iter(&main) {
        let (Ok(w), Ok(lo), Ok(hi)) = (c[2].parse(), c[3].parse(), c[4].parse()) else { continue };
        for field in c[6].split(',').map(|f| f.trim().trim_start_matches("BiomeGenBase.")) {
            let name = field_names.get(field).map(String::as_str).unwrap_or(field);
            groups.entry((c[1].to_owned(), w, lo, hi)).or_default().extend(biomes_for(name).iter().copied());
        }
    }

    let package_path = package.replace('.', "/");
    let registry_dir = output_root.join("src/main/java").join(&package_path).join("registry");
    let entities_java = fs::read_to_string(registry_dir.join("ModEntities.java")).unwrap_or_default();
    let holder_re = crate::parsing::regex_cache::cached_regex(r#"EntityType<Converted(\w+)>>\s+(ENTITY_\w+)\s*=\s*ENTITY_TYPES\.register\("([^"]+)",[^;]*?MobCategory\.(\w+)\)"#)?;
    let mut by_class: BTreeMap<String, Vec<(String, String, String)>> = BTreeMap::new();
    for c in holder_re.captures_iter(&entities_java) {
        by_class.entry(c[1].to_owned()).or_default().push((c[2].to_owned(), c[3].to_owned(), c[4].to_owned()));
    }

    let dir = output_root.join("src/main/resources/data").join(mod_id).join("neoforge/biome_modifier");
    fs::create_dir_all(&dir)?;
    let (mut done, mut missed) = (0usize, 0usize);
    let mut placements: BTreeMap<String, String> = BTreeMap::new();
    for ((class, weight, lo, hi), biomes) in &groups {
        let hit = by_class.get(class).and_then(|v| v.iter().find(|(_, id, _)| norm(id) == norm(class)).or_else(|| v.first()));
        let (Some((field, id, category)), false) = (hit, biomes.is_empty()) else { missed += 1; continue };
        let list: Vec<String> = biomes.iter().map(|b| format!("\"minecraft:{b}\"")).collect();
        let body = format!(
            "{{\n  \"type\": \"neoforge:add_spawns\",\n  \"biomes\": [{}],\n  \"spawners\": {{\"type\": \"{mod_id}:{id}\", \"weight\": {weight}, \"minCount\": {lo}, \"maxCount\": {}}}\n}}\n",
            list.join(", "), (*hi).max(*lo));
        fs::write(dir.join(format!("legacy_spawn_{id}_{weight}_{lo}_{hi}.json")), body)?;
        placements.insert(field.clone(), category.clone());
        done += 1;
    }
    // Per-dimension creature lists from the biome class (constructor = Utopia/Extreme, setters = the rest).
    if let Some(biome_path) = java_files.get("BiomeGenUtopianPlains") {
        if let Ok(text) = fs::read_to_string(biome_path) {
            let entry = crate::parsing::regex_cache::cached_regex(r"this\.(field_\w+)\.add\(new BiomeGenBase\.SpawnListEntry\((\w+)\.class,\s*(\d+),\s*(\d+),\s*(\d+)\)\)")?;
            let segments: [(&str, &[&str]); 5] = [
                ("", &["dim_utopia", "dim_extreme"]),
                ("setVillageCreatures", &["dim_village_mania"]),
                ("setIslandCreatures", &["dim_islands"]),
                ("setCrystalCreatures", &["dim_crystal"]),
                ("setChaosCreatures", &["dim_chaos"]),
            ];
            let mut starts: Vec<usize> = Vec::new();
            for (name, _) in &segments {
                starts.push(if name.is_empty() { 0 } else { text.find(&format!("public void {name}(")).unwrap_or(usize::MAX) });
            }
            for (i, (_, dims)) in segments.iter().enumerate() {
                let start = starts[i];
                if start == usize::MAX { continue; }
                let end = if i == 0 {
                    text.find("public void ").unwrap_or(text.len())
                } else {
                    text[start + 12..].find("public void ").map(|o| start + 12 + o).unwrap_or(text.len())
                };
                let list: Vec<String> = dims.iter().map(|d| format!("\"{mod_id}:{d}\"")).collect();
                for c in entry.captures_iter(&text[start..end]) {
                    let (Ok(w), Ok(lo), Ok(hi)) = (c[3].parse::<u32>(), c[4].parse::<u32>(), c[5].parse::<u32>()) else { continue };
                    let class = c[2].to_owned();
                    let hit = by_class.get(&class).and_then(|v| v.iter().find(|(_, id, _)| norm(id) == norm(&class)).or_else(|| v.first()));
                    let Some((field, id, category)) = hit else { missed += 1; continue };
                    let body = format!(
                        "{{\n  \"type\": \"neoforge:add_spawns\",\n  \"biomes\": [{}],\n  \"spawners\": {{\"type\": \"{mod_id}:{id}\", \"weight\": {w}, \"minCount\": {lo}, \"maxCount\": {}}}\n}}\n",
                        list.join(", "), hi.max(lo));
                    fs::write(dir.join(format!("legacy_dim_spawn_{}_{id}_{w}_{lo}_{hi}.json", dims[0].trim_start_matches("dim_"))), body)?;
                    placements.insert(field.clone(), category.clone());
                    done += 1;
                }
            }
        }
    }
    // The generic spawn-rule pass writes `spawn_<id>[_rule_N].json` with a broad overworld/tag fallback for the same
    // `addSpawn` calls; for mobs the exact per-biome files above cover, those only duplicate (and widen) the spawn.
    let covered: BTreeSet<String> = fs::read_dir(&dir)?.filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .filter_map(|n| n.strip_prefix("legacy_spawn_").map(str::to_owned))
        .filter_map(|n| n.rsplitn(4, '_').nth(3).map(str::to_owned))
        .collect();
    let own_marker = format!("\"{mod_id}:");
    for entry in fs::read_dir(&dir)?.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix("spawn_").and_then(|n| n.strip_suffix(".json")) else { continue };
        let id = rest.split("_rule_").next().unwrap_or(rest);
        if !covered.contains(id) { continue; }
        let body = fs::read_to_string(entry.path()).unwrap_or_default();
        let biomes_part = body.split("\"spawners\"").next().unwrap_or("");
        if biomes_part.contains(&own_marker) { continue; }
        let _ = fs::remove_file(entry.path());
    }
    if placements.is_empty() { return Ok((done, missed)); }

    let mut lines = String::new();
    for (field, category) in &placements {
        let kind = match category.as_str() { "MONSTER" => 1, "WATER_CREATURE" | "WATER_AMBIENT" | "UNDERGROUND_WATER_CREATURE" | "AXOLOTLS" => 2, _ => 0 };
        lines.push_str(&format!("        place(event, ModEntities.{field}.get(), {kind});\n"));
    }
    let java = format!(r#"package {package}.registry;

import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.SpawnPlacementTypes;
import net.minecraft.world.entity.monster.Monster;
import net.minecraft.world.level.levelgen.Heightmap;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.RegisterSpawnPlacementsEvent;

/** Placement rules for mobs that the original spawned naturally through EntityRegistry.addSpawn. */
@EventBusSubscriber(modid = "{mod_id}", bus = EventBusSubscriber.Bus.MOD)
public final class LegacySpawnPlacements {{
    private LegacySpawnPlacements() {{}}

    @net.neoforged.bus.api.SubscribeEvent
    public static void onRegister(RegisterSpawnPlacementsEvent event) {{
{lines}    }}

    private static <T extends Mob> void place(RegisterSpawnPlacementsEvent event, EntityType<T> type, int kind) {{
        if (kind == 2) {{
            event.register(type, SpawnPlacementTypes.IN_WATER, Heightmap.Types.OCEAN_FLOOR, (t, level, reason, pos, random) -> level.getFluidState(pos).is(net.minecraft.tags.FluidTags.WATER), RegisterSpawnPlacementsEvent.Operation.OR);
        }} else if (kind == 1) {{
            event.register(type, SpawnPlacementTypes.ON_GROUND, Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, (t, level, reason, pos, random) -> level.getDifficulty() != net.minecraft.world.Difficulty.PEACEFUL && Monster.isDarkEnoughToSpawn(level, pos, random) && Mob.checkMobSpawnRules(t, level, reason, pos, random), RegisterSpawnPlacementsEvent.Operation.OR);
        }} else {{
            event.register(type, SpawnPlacementTypes.ON_GROUND, Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, Mob::checkMobSpawnRules, RegisterSpawnPlacementsEvent.Operation.OR);
        }}
    }}
}}
"#);
    fs::write(registry_dir.join("LegacySpawnPlacements.java"), java)?;
    Ok((done, missed))
}
