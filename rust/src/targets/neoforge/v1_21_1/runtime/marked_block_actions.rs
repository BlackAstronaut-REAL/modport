//! NeoForge 1.21.1 runtime for source-recovered marked-block item actions.
use crate::source::forge::common::items::held_items::LegacyMarkedBlockActionPlan;

fn split_registry(value: &str, fallback_namespace: &str) -> (String, String) {
    value.split_once(':')
        .map(|(namespace, path)| (namespace.to_owned(), path.to_owned()))
        .unwrap_or_else(|| (fallback_namespace.to_owned(), value.to_owned()))
}

fn resource_location(value: &str, fallback_namespace: &str) -> String {
    let (namespace, path) = split_registry(value, fallback_namespace);
    format!(
        "ResourceLocation.fromNamespaceAndPath({}, {})",
        java_string(&namespace),
        java_string(&path)
    )
}

fn java_string(value: &str) -> String {
    format!(
        "\"{}\"",
        value.replace('\\', "\\\\").replace('"', "\\\"")
            .replace('\n', "\\n").replace('\r', "\\r")
    )
}

pub fn generate_marked_block_actions_java(
    package: &str,
    mod_id: &str,
    plans: &[LegacyMarkedBlockActionPlan],
    has_combat_damage: bool,
    has_multi_life_runtime: bool,
) -> String {
    if plans.is_empty() { return String::new(); }
    let entries = plans.iter().map(|plan| format!(
        concat!(
            "        new Rule({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}D, {}F, {}, {}, {}D, {}D, {}F, {}F, {}, {}, {}, {}, {})"
        ),
        resource_location(&plan.registry_name, mod_id),
        resource_location(&plan.block_registry_name, mod_id),
        plan.marker_count,
        java_string(&plan.marker_x_prefix),
        java_string(&plan.marker_y_prefix),
        java_string(&plan.marker_z_prefix),
        plan.marker_sentinel,
        plan.trace_distance,
        plan.placement_cooldown_millis,
        plan.detonation_cooldown_millis,
        plan.pull_ticks,
        plan.pull_box_radius,
        plan.pull_strength,
        plan.pull_sound_interval_ticks,
        plan.pull_sound_before_tick,
        plan.blast_box_radius,
        plan.blast_inner_radius,
        plan.inner_true_damage_multiplier,
        plan.outer_max_health_multiplier,
        plan.removed_lives,
        resource_location(&plan.placement_sound_registry_name, mod_id),
        resource_location(&plan.detonation_sound_registry_name, mod_id),
        resource_location(&plan.pull_sound_registry_name, mod_id),
        resource_location(&plan.blast_sound_registry_name, mod_id),
    )).collect::<Vec<_>>().join(",\n");

    let damage_imports = if has_combat_damage {
        format!("import {package}.combat.CombatDamage;\n")
    } else { String::new() };
    let life_imports = if has_multi_life_runtime {
        format!("import {package}.combat.MultiLifeEvents;\n")
    } else { String::new() };
    let inner_damage = if has_combat_damage {
        let life_hook = if has_multi_life_runtime {
            "                if (!result.wasTargetKilled()) MultiLifeEvents.removeLives(target, rule.removedLives());\n"
        } else { "" };
        format!(
            "                DamageResult result = CombatDamage.dealTrueDamage(attacker, target, target.getMaxHealth() * rule.innerTrueDamageMultiplier());\n{life_hook}"
        )
    } else {
        "                target.hurt(level.damageSources().magic(), target.getMaxHealth() * rule.innerTrueDamageMultiplier());\n".to_owned()
    };
    let outer_damage = if has_combat_damage {
        "                CombatDamage.dealMaxHealthDamage(attacker, target, 1, rule.outerMaxHealthMultiplier());\n".to_owned()
    } else {
        "                target.hurt(level.damageSources().magic(), target.getMaxHealth() * rule.outerMaxHealthMultiplier());\n".to_owned()
    };

    format!(r#"package {package}.combat;

import java.util.List;
import java.util.UUID;
{damage_imports}{life_imports}import net.minecraft.ChatFormatting;
import net.minecraft.core.BlockPos;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.AreaEffectCloud;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.tick.EntityTickEvent;
import {package}.NeoForgeMod;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class LegacyMarkedBlockActions {{
    private static final String OWNER_TAG = "modport_marked_action_owner";
    private static final String ITEM_TAG = "modport_marked_action_item";
    private static final String EXPLODED_TAG = "modport_marked_action_exploded";
    private static final String EFFECT_TAG = "modport_marked_action_effect";
    private static final List<Rule> RULES = List.of(
{entries}
    );

    private record Rule(ResourceLocation item, ResourceLocation block, int markerCount,
        String xPrefix, String yPrefix, String zPrefix, int sentinel, int traceDistance,
        int placementCooldown, int detonationCooldown, int pullTicks, double pullBoxRadius,
        float pullStrength, int pullSoundInterval, int pullSoundBefore, double blastBoxRadius,
        double blastInnerRadius, float innerTrueDamageMultiplier, float outerMaxHealthMultiplier,
        int removedLives, ResourceLocation placementSound, ResourceLocation detonationSound,
        ResourceLocation pullSound, ResourceLocation blastSound) {{}}

    private LegacyMarkedBlockActions() {{}}

    private static Rule matching(ItemStack stack) {{
        if (stack == null || stack.isEmpty()) return null;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (id == null) return null;
        for (Rule rule : RULES) if (rule.item().equals(id)) return rule;
        return null;
    }}

    private static void cancel(PlayerInteractEvent.RightClickItem event) {{
        event.setCanceled(true);
        event.setCancellationResult(InteractionResult.SUCCESS);
    }}

    private static void cancel(PlayerInteractEvent.RightClickBlock event) {{
        event.setCanceled(true);
        event.setCancellationResult(InteractionResult.SUCCESS);
    }}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (!player.level().isClientSide() && handle(player, event.getItemStack())) cancel(event);
    }}

    @SubscribeEvent
    public static void onRightClickBlock(PlayerInteractEvent.RightClickBlock event) {{
        Player player = event.getEntity();
        if (!player.level().isClientSide() && handle(player, event.getItemStack())) cancel(event);
    }}

    private static boolean handle(Player player, ItemStack stack) {{
        Rule rule = matching(stack);
        if (rule == null) return false;
        if (!(player.level() instanceof ServerLevel level)) return false;
        placeMarker(level, player, stack, rule);
        return true;
    }}

    private static CompoundTag readData(ItemStack stack) {{
        return stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
    }}

    private static void writeData(ItemStack stack, CompoundTag data) {{
        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
    }}

    private static boolean coolingDown(CompoundTag data) {{
        long elapsed = System.currentTimeMillis() - data.getLong("lastUse");
        return elapsed <= Math.max(0, data.getInt("ComplexCooldown"));
    }}

    private static void setCooldown(ItemStack stack, CompoundTag data, int milliseconds) {{
        data.putInt("ComplexCooldown", milliseconds);
        data.putLong("lastUse", System.currentTimeMillis());
        writeData(stack, data);
    }}

    private static void initializeMarkers(CompoundTag data, Rule rule) {{
        for (int index = 0; index < rule.markerCount(); index++) {{
            data.putInt(rule.xPrefix() + index, rule.sentinel());
            data.putInt(rule.yPrefix() + index, rule.sentinel());
            data.putInt(rule.zPrefix() + index, rule.sentinel());
        }}
    }}

    private static void placeMarker(ServerLevel level, Player player, ItemStack stack, Rule rule) {{
        CompoundTag data = readData(stack);
        if (coolingDown(data)) return;
        Block block = BuiltInRegistries.BLOCK.getOptional(rule.block()).orElse(null);
        BlockPos resultPos = tracePosition(level, player, rule.traceDistance());
        if (resultPos != null && block != null) {{
            if (!data.contains(rule.yPrefix() + "0")) initializeMarkers(data, rule);
            int slot = -1;
            for (int index = 0; index < rule.markerCount(); index++) {{
                int y = data.getInt(rule.yPrefix() + index);
                if (y == rule.sentinel()) {{
                    slot = index;
                    break;
                }}
                BlockPos oldPos = markerPosition(data, rule, index);
                if (level.getBlockState(oldPos).getBlock() != block) {{
                    slot = index;
                    break;
                }}
            }}
            if (slot < 0) {{
                BlockPos oldest = markerPosition(data, rule, 0);
                if (level.getBlockState(oldest).getBlock() == block) {{
                    level.setBlock(oldest, Blocks.AIR.defaultBlockState(), 3);
                }}
                slot = 0;
            }}
            if (level.setBlock(resultPos, block.defaultBlockState(), 3)) {{
                data.putInt(rule.xPrefix() + slot, resultPos.getX());
                data.putInt(rule.yPrefix() + slot, resultPos.getY());
                data.putInt(rule.zPrefix() + slot, resultPos.getZ());
                play(level, resultPos, rule.placementSound(), SoundSource.MASTER,
                    1.5F, 0.9F + level.getRandom().nextFloat() * 0.2F);
            }}
        }}
        setCooldown(stack, data, rule.placementCooldown());
    }}

    private static BlockPos tracePosition(ServerLevel level, Player player, int distance) {{
        Vec3 start = player.position().add(0.0D, 1.5D, 0.0D);
        Vec3 look = player.getLookAngle();
        for (int step = 0; step <= distance; step++) {{
            Vec3 sample = start.add(look.scale(step));
            BlockPos min = BlockPos.containing(sample.x - 0.4D, sample.y - 0.4D, sample.z - 0.4D);
            BlockPos max = BlockPos.containing(sample.x + 0.4D, sample.y + 0.4D, sample.z + 0.4D);
            boolean hitSolid = false;
            for (int x = min.getX(); x <= max.getX() && !hitSolid; x++) {{
                for (int y = min.getY(); y <= max.getY() && !hitSolid; y++) {{
                    for (int z = min.getZ(); z <= max.getZ(); z++) {{
                        if (level.getBlockState(new BlockPos(x, y, z)).blocksMotion()) {{
                            hitSolid = true;
                            break;
                        }}
                    }}
                }}
            }}
            if (hitSolid && step > 0) {{
                return BlockPos.containing(start.add(look.scale(step - 1.0D)));
            }}
        }}
        return null;
    }}

    private static BlockPos markerPosition(CompoundTag data, Rule rule, int index) {{
        return new BlockPos(
            data.getInt(rule.xPrefix() + index),
            data.getInt(rule.yPrefix() + index),
            data.getInt(rule.zPrefix() + index)
        );
    }}

    private static void clearMarkers(CompoundTag data, Rule rule) {{
        for (int index = 0; index < rule.markerCount(); index++) {{
            data.putInt(rule.xPrefix() + index, rule.sentinel());
            data.putInt(rule.yPrefix() + index, rule.sentinel());
            data.putInt(rule.zPrefix() + index, rule.sentinel());
        }}
    }}

    public static void detonate(Player player, ItemStack stack) {{
        Rule rule = matching(stack);
        if (rule == null || !(player.level() instanceof ServerLevel level)) return;
        CompoundTag data = readData(stack);
        if (coolingDown(data)) return;
        boolean noMarkers = !data.contains(rule.yPrefix() + "0");
        if (!noMarkers) {{
            noMarkers = true;
            for (int index = 0; index < rule.markerCount(); index++) {{
                if (data.getInt(rule.yPrefix() + index) != rule.sentinel()) {{
                    noMarkers = false;
                    break;
                }}
            }}
        }}
        if (noMarkers) {{
            player.sendSystemMessage(Component.literal("No bombs are placed.").withStyle(ChatFormatting.RED));
        }} else {{
            Block block = BuiltInRegistries.BLOCK.getOptional(rule.block()).orElse(null);
            for (int index = 0; index < rule.markerCount(); index++) {{
                if (data.getInt(rule.yPrefix() + index) == rule.sentinel()) continue;
                BlockPos pos = markerPosition(data, rule, index);
                if (block != null && level.getBlockState(pos).getBlock() == block) {{
                    spawnDelayedExplosion(level, player, pos.getX() + 0.5D,
                        pos.getY() + 0.5D, pos.getZ() + 0.5D, rule);
                    level.setBlock(pos, Blocks.AIR.defaultBlockState(), 3);
                }}
            }}
            clearMarkers(data, rule);
            play(level, player.blockPosition(), rule.detonationSound(), SoundSource.MASTER,
                1.5F, 0.9F + level.getRandom().nextFloat() * 0.2F);
        }}
        setCooldown(stack, data, rule.detonationCooldown());
    }}

    private static void spawnDelayedExplosion(ServerLevel level, Player owner,
            double x, double y, double z, Rule rule) {{
        AreaEffectCloud cloud = new AreaEffectCloud(level, x, y, z);
        cloud.setOwner(owner);
        cloud.setDuration(rule.lifetimeTicks() + 5);
        cloud.setWaitTime(0);
        cloud.setRadius(0.1F);
        cloud.setRadiusOnUse(0.0F);
        cloud.setRadiusPerTick(0.0F);
        cloud.setInvisible(true);
        cloud.setNoGravity(true);
        cloud.getPersistentData().putUUID(OWNER_TAG, owner.getUUID());
        cloud.getPersistentData().putString(ITEM_TAG, rule.item().toString());
        cloud.addTag(EFFECT_TAG);
        level.addFreshEntity(cloud);
    }}

    @SubscribeEvent
    public static void onEffectTick(EntityTickEvent.Post event) {{
        if (!(event.getEntity() instanceof AreaEffectCloud cloud)
            || !cloud.getTags().contains(EFFECT_TAG)
            || !(cloud.level() instanceof ServerLevel level)) return;
        Rule rule = ruleForEffect(cloud);
        if (rule == null) {{
            cloud.discard();
            return;
        }}
        int age = cloud.tickCount;
        if (age > rule.lifetimeTicks()) {{
            cloud.discard();
            return;
        }}
        if (age > rule.pullTicks()) {{
            if (!cloud.getPersistentData().getBoolean(EXPLODED_TAG)) {{
                cloud.getPersistentData().putBoolean(EXPLODED_TAG, true);
                explode(level, cloud, rule);
            }}
        }} else {{
            pullNearby(level, cloud, rule);
            if (age % 5 == 0) renderCore(level, cloud, age);
            if (age % rule.pullSoundInterval() == 0 && age < rule.pullSoundBefore()) {{
                play(level, cloud.blockPosition(), rule.pullSound(), SoundSource.MASTER, 5.0F, 0.5F);
            }}
        }}
    }}

    private static Rule ruleForEffect(AreaEffectCloud cloud) {{
        String item = cloud.getPersistentData().getString(ITEM_TAG);
        for (Rule rule : RULES) if (rule.item().toString().equals(item)) return rule;
        return null;
    }}

    private static void pullNearby(ServerLevel level, AreaEffectCloud cloud, Rule rule) {{
        UUID owner = cloud.getPersistentData().hasUUID(OWNER_TAG)
            ? cloud.getPersistentData().getUUID(OWNER_TAG) : null;
        Vec3 origin = cloud.position();
        AABB area = cloud.getBoundingBox().inflate(rule.pullBoxRadius());
        for (LivingEntity target : level.getEntitiesOfClass(LivingEntity.class, area,
                candidate -> candidate.canBeCollidedWith()
                    && (owner == null || !owner.equals(candidate.getUUID())))) {{
            Vec3 direction = origin.subtract(target.position());
            if (direction.lengthSqr() < 1.0E-8D) continue;
            Vec3 force = direction.normalize().scale(rule.pullStrength());
            target.push(force.x, force.y, force.z);
            target.hurtMarked = true;
        }}
    }}

    private static void explode(ServerLevel level, AreaEffectCloud cloud, Rule rule) {{
        UUID ownerId = cloud.getPersistentData().hasUUID(OWNER_TAG)
            ? cloud.getPersistentData().getUUID(OWNER_TAG) : null;
        Entity owner = ownerId == null ? null : level.getPlayerByUUID(ownerId);
        Entity attacker = owner == null ? cloud : owner;
        AABB damageArea = cloud.getBoundingBox().inflate(rule.blastBoxRadius());
        for (LivingEntity target : level.getEntitiesOfClass(LivingEntity.class, damageArea,
                candidate -> candidate.canBeCollidedWith()
                    && (ownerId == null || !ownerId.equals(candidate.getUUID())))) {{
            if (target == attacker) continue;
            if (target.distanceTo(cloud) < rule.blastInnerRadius()) {{
{inner_damage}            }} else {{
{outer_damage}            }}
        }}
        AABB soundArea = cloud.getBoundingBox().inflate(70.0D);
        for (Player nearby : level.getEntitiesOfClass(Player.class, soundArea)) {{
            play(level, nearby.blockPosition(), rule.blastSound(), SoundSource.MASTER,
                1.5F, 0.75F + level.getRandom().nextFloat() * 0.5F);
        }}
        level.sendParticles(ParticleTypes.EXPLOSION_EMITTER, cloud.getX(), cloud.getY(),
            cloud.getZ(), 1, 0.0D, 0.0D, 0.0D, 0.0D);
        level.sendParticles(ParticleTypes.LARGE_SMOKE, cloud.getX(), cloud.getY(),
            cloud.getZ(), 80, 5.0D, 3.0D, 5.0D, 0.04D);
    }}

    private static void renderCore(ServerLevel level, AreaEffectCloud cloud, int age) {{
        double radius = 1.5D + Math.sin(age * 0.07D) * 0.4D;
        for (int index = 0; index < 6; index++) {{
            double angle = age * 0.09D + index * (Math.PI / 3.0D);
            level.sendParticles(ParticleTypes.END_ROD,
                cloud.getX() + Math.cos(angle) * radius,
                cloud.getY() + 0.4D + Math.sin(angle * 0.7D) * 0.8D,
                cloud.getZ() + Math.sin(angle) * radius,
                1, 0.0D, 0.0D, 0.0D, 0.0D);
        }}
    }}

    private static void play(ServerLevel level, BlockPos pos, ResourceLocation id,
            SoundSource category, float volume, float pitch) {{
        BuiltInRegistries.SOUND_EVENT.getOptional(id).ifPresent(sound ->
            level.playSound(null, pos, sound, category, volume, pitch));
    }}
}}
"#,
        package=package,
        damage_imports=damage_imports,
        life_imports=life_imports,
        entries=entries,
        inner_damage=inner_damage,
        outer_damage=outer_damage
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> LegacyMarkedBlockActionPlan {
        LegacyMarkedBlockActionPlan {
            registry_name: "nuclear_receiver".to_owned(),
            block_registry_name: "lostinfinity:nuclear_bomb".to_owned(),
            marker_count: 3,
            marker_x_prefix: "BombX".to_owned(),
            marker_y_prefix: "BombY".to_owned(),
            marker_z_prefix: "BombZ".to_owned(),
            marker_sentinel: -10,
            trace_distance: 60,
            placement_cooldown_millis: 150,
            detonation_cooldown_millis: 14_000,
            pull_ticks: 160,
            lifetime_ticks: 200,
            pull_box_radius: 32.0,
            pull_strength: 0.2,
            pull_sound_interval_ticks: 20,
            pull_sound_before_tick: 140,
            blast_box_radius: 60.0,
            blast_inner_radius: 15.0,
            inner_true_damage_multiplier: 2.0,
            outer_max_health_multiplier: 4.0,
            removed_lives: 8,
            placement_sound_registry_name: "minecraft:block.stone.place".to_owned(),
            detonation_sound_registry_name: "lostinfinity:generic_weapon_3".to_owned(),
            pull_sound_registry_name: "lostinfinity:generic_weapon_12".to_owned(),
            blast_sound_registry_name: "lostinfinity:deep_explosion".to_owned(),
        }
    }

    #[test]
    fn emits_three_marker_placement_and_delayed_nuclear_damage_runtime() {
        let java = generate_marked_block_actions_java("com.example", "lostinfinity", &[sample()], true, true);
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("PlayerInteractEvent.RightClickBlock"));
        assert!(java.contains("!player.level().isClientSide()"));
        assert!(java.contains("simpleBlockTrace") == false);
        assert!(java.contains("tracePosition(level, player, rule.traceDistance())"));
        assert!(java.contains("if (slot < 0)"));
        assert!(java.contains("level.setBlock(oldest, Blocks.AIR.defaultBlockState(), 3)"));
        assert!(java.contains("LegacyMarkedBlockActions.detonate"));
        assert!(java.contains("age > rule.pullTicks()"));
        assert!(java.contains("pullStrength()"));
        assert!(java.contains("target.getMaxHealth() * rule.innerTrueDamageMultiplier()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(attacker, target, 1, rule.outerMaxHealthMultiplier())"));
        assert!(java.contains("MultiLifeEvents.removeLives(target, rule.removedLives())"));
        assert!(java.contains("new AreaEffectCloud(level, x, y, z)"));
        assert!(java.contains("age > rule.lifetimeTicks()"));
        assert!(java.contains("ParticleTypes.EXPLOSION_EMITTER"));
    }

    #[test]
    fn does_not_reference_optional_combat_helpers_when_the_target_has_none() {
        let java = generate_marked_block_actions_java("com.example", "example", &[sample()], false, false);
        assert!(!java.contains("CombatDamage."));
        assert!(!java.contains("MultiLifeEvents."));
        assert!(java.contains("target.hurt(level.damageSources().magic()"));
    }
}
