//! Spawn eggs from `ItemSpawnEgg` (`new ItemSpawnEgg(id, myId)` plus its `switch (id)` of mob names).
//!
//! The generic port turns each egg into a plain item. Here every egg whose mob exists in the generated mod becomes a
//! `LegacySpawnEggItem` that spawns that mob where the block was clicked, like the original.

use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use anyhow::Result;
use regex::Regex;

fn norm(s: &str) -> String { s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase() }

enum Target { Name(String), Vanilla(&'static str) }

fn parse_switch(text: &str) -> BTreeMap<i64, Target> {
    let mut out = BTreeMap::new();
    let (case_re, name_re, id_re) = (
        crate::parsing::regex_cache::cached_regex(r"^case (\d+):$").unwrap(),
        crate::parsing::regex_cache::cached_regex(r#"^name = "([^"]+)";$"#).unwrap(),
        crate::parsing::regex_cache::cached_regex(r"^entityID = (\d+);$").unwrap(),
    );
    let Some(start) = text.find("spawn_something(") else { return out };
    let mut pending: Vec<i64> = Vec::new();
    let mut skelly = false;
    for line in text[start..].lines().map(str::trim) {
        if line.starts_with("Entity ent = null") { break; }
        if let Some(c) = case_re.captures(line) { if let Ok(n) = c[1].parse() { pending.push(n); } }
        else if let Some(c) = name_re.captures(line) {
            for id in pending.drain(..) { out.insert(id, Target::Name(c[1].to_owned())); }
        } else if line == "skelly_type = 1;" { skelly = true; }
        else if let Some(c) = id_re.captures(line) {
            let vanilla = match (&c[1], skelly) {
                ("51", true) => "minecraft:wither_skeleton", ("63", _) => "minecraft:ender_dragon", ("97", _) => "minecraft:snow_golem",
                ("99", _) => "minecraft:iron_golem", ("64", _) => "minecraft:wither", _ => "",
            };
            for id in pending.drain(..) { if !vanilla.is_empty() { out.insert(id, Target::Vanilla(vanilla)); } }
            skelly = false;
        }
    }
    out
}

pub fn write(output_root: &Path, package: &str, mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<(usize, usize)> {
    let (Some(egg_path), Some(main_path)) = (java_files.get("ItemSpawnEgg"), java_files.get("OreSpawnMain")) else { return Ok((0, 0)) };
    let (Ok(egg_src), Ok(main)) = (fs::read_to_string(egg_path), fs::read_to_string(main_path)) else { return Ok((0, 0)) };
    let targets = parse_switch(&egg_src);

    let reg = crate::parsing::regex_cache::cached_regex(r#"GameRegistry\.registerItem\((\w+),\s*"([^"]+)""#)?;
    let mut item_path = BTreeMap::new();
    for c in reg.captures_iter(&main) {
        let name = c[2].to_ascii_lowercase();
        item_path.insert(c[1].to_owned(), if name.starts_with(&format!("{mod_id}_")) { name } else { format!("{mod_id}_{name}") });
    }
    let eggs = crate::parsing::regex_cache::cached_regex(r"(\w+)\s*=\s*\(?new ItemSpawnEgg\([^,]+,\s*(\d+)\)")?;

    let package_path = package.replace('.', "/");
    let registry_dir = output_root.join("src/main/java").join(&package_path).join("registry");
    let entities_java = fs::read_to_string(registry_dir.join("ModEntities.java")).unwrap_or_default();
    let holder_re = crate::parsing::regex_cache::cached_regex(r#"(ENTITY_\w+)\s*=\s*ENTITY_TYPES\.register\("([^"]+)""#)?;
    let holders: Vec<(String, String)> = holder_re.captures_iter(&entities_java).map(|c| (norm(&c[2]), c[1].to_owned())).collect();
    let items_path = registry_dir.join("ModItems.java");
    let Ok(mut items) = fs::read_to_string(&items_path) else { return Ok((0, 0)) };
    let debug = std::env::var_os("MODPORT_EGG_DEBUG").is_some();

    let (mut done, mut missed) = (0usize, 0usize);
    for c in eggs.captures_iter(&main) {
        let (Some(path), Ok(my_id)) = (item_path.get(&c[1]), c[2].parse::<i64>()) else { continue };
        let supplier = match targets.get(&my_id) {
            Some(Target::Vanilla(id)) => format!("() -> net.minecraft.core.registries.BuiltInRegistries.ENTITY_TYPE.get(net.minecraft.resources.ResourceLocation.parse(\"{id}\"))"),
            Some(Target::Name(name)) => {
                let key = norm(name);
                let hit = holders.iter().find(|(p, _)| *p == key)
                    .or_else(|| holders.iter().find(|(p, _)| p.contains(&key) || key.contains(p.as_str())));
                match hit { Some((_, field)) => format!("() -> ModEntities.{field}.get()"), None => { if debug { eprintln!("EGG-MISS {path} -> {name}"); } missed += 1; continue; } }
            }
            None => { if debug { eprintln!("EGG-MISS {path} id {my_id}"); } missed += 1; continue }
        };
        let simple = crate::parsing::regex_cache::cached_regex(&format!(r#"ITEMS\.registerSimpleItem\("{}",\s*new Item\.Properties\(\)([^;]*)\);"#, regex::escape(path)))?;
        let Some(m) = simple.captures(&items) else { continue };
        let whole = m.get(0).unwrap().range();
        let replacement = format!("ITEMS.register(\"{path}\", () -> new LegacySpawnEggItem({supplier}, new Item.Properties(){}));", &m[1]);
        items.replace_range(whole, &replacement);
        done += 1;
    }
    if done > 0 {
        fs::write(&items_path, items)?;
        fs::write(registry_dir.join("LegacySpawnEggItem.java"), helper_java(package))?;
        // ModItems builds `ITEMS.register(..., () -> new LegacySpawnEggItem(...))`; the class lives in the same package.
    }
    Ok((done, missed))
}

fn helper_java(package: &str) -> String {
    format!(r#"package {package}.registry;

import java.util.function.Supplier;
import net.minecraft.core.BlockPos;
import net.minecraft.core.component.DataComponents;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.MobSpawnType;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.context.UseOnContext;

/** A 1.7.10-style spawn egg: spawns its mob on top of the clicked block. */
public class LegacySpawnEggItem extends Item {{
    private final Supplier<EntityType<?>> type;

    public LegacySpawnEggItem(Supplier<EntityType<?>> type, Item.Properties properties) {{
        super(properties);
        this.type = type;
    }}

    @Override
    public InteractionResult useOn(UseOnContext context) {{
        if (!(context.getLevel() instanceof ServerLevel level)) return InteractionResult.SUCCESS;
        BlockPos pos = context.getClickedPos();
        Entity entity = type.get().create(level);
        if (entity == null) return InteractionResult.FAIL;
        entity.moveTo(pos.getX() + 0.5D, pos.getY() + 1.01D, pos.getZ() + 0.5D, level.random.nextFloat() * 360.0F, 0.0F);
        ItemStack stack = context.getItemInHand();
        if (entity instanceof Mob mob) {{
            mob.finalizeSpawn(level, level.getCurrentDifficultyAt(pos), MobSpawnType.SPAWN_EGG, null);
        }}
        if (stack.has(DataComponents.CUSTOM_NAME)) entity.setCustomName(stack.getHoverName());
        level.addFreshEntity(entity);
        if (context.getPlayer() == null || !context.getPlayer().getAbilities().instabuild) stack.shrink(1);
        return InteractionResult.CONSUME;
    }}
}}
"#)
}
