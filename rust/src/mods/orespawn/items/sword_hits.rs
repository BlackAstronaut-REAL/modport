//! Swords with on-hit behaviour in `hitEntity` (`func_77644_a`): Poison (potion cocktail), Fairy / Rat
//! (summon owned helpers), Experience (xp gain + level-based bonus damage). Done as a damage event
//! keyed on the attacker's main-hand item, since the swords are plain `SwordItem`s.

use anyhow::Result;
use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn write(output_root: &Path, package: &str, mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<usize> {
    let package_path = package.replace('.', "/");
    let items = output_root.join("src/main/java").join(&package_path).join("registry/ModItems.java");
    let Ok(items_text) = fs::read_to_string(&items) else { return Ok(0) };
    let read = |class: &str| java_files.get(class).and_then(|p| fs::read_to_string(p).ok());
    let mut cases = String::new();
    let mut count = 0usize;
    let has = |name: &str| items_text.contains(&format!("\"{name}\""));

    if let (Some(src), true) = (read("PoisonSword"), has("orespawn_poisonsword")) {
        let range = crate::parsing::regex_cache::cached_regex(r"= (\d+) \+ [^;]*nextInt\((\d+)\)")?.captures(&src).and_then(|c| Some((c[1].parse::<i32>().ok()?, c[2].parse::<i32>().ok()?))).unwrap_or((10, 10));
        let effect = crate::parsing::regex_cache::cached_regex(r"Potion\.(field_\w+)\.field_76415_H, \w+ \* 20, (\d+)")?;
        let mut lines = String::new();
        for c in effect.captures_iter(&src) {
            let name = match &c[1] { "field_76436_u" => "POISON", "field_82731_v" => "WITHER", "field_76437_t" => "WEAKNESS", "field_76440_q" => "BLINDNESS", "field_76438_s" => "HUNGER", "field_76421_d" => "MOVEMENT_SLOWDOWN", _ => continue };
            lines.push_str(&format!("                target.addEffect(new net.minecraft.world.effect.MobEffectInstance(net.minecraft.world.effect.MobEffects.{name}, ({} + level.random.nextInt({})) * 20, {}));\n", range.0, range.1, &c[2]));
        }
        if !lines.is_empty() {
            cases.push_str(&format!("            case \"orespawn_poisonsword\" -> {{\n{lines}            }}\n"));
            count += 1;
        }
    }
    for (class, id, entity) in [("FairySword", "orespawn_fairysword", "fairy"), ("RatSword", "orespawn_ratsword", "rat")] {
        let (Some(src), true) = (read(class), has(id)) else { continue };
        let Some(bound) = crate::parsing::regex_cache::cached_regex(r"int num = 1 \+ [^;]*nextInt\((\d+)\)")?.captures(&src).and_then(|c| c[1].parse::<i32>().ok()) else { continue };
        cases.push_str(&format!("            case \"{id}\" -> {{\n                int num = 1 + level.random.nextInt({bound});\n                for (int i = 0; i < num; i++) summon(level, attacker, target, \"{entity}\");\n            }}\n"));
        count += 1;
    }
    if read("ExperienceSword").is_some() && has("orespawn_experiencesword") {
        cases.push_str("            case \"orespawn_experiencesword\" -> {\n                if (attacker instanceof net.minecraft.world.entity.player.Player player) {\n                    if (target instanceof net.minecraft.world.entity.Mob) player.giveExperiencePoints(10);\n                    float bonus = player.experienceLevel / 2.0F;\n                    if (bonus > 0.0F) target.hurt(level.damageSources().playerAttack(player), bonus);\n                }\n            }\n");
        count += 1;
    }
    if count == 0 { return Ok(0) }
    let java = format!(r#"package {package}.combat;

import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingDamageEvent;

/** On-hit effects of the original swords' hitEntity methods. */
@EventBusSubscriber(modid = "{mod_id}")
public final class LegacySwordHits {{
    private LegacySwordHits() {{}}
    private static boolean busy;

    @SubscribeEvent
    public static void onDamage(LivingDamageEvent.Post event) {{
        if (!(event.getSource().getEntity() instanceof LivingEntity attacker)) return;
        if (!(attacker.level() instanceof ServerLevel level)) return;
        if (busy || event.getSource().getDirectEntity() != attacker) return;
        busy = true;
        try {{
        LivingEntity target = event.getEntity();
        String id = BuiltInRegistries.ITEM.getKey(attacker.getMainHandItem().getItem()).getPath();
        switch (id) {{
{cases}            default -> {{}}
        }}
        }} finally {{
            busy = false;
        }}
    }}

    private static void summon(ServerLevel level, LivingEntity attacker, LivingEntity target, String name) {{
        for (var entry : BuiltInRegistries.ENTITY_TYPE.entrySet()) {{
            var key = entry.getKey().location();
            if (!key.getNamespace().equals("{mod_id}") || !key.getPath().replaceAll("[^a-z0-9]", "").endsWith(name)) continue;
            Entity entity = entry.getValue().create(level);
            if (entity == null) return;
            entity.moveTo(target.getX() + level.random.nextFloat() * 2.0F - 1.0F, target.getY() + 1.0D, target.getZ() + level.random.nextFloat() * 2.0F - 1.0F, level.random.nextFloat() * 360.0F, 0.0F);
            if (entity instanceof net.minecraft.world.entity.TamableAnimal tame && attacker instanceof net.minecraft.world.entity.player.Player player) tame.tame(player);
            level.addFreshEntity(entity);
            return;
        }}
    }}
}}
"#);
    let dir = output_root.join("src/main/java").join(&package_path).join("combat");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("LegacySwordHits.java"), java)?;
    Ok(count)
}
