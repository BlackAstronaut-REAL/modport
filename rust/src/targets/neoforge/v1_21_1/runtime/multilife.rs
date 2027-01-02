//! NeoForge 1.21.1 runtime writer for source-recovered multi-life behavior.
use std::fs;
use std::path::Path;

use crate::conversion::entities::multilife::NativeMultiLifePlan;

fn entity_field(registry_name: &str) -> String {
    let id = registry_name.rsplit(':').next().unwrap_or(registry_name);
    let mut field = String::from("ENTITY_");
    let mut word_start = true;
    for ch in id.chars() {
        if ch.is_ascii_alphanumeric() {
            if word_start && field.len() > "ENTITY_".len() { field.push('_'); }
            field.push(ch.to_ascii_uppercase());
            word_start = false;
        } else {
            word_start = true;
        }
    }
    field
}


fn item_field(registry_name: &str) -> String {
    let path = registry_name.rsplit_once(':').map(|(_, path)| path).unwrap_or(registry_name);
    let mut field = String::from("ITEM_");
    let mut word_start = true;
    for ch in path.chars() {
        if ch.is_ascii_alphanumeric() {
            if word_start && field.len() > "ITEM_".len() { field.push('_'); }
            field.push(ch.to_ascii_uppercase());
            word_start = false;
        } else {
            word_start = true;
        }
    }
    field
}

pub fn generate_multi_life_events_java(package: &str, plan: &NativeMultiLifePlan) -> String {
    let mut java = format!(r#"package {package}.combat;

import {package}.NeoForgeMod;
import {package}.registry.ModEntities;
import {package}.registry.ModItems;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.Level;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.network.chat.Component;
import net.minecraft.ChatFormatting;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.bus.api.EventPriority;
import net.neoforged.neoforge.event.entity.living.LivingDeathEvent;
import net.neoforged.neoforge.event.entity.living.LivingIncomingDamageEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class MultiLifeEvents {{
    public static final String LIVES_USED_KEY = "modport_lives_used";
    public static final String EXTRA_LIVES_KEY = "modport_extra_lives";
    private MultiLifeEvents() {{}}

    public static void removeLives(LivingEntity entity, int count) {{
        if (entity == null || entity.level().isClientSide || count <= 0) return;
        boolean supported = {supported_entities};
        if (!supported) return;
        DamageSource source = entity.damageSources().magic();
        for (int removed = 0; removed < count && entity.isAlive(); removed++) {{
            entity.setHealth(0.0F);
            entity.die(source);
        }}
    }}

    @SubscribeEvent
    public static void onLivingDeath(LivingDeathEvent event) {{
        LivingEntity entity = event.getEntity();
        if (entity.level().isClientSide) return;
"#, supported_entities=if plan.entities.is_empty() {
    "false".to_owned()
} else {
    plan.entities.iter().map(|entry| format!(
        "entity.getType() == ModEntities.{}.get()", entity_field(&entry.registry_name)
    )).collect::<Vec<_>>().join(" || ")
});
    for entry in &plan.entities {
        let field = entity_field(&entry.registry_name);
        let ozor_life_hook = if plan.ozor_boss.is_some() {
            "            OzorBossEvents.onLifeConsumed(entity, nextUsed, maxLives);\n".to_owned()
        } else { String::new() };
        let cthulhu_life_hook = if plan.cthulhu_boss.as_ref()
            .is_some_and(|boss| boss.entity_registry_name == entry.registry_name) {
            "            CthulhuBossEvents.onLifeConsumed(entity, nextUsed, maxLives);\n".to_owned()
        } else { String::new() };
        let cthulhu_final_death_hook = if plan.cthulhu_boss.as_ref()
            .is_some_and(|boss| boss.entity_registry_name == entry.registry_name) {
            "            if (nextUsed >= maxLives) CthulhuBossEvents.onFinalDeath(entity);\n".to_owned()
        } else { String::new() };
        java.push_str(&format!(r#"        if (entity.getType() == ModEntities.{field}.get()) {{
            int used = entity.getPersistentData().getInt(LIVES_USED_KEY);
            int nextUsed = used + 1;
            int maxLives = {max_lives_expression}
                + Math.max(0, entity.getPersistentData().getInt(EXTRA_LIVES_KEY));
{ozor_life_hook}{cthulhu_life_hook}            entity.getPersistentData().putInt(LIVES_USED_KEY, nextUsed);
            if (nextUsed < maxLives) {{
                entity.setHealth(entity.getMaxHealth());
                event.setCanceled(true);
            }}
{final_death_action}{final_death_items}{cthulhu_final_death_hook}            return;
        }}
"#, max_lives_expression=entry.max_lives_expression,
    ozor_life_hook=ozor_life_hook,
    cthulhu_life_hook=cthulhu_life_hook,
    cthulhu_final_death_hook=cthulhu_final_death_hook,
    final_death_items=if entry.final_death_item_drops.is_empty() {
        String::new()
    } else {
        format!("            if (nextUsed >= maxLives && entity.level() instanceof ServerLevel) {{\n{}            }}\n",
            entry.final_death_item_drops.iter().map(|drop| format!(
                "                entity.spawnAtLocation(new ItemStack(ModItems.{}.get(), {}));\n",
                item_field(&drop.registry_name), drop.count
            )).collect::<String>())
    },
    final_death_action=entry.final_death_spawn.as_ref().map(|spawn| {{
        let dimension_gate = if spawn.overworld_only {{
            " && serverLevel.dimension() == Level.OVERWORLD"
        }} else {{ "" }};
        let comparison = if spawn.succeeds_when_equal {{ "==" }} else {{ "!=" }};
        let particle_code = spawn.particle.as_ref().map(|particle| {
            format!(
                "                serverLevel.sendParticles(ParticleTypes.{}, entity.getX(), entity.getY(), entity.getZ(), {}, {}D, {}D, {}D, {}D);\n",
                particle.particle, particle.count, particle.spread_x, particle.spread_y,
                particle.spread_z, particle.speed
            )
        }).unwrap_or_default();
        let chat_code = spawn.chat.as_ref().map(|chat| {
            format!(r#"                for (Player nearby : serverLevel.getEntitiesOfClass(Player.class, entity.getBoundingBox().inflate({}D))) {{
                    nearby.sendSystemMessage(Component.literal({:?}).withStyle(ChatFormatting.{}));
                }}
"#, chat.radius, chat.message, chat.color)
        }).unwrap_or_default();
        format!(r#"            if (nextUsed >= maxLives && entity.level() instanceof ServerLevel serverLevel{dimension_gate}
                    && serverLevel.getRandom().nextInt({}) {comparison} {}) {{
                Entity finalDeathSpawn = ModEntities.{}.get().create(serverLevel);
                if (finalDeathSpawn != null) {{
                    finalDeathSpawn.moveTo(entity.getX(), entity.getY(), entity.getZ(), entity.getYRot(), entity.getXRot());
                    serverLevel.addFreshEntity(finalDeathSpawn);
                }}
{particle_code}{chat_code}            }}
"#, spawn.chance_one_in, spawn.roll_value, entity_field(&spawn.registry_name))
    }}).unwrap_or_default()));
    }

    java.push_str("    }\n\n");

    if plan.entities.iter().any(|entry| entry.minion_protection.is_some()) {
        java.push_str(r#"
    /**
     * Arena minion shields protect against ModPort's recovered max-health/true
     * damage only. Normal vanilla damage remains unaffected.
     */
    @SubscribeEvent(priority = EventPriority.HIGHEST)
    public static void onIncomingDamage(LivingIncomingDamageEvent event) {
        LivingEntity entity = event.getEntity();
        if (entity.level().isClientSide || !event.getSource().getMsgId().endsWith(".true_damage")) return;
"#);
        for entry in plan.entities.iter().filter(|entry| entry.minion_protection.is_some()) {
            let shield = entry.minion_protection.as_ref().expect("filtered shield");
            let entity_type = entity_field(&entry.registry_name);
            let min_x = shield.arena_min[0];
            let min_y = shield.arena_min[1];
            let min_z = shield.arena_min[2];
            let max_x = shield.arena_max[0] + 1;
            let max_y = shield.arena_max[1] + 1;
            let max_z = shield.arena_max[2] + 1;
            let minion_condition = shield.minion_registry_names.iter()
                .map(|registry_name| format!(
                    "minion.getType() == ModEntities.{}.get()",
                    entity_field(registry_name)
                ))
                .collect::<Vec<_>>()
                .join(" || ");
            java.push_str(&format!(r#"        if (entity.getType() == ModEntities.{entity_type}.get()) {{
            AABB arena = new AABB({min_x}D, {min_y}D, {min_z}D, {max_x}D, {max_y}D, {max_z}D);
            if (entity.level().getEntitiesOfClass(LivingEntity.class, arena).stream()
                    .anyMatch(minion -> {minion_condition})) {{
                event.setCanceled(true);
                return;
            }}
        }}
"#));
        }
        java.push_str("    }\n\n");
    }

    java.push_str("}\n");
    java
}

fn generated_cthulhu_entity_class(
    entities: &[crate::discovery::mod_graph::EntityMetadata],
    registry_name: &str,
) -> Option<String> {
    let entity = entities.iter().find(|entity| entity.registry_name == registry_name)?;
    let simple = entity.class_name.rsplit('
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/")).join("combat");
    fs::create_dir_all(&java_root)?;
    fs::write(java_root.join("MultiLifeEvents.java"), generate_multi_life_events_java(package, plan))?;
    let mut generated=vec![format!("src/main/java/{}/combat/MultiLifeEvents.java",package.replace('.', "/"))];
    if let Some(ozor)=plan.ozor_boss.as_ref(){
        generated.extend(crate::targets::neoforge::v1_21_1::runtime::ozor_boss::write_ozor_boss_events_java(output_root,package,ozor)?);
    }
    if let Some(droid_boss)=plan.droid_boss.as_ref(){
        generated.extend(crate::targets::neoforge::v1_21_1::runtime::droid_boss::write_droid_boss_events_java(output_root,package,droid_boss)?);
    }
    if let Some(vycellia)=plan.vycellia_boss.as_ref(){
        generated.extend(crate::targets::neoforge::v1_21_1::runtime::vycellia_boss::write_vycellia_boss_events_java(output_root,package,vycellia)?);
    }
    if let Some(cthulhu)=plan.cthulhu_boss.as_ref(){
        let boss_class = generated_cthulhu_entity_class(native_entities, &cthulhu.entity_registry_name);
        generated.extend(crate::targets::neoforge::v1_21_1::runtime::cthulhu_boss::write_cthulhu_boss_events_java(
            output_root, package, cthulhu, block_entities, boss_class.as_deref()
        )?);
    }
    Ok(generated)
}

).next().unwrap_or(&entity.class_name);
    let simple = simple.rsplit('/').next().unwrap_or(simple);
    let simple = simple.rsplit('.').next().unwrap_or(simple);
    let mut output = String::new();
    let mut capitalize = true;
    for ch in simple.chars() {
        if ch.is_ascii_alphanumeric() {
            output.push(if capitalize { ch.to_ascii_uppercase() } else { ch });
            capitalize = false;
        } else {
            capitalize = true;
        }
    }
    if output.is_empty() { return None; }
    if output.as_bytes()[0].is_ascii_digit() { output.insert_str(0, "Entity"); }
    Some(format!("Converted{output}"))
}

pub fn write_multi_life_events_java(
    output_root: &Path,
    package: &str,
    plan: &NativeMultiLifePlan,
    block_entities: &[crate::targets::neoforge::v1_21_1::port::NativeBlockEntityPlan],
    native_entities: &[crate::discovery::mod_graph::EntityMetadata],
) -> anyhow::Result<Vec<String>> {
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/")).join("combat");
    fs::create_dir_all(&java_root)?;
    fs::write(java_root.join("MultiLifeEvents.java"), generate_multi_life_events_java(package, plan))?;
    let mut generated=vec![format!("src/main/java/{}/combat/MultiLifeEvents.java",package.replace('.', "/"))];
    if let Some(ozor)=plan.ozor_boss.as_ref(){
        generated.extend(crate::targets::neoforge::v1_21_1::runtime::ozor_boss::write_ozor_boss_events_java(output_root,package,ozor)?);
    }
    if let Some(droid_boss)=plan.droid_boss.as_ref(){
        generated.extend(crate::targets::neoforge::v1_21_1::runtime::droid_boss::write_droid_boss_events_java(output_root,package,droid_boss)?);
    }
    if let Some(vycellia)=plan.vycellia_boss.as_ref(){
        generated.extend(crate::targets::neoforge::v1_21_1::runtime::vycellia_boss::write_vycellia_boss_events_java(output_root,package,vycellia)?);
    }
    if let Some(cthulhu)=plan.cthulhu_boss.as_ref(){
        generated.extend(crate::targets::neoforge::v1_21_1::runtime::cthulhu_boss::write_cthulhu_boss_events_java(
            output_root, package, cthulhu, block_entities
        )?);
    }
    Ok(generated)
}

