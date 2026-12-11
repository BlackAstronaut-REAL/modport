//! Chest loot. 1.7.10 mods fill chests from `WeightedRandomChestContent[]` lists: either added to a vanilla
//! category through `ChestGenHooks.getInfo(..).addItem(..)`, or rolled into a chest a builder just placed with
//! `WeightedRandomChestContent.func_76293_a(random, list, chest, count)`. Both are read from the bytecode.
//! Builder lists become `loot_table` JSON assigned to the baked structure's chests, hook lists become a
//! `LootTableLoadEvent` handler that appends a pool to the vanilla table.

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs,
    path::Path,
};

use anyhow::{Context, Result};
use serde_json::json;

use crate::{
    bytecode::{decode_instructions, Instruction},
    compiled_registry::CompiledRegistryIndex,
};

const WRCC_ARRAY: &str = "[Lnet/minecraft/util/WeightedRandomChestContent;";

fn simple(name: &str) -> &str { name.rsplit(['/', '.']).next().unwrap_or(name) }

#[derive(Debug, Clone, PartialEq)]
pub struct LootEntry {
    pub item: String,
    pub min: i32,
    pub max: i32,
    pub weight: i32,
}

#[derive(Debug, Clone)]
pub struct LootTable {
    pub entries: Vec<LootEntry>,
    pub rolls: (i32, i32),
}

#[derive(Default)]
pub struct LootIndex {
    lists: BTreeMap<String, Vec<LootEntry>>,
    sites: BTreeMap<(String, String), Vec<(String, (i32, i32))>>,
    calls: BTreeMap<(String, String), BTreeSet<(String, String)>>,
    /// Vanilla `ChestGenHooks` category -> added entries.
    pub hooks: BTreeMap<String, Vec<LootEntry>>,
}

/// 1.7.10 `Items` fields (SRG) used by OreSpawn's loot lists, as 1.21 item ids.
fn vanilla_item(field: &str, damage: i32) -> Option<&'static str> {
    Some(match field.trim_start_matches("field_") {
        "151007_F" => "string", "151008_G" => "feather", "151010_B" => "golden_sword", "151015_O" => "wheat",
        "151016_H" => "gunpowder", "151025_P" => "bread", "151033_d" => "flint_and_steel", "151034_e" => "apple",
        "151035_b" => "iron_pickaxe", "151036_c" => "iron_axe", "151040_l" => "iron_sword", "151042_j" => "iron_ingot",
        "151043_k" => "gold_ingot", "151044_h" => "coal", "151045_i" => "diamond", "151046_w" => "diamond_pickaxe",
        "151048_u" => "diamond_sword", "151054_z" => "bowl", "151055_y" => "stick", "151059_bz" => "fire_charge",
        "151061_bv" => "ender_eye", "151062_by" => "experience_bottle", "151065_br" => "blaze_powder",
        "151069_bo" => "glass_bottle", "151072_bj" => "blaze_rod", "151074_bl" => "gold_nugget",
        "151075_bm" => "nether_wart", "151076_bf" => "chicken", "151077_bg" => "cooked_chicken",
        "151078_bh" => "rotten_flesh", "151079_bi" => "ender_pearl", "151082_bd" => "beef",
        "151100_aR" => match damage { 3 => "cocoa_beans", 4 => "lapis_lazuli", 15 => "bone_meal", _ => return None },
        "151101_aQ" => "cooked_cod", "151102_aT" => "sugar", "151103_aS" => "bone", "151104_aV" => "red_bed",
        "151107_aW" => "repeater", "151111_aL" => "compass", "151114_aO" => "glowstone_dust", "151115_aP" => "cod",
        "151117_aB" => "milk_bucket", "151121_aF" => "paper", "151123_aH" => "slime_ball", "151128_bU" => "quartz",
        "151131_as" => "water_bucket", "151132_bS" => "comparator", "151133_ar" => "bucket", "151135_aq" => "oak_door",
        "151137_ax" => "redstone", "151139_aw" => "iron_door", "151140_bW" => "hopper_minecart", "151143_au" => "minecart",
        "151147_al" => "porkchop", "151148_bJ" => "map", "151149_ai" => "golden_leggings", "151151_aj" => "golden_boots",
        "151153_ao" => "golden_apple", "151156_bN" => "nether_star", "151157_am" => "cooked_porkchop",
        "151161_ac" => "diamond_helmet", "151162_bE" => "flower_pot", "151163_ad" => "diamond_chestplate",
        "151166_bC" => "emerald", "151169_ag" => "golden_helmet", "151171_ah" => "golden_chestplate",
        "151172_bF" => "carrot", "151173_ae" => "diamond_leggings", "151175_af" => "diamond_boots",
        _ => return None,
    })
}

fn category_table(category: &str) -> Option<&'static str> {
    Some(match category {
        "dungeonChest" => "minecraft:chests/simple_dungeon",
        "pyramidJungleChest" => "minecraft:chests/jungle_temple",
        "pyramidDesertyChest" | "pyramidDesertChest" => "minecraft:chests/desert_pyramid",
        "mineshaftCorridor" => "minecraft:chests/abandoned_mineshaft",
        "strongholdCorridor" => "minecraft:chests/stronghold_corridor",
        "strongholdCrossing" => "minecraft:chests/stronghold_crossing",
        "strongholdLibrary" => "minecraft:chests/stronghold_library",
        "villageBlacksmith" => "minecraft:chests/village/village_weaponsmith",
        "bonusChest" => "minecraft:chests/spawn_bonus_chest",
        _ => return None,
    })
}

fn int_of(i: &Instruction) -> Option<i32> {
    match i.opcode {
        0x02..=0x08 => Some(i.opcode as i32 - 3),
        0x10 => i.operands.first().map(|b| *b as i8 as i32),
        0x11 => Some(i16::from_be_bytes([i.operands[0], i.operands[1]]) as i32),
        _ => None,
    }
}

impl LootIndex {
    pub fn scan(index: &CompiledRegistryIndex, mod_id: &str) -> Self {
        let mut out = LootIndex::default();
        for class in index.parsed_classes.values() {
            let Some(cname) = class.this_name().map(simple) else { continue };
            for method in &class.methods {
                let Some(code) = &method.code else { continue };
                let Ok(ins) = decode_instructions(&code.code) else { continue };
                let mkey = (cname.to_owned(), method.name.clone());
                let refr = |i: &Instruction| class.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]]));

                let mut entries: Vec<(Option<String>, LootEntry)> = Vec::new();
                let mut last_item: Option<String> = None;
                let mut ints: Vec<i32> = Vec::new();
                let mut category: Option<String> = None;
                let mut list_field: Option<String> = None;
                let mut prev_string: Option<String> = None;
                for (n, i) in ins.iter().enumerate() {
                    if let Some(v) = int_of(i) { ints.push(v); continue; }
                    match i.opcode {
                        0x12 | 0x13 => {
                            let idx = if i.opcode == 0x12 { i.operands[0] as u16 } else { u16::from_be_bytes([i.operands[0], i.operands[1]]) };
                            prev_string = class.string_constant(idx).map(str::to_owned);
                        }
                        0xb2 | 0xb4 => {
                            let Some((owner, name, desc)) = refr(i) else { continue };
                            if desc.starts_with(WRCC_ARRAY) {
                                // Reading a list: remember it for the next `func_76293_a` site.
                                list_field = Some(format!("{}#{}", simple(&owner), name));
                            } else if owner.ends_with("init/Items") {
                                last_item = vanilla_item(&name, 0).map(str::to_owned).or_else(|| Some(format!("?{name}")));
                                ints.clear();
                            } else if owner.ends_with("init/Blocks") {
                                last_item = Some(crate::legacy_code_structures::block_id_for_key(index, mod_id, name.trim_start_matches("field_")));
                                ints.clear();
                            } else if desc == "Lnet/minecraft/item/Item;" || desc == "Lnet/minecraft/block/Block;" {
                                let suffix = format!("#{name}");
                                last_item = index.field_registry.iter()
                                    .find(|(k, _)| k.ends_with(&suffix) || k.as_str() == name)
                                    .map(|(_, v)| format!("{mod_id}:{v}"));
                                ints.clear();
                            }
                        }
                        0xb3 | 0xb5 => {
                            if let Some((owner, name, desc)) = refr(i) {
                                if desc.starts_with(WRCC_ARRAY) && !entries.is_empty() {
                                    let key = format!("{}#{}", simple(&owner), name);
                                    let list: Vec<LootEntry> = entries.drain(..).filter(|(c, _)| c.is_none()).map(|(_, e)| e).collect();
                                    out.lists.entry(key).or_default().extend(list);
                                }
                            }
                        }
                        0xb8 | 0xb6 | 0xb7 => {
                            let Some((owner, name, desc)) = refr(i) else { continue };
                            if owner.ends_with("ChestGenHooks") && name == "getInfo" {
                                category = prev_string.clone();
                            } else if owner.ends_with("WeightedRandomChestContent") && name == "<init>" {
                                let want = if desc.starts_with("(Lnet/minecraft/item/Item;IIII") { 4 } else if desc.starts_with("(Lnet/minecraft/item/ItemStack;III") { 3 } else { 0 };
                                if want > 0 && ints.len() >= want {
                                    let tail = &ints[ints.len() - want..];
                                    let (min, max, weight) = (tail[want - 3], tail[want - 2], tail[want - 1]);
                                    let item = if want == 4 && last_item.as_deref().is_some_and(|s| s.starts_with('?')) { None } else { last_item.clone() };
                                    if let Some(item) = item.filter(|s| !s.starts_with('?')) {
                                        entries.push((category.clone(), LootEntry { item, min, max: max.max(min), weight: weight.max(1) }));
                                    }
                                }
                                ints.clear();
                                last_item = None;
                            } else if owner.ends_with("ItemStack") && name == "<init>" {
                                ints.clear();
                            } else if name == "func_150898_a" {
                                ints.clear();
                            } else if owner.ends_with("WeightedRandomChestContent") && name == "func_76293_a" {
                                // Site: list from the last WRCC[] read (or a local array built in this method).
                                let key = list_field.take().unwrap_or_else(|| format!("{}.{}", mkey.0, mkey.1));
                                let window = &ins[n.saturating_sub(12)..n];
                                let consts: Vec<i32> = window.iter().filter_map(int_of).collect();
                                let rolls = if window.last().is_some_and(|w| w.opcode == 0x60) && consts.len() >= 2 {
                                    (consts[0], consts[0] + consts[consts.len() - 1] - 1)
                                } else if let Some(c) = window.last().and_then(int_of) { (c, c) } else { (2, 5) };
                                out.sites.entry(mkey.clone()).or_default().push((key, rolls));
                            }
                            if owner.contains("danger/orespawn") || owner.starts_with(&format!("{}", class.this_name().unwrap_or(""))) {
                                out.calls.entry(mkey.clone()).or_default().insert((simple(&owner).to_owned(), name.clone()));
                            }
                        }
                        _ => {}
                    }
                }
                // Entries still pending belong to a category hook or to a local array of this method.
                let mut local = Vec::new();
                for (cat, e) in entries {
                    match cat {
                        Some(c) => out.hooks.entry(c).or_default().push(e),
                        None => local.push(e),
                    }
                }
                if !local.is_empty() {
                    out.lists.entry(format!("{}.{}", mkey.0, mkey.1)).or_default().extend(local);
                }
            }
        }
        out
    }

    /// The loot table for chests placed by a builder: every list its call graph rolls into a chest.
    pub fn table_for(&self, class: &str, method: &str) -> Option<LootTable> {
        let mut seen = BTreeSet::new();
        let mut queue = VecDeque::from([(class.to_owned(), method.to_owned())]);
        let mut keys: Vec<String> = Vec::new();
        let mut rolls = None;
        while let Some(node) = queue.pop_front() {
            if !seen.insert(node.clone()) || seen.len() > 300 { continue; }
            for (key, r) in self.sites.get(&node).into_iter().flatten() {
                if !keys.contains(key) { keys.push(key.clone()); }
                rolls.get_or_insert(*r);
            }
            for next in self.calls.get(&node).into_iter().flatten() { queue.push_back(next.clone()); }
        }
        let mut entries: Vec<LootEntry> = Vec::new();
        for key in &keys {
            for e in self.lists.get(key).into_iter().flatten() {
                if !entries.iter().any(|x| x.item == e.item) { entries.push(e.clone()); }
            }
        }
        if entries.is_empty() { return None; }
        Some(LootTable { entries, rolls: rolls.unwrap_or((2, 5)) })
    }
}

pub fn table_json(table: &LootTable) -> serde_json::Value {
    let entries: Vec<_> = table.entries.iter().map(|e| json!({
        "type": "minecraft:item", "name": e.item, "weight": e.weight,
        "functions": [{ "function": "minecraft:set_count", "count": { "type": "minecraft:uniform", "min": e.min.max(1), "max": e.max.max(1) } }],
    })).collect();
    json!({ "type": "minecraft:chest", "pools": [{
        "rolls": { "type": "minecraft:uniform", "min": table.rolls.0, "max": table.rolls.1.max(table.rolls.0) },
        "entries": entries,
    }]})
}

/// Writes the vanilla-category hook handler (`LootTableLoadEvent`). Returns the files it touched.
pub fn write_hooks(output_root: &Path, package: &str, loot: &LootIndex) -> Result<Vec<String>> {
    let mut puts = String::new();
    for (category, entries) in &loot.hooks {
        let Some(table) = category_table(category) else { continue };
        for e in entries {
            puts.push_str(&format!("        add(\"{table}\", \"{}\", {}, {}, {});\n", e.item, e.min.max(1), e.max.max(1), e.weight));
        }
    }
    if puts.is_empty() { return Ok(Vec::new()); }
    let java = format!(r#"package {package}.registry;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.level.storage.loot.LootPool;
import net.minecraft.world.level.storage.loot.entries.LootItem;
import net.minecraft.world.level.storage.loot.functions.SetItemCountFunction;
import net.minecraft.world.level.storage.loot.providers.number.ConstantValue;
import net.minecraft.world.level.storage.loot.providers.number.UniformGenerator;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.LootTableLoadEvent;

/** Items the legacy mod added to vanilla chest categories through ChestGenHooks. */
public final class LegacyChestHooks {{
    private record Add(String item, int min, int max, int weight) {{}}

    private static final Map<String, List<Add>> ADDS = new HashMap<>();

    private static void add(String table, String item, int min, int max, int weight) {{
        ADDS.computeIfAbsent(table, k -> new ArrayList<>()).add(new Add(item, min, max, weight));
    }}

    static {{
{puts}    }}

    private LegacyChestHooks() {{}}

    public static void register() {{
        NeoForge.EVENT_BUS.addListener(LegacyChestHooks::onLoad);
    }}

    private static void onLoad(LootTableLoadEvent event) {{
        List<Add> adds = ADDS.get(event.getName().toString());
        if (adds == null) return;
        LootPool.Builder pool = LootPool.lootPool().setRolls(ConstantValue.exactly(1));
        boolean any = false;
        for (Add a : adds) {{
            var item = BuiltInRegistries.ITEM.getOptional(ResourceLocation.parse(a.item()));
            if (item.isEmpty()) continue;
            pool.add(LootItem.lootTableItem(item.get()).setWeight(a.weight())
                .apply(SetItemCountFunction.setCount(UniformGenerator.between(a.min(), a.max()))));
            any = true;
        }}
        if (any) event.getTable().addPool(pool.build());
    }}
}}
"#);
    let root = output_root.join("src/main/java").join(package.replace('.', "/"));
    fs::write(root.join("registry/LegacyChestHooks.java"), java).context("writing LegacyChestHooks.java")?;
    let entry_path = root.join("NeoForgeMod.java");
    let mut entry = fs::read_to_string(&entry_path)?;
    let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
    if !entry.contains("LegacyChestHooks.register();") && entry.contains(constructor) {
        entry = entry.replacen(constructor, &format!("{constructor}\n        {package}.registry.LegacyChestHooks.register();"), 1);
        fs::write(&entry_path, entry)?;
    }
    let rel = package.replace('.', "/");
    Ok(vec![format!("src/main/java/{rel}/registry/LegacyChestHooks.java"), format!("src/main/java/{rel}/NeoForgeMod.java")])
}
