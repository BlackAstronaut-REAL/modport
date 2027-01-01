//! Ore generation from `OreSpawnWorld.generateSurface/generateNether` (and `ChunkOreGenerator` for the custom dimensions).
//!
//! The original rolls `rate + nextInt(n)` veins per chunk at a random y in 0..127 and discards the ones outside
//! `mindepth..maxdepth`. That becomes `minecraft:ore` configured/placed features whose count is scaled by the kept y fraction,
//! attached through `neoforge:add_features` biome modifiers (overworld, nether and the OreSpawn dimension biomes).

use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use anyhow::Result;
use regex::Regex;
use serde_json::{json, Value};

struct Rule { name: String, block: String, size: i64, min_count: f64, max_count: f64, ymin: i64, ymax: i64, nether: bool }

fn vanilla_block(field: &str) -> Option<&'static str> {
    Some(match field {
        "field_150482_ag" => "minecraft:diamond_ore", "field_150484_ah" => "minecraft:diamond_block",
        "field_150412_bA" => "minecraft:emerald_ore", "field_150475_bE" => "minecraft:emerald_block",
        "field_150352_o" => "minecraft:gold_ore", "field_150340_R" => "minecraft:gold_block",
        _ => return None,
    })
}

fn registry_id(mod_id: &str, name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with(&format!("{mod_id}_")) { format!("{mod_id}:{lower}") } else { format!("{mod_id}:{mod_id}_{lower}") }
}

fn counts(rate: f64, extra: f64, ymin: i64, ymax: i64) -> (f64, f64) {
    let fraction = ((ymax.min(127) - ymin.max(0) + 1).max(1) as f64) / 128.0;
    (rate * fraction, (rate + extra) * fraction)
}

fn placement(rule: &Rule, multiplier: f64) -> Vec<Value> {
    let (lo, hi) = (rule.min_count * multiplier, rule.max_count * multiplier);
    let mean = (lo + hi) / 2.0;
    let mut out = Vec::new();
    if mean < 1.0 {
        out.push(json!({"type": "minecraft:rarity_filter", "chance": (1.0 / mean.max(0.02)).round().max(1.0) as i64}));
    } else {
        out.push(json!({"type": "minecraft:count", "count": {"type": "minecraft:uniform", "min_inclusive": lo.floor().max(1.0) as i64, "max_inclusive": hi.ceil().max(lo.ceil()).max(1.0) as i64}}));
    }
    out.push(json!({"type": "minecraft:in_square"}));
    out.push(json!({"type": "minecraft:height_range", "height": {"type": "minecraft:uniform",
        "min_inclusive": {"absolute": rule.ymin}, "max_inclusive": {"absolute": rule.ymax.min(127)}}}));
    out.push(json!({"type": "minecraft:biome"}));
    out
}


fn vein_java(package: &str, mod_id: &str) -> String {
    format!(r#"package {package}.worldgen;

import com.mojang.serialization.Codec;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import java.util.Random;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.levelgen.feature.Feature;
import net.minecraft.world.level.levelgen.feature.FeaturePlaceContext;
import net.minecraft.world.level.levelgen.feature.configurations.FeatureConfiguration;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

/** Crystal dimension tourmaline / tiger's eye: a few diagonal columns leaning in a random direction. */
public class CrystalVeinFeature extends Feature<CrystalVeinFeature.Config> {{
    public record Config(String stone, String block, int y_base, int y_rand, int patchy, int width_bound, int length_base, int length_rand) implements FeatureConfiguration {{
        public static final Codec<Config> CODEC = RecordCodecBuilder.create(i -> i.group(
            Codec.STRING.fieldOf("stone").forGetter(Config::stone),
            Codec.STRING.fieldOf("block").forGetter(Config::block),
            Codec.INT.fieldOf("y_base").forGetter(Config::y_base),
            Codec.INT.fieldOf("y_rand").forGetter(Config::y_rand),
            Codec.INT.fieldOf("patchy").forGetter(Config::patchy),
            Codec.INT.fieldOf("width_bound").forGetter(Config::width_bound),
            Codec.INT.fieldOf("length_base").forGetter(Config::length_base),
            Codec.INT.fieldOf("length_rand").forGetter(Config::length_rand)
        ).apply(i, Config::new));
    }}

    private static final DeferredRegister<Feature<?>> FEATURES = DeferredRegister.create(Registries.FEATURE, "{mod_id}");
    public static final DeferredHolder<Feature<?>, CrystalVeinFeature> TYPE =
        FEATURES.register("crystal_vein", () -> new CrystalVeinFeature(Config.CODEC));

    public static void register(IEventBus bus) {{
        FEATURES.register(bus);
    }}

    public CrystalVeinFeature(Codec<Config> codec) {{
        super(codec);
    }}

    @Override
    public boolean place(FeaturePlaceContext<Config> context) {{
        long slowStart = System.nanoTime();
        boolean result = placeTimed(context);
        long slowMs = (System.nanoTime() - slowStart) / 1000000L;
        if (slowMs > 250) {{
            org.slf4j.LoggerFactory.getLogger("orespawn").warn("Slow worldgen feature {{}} took {{}} ms at {{}}", getClass().getSimpleName(), slowMs, context.origin());
        }}
        return result;
    }}

    private boolean placeTimed(FeaturePlaceContext<Config> context) {{
        WorldGenLevel level = context.level();
        Config c = context.config();
        Random random = new Random(context.random().nextLong());
        BlockState stone = BuiltInRegistries.BLOCK.get(ResourceLocation.parse(c.stone())).defaultBlockState();
        BlockState block = BuiltInRegistries.BLOCK.get(ResourceLocation.parse(c.block())).defaultBlockState();
        int x0 = (context.origin().getX() & ~15) + 3 + random.nextInt(10);
        int z0 = (context.origin().getZ() & ~15) + 3 + random.nextInt(10);
        int y0 = c.y_base() + random.nextInt(c.y_rand());
        int bundles = 1 + random.nextInt(c.patchy());
        for (int i = 0; i < bundles; i++) {{
            float dx = random.nextFloat() - random.nextFloat();
            float dz = random.nextFloat() - random.nextFloat();
            float dy = 0.5F + random.nextFloat() / 2.0F;
            int width = c.width_bound() > 1 ? random.nextInt(c.width_bound()) : 0;
            int length = c.length_base() + width * 3 + random.nextInt(c.length_rand());
            float rx = x0, ry = y0, rz = z0;
            for (int iy = 0; iy <= length; iy++) {{
                for (int ix = 0; ix <= width; ix++) for (int iz = 0; iz <= width; iz++) {{
                    BlockPos pos = new BlockPos((int) (rx + ix), (int) ry, (int) (rz + iz));
                    if (level.ensureCanWrite(pos) && level.getBlockState(pos).is(stone.getBlock())) level.setBlock(pos, block, 2);
                }}
                ry += dy; rx += dx; rz += dz;
            }}
        }}
        return true;
    }}
}}
"#)
}

fn maze_java(package: &str, mod_id: &str) -> String {
    format!(r#"package {package}.worldgen;

import com.mojang.serialization.Codec;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import java.util.ArrayList;
import java.util.List;
import java.util.Random;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.levelgen.feature.Feature;
import net.minecraft.world.level.levelgen.feature.FeaturePlaceContext;
import net.minecraft.world.level.levelgen.feature.configurations.FeatureConfiguration;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

/** The Crystal dimension's per-chunk maze: a three-high bedrock maze (4x4 cells of 4 blocks) sealed by bedrock floor and ceiling. */
public class CrystalMazeFeature extends Feature<CrystalMazeFeature.Config> {{
    public record Config(String stone, int y) implements FeatureConfiguration {{
        public static final Codec<Config> CODEC = RecordCodecBuilder.create(i -> i.group(
            Codec.STRING.fieldOf("stone").forGetter(Config::stone),
            Codec.INT.fieldOf("y").forGetter(Config::y)
        ).apply(i, Config::new));
    }}

    private static final DeferredRegister<Feature<?>> FEATURES = DeferredRegister.create(Registries.FEATURE, "{mod_id}");
    public static final DeferredHolder<Feature<?>, CrystalMazeFeature> TYPE =
        FEATURES.register("crystal_maze", () -> new CrystalMazeFeature(Config.CODEC));

    public static void register(IEventBus bus) {{
        FEATURES.register(bus);
    }}

    public CrystalMazeFeature(Codec<Config> codec) {{
        super(codec);
    }}

    private record Point(int x, int y) {{}}

    private static final int SIZE = 4;
    private static final int CELL = 4;

    @Override
    public boolean place(FeaturePlaceContext<Config> context) {{
        long slowStart = System.nanoTime();
        boolean result = placeTimed(context);
        long slowMs = (System.nanoTime() - slowStart) / 1000000L;
        if (slowMs > 250) {{
            org.slf4j.LoggerFactory.getLogger("orespawn").warn("Slow worldgen feature {{}} took {{}} ms at {{}}", getClass().getSimpleName(), slowMs, context.origin());
        }}
        return result;
    }}

    private boolean placeTimed(FeaturePlaceContext<Config> context) {{
        WorldGenLevel level = context.level();
        Random random = new Random(context.random().nextLong());
        int x0 = context.origin().getX() & ~15;
        int z0 = context.origin().getZ() & ~15;
        int y = context.config().y();
        BlockState air = Blocks.AIR.defaultBlockState();
        BlockState bedrock = Blocks.BEDROCK.defaultBlockState();
        BlockState stone = BuiltInRegistries.BLOCK.get(ResourceLocation.parse(context.config().stone())).defaultBlockState();

        for (int i = 0; i < 16; i++) for (int j = 0; j < 16; j++) for (int k = 0; k < 3; k++) {{
            set(level, x0 + j, y + k, z0 + i, air);
        }}

        int[][] cells = new int[SIZE][SIZE];
        for (int[] row : cells) java.util.Arrays.fill(row, 15);
        for (int i = 0; i < SIZE; i++) {{
            cells[0][i] |= 128;
            cells[SIZE - 1][i] |= 32;
            cells[i][0] |= 16;
            cells[i][SIZE - 1] |= 64;
        }}
        List<Point> out = new ArrayList<>();
        List<Point> in = new ArrayList<>();
        List<Point> front = new ArrayList<>();
        for (int i = 0; i < SIZE; i++) for (int j = 0; j < SIZE; j++) out.add(new Point(i, j));
        Point current = take(out, random);
        in.add(current);
        moveNeighbours(current, cells, out, front);
        while (!front.isEmpty()) {{
            current = take(front, random);
            in.add(current);
            moveNeighbours(current, cells, out, front);
            removeWall(current, findInNeighbour(current, cells, in, random), cells);
        }}
        for (int cx = 0; cx < SIZE; cx++) for (int cz = 0; cz < SIZE; cz++) {{
            int v = cells[cx][cz];
            if ((v & 1) != 0) side(level, cx * CELL, cz * CELL, (cx + 1) * CELL, cz * CELL, x0, y, z0, bedrock);
            if ((v & 2) != 0) side(level, (cx + 1) * CELL - 1, cz * CELL, (cx + 1) * CELL - 1, (cz + 1) * CELL, x0, y, z0, bedrock);
            if ((v & 4) != 0) side(level, cx * CELL, (cz + 1) * CELL - 1, (cx + 1) * CELL, (cz + 1) * CELL - 1, x0, y, z0, bedrock);
            if ((v & 8) != 0) side(level, cx * CELL, cz * CELL, cx * CELL, (cz + 1) * CELL, x0, y, z0, bedrock);
        }}
        // Open the outer ring so neighbouring mazes connect.
        for (int i = 0; i < 16; i++) for (int k = 0; k < 3; k++) {{
            set(level, x0, y + k, z0 + i, air);
            set(level, x0 + i, y + k, z0, air);
            set(level, x0 + 15, y + k, z0 + i, air);
            set(level, x0 + i, y + k, z0 + 15, air);
        }}
        for (int i = 0; i < 16; i++) for (int j = 0; j < 16; j++) {{
            set(level, x0 + j, y - 1, z0 + i, bedrock);
            set(level, x0 + j, y + 3, z0 + i, bedrock);
        }}
        for (int k = 0; k < 4; k++) set(level, x0 + random.nextInt(16), y + 3, z0 + random.nextInt(16), stone);
        set(level, x0 + random.nextInt(16), y - 1, z0 + random.nextInt(16), stone);
        return true;
    }}

    private static void set(WorldGenLevel level, int x, int y, int z, BlockState state) {{
        level.setBlock(new BlockPos(x, y, z), state, 2);
    }}

    private static Point take(List<Point> list, Random random) {{
        return list.remove(random.nextInt(list.size()));
    }}

    private static void side(WorldGenLevel level, int fx, int fz, int tx, int tz, int x, int y, int z, BlockState block) {{
        int ax = Math.min(fx, tx), bx = Math.max(fx, tx), az = Math.min(fz, tz), bz = Math.max(fz, tz);
        if (ax == bx) {{
            for (int j = az; j <= bz; j++) if (j < CELL * SIZE) for (int k = 0; k < 3; k++) set(level, ax + x, y + k, j + z, block);
        }} else {{
            for (int i = ax; i <= bx; i++) if (i < CELL * SIZE) for (int k = 0; k < 3; k++) set(level, i + x, y + k, az + z, block);
        }}
    }}

    private static void movePoint(Point p, List<Point> from, List<Point> to) {{
        if (from.remove(p)) to.add(p);
    }}

    private static void moveNeighbours(Point p, int[][] cells, List<Point> out, List<Point> front) {{
        if ((cells[p.x()][p.y()] & 16) == 0) movePoint(new Point(p.x(), p.y() - 1), out, front);
        if ((cells[p.x()][p.y()] & 32) == 0) movePoint(new Point(p.x() + 1, p.y()), out, front);
        if ((cells[p.x()][p.y()] & 64) == 0) movePoint(new Point(p.x(), p.y() + 1), out, front);
        if ((cells[p.x()][p.y()] & 128) == 0) movePoint(new Point(p.x() - 1, p.y()), out, front);
    }}

    private static int findInNeighbour(Point p, int[][] cells, List<Point> in, Random random) {{
        int d = random.nextInt(4);
        for (int k = 0; k < 4; k++) {{
            switch (d) {{
                case 0 -> {{ if ((cells[p.x()][p.y()] & 16) == 0 && in.contains(new Point(p.x(), p.y() - 1))) return 1; }}
                case 1 -> {{ if ((cells[p.x()][p.y()] & 32) == 0 && in.contains(new Point(p.x() + 1, p.y()))) return 2; }}
                case 2 -> {{ if ((cells[p.x()][p.y()] & 64) == 0 && in.contains(new Point(p.x(), p.y() + 1))) return 4; }}
                default -> {{ if ((cells[p.x()][p.y()] & 128) == 0 && in.contains(new Point(p.x() - 1, p.y()))) return 8; }}
            }}
            d = (d + 1) % 4;
        }}
        return 0;
    }}

    private static void removeWall(Point p, int d, int[][] cells) {{
        cells[p.x()][p.y()] ^= d;
        switch (d) {{
            case 1 -> cells[p.x()][p.y() - 1] ^= 4;
            case 2 -> cells[p.x() + 1][p.y()] ^= 8;
            case 4 -> cells[p.x()][p.y() + 1] ^= 1;
            case 8 -> cells[p.x() - 1][p.y()] ^= 2;
            default -> {{ }}
        }}
    }}
}}
"#)
}

pub fn write(output_root: &Path, package: &str, mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<(usize, usize)> {
    let (Some(main_path), Some(world_path)) = (java_files.get("OreSpawnMain"), java_files.get("OreSpawnWorld")) else { return Ok((0, 0)) };
    let (Ok(main), Ok(world)) = (fs::read_to_string(main_path), fs::read_to_string(world_path)) else { return Ok((0, 0)) };

    let stats_re = crate::parsing::regex_cache::cached_regex(r#"(\w+)_stats = this\.get_orestats\(\w+,\s*\w+,\s*"[^"]+",\s*(-?\d+),\s*(-?\d+),\s*(-?\d+),\s*(-?\d+)\)"#)?;
    let mut stats: BTreeMap<String, (i64, i64, i64, i64)> = BTreeMap::new();
    for c in stats_re.captures_iter(&main) {
        if let (Ok(a), Ok(b), Ok(d), Ok(e)) = (c[2].parse(), c[3].parse(), c[4].parse(), c[5].parse()) { stats.insert(c[1].to_owned(), (a, b, d, e)); }
    }
    let reg_re = crate::parsing::regex_cache::cached_regex(r#"GameRegistry\.registerBlock\((\w+),\s*"([^"]+)""#)?;
    let blocks: BTreeMap<String, String> = reg_re.captures_iter(&main).map(|c| (c[1].to_owned(), registry_id(mod_id, &c[2]))).collect();
    let block_of = |field: &str| -> Option<String> {
        let field = field.trim_start_matches("OreSpawnMain.").trim_start_matches("Blocks.");
        vanilla_block(field).map(str::to_owned).or_else(|| blocks.get(field).cloned())
    };

    let slice = |start: &str, end: &str| -> String {
        let Some(a) = world.find(start) else { return String::new() };
        let b = world[a + start.len()..].find(end).map_or(world.len(), |i| a + start.len() + i);
        world[a..b].to_owned()
    };
    let surface = world.find("public void generateRuby(").or_else(|| world.find("public void generateOres("))
        .map(|i| world[i..].to_owned()).unwrap_or_default();
    let nether = slice("private void generateNether(", "\n   public ");

    let mut surface_rules: Vec<Rule> = Vec::new();
    // `patchy = X.rate + random.nextInt(n)` veins.
    let loop_a = crate::parsing::regex_cache::cached_regex(r"(?s)if \(OreSpawnMain\.(\w+)_stats\.rate > 0\) \{\s*(?:int )?patchy = OreSpawnMain\.\w+_stats\.rate \+ random\.nextInt\((\d+)\);(.*?)new WorldGenMinable\(([\w.]+),")?;
    // `for (i < X.rate)` veins.
    let loop_b = crate::parsing::regex_cache::cached_regex(r"(?s)if \(OreSpawnMain\.(\w+)_stats\.rate > 0\) \{\s*for\(int i = 0; i < OreSpawnMain\.\w+_stats\.rate; \+\+i\) \{(.*?)new WorldGenMinable\(([\w.]+),")?;
    let mut seen = std::collections::BTreeSet::new();
    for c in loop_a.captures_iter(&surface) {
        let name = c[1].to_owned();
        if name == "SpawnOres" || name == "Ruby" || !seen.insert(name.clone()) { continue; }
        let (Some(&(rate, size, lo, hi)), Some(block)) = (stats.get(&name), block_of(&c[4])) else { continue };
        let extra: f64 = c[2].parse::<f64>().unwrap_or(1.0) - 1.0;
        let (min_count, max_count) = counts(rate as f64, extra.max(0.0), lo, hi);
        surface_rules.push(Rule { name, block, size, min_count, max_count, ymin: lo, ymax: hi, nether: false });
    }
    for c in loop_b.captures_iter(&surface) {
        let name = c[1].to_owned();
        if !seen.insert(name.clone()) { continue; }
        let (Some(&(rate, size, lo, hi)), Some(block)) = (stats.get(&name), block_of(&c[3])) else { continue };
        let (min_count, max_count) = counts(rate as f64, 0.0, lo, hi);
        surface_rules.push(Rule { name, block, size, min_count, max_count, ymin: lo, ymax: hi, nether: false });
    }
    // Ruby ore: originally dropped beneath lava; approximated as single ore blocks in the lower stone.
    if let (Some(&(rate, _, lo, hi)), Some(block)) = (stats.get("Ruby"), blocks.get("MyOreRubyBlock")) {
        let (min_count, max_count) = counts(rate as f64, 4.0, lo, hi);
        surface_rules.push(Rule { name: "Ruby".into(), block: block.clone(), size: 1, min_count, max_count, ymin: lo, ymax: hi, nether: false });
    }
    // Ant trolls: 4 + nextInt(4) veins of 4 at y 5..50.
    for field in ["RedAntTroll", "TermiteTroll"] {
        if let Some(block) = blocks.get(field) {
            let (min_count, max_count) = counts(4.0, 3.0, 5, 50);
            surface_rules.push(Rule { name: field.to_owned(), block: block.clone(), size: 4, min_count, max_count, ymin: 5, ymax: 50, nether: false });
        }
    }
    // Mob spawn blocks: `SpawnOres`, one random block per vein, ~1/104 per attempt each.
    if let Some(&(rate, size, lo, hi)) = stats.get("SpawnOres") {
        if let Some(start) = surface.find("SpawnOres_stats.rate > 0") {
            let case_re = crate::parsing::regex_cache::cached_regex(r"case \d+:\s*b = OreSpawnMain\.(\w+);")?;
            let region = &surface[start..];
            let mut spawn_blocks = std::collections::BTreeSet::new();
            for c in case_re.captures_iter(region) {
                if let Some(id) = blocks.get(&c[1]) { spawn_blocks.insert(id.clone()); }
            }
            let (min_count, max_count) = counts((rate as f64 + 11.0) / 104.0, 0.0, lo, hi);
            for id in spawn_blocks {
                surface_rules.push(Rule { name: format!("spawn_{}", id.rsplit(':').next().unwrap_or("x")), block: id, size, min_count, max_count, ymin: lo, ymax: hi, nether: false });
            }
        }
    }
    let mut nether_rules: Vec<Rule> = Vec::new();
    for (name, field, size, count_lo, count_hi) in [("lavafoam", "MyLavafoamBlock", 6, 15.0, 24.0), ("ruby", "MyOreRubyBlock", 2, 5.0, 9.0)] {
        if nether.contains(field) {
            if let Some(block) = blocks.get(field) {
                nether_rules.push(Rule { name: format!("nether_{name}"), block: block.clone(), size, min_count: count_lo, max_count: count_hi, ymin: 10, ymax: 117, nether: true });
            }
        }
    }

    // Crystal dimension ores (ChunkProviderOreSpawn5.generateCrystalOres): veins replace crystal stone only.
    let mut crystal_rules: Vec<Rule> = Vec::new();
    let crystal_stone = blocks.get("CrystalStone").cloned();
    if let (Some(path), Some(_)) = (java_files.get("ChunkProviderOreSpawn5"), crystal_stone.as_ref()) {
        if let Ok(text) = fs::read_to_string(path) {
            if let Some(start) = text.find("public void generateCrystalOres(") {
                let body = &text[start..];
                let vein = crate::parsing::regex_cache::cached_regex(r"(?s)patchy = (\d+) \+ random\.nextInt\((\d+)\);(.*?)this\.generateOre\([^;]*?chunk, ([\w.]+), (\d+), OreSpawnMain\.CrystalStone\)")?;
                let cond = crate::parsing::regex_cache::cached_regex(r"randPosY ([<>]) (\d+)")?;
                let case_re = crate::parsing::regex_cache::cached_regex(r"case \d+:\s*b = OreSpawnMain\.(\w+);")?;
                for c in vein.captures_iter(body) {
                    let (Ok(base), Ok(spread), Ok(size)) = (c[1].parse::<i64>(), c[2].parse::<i64>(), c[5].parse::<i64>()) else { continue };
                    let (mut ymin, mut ymax) = (0, 127);
                    if let Some(k) = cond.captures(&c[3]) {
                        let n: i64 = k[2].parse().unwrap_or(0);
                        if &k[1] == "<" { ymax = n - 1 } else { ymin = n + 1 }
                    }
                    let chosen = c[4].trim_start_matches("OreSpawnMain.").to_owned();
                    let names: Vec<String> = if chosen == "b" {
                        case_re.captures_iter(&c[3]).map(|k| k[1].to_owned()).collect::<std::collections::BTreeSet<_>>().into_iter().collect()
                    } else { vec![chosen] };
                    let share = names.len().max(1) as f64;
                    // One chunk in 20 adds 30 more attempts to the first (spawn block) group.
                    let bonus = if c[4].trim() == "b" { 1.5 } else { 0.0 };
                    for field in names {
                        let Some(block) = blocks.get(&field) else { continue };
                        let (lo, hi) = counts(base as f64 + bonus, (spread - 1) as f64, ymin, ymax);
                        crystal_rules.push(Rule { name: format!("crystal_{}", field.to_ascii_lowercase()), block: block.clone(), size, min_count: lo / share, max_count: hi / share, ymin, ymax, nether: false });
                    }
                }
            }
        }
    }
    let data = output_root.join("src/main/resources/data").join(mod_id);
    let (feature_dir, placed_dir, modifier_dir) = (data.join("worldgen/configured_feature"), data.join("worldgen/placed_feature"), data.join("neoforge/biome_modifier"));
    for dir in [&feature_dir, &placed_dir, &modifier_dir] { fs::create_dir_all(dir)?; }
    let mut written = 0usize;

    // (scope, rules, multiplier, biomes)
    let dim_biomes: Vec<String> = ["utopia", "extreme", "village_mania", "chaos"].iter()
        .filter(|slug| data.join(format!("worldgen/biome/dim_{slug}.json")).exists())
        .map(|slug| format!("{mod_id}:dim_{slug}")).collect();
    let scopes: Vec<(&str, &[Rule], f64, Value)> = vec![
        ("overworld", &surface_rules, 1.0, json!("#minecraft:is_overworld")),
        ("nether", &nether_rules, 1.0, json!("#minecraft:is_nether")),
        ("dimensions", &surface_rules, 1.0, json!(dim_biomes)),
        ("crystal", &crystal_rules, 1.0, json!(if data.join("worldgen/biome/dim_crystal.json").exists() { vec![format!("{mod_id}:dim_crystal")] } else { vec![] })),
    ];
    for (scope, rules, multiplier, biomes) in scopes {
        if rules.is_empty() || biomes == json!([]) { continue; }
        let mut features = Vec::new();
        for rule in rules {
            let id = format!("legacy_ore_{scope}_{}", rule.name.to_ascii_lowercase());
            let target = if rule.name.starts_with("crystal_") { json!({"predicate_type": "minecraft:block_match", "block": crystal_stone.clone().unwrap_or_default()}) }
                else if rule.nether { json!({"predicate_type": "minecraft:tag_match", "tag": "minecraft:base_stone_nether"}) }
                else { json!({"predicate_type": "minecraft:tag_match", "tag": "minecraft:stone_ore_replaceables"}) };
            fs::write(feature_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                "type": "minecraft:ore",
                "config": {"size": rule.size.max(1), "discard_chance_on_air_exposure": 0.0,
                    "targets": [{"target": target, "state": {"Name": rule.block}}]}
            }))?)?;
            fs::write(placed_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                "feature": format!("{mod_id}:{id}"), "placement": placement(rule, multiplier)
            }))?)?;
            features.push(format!("{mod_id}:{id}"));
            written += 1;
        }
        fs::write(modifier_dir.join(format!("legacy_ores_{scope}.json")), serde_json::to_string_pretty(&json!({
            "type": "neoforge:add_features", "biomes": biomes, "features": features, "step": "underground_ores"
        }))?)?;
    }
    if data.join("worldgen/biome/dim_crystal.json").exists() {
        if let Some(stone) = &crystal_stone {
            // Tourmaline / tiger's eye: rare chunks with a bundle of diagonal crystal columns (approximated as one vein).
            let mut vein_features = Vec::new();
            let worldgen_dir = output_root.join("src/main/java").join(package.replace('.', "/")).join("worldgen");
            let hook = worldgen_dir.join("CodeStructureFeature.java");
            let hook_text = fs::read_to_string(&hook).ok();
            for (name, field, patchy, width_bound, length_base, length_rand, chance, y_base, y_rand) in [
                ("pink_tourmaline", "CrystalCrystal", 10, 2, 1, 15, 30, 30, 5), ("tigers_eye", "TigersEye", 5, 1, 0, 6, 30, 5, 5)] {
                let Some(block) = blocks.get(field) else { continue };
                let id = format!("legacy_crystal_{name}");
                if hook_text.is_none() { break }
                if !fs::read_to_string(&hook)?.contains("CrystalVeinFeature.register") {
                    fs::write(&hook, fs::read_to_string(&hook)?.replacen("FEATURES.register(bus);", "FEATURES.register(bus);\n        CrystalVeinFeature.register(bus);", 1))?;
                }
                fs::write(worldgen_dir.join("CrystalVeinFeature.java"), vein_java(package, mod_id))?;
                fs::write(feature_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                    "type": format!("{mod_id}:crystal_vein"),
                    "config": {"stone": stone, "block": block, "y_base": y_base, "y_rand": y_rand, "patchy": patchy,
                        "width_bound": width_bound, "length_base": length_base, "length_rand": length_rand}
                }))?)?;
                fs::write(placed_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                    "feature": format!("{mod_id}:{id}"), "placement": [{"type": "minecraft:rarity_filter", "chance": chance}, {"type": "minecraft:biome"}]
                }))?)?;
                vein_features.push(format!("{mod_id}:{id}"));
                written += 1;
            }
            if !vein_features.is_empty() {
                fs::write(modifier_dir.join("legacy_crystal_veins.json"), serde_json::to_string_pretty(&json!({
                    "type": "neoforge:add_features", "biomes": [format!("{mod_id}:dim_crystal")], "features": vein_features, "step": "underground_ores"
                }))?)?;
            }
        }
        // The per-chunk maze layer (CrystalMaze at the y given in ChunkProviderOreSpawn5).
        // LegacyCrystalDungeon (crystal_dungeon.rs) already builds the maze with its chests and spawners; a second feature-built
        // maze on top of it only doubled the work per chunk, so the feature form is off unless that class was not emitted.
        let dungeon_emitted = output_root.join("src/main/java").join(package.replace('.', "/")).join("registry/LegacyCrystalDungeon.java").exists();
        if let (Some(_), Some(stone), false) = (java_files.get("CrystalMaze"), crystal_stone.as_ref(), dungeon_emitted) {
            let y = java_files.get("ChunkProviderOreSpawn5").and_then(|p| fs::read_to_string(p).ok())
                .and_then(|t| crate::parsing::regex_cache::cached_regex(r"buildCrystalMaze\([^,]+,[^,]+,\s*(\d+),").ok().and_then(|re| re.captures(&t).and_then(|c| c[1].parse::<i64>().ok())))
                .unwrap_or(25);
            let worldgen_dir = output_root.join("src/main/java").join(package.replace('.', "/")).join("worldgen");
            let hook = worldgen_dir.join("CodeStructureFeature.java");
            if let Ok(text) = fs::read_to_string(&hook) {
                fs::write(worldgen_dir.join("CrystalMazeFeature.java"), maze_java(package, mod_id))?;
                if !text.contains("CrystalMazeFeature.register") {
                    fs::write(&hook, text.replacen("FEATURES.register(bus);", "FEATURES.register(bus);\n        CrystalMazeFeature.register(bus);", 1))?;
                }
                fs::write(feature_dir.join("legacy_crystal_maze.json"), serde_json::to_string_pretty(&json!({
                    "type": format!("{mod_id}:crystal_maze"), "config": {"stone": stone, "y": y}}))?)?;
                fs::write(placed_dir.join("legacy_crystal_maze.json"), serde_json::to_string_pretty(&json!({
                    "feature": format!("{mod_id}:legacy_crystal_maze"), "placement": [{"type": "minecraft:biome"}]}))?)?;
                fs::write(modifier_dir.join("legacy_crystal_maze.json"), serde_json::to_string_pretty(&json!({
                    "type": "neoforge:add_features", "biomes": [format!("{mod_id}:dim_crystal")],
                    "features": [format!("{mod_id}:legacy_crystal_maze")], "step": "underground_structures"}))?)?;
                written += 1;
            }
        }
        // Rice (1 chunk in 10) and quinoa (1 in 20): five plants on crystal grass.
        if let Some(grass) = blocks.get("CrystalGrass") {
            let mut crop_features = Vec::new();
            for (name, field, chance) in [("rice", "MyRicePlant", 10), ("quinoa", "MyQuinoaPlant1", 20)] {
                let Some(block) = blocks.get(field) else { continue };
                let id = format!("legacy_crystal_{name}");
                fs::write(feature_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                    "type": "minecraft:random_patch",
                    "config": {"tries": 5, "xz_spread": 7, "y_spread": 3, "feature": {
                        "feature": {"type": "minecraft:simple_block", "config": {"to_place": {"type": "minecraft:simple_state_provider", "state": {"Name": block}}}},
                        "placement": [{"type": "minecraft:block_predicate_filter", "predicate": {"type": "minecraft:all_of", "predicates": [
                            {"type": "minecraft:matching_blocks", "blocks": "minecraft:air"},
                            {"type": "minecraft:matching_blocks", "offset": [0, -1, 0], "blocks": grass}]}}]}}
                }))?)?;
                fs::write(placed_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                    "feature": format!("{mod_id}:{id}"), "placement": [
                        {"type": "minecraft:rarity_filter", "chance": chance}, {"type": "minecraft:in_square"},
                        {"type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE_WG"}, {"type": "minecraft:biome"}]
                }))?)?;
                crop_features.push(format!("{mod_id}:{id}"));
                written += 1;
            }
            if !crop_features.is_empty() {
                fs::write(modifier_dir.join("legacy_crystal_crops.json"), serde_json::to_string_pretty(&json!({
                    "type": "neoforge:add_features", "biomes": [format!("{mod_id}:dim_crystal")], "features": crop_features, "step": "vegetal_decoration"
                }))?)?;
            }
        }
    }
    // Extreme runs the generator three times per chunk.
    if let Some(extreme) = data.join("worldgen/biome/dim_extreme.json").exists().then(|| format!("{mod_id}:dim_extreme")) {
        let mut features = Vec::new();
        for rule in &surface_rules {
            let base = format!("legacy_ore_dimensions_{}", rule.name.to_ascii_lowercase());
            let id = format!("{base}_extra");
            fs::write(placed_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                "feature": format!("{mod_id}:{base}"), "placement": placement(rule, 2.0)
            }))?)?;
            features.push(format!("{mod_id}:{id}"));
        }
        if !features.is_empty() {
            fs::write(modifier_dir.join("legacy_ores_extreme_extra.json"), serde_json::to_string_pretty(&json!({
                "type": "neoforge:add_features", "biomes": [extreme], "features": features, "step": "underground_ores"
            }))?)?;
        }
    }
    Ok((written, 0))
}

/// Registry paths of the blocks OreSpawn places in the overworld (`generateSurface`), used to decide which ores get a
/// deepslate counterpart and a modernized stone-hosted texture. Ores that only appear in the Nether stay as they are.
pub fn overworld_ore_block_ids(java_files: &BTreeMap<String, PathBuf>, mod_id: &str) -> Option<std::collections::BTreeSet<String>> {
    let (main_path, world_path) = (java_files.get("OreSpawnMain")?, java_files.get("OreSpawnWorld")?);
    let (main, world) = (fs::read_to_string(main_path).ok()?, fs::read_to_string(world_path).ok()?);
    let reg_re = crate::parsing::regex_cache::cached_regex(r#"GameRegistry\.registerBlock\((\w+),\s*"([^"]+)""#).ok()?;
    let blocks: BTreeMap<String, String> = reg_re.captures_iter(&main).map(|c| (c[1].to_owned(), registry_id(mod_id, &c[2]))).collect();
    let mut surface = world.find("public void generateRuby(").or_else(|| world.find("public void generateOres("))
        .map(|i| world[i..].to_owned())?;
    if let Some(a) = surface.find("private void generateNether(") {
        let end = surface[a..].find("\n   public ").map_or(surface.len(), |i| a + i);
        surface.replace_range(a..end, "");
    }
    let mut ids = std::collections::BTreeSet::new();
    let mut add = |field: &str| {
        if let Some(id) = blocks.get(field.trim_start_matches("OreSpawnMain.")) { ids.insert(id.rsplit(':').next().unwrap_or(id).to_owned()); }
    };
    for c in crate::parsing::regex_cache::cached_regex(r"new WorldGenMinable\(([\w.]+),").ok()?.captures_iter(&surface) { add(&c[1]); }
    for c in crate::parsing::regex_cache::cached_regex(r"case \d+:\s*b = OreSpawnMain\.(\w+);").ok()?.captures_iter(&surface) { add(&c[1]); }
    for field in ["RedAntTroll", "TermiteTroll", "MyOreRubyBlock"] { add(field); }
    Some(ids)
}
