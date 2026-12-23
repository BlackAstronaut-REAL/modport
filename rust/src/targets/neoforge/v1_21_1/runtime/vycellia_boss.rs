//! NeoForge runtime for Vycellia's timed Easy/Hard encounter stages.
use std::fs;
use std::path::Path;

use crate::mods::lost_infinity::vycellia_boss::NativeVycelliaBossPlan;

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

fn resource_location(registry_name: Option<&str>) -> String {
    registry_name.map(|value| {
        let path = value.rsplit_once(':').map(|(_, path)| path).unwrap_or(value);
        format!("ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, {:?})", path)
    }).unwrap_or_else(|| "null".to_owned())
}

pub fn generate_vycellia_boss_events_java(
    package: &str,
    plan: &NativeVycelliaBossPlan,
) -> String {
    let [min_x, min_y, min_z] = plan.arena_min;
    let [max_x, max_y, max_z] = plan.arena_max;
    let template = r#"package @PACKAGE@.combat;

import @PACKAGE@.NeoForgeMod;
import @PACKAGE@.registry.ModEntities;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.chat.Component;
import net.minecraft.ChatFormatting;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.monster.Spider;
import net.minecraft.world.entity.projectile.Projectile;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.tick.EntityTickEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class VycelliaBossEvents {
    private static final String EASY_KEY = "modport_vycellia_easy";
    private static final String STAGE_KEY = "modport_vycellia_stage";
    private static final String SCALE_KEY = "modport_vycellia_scale";
    private static final AABB ARENA = new AABB(
        @MIN_X@D, @MIN_Y@D, @MIN_Z@D, @MAX_X@D + 1.0D, @MAX_Y@D + 1.0D, @MAX_Z@D + 1.0D
    );
    private static final int EASY_WAVE = @EASY_WAVE@, EASY_WAVE_OFFSET = @EASY_WAVE_OFFSET@;
    private static final int EASY_STAGE = @EASY_STAGE@, EASY_BLAST = @EASY_BLAST@, EASY_GLOOM = @EASY_GLOOM@;
    private static final int HARD_WAVE = @HARD_WAVE@, HARD_WAVE_OFFSET = @HARD_WAVE_OFFSET@;
    private static final int HARD_STAGE = @HARD_STAGE@, HARD_BLAST = @HARD_BLAST@, HARD_GLOOM = @HARD_GLOOM@;
    private static final int INITIAL_SPIDERS_TICK = @INITIAL_TICK@, INITIAL_SPIDERS = @INITIAL_SPIDERS@;
    private static final int CLEAR_SPIDERS = @CLEAR_SPIDERS@, MINION_LIMIT = @MINION_LIMIT@;
    private static final int WAVE_MIN = @WAVE_MIN@, WAVE_RANDOM_BOUND = @WAVE_RANDOM_BOUND@;
    private static final boolean EASY_DEFAULT = @EASY_DEFAULT@;
    private static final ResourceLocation DEVIANT_SPIDER_ID = @DEVIANT_SPIDER@;
    private static final ResourceLocation DEVIANT_CAVE_SPIDER_ID = @DEVIANT_CAVE_SPIDER@;
    private static final ResourceLocation SPIDER_BLAST_ID = @SPIDER_BLAST@;
    private static final ResourceLocation GLOOM_SPELL_ID = @GLOOM_SPELL@;

    private VycelliaBossEvents() {}

    @SubscribeEvent
    public static void onEntityTick(EntityTickEvent.Post event) {
        Entity entity = event.getEntity();
        if (entity.level().isClientSide || entity.getType() != ModEntities.@ENTITY@.get()) return;
        if (entity instanceof Mob boss && entity.level() instanceof ServerLevel level) tickBoss(level, boss);
    }

    /** Exposed for recovered items/commands that switch the encounter difficulty. */
    public static void setEasyMode(Mob boss, boolean easy) {
        if (boss == null || boss.level().isClientSide) return;
        CompoundTag data = boss.getPersistentData();
        data.putBoolean(EASY_KEY, easy);
        data.putInt(STAGE_KEY, 0);
        data.putFloat(SCALE_KEY, 0.0F);
        boss.setNoGravity(false);
    }

    private static void tickBoss(ServerLevel level, Mob boss) {
        CompoundTag data = boss.getPersistentData();
        if (!data.contains(EASY_KEY)) data.putBoolean(EASY_KEY, EASY_DEFAULT);
        int tick = boss.tickCount;
        if (data.getBoolean(EASY_KEY)) tickEasy(level, boss, data, tick);
        else tickHard(level, boss, data, tick);
    }

    private static AABB arena(Mob boss) {
        return ARENA;
    }

    private static EntityType<?> entityType(ResourceLocation id) {
        return id == null ? null : BuiltInRegistries.ENTITY_TYPE.getOptional(id).orElse(null);
    }

    private static boolean isDeviantMinion(LivingEntity entity) {
        return (DEVIANT_SPIDER_ID != null
                    && BuiltInRegistries.ENTITY_TYPE.getOptional(DEVIANT_SPIDER_ID).orElse(null) == entity.getType())
            || (DEVIANT_CAVE_SPIDER_ID != null
                    && BuiltInRegistries.ENTITY_TYPE.getOptional(DEVIANT_CAVE_SPIDER_ID).orElse(null) == entity.getType());
    }

    private static void spawnMinionWave(ServerLevel level, Mob boss, boolean allowCaveSpiders, boolean announce) {
        if (entityType(DEVIANT_SPIDER_ID) == null && entityType(DEVIANT_CAVE_SPIDER_ID) == null) return;
        long active = level.getEntitiesOfClass(LivingEntity.class, arena(boss)).stream()
            .filter(VycelliaBossEvents::isDeviantMinion).count();
        if (active >= MINION_LIMIT) return;
        int count = WAVE_MIN + level.getRandom().nextInt(WAVE_RANDOM_BOUND);
        for (int index = 0; index < count; index++) {
            boolean cave = allowCaveSpiders && level.getRandom().nextBoolean();
            EntityType<?> type = cave ? entityType(DEVIANT_CAVE_SPIDER_ID) : entityType(DEVIANT_SPIDER_ID);
            if (type == null) type = entityType(DEVIANT_SPIDER_ID);
            if (type == null) type = entityType(DEVIANT_CAVE_SPIDER_ID);
            if (type == null) break;
            Entity minion = type.create(level);
            if (minion == null) continue;
            minion.moveTo(boss.getX(), boss.getY(), boss.getZ(), boss.getYRot(), boss.getXRot());
            level.addFreshEntity(minion);
        }
        if (announce) {
            for (Player player : level.getEntitiesOfClass(Player.class, arena(boss))) {
                player.sendSystemMessage(Component.literal(
                    "Vycellia: While my spiders live, I cannot die!"
                ).withStyle(ChatFormatting.DARK_AQUA));
            }
        }
    }

    private static void spawnInitialSpiders(ServerLevel level, Mob boss) {
        double centerX = (ARENA.minX + ARENA.maxX) * 0.5D;
        double centerY = ARENA.minY + 5.0D;
        double centerZ = (ARENA.minZ + ARENA.maxZ) * 0.5D;
        for (int index = 0; index < INITIAL_SPIDERS; index++) {
            Spider spider = EntityType.SPIDER.create(level);
            if (spider == null) continue;
            double x = centerX - 2.0D + level.getRandom().nextDouble() * 4.0D;
            double z = centerZ - 2.0D + level.getRandom().nextDouble() * 4.0D;
            spider.moveTo(x, centerY, z, boss.getYRot(), boss.getXRot());
            level.addFreshEntity(spider);
        }
    }

    private static void clearArenaSpiders(ServerLevel level, Mob boss) {
        for (Spider spider : level.getEntitiesOfClass(Spider.class, arena(boss))) spider.discard();
    }

    private static void fireBlast(ServerLevel level, Mob boss, float speed, boolean easy) {
        EntityType<?> type = entityType(SPIDER_BLAST_ID);
        if (type == null) return;
        double startX = (boss.getBoundingBox().minX + boss.getBoundingBox().maxX) * 0.5D;
        double startY = boss.getY() + boss.getBbHeight() * 0.5D + 0.5D;
        double startZ = (boss.getBoundingBox().minZ + boss.getBoundingBox().maxZ) * 0.5D;
        for (Player target : level.getEntitiesOfClass(Player.class, arena(boss))) {
            if (target.isSpectator() || target.isCreative()) continue;
            Vec3 center = target.getBoundingBox().getCenter();
            double dy = center.y - startY - (easy ? 0.0D : 3.0D);
            Entity shot = type.create(level);
            if (shot == null) continue;
            shot.moveTo(startX, startY, startZ, boss.getYRot(), boss.getXRot());
            double dx = target.getX() - startX;
            double dz = target.getZ() - startZ;
            if (shot instanceof Projectile projectile) {
                projectile.setOwner(boss);
                projectile.shoot(dx, dy, dz, speed, 0.0F);
            } else {
                shot.setDeltaMovement(new Vec3(dx, dy, dz).normalize().scale(speed));
            }
            level.addFreshEntity(shot);
        }
    }

    private static void fireGloom(ServerLevel level, Mob boss, float speed, float verticalVelocity) {
        EntityType<?> type = entityType(GLOOM_SPELL_ID);
        if (type == null) return;
        Entity shot = type.create(level);
        if (shot == null) return;
        shot.moveTo(boss.getX(), boss.getY(), boss.getZ(), boss.getYRot(), boss.getXRot());
        double dx = level.getRandom().nextDouble() - 0.5D;
        double dz = level.getRandom().nextDouble() - 0.5D;
        if (shot instanceof Projectile projectile) {
            projectile.setOwner(boss);
            projectile.shoot(dx, verticalVelocity, dz, speed, 0.0F);
        } else {
            shot.setDeltaMovement(new Vec3(dx, verticalVelocity, dz).normalize().scale(speed));
        }
        level.addFreshEntity(shot);
    }

    private static void tickEasy(ServerLevel level, Mob boss, CompoundTag data, int tick) {
        if (tick % EASY_WAVE == EASY_WAVE_OFFSET) spawnMinionWave(level, boss, false, true);
        if (tick % EASY_STAGE == 0) {
            int stage = data.getInt(STAGE_KEY) == 0 ? 1 : 0;
            data.putInt(STAGE_KEY, stage);
            boss.setNoGravity(stage == 1);
            return;
        }
        if (data.getInt(STAGE_KEY) == 0) {
            boss.setNoGravity(false);
            if (tick % EASY_BLAST == 0) fireBlast(level, boss, 1.5F, true);
        } else {
            boss.setNoGravity(true);
            Vec3 motion = boss.getDeltaMovement();
            boss.setDeltaMovement(motion.x, boss.getY() < 70.0D ? 0.1D : 0.0D, motion.z);
            boss.hasImpulse = true;
            if (tick % EASY_GLOOM == 0) fireGloom(level, boss, 1.0F, -0.1F);
        }
    }

    private static void tickHard(ServerLevel level, Mob boss, CompoundTag data, int tick) {
        int stage = data.getInt(STAGE_KEY);
        float scale = data.getFloat(SCALE_KEY);
        if (scale < 5.0F) {
            scale = Math.min(5.0F, scale + 0.05F);
            data.putFloat(SCALE_KEY, scale);
        } else if (stage == 0) {
            stage = 1;
            data.putInt(STAGE_KEY, stage);
        }
        if (stage == 0) {
            if (tick == INITIAL_SPIDERS_TICK) spawnInitialSpiders(level, boss);
            if (tick % CLEAR_SPIDERS == 0) clearArenaSpiders(level, boss);
            return;
        }
        if (tick % HARD_WAVE == HARD_WAVE_OFFSET) spawnMinionWave(level, boss, true, true);
        if (tick % HARD_STAGE == 0) {
            stage = stage == 1 ? 2 : 1;
            data.putInt(STAGE_KEY, stage);
            return;
        }
        if (stage == 1 && tick % HARD_BLAST == 0) fireBlast(level, boss, 2.5F, false);
        else if (stage == 2 && tick % HARD_GLOOM == 0) fireGloom(level, boss, 1.0F, 0.0F);
    }
}
"#;
    let replacements = [
        ("@PACKAGE@", package.to_owned()),
        ("@ENTITY@", entity_field(&plan.entity_registry_name)),
        ("@MIN_X@", min_x.to_string()),
        ("@MIN_Y@", min_y.to_string()),
        ("@MIN_Z@", min_z.to_string()),
        ("@MAX_X@", max_x.to_string()),
        ("@MAX_Y@", max_y.to_string()),
        ("@MAX_Z@", max_z.to_string()),
        ("@EASY_WAVE@", plan.easy_wave_interval_ticks.to_string()),
        ("@EASY_WAVE_OFFSET@", plan.easy_wave_offset_ticks.to_string()),
        ("@EASY_STAGE@", plan.easy_stage_interval_ticks.to_string()),
        ("@EASY_BLAST@", plan.easy_blast_interval_ticks.to_string()),
        ("@EASY_GLOOM@", plan.easy_gloom_interval_ticks.to_string()),
        ("@HARD_WAVE@", plan.hard_wave_interval_ticks.to_string()),
        ("@HARD_WAVE_OFFSET@", plan.hard_wave_offset_ticks.to_string()),
        ("@HARD_STAGE@", plan.hard_stage_interval_ticks.to_string()),
        ("@HARD_BLAST@", plan.hard_blast_interval_ticks.to_string()),
        ("@HARD_GLOOM@", plan.hard_gloom_interval_ticks.to_string()),
        ("@INITIAL_TICK@", plan.hard_initial_wave_tick.to_string()),
        ("@INITIAL_SPIDERS@", plan.hard_initial_spider_count.to_string()),
        ("@CLEAR_SPIDERS@", plan.hard_clear_spiders_interval_ticks.to_string()),
        ("@MINION_LIMIT@", plan.minion_limit.to_string()),
        ("@WAVE_MIN@", plan.minion_wave_minimum.to_string()),
        ("@WAVE_RANDOM_BOUND@", plan.minion_wave_random_bound.to_string()),
        ("@EASY_DEFAULT@", plan.easy_default.to_string()),
        ("@DEVIANT_SPIDER@", resource_location(plan.deviant_spider_registry_name.as_deref())),
        ("@DEVIANT_CAVE_SPIDER@", resource_location(plan.deviant_cave_spider_registry_name.as_deref())),
        ("@SPIDER_BLAST@", resource_location(plan.spider_blast_registry_name.as_deref())),
        ("@GLOOM_SPELL@", resource_location(plan.gloom_spell_registry_name.as_deref())),
    ];
    replacements.into_iter().fold(template.to_owned(), |source, (key, value)| {
        source.replace(key, &value)
    })
}

pub fn write_vycellia_boss_events_java(
    output_root: &Path,
    package: &str,
    plan: &NativeVycelliaBossPlan,
) -> anyhow::Result<Vec<String>> {
    let relative = format!(
        "src/main/java/{}/combat/VycelliaBossEvents.java",
        package.replace('.', "/")
    );
    let path = output_root.join(&relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, generate_vycellia_boss_events_java(package, plan))?;
    Ok(vec![relative])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> NativeVycelliaBossPlan {
        NativeVycelliaBossPlan {
            entity_registry_name: "lostinfinity:vycellia".to_owned(),
            arena_min: [-3, 60, -149],
            arena_max: [52, 85, -36],
            easy_default: true,
            easy_wave_interval_ticks: 500,
            easy_wave_offset_ticks: 250,
            easy_stage_interval_ticks: 350,
            easy_blast_interval_ticks: 30,
            easy_gloom_interval_ticks: 4,
            hard_wave_interval_ticks: 400,
            hard_wave_offset_ticks: 150,
            hard_stage_interval_ticks: 150,
            hard_blast_interval_ticks: 15,
            hard_gloom_interval_ticks: 3,
            hard_initial_wave_tick: 8,
            hard_initial_spider_count: 15,
            hard_clear_spiders_interval_ticks: 5,
            minion_limit: 15,
            minion_wave_minimum: 2,
            minion_wave_random_bound: 3,
            deviant_spider_registry_name: Some("lostinfinity:deviant_spider".to_owned()),
            deviant_cave_spider_registry_name: Some("lostinfinity:deviant_cave_spider".to_owned()),
            spider_blast_registry_name: Some("lostinfinity:spider_blast".to_owned()),
            gloom_spell_registry_name: Some("lostinfinity:gloom_spell".to_owned()),
        }
    }

    #[test]
    fn emits_vycellia_timed_stages_minion_waves_and_projectile_attacks() {
        let java = generate_vycellia_boss_events_java("com.example", &sample());
        assert!(java.contains("EntityTickEvent.Post"));
        assert!(java.contains("ModEntities.ENTITY_VYCELLIA.get()"));
        assert!(java.contains("data.putBoolean(EASY_KEY, EASY_DEFAULT)"));
        assert!(java.contains("if (tick % EASY_WAVE == EASY_WAVE_OFFSET)"));
        assert!(java.contains("if (tick % EASY_STAGE == 0)"));
        assert!(java.contains("if (tick % EASY_BLAST == 0)"));
        assert!(java.contains("if (tick % EASY_GLOOM == 0)"));
        assert!(java.contains("if (tick % HARD_WAVE == HARD_WAVE_OFFSET)"));
        assert!(java.contains("if (tick % HARD_STAGE == 0)"));
        assert!(java.contains("spawnMinionWave(level, boss, true, true)"));
        assert!(java.contains("int count = WAVE_MIN + level.getRandom().nextInt(WAVE_RANDOM_BOUND)"));
        assert!(java.contains("active >= MINION_LIMIT"));
        assert!(!java.contains("setInvisible("), "Vycellia's source switches gravity, not invisibility");
        assert!(java.contains("boss.setNoGravity(stage == 1)"));
        assert!(java.contains("data.putFloat(SCALE_KEY, scale);"));
        assert!(java.contains("@MAX_X@D + 1.0D, @MAX_Y@D + 1.0D, @MAX_Z@D + 1.0D"));
        assert!(java.contains("fireBlast(level, boss, 2.5F, false)"));
        assert!(java.contains("fireGloom(level, boss, 1.0F, -0.1F)"));
        assert!(java.contains("setEasyMode(Mob boss, boolean easy)"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, \"deviant_spider\")"));
    }
}
