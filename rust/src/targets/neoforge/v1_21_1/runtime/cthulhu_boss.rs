//! NeoForge 1.21.1 Cthulhu boss encounter and Rift Generator runtime.
use std::fs;
use std::path::Path;

use crate::mods::lost_infinity::cthulhu_boss::NativeCthulhuBossPlan;
use crate::targets::neoforge::v1_21_1::port::NativeBlockEntityPlan;

fn path(value: &str) -> &str {
    value.rsplit_once(':').map(|(_, path)| path).unwrap_or(value)
}

fn resource(value: Option<&str>) -> String {
    value.map(|value| format!(
        "ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, {:?})",
        path(value)
    )).unwrap_or_else(|| "null".to_owned())
}

fn item_field(value: &str) -> String {
    let mut field = String::from("ITEM_");
    let mut word_start = true;
    for ch in path(value).chars() {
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

pub fn generate_cthulhu_boss_events_java(
    package: &str,
    plan: &NativeCthulhuBossPlan,
    spawner_class: Option<&str>,
    boss_class: Option<&str>,
) -> String {
    let spawner_import = spawner_class.map(|class| format!(
        "import {package}.blockentity.{class};\n"
    )).unwrap_or_default();
    let animation_sync = boss_class.map(|class| format!(
        "        if (animation != 0 && boss instanceof {package}.entity.{class} cthulhu) cthulhu.modportSetCthulhuAnimation(animation, (int) level.getGameTime());\n"
    )).unwrap_or_default();
    let render_state_sync = boss_class.map(|class| format!(r#"
    private static void syncRenderState(Entity boss) {{
        if (boss instanceof {package}.entity.{class} cthulhu) {{
            CompoundTag data = boss.getPersistentData();
            cthulhu.modportSetCthulhuRenderState(
                data.getBoolean(ACTIVATED_KEY), data.getBoolean(BARRIER_KEY), phase(boss));
        }}
    }}
"#)).unwrap_or_else(|| "    private static void syncRenderState(Entity boss) { }\n".to_owned());
    let render_state_accessors = boss_class.map(|class| format!(r#"
    public static boolean isActivatedForRender(Entity boss) {{
        return boss instanceof {package}.entity.{class} cthulhu
            && cthulhu.modportIsCthulhuActivated();
    }}

    public static boolean isBarrierActiveForRender(Entity boss) {{
        return boss instanceof {package}.entity.{class} cthulhu
            && cthulhu.modportIsCthulhuBarrierActive();
    }}

    public static int phaseForRender(Entity boss) {{
        return boss instanceof {package}.entity.{class} cthulhu ? cthulhu.modportCthulhuPhase() : 1;
    }}
"#)).unwrap_or_else(|| r#"
    public static boolean isActivatedForRender(Entity boss) {
        return boss != null && boss.getPersistentData().getBoolean(ACTIVATED_KEY);
    }
    public static boolean isBarrierActiveForRender(Entity boss) {
        return boss != null && boss.getPersistentData().getBoolean(BARRIER_KEY);
    }
    public static int phaseForRender(Entity boss) {
        return boss == null ? 1 : phase(boss);
    }
"#.to_owned());
    let spawner_support = spawner_class.map(|class| format!(r#"
    private static boolean tileCanSpawn({class} tile) {{
        return tile != null && !tile.modportCthulhuSpawned()
            && tile.modportGetGuiInventory().getItem(0).getCount() >= 2;
    }}

    private static boolean spawnCthulhu(Level level, BlockPos origin) {{
        if (!(level instanceof ServerLevel serverLevel) || !isBlock(level, origin)) return false;
        BlockPos center = origin.relative(Direction.NORTH, 30);
        BlockPos east = center.relative(Direction.WEST, 30);
        BlockPos south = center.relative(Direction.NORTH, 30);
        BlockPos west = center.relative(Direction.EAST, 30);
        if (!isBlock(level, east) || !isBlock(level, south) || !isBlock(level, west)) return false;

        {class} eastTile = level.getBlockEntity(east) instanceof {class} tile ? tile : null;
        {class} southTile = level.getBlockEntity(south) instanceof {class} tile ? tile : null;
        {class} westTile = level.getBlockEntity(west) instanceof {class} tile ? tile : null;
        {class} originTile = level.getBlockEntity(origin) instanceof {class} tile ? tile : null;
        if (!tileCanSpawn(originTile) || !tileCanSpawn(eastTile)
                || !tileCanSpawn(southTile) || !tileCanSpawn(westTile)) return false;

        Direction mainFacing = level.getBlockState(origin).getValue(HorizontalDirectionalBlock.FACING);
        Direction eastFacing = level.getBlockState(east).getValue(HorizontalDirectionalBlock.FACING);
        Direction southFacing = level.getBlockState(south).getValue(HorizontalDirectionalBlock.FACING);
        Direction westFacing = level.getBlockState(west).getValue(HorizontalDirectionalBlock.FACING);
        if (mainFacing != Direction.NORTH || eastFacing != Direction.EAST
                || southFacing != Direction.SOUTH || westFacing != Direction.WEST) return false;

        EntityType<?> type = entityType(BOSS_ID);
        Entity boss = type == null ? null : type.create(serverLevel);
        if (boss == null) return false;
        boss.moveTo(center.getX() + 0.5D, center.getY(), center.getZ() + 0.5D, 0.0F, 0.0F);
        if (boss instanceof Mob mob) {{
            mob.setNoAi(true);
            mob.setNoGravity(true);
        }}
        serverLevel.addFreshEntity(boss);
        setBossAnimation(serverLevel, boss, 1);
        for ({class} tile : new {class}[] {{originTile, eastTile, southTile, westTile}}) {{
            tile.modportSetCthulhuSpawned(true);
            tile.setChanged();
        }}
        serverLevel.playSound(null, center, SoundEvents.END_PORTAL_SPAWN, SoundSource.BLOCKS, 2.0F, 1.0F);
        return true;
    }}

    public static void tickSpawner({class} tile) {{
        if (tile == null || tile.getLevel() == null || tile.getLevel().isClientSide) return;
        Level level = tile.getLevel();
        boolean wasBurning = tile.modportCthulhuBurnTime() > 0;
        if (wasBurning) tile.modportSetCthulhuBurnTime(tile.modportCthulhuBurnTime() - 1);
        boolean burning = tile.modportCthulhuBurnTime() > 0;

        BlockState state = tile.getBlockState();
        Direction facing = state.hasProperty(HorizontalDirectionalBlock.FACING)
            ? state.getValue(HorizontalDirectionalBlock.FACING) : Direction.DOWN;
        if (!tile.modportCthulhuSpawned() && tileCanSpawn(tile) && facing == Direction.NORTH) {{
            tile.modportSetCthulhuSpawned(spawnCthulhu(level, tile.getBlockPos()));
        }}

        ItemStack fuel = tile.modportGetGuiInventory().getItem(0);
        if (!burning && !fuel.isEmpty() && tile.modportCthulhuSpawned() && isEternoCell(fuel)) {{
            tile.modportSetCthulhuBurnTime(300);
            fuel.shrink(1);
            tile.modportGetGuiInventory().setItem(0, fuel.isEmpty() ? ItemStack.EMPTY : fuel);
            tile.setChanged();
        }}

        boolean nowBurning = tile.modportCthulhuBurnTime() > 0;
        if (wasBurning != nowBurning && tile.modportCthulhuSpawned() && !nowBurning) {{
            tile.modportSetCthulhuSpawned(false);
        }}
    }}
"#, class = class)).unwrap_or_default();

    let template = r#"package @PACKAGE@.combat;

import @PACKAGE@.NeoForgeMod;
import @PACKAGE@.registry.ModEntities;
@SPAWNER_IMPORT@
@BOSS_CLASS_IMPORT@
import net.minecraft.ChatFormatting;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.Holder;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.ListTag;
import io.netty.buffer.ByteBuf;
import net.minecraft.network.chat.Component;
import net.minecraft.network.codec.ByteBufCodecs;
import net.minecraft.network.codec.StreamCodec;
import net.minecraft.network.protocol.common.custom.CustomPacketPayload;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.server.level.ServerBossEvent;
import net.minecraft.world.BossEvent;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.Container;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LightningBolt;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.player.Player;
import java.util.List;
import java.util.UUID;
import java.util.Map;
import java.util.HashMap;
import java.util.HashSet;
import java.util.ArrayList;
import java.util.Set;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.projectile.Projectile;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.HorizontalDirectionalBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import net.neoforged.bus.api.EventPriority;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.network.PacketDistributor;
import net.neoforged.neoforge.network.event.RegisterPayloadHandlersEvent;
import net.neoforged.neoforge.network.handling.IPayloadContext;
import net.neoforged.neoforge.network.registration.PayloadRegistrar;
import net.neoforged.neoforge.event.entity.EntityLeaveLevelEvent;
import net.neoforged.neoforge.event.entity.living.LivingIncomingDamageEvent;
import net.neoforged.neoforge.event.entity.player.AttackEntityEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.tick.EntityTickEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class CthulhuBossEvents {
    private static final ResourceLocation BOSS_ID = @BOSS@;
    private static final ResourceLocation SPAWNER_BLOCK_ID = @SPAWNER_BLOCK@;
    private static final ResourceLocation ETERNO_CELL_ID = @FUEL_ITEM@;
    private static final ResourceLocation TURRET_ID = @TURRET@;
    private static final ResourceLocation CLOUD_ID = @CLOUD@;
    private static final ResourceLocation TENTACLE_ID = @TENTACLE@;
    private static final ResourceLocation PERSIST_TENTACLE_ID = @PERSIST_TENTACLE@;
    private static final ResourceLocation BEAM_ID = @BEAM@;
    private static final ResourceLocation BLACK_HOLE_ID = @BLACK_HOLE@;
    private static final ResourceLocation RIFT_ID = @RIFT@;
    private static final ResourceLocation HEALING_ORB_ID = @HEALING_ORB@;
    private static final ResourceLocation STATUE_ID = @STATUE@;
    private static final ResourceLocation DEATH_FX_ID = @DEATH_FX@;
    private static final ResourceLocation MISSILE_ID = @MISSILE@;
    private static final ResourceLocation METEOR_ID = @METEOR@;
    private static final ResourceLocation TURRET_BULLET_ID = @TURRET_BULLET@;
    private static final ResourceLocation SPEAR_ENTITY_ID = @SPEAR_ENTITY@;
    private static final ResourceLocation SPEAR_ITEM_ID = @SPEAR_ITEM@;
    private static final ResourceLocation SWORD_BALANCE_ID = @SWORD_BALANCE@;
    private static final ResourceLocation SWORD_WAR_ID = @SWORD_WAR@;
    private static final ResourceLocation SWORD_PEACE_ID = @SWORD_PEACE@;
    private static final ResourceLocation SWORD_UNCERTAINTY_ID = @SWORD_UNCERTAINTY@;
    private static final ResourceLocation PROTECTED_EFFECT_ID = @PROTECTED_EFFECT@;

    private static final String PHASE_KEY = "modport_cthulhu_phase";
    private static final String BARRIER_KEY = "modport_cthulhu_barrier";
    private static final String ACTIVATED_KEY = "modport_cthulhu_activated";
    private static final String ATTACK_KEY = "modport_cthulhu_attack";
    private static final String TIMER_KEY = "modport_cthulhu_attack_timer";
    private static final String CD_PREFIX = "modport_cthulhu_barrier_cd_";
    private static final String OWNER_KEY = "modport_cthulhu_owner";
    private static final String MINION_HIT_KEY = "modport_cthulhu_last_hit";
    private static final String SPEAR_TICK_KEY = "modport_cthulhu_spear_tick";
    private static final String STRIKE_LIST_KEY = "modport_cthulhu_strike_locations";
    private static final Map<UUID, ServerBossEvent> BOSS_BARS = new HashMap<>();

    private CthulhuBossEvents() {}

    public record BarrierSwingPayload(int hand) implements CustomPacketPayload {
        public static final Type<BarrierSwingPayload> TYPE = new Type<>(
            ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "cthulhu_barrier_swing"));
        public static final StreamCodec<ByteBuf, BarrierSwingPayload> STREAM_CODEC =
            StreamCodec.composite(ByteBufCodecs.VAR_INT, BarrierSwingPayload::hand, BarrierSwingPayload::new);
        @Override public Type<? extends CustomPacketPayload> type() { return TYPE; }
    }

    @EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD)
    public static final class PayloadRegistration {
        private PayloadRegistration() {}
        @SubscribeEvent
        public static void register(RegisterPayloadHandlersEvent event) {
            PayloadRegistrar registrar = event.registrar("1");
            registrar.playToServer(BarrierSwingPayload.TYPE, BarrierSwingPayload.STREAM_CODEC,
                CthulhuBossEvents::handleBarrierSwing);
        }
    }

    private static void handleBarrierSwing(BarrierSwingPayload payload, IPayloadContext context) {
        context.enqueueWork(() -> {
            if (!(context.player() instanceof ServerPlayer player) || !player.isAlive()) return;
            if (payload.hand() < 0 || payload.hand() >= InteractionHand.values().length) return;
            ItemStack held = player.getItemInHand(InteractionHand.values()[payload.hand()]);
            onBarrierSwordSwing(player, held);
        });
    }

    public static boolean isBarrierSword(ItemStack stack) {
        return swordIndex(stack) > 0;
    }

    /** Read the original EntityDataManager-compatible values replicated to all clients. */
@RENDER_STATE_ACCESSORS@
@RENDER_STATE_SYNC@

    private static boolean matches(Entity entity, ResourceLocation id) {
        return entity != null && id != null
            && id.equals(BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType()));
    }

    private static EntityType<?> entityType(ResourceLocation id) {
        return id == null ? null : BuiltInRegistries.ENTITY_TYPE.getOptional(id).orElse(null);
    }

    private static Entity spawn(ServerLevel level, ResourceLocation id, Entity owner,
            double x, double y, double z) {
        EntityType<?> type = entityType(id);
        if (type == null) return null;
        Entity child = type.create(level);
        if (child == null) return null;
        child.moveTo(x, y, z, level.getRandom().nextFloat() * 360.0F, 0.0F);
        child.getPersistentData().putUUID(OWNER_KEY, owner.getUUID());
        if (child instanceof Projectile projectile && owner != null) projectile.setOwner(owner);
        level.addFreshEntity(child);
        return child;
    }

    private static int countOwned(ServerLevel level, Entity owner, ResourceLocation id) {
        if (id == null) return 0;
        AABB search = owner.getBoundingBox().inflate(160.0D);
        return level.getEntitiesOfClass(Entity.class, search,
            entity -> matches(entity, id)
                && entity.getPersistentData().hasUUID(OWNER_KEY)
                && owner.getUUID().equals(entity.getPersistentData().getUUID(OWNER_KEY))).size();
    }

    private static List<Player> arenaPlayers(ServerLevel level, Entity boss) {
        return level.getEntitiesOfClass(Player.class, boss.getBoundingBox().inflate(96.0D),
            player -> !player.isSpectator());
    }

    private static void tellPlayers(ServerLevel level, Entity boss, String message, ChatFormatting color) {
        for (Player player : arenaPlayers(level, boss)) {
            player.sendSystemMessage(Component.literal(message).withStyle(color));
        }
    }

    private static void updateBossBar(ServerLevel level, Mob boss) {
        ServerBossEvent bar = BOSS_BARS.computeIfAbsent(boss.getUUID(), ignored ->
            new ServerBossEvent(Component.literal("Cthulhu"),
                BossEvent.BossBarColor.PURPLE, BossEvent.BossBarOverlay.PROGRESS));
        bar.setPlayBossMusic(true);
        bar.setDarkenScreen(true);
        bar.setCreateWorldFog(true);
        CompoundTag data = boss.getPersistentData();
        int maximum = 15000 + Math.max(0, data.getInt("modport_extra_lives"));
        int used = Math.max(0, data.getInt("modport_lives_used"));
        bar.setProgress(maximum <= 0 ? 0.0F
            : net.minecraft.util.Mth.clamp((float)(maximum - used) / (float)maximum, 0.0F, 1.0F));

        int completedSeals = 0;
        for (int slot = 1; slot <= 4; slot++) {
            if (cooldown(boss, slot) > 0) completedSeals++;
        }
        String label = data.getBoolean(BARRIER_KEY)
            ? "Cthulhu — Phase " + phase(boss) + " — seals " + completedSeals + "/4"
            : "Cthulhu — Phase " + phase(boss);
        bar.setName(Component.literal(label));

        Set<UUID> nearbyIds = new HashSet<>();
        for (ServerPlayer player : level.getEntitiesOfClass(ServerPlayer.class,
                boss.getBoundingBox().inflate(96.0D),
                candidate -> !candidate.isSpectator() && candidate.distanceToSqr(boss) <= 9216.0D)) {
            nearbyIds.add(player.getUUID());
            if (!bar.getPlayers().contains(player)) bar.addPlayer(player);
        }
        for (ServerPlayer player : new ArrayList<>(bar.getPlayers())) {
            if (!nearbyIds.contains(player.getUUID())) bar.removePlayer(player);
        }
    }

    private static void removeBossBar(Entity boss) {
        ServerBossEvent bar = BOSS_BARS.remove(boss.getUUID());
        if (bar != null) bar.removeAllPlayers();
    }

    private static void setBossAnimation(ServerLevel level, Entity boss, int animation) {
@ANIMATION_SYNC@
        double y = boss.getY() + boss.getBbHeight() * 0.5D;
        switch (animation) {
            case 1 -> level.sendParticles(ParticleTypes.REVERSE_PORTAL, boss.getX(), y, boss.getZ(),
                48, 2.0D, 3.0D, 2.0D, 0.04D);
            case 2 -> {
                level.sendParticles(ParticleTypes.END_ROD, boss.getX(), y, boss.getZ(),
                    64, 5.0D, 7.0D, 5.0D, 0.02D);
                level.sendParticles(ParticleTypes.SOUL_FIRE_FLAME, boss.getX(), y, boss.getZ(),
                    36, 4.0D, 6.0D, 4.0D, 0.01D);
            }
            case 3 -> level.sendParticles(ParticleTypes.ENCHANT, boss.getX(), y, boss.getZ(),
                48, 3.0D, 5.0D, 3.0D, 0.15D);
            case 4, 5 -> level.sendParticles(ParticleTypes.SOUL_FIRE_FLAME, boss.getX(), y, boss.getZ(),
                28, 2.5D, 3.5D, 2.5D, 0.03D);
            case 6 -> level.sendParticles(ParticleTypes.REVERSE_PORTAL, boss.getX(), y, boss.getZ(),
                80, 5.0D, 7.0D, 5.0D, 0.12D);
            default -> { }
        }
    }

    private static void playNear(ServerLevel level, Entity source, net.minecraft.sounds.SoundEvent sound,
            float volume, float pitch) {
        for (Player player : level.getEntitiesOfClass(Player.class, source.getBoundingBox().inflate(64.0D))) {
            level.playSound(null, player.blockPosition(), sound, SoundSource.HOSTILE, volume, pitch);
        }
    }

    private static int phase(Entity boss) {
        int value = boss.getPersistentData().getInt(PHASE_KEY);
        return value <= 0 ? 1 : Math.min(3, value);
    }

    private static int attack(Entity boss) {
        return Math.floorMod(boss.getPersistentData().getInt(ATTACK_KEY), 4);
    }

    private static int timer(Entity boss) {
        return Math.max(0, boss.getPersistentData().getInt(TIMER_KEY));
    }

    private static void setCooldown(Entity boss, int slot, int ticks) {
        boss.getPersistentData().putInt(CD_PREFIX + slot, Math.max(0, ticks));
    }

    private static int cooldown(Entity boss, int slot) {
        return boss.getPersistentData().getInt(CD_PREFIX + slot);
    }

    public static void onLifeConsumed(Entity entity, int livesUsed, int maximumLives) {
        if (!matches(entity, BOSS_ID) || maximumLives <= 0 || entity.level().isClientSide) return;
        CompoundTag data = entity.getPersistentData();
        double remaining = (double) Math.max(0, maximumLives - livesUsed) / (double) maximumLives;
        int current = phase(entity);
        if (!data.getBoolean(BARRIER_KEY) && current == 1 && remaining < 0.6666D) {
            data.putInt(PHASE_KEY, 2);
            if (entity.level() instanceof ServerLevel level) enableBarrier(level, entity, 2);
        } else if (!data.getBoolean(BARRIER_KEY) && current == 2 && remaining < 0.3333D) {
            data.putInt(PHASE_KEY, 3);
            if (entity.level() instanceof ServerLevel level) enableBarrier(level, entity, 3);
        }
    }

    public static void onFinalDeath(Entity entity) {
        if (!matches(entity, BOSS_ID) || !(entity.level() instanceof ServerLevel level)) return;
        setBossAnimation(level, entity, 6);
        removeBossBar(entity);
        clearOwnedMinions(level, entity);
        Entity death = spawn(level, DEATH_FX_ID, entity, entity.getX(), entity.getY() + entity.getBbHeight() * 0.5D, entity.getZ());
        if (death != null) death.getPersistentData().putBoolean("modport_cthulhu_death_fx", true);
    }

    private static void enableBarrier(ServerLevel level, Entity boss, int phase) {
        CompoundTag data = boss.getPersistentData();
        data.putBoolean(BARRIER_KEY, true);
        syncRenderState(boss);
        setBossAnimation(level, boss, 2);
        if (boss instanceof LivingEntity living && PROTECTED_EFFECT_ID != null) {
            ResourceKey<MobEffect> key = ResourceKey.create(Registries.MOB_EFFECT, PROTECTED_EFFECT_ID);
            level.registryAccess().registryOrThrow(Registries.MOB_EFFECT).getHolder(key).ifPresent(holder ->
                living.addEffect(new MobEffectInstance(holder, Integer.MAX_VALUE, 0, false, false, false)));
        }
        for (int i = 1; i <= 4; i++) setCooldown(boss, i, 0);
        playNear(level, boss, SoundEvents.ENDER_DRAGON_GROWL, 1.0F, 1.0F);
        knockbackWave(level, boss);
        spawnStatue(level, boss, 80.0D, phase == 2 ? 0 : 2);
        spawnStatue(level, boss, -80.0D, phase == 2 ? 1 : 3);
        tellPlayers(level, boss, "Cthulhu's barrier is active. Strike its four seals to break it.", ChatFormatting.DARK_PURPLE);
    }

    /** Starts the original Cthulhu encounter sequence for an admin-spawned boss. */
    public static void beginCommandFight(ServerLevel level, Entity boss) {
        if (level == null || boss == null || !matches(boss, BOSS_ID)) return;
        if (boss instanceof Mob mob) {
            mob.setNoAi(true);
            mob.setNoGravity(true);
        }
        syncRenderState(boss);
        setBossAnimation(level, boss, 1);
        level.playSound(null, boss.blockPosition(), SoundEvents.END_PORTAL_SPAWN,
            SoundSource.HOSTILE, 1.5F, 1.0F);
    }

    private static void spawnStatue(ServerLevel level, Entity boss, double offsetX, int type) {
        Entity statue = spawn(level, STATUE_ID, boss, boss.getX() + offsetX, boss.getY(), boss.getZ());
        if (statue != null) {
            statue.getPersistentData().putInt("modport_cthulhu_statue_type", type);
            statue.setNoGravity(true);
            if (statue instanceof Mob mob) mob.setNoAi(true);
        }
    }

    private static void disableBarrier(ServerLevel level, Entity boss) {
        boss.getPersistentData().putBoolean(BARRIER_KEY, false);
        syncRenderState(boss);
        setBossAnimation(level, boss, 3);
        if (boss instanceof LivingEntity living && PROTECTED_EFFECT_ID != null) {
            ResourceKey<MobEffect> key = ResourceKey.create(Registries.MOB_EFFECT, PROTECTED_EFFECT_ID);
            level.registryAccess().registryOrThrow(Registries.MOB_EFFECT).getHolder(key)
                .ifPresent(living::removeEffect);
        }
        for (int i = 1; i <= 4; i++) setCooldown(boss, i, 0);
        for (Entity statue : level.getEntitiesOfClass(Entity.class, boss.getBoundingBox().inflate(100.0D),
            entity -> matches(entity, STATUE_ID)
                && entity.getPersistentData().hasUUID(OWNER_KEY)
                && boss.getUUID().equals(entity.getPersistentData().getUUID(OWNER_KEY)))) {
            statue.discard();
        }
        playNear(level, boss, SoundEvents.ELDER_GUARDIAN_CURSE, 1.0F, 1.0F);
        tellPlayers(level, boss, "Cthulhu's barrier has fallen!", ChatFormatting.GOLD);
    }

    private static void decrementBarrier(ServerLevel level, Entity boss) {
        boolean complete = true;
        for (int i = 1; i <= 4; i++) {
            int ticks = cooldown(boss, i);
            if (ticks > 0) setCooldown(boss, i, ticks - 1);
            if (cooldown(boss, i) == 0) complete = false;
        }
        if (complete) disableBarrier(level, boss);
    }

    private static void barrierKnockback(ServerLevel level, Entity boss) {
        for (Player player : arenaPlayers(level, boss)) {
            double dx = player.getX() - boss.getX();
            double dz = player.getZ() - boss.getZ();
            double distance = Math.sqrt(dx * dx + dz * dz);
            if (distance < 47.8D && distance > 0.001D) {
                Vec3 push = new Vec3(dx / distance * 2.0D, 1.5D, dz / distance * 2.0D);
                player.setDeltaMovement(push);
                player.hasImpulse = true;
            }
        }
    }

    @SubscribeEvent
    public static void onEntityLeaveLevel(EntityLeaveLevelEvent event) {
        if (!event.getLevel().isClientSide && matches(event.getEntity(), BOSS_ID)) {
            removeBossBar(event.getEntity());
        }
    }

    @SubscribeEvent
    public static void onLivingIncomingDamage(LivingIncomingDamageEvent event) {
        LivingEntity target = event.getEntity();
        if (target.level().isClientSide) return;
        if (matches(target, STATUE_ID)) {
            event.setCanceled(true);
            return;
        }
        if (!matches(target, BOSS_ID)) return;
        if (target.getPersistentData().getBoolean(BARRIER_KEY)) {
            event.setCanceled(true);
            return;
        }
        Entity attacker = event.getSource().getEntity();
        if (attacker == null) attacker = event.getSource().getDirectEntity();
        if (attacker == null) return;
        Vec3 center = target.getBoundingBox().getCenter();
        if (center.distanceToSqr(attacker.position()) >= 4096.0D) {
            event.setCanceled(true);
        }
    }

    @SubscribeEvent
    public static void onAttackEntity(AttackEntityEvent event) {
        Player player = event.getEntity();
        ItemStack mainHand = player.getMainHandItem();
        ItemStack offHand = player.getOffhandItem();
        if (swordIndex(mainHand) > 0) onBarrierSwordSwing(player, mainHand);
        else onBarrierSwordSwing(player, offHand);
    }

    @SubscribeEvent
    public static void onLeftClickBlock(PlayerInteractEvent.LeftClickBlock event) {
        onBarrierSwordSwing(event.getEntity(), event.getItemStack());
    }

    private static void onBarrierSwordSwing(Player player, ItemStack held) {
        if (player.level().isClientSide || !(player.level() instanceof ServerLevel level)) return;
        int index = swordIndex(held);
        if (index < 1) return;
        for (Entity boss : level.getEntitiesOfClass(Entity.class, player.getBoundingBox().inflate(56.0D),
            entity -> matches(entity, BOSS_ID))) {
            if (phase(boss) != 3 || !boss.getPersistentData().getBoolean(BARRIER_KEY)) continue;
            // The legacy check measures the player's horizontal position at the
            // boss's Y level, so terrain elevation does not change the seal radius.
            double dx = player.getX() - boss.getX();
            double dz = player.getZ() - boss.getZ();
            double distance = Math.sqrt(dx * dx + dz * dz);
            if (distance >= 48.0D && distance <= 52.0D && cooldown(boss, index) == 0) {
                setCooldown(boss, index, 20);
                level.sendParticles(ParticleTypes.END_ROD, player.getX(), player.getY() + 1.0D,
                    player.getZ(), 18, 0.45D, 0.6D, 0.45D, 0.02D);
                level.playSound(null, player.blockPosition(), SoundEvents.SHIELD_BLOCK, SoundSource.PLAYERS,
                    1.0F, 0.8F + level.getRandom().nextFloat() * 0.4F);
                tellPlayers(level, boss, "Seal " + index + " has been struck.", ChatFormatting.LIGHT_PURPLE);
                return;
            }
        }
    }

    private static int swordIndex(ItemStack stack) {
        if (isItem(stack, SWORD_BALANCE_ID)) return 1;
        if (isItem(stack, SWORD_WAR_ID)) return 2;
        if (isItem(stack, SWORD_PEACE_ID)) return 3;
        if (isItem(stack, SWORD_UNCERTAINTY_ID)) return 4;
        return 0;
    }

    private static boolean isItem(ItemStack stack, ResourceLocation itemId) {
        return itemId != null && !stack.isEmpty()
            && itemId.equals(BuiltInRegistries.ITEM.getKey(stack.getItem()));
    }

    @SubscribeEvent
    public static void onEntityTick(EntityTickEvent.Post event) {
        Entity entity = event.getEntity();
        if (matches(entity, BOSS_ID)) {
            @CLIENT_PART_UPDATE@
        }
        if (entity.level().isClientSide || !(entity.level() instanceof ServerLevel level)) return;
        if (matches(entity, BOSS_ID) && entity instanceof Mob boss) tickBoss(level, boss);
        else if (matches(entity, TURRET_ID)) tickTurret(level, entity);
        else if (matches(entity, TENTACLE_ID)) tickTentacle(level, entity, false);
        else if (matches(entity, PERSIST_TENTACLE_ID)) tickTentacle(level, entity, true);
        else if (matches(entity, CLOUD_ID)) tickCloud(level, entity);
        else if (matches(entity, BLACK_HOLE_ID)) tickBlackHole(level, entity);
        else if (matches(entity, HEALING_ORB_ID)) tickHealingOrb(level, entity);
        else if (matches(entity, SPEAR_ENTITY_ID)) tickSpearBarrier(level, entity);
    }

    private static void tickBoss(ServerLevel level, Mob boss) {
        CompoundTag data = boss.getPersistentData();
        syncRenderState(boss);
        boss.setNoAi(true);
        boss.setNoGravity(true);
        boss.setDeltaMovement(Vec3.ZERO);
        updateBossBar(level, boss);
        if (!data.getBoolean(ACTIVATED_KEY)) {
            if (boss.tickCount >= 280) {
                data.putBoolean(ACTIVATED_KEY, true);
                syncRenderState(boss);
                setBossAnimation(level, boss, 0);
                tellPlayers(level, boss, "The Rift has awakened Cthulhu.", ChatFormatting.DARK_PURPLE);
                playNear(level, boss, SoundEvents.ENDER_DRAGON_GROWL, 1.75F, 0.8F);
            } else {
                return;
            }
        }

        decrementBarrier(level, boss);
        if (data.getBoolean(BARRIER_KEY)) {
            barrierKnockback(level, boss);
            return;
        }

        if (boss.tickCount % 140 == 0) {
            playNear(level, boss, SoundEvents.ELDER_GUARDIAN_AMBIENT, 1.0F, 0.8F + level.getRandom().nextFloat() * 0.4F);
        }
        if (boss.tickCount % 4 == 1) punishDistantPlayers(level, boss);
        int stage = phase(boss);
        int currentAttack = attack(boss);
        int time = timer(boss) + 1;

        if (time == 1) setBossAnimation(level, boss, (currentAttack & 1) == 0 ? 4 : 5);
        runPhaseOne(level, boss, currentAttack, time);
        if (stage >= 2) runPhaseTwo(level, boss, currentAttack, time);
        if (stage >= 3) runPhaseThree(level, boss, currentAttack, time);

        int duration = switch (currentAttack) {
            case 0 -> stage == 1 ? 60 : stage == 2 ? 200 : 300;
            case 1 -> stage == 1 ? 150 : stage == 2 ? 200 : 300;
            case 2 -> 100;
            default -> 400;
        };
        if (time >= duration) {
            data.putInt(ATTACK_KEY, (currentAttack + 1) % 4);
            data.putInt(TIMER_KEY, 0);
            boss.setNoAi(true);
        } else {
            data.putInt(TIMER_KEY, time);
        }
    }

    private static void punishDistantPlayers(ServerLevel level, Mob boss) {
        for (Player player : level.players()) {
            double distance = player.distanceToSqr(boss);
            if (distance > 4096.0D && distance <= 10000.0D && !player.isSpectator()) {
                player.hurt(level.damageSources().magic(), player.getMaxHealth() * 0.05F);
            }
        }
    }

    private static void runPhaseOne(ServerLevel level, Mob boss, int attack, int tick) {
        switch (attack) {
            case 0 -> { if (tick == 1) knockbackWave(level, boss); }
            case 1 -> {
                if (tick % 5 == 1 && tick <= 101) {
                    float size = 3.0F + level.getRandom().nextFloat() * (4.0F + phase(boss) * 0.75F);
                    Entity tentacle = spawn(level, TENTACLE_ID, boss,
                        boss.getX() + random(level, 64.0D),
                        boss.getY() + boss.getBbHeight() * 0.5D + random(level, 10.0D),
                        boss.getZ() + random(level, 64.0D));
                    if (tentacle != null) tentacle.getPersistentData().putFloat("modport_cthulhu_size", size);
                }
            }
            case 2 -> {
                if (tick % 15 == 0 && tick <= 45 && countOwned(level, boss, TURRET_ID) < 5) {
                    Entity turret = spawn(level, TURRET_ID, boss, boss.getX(),
                        boss.getY() + boss.getBbHeight() * 0.5D, boss.getZ());
                    if (turret != null) turret.setDeltaMovement(random(level, 1.0D) * 5.0D, 0.0D,
                        random(level, 1.0D) * 5.0D);
                }
            }
            case 3 -> {
                if (tick % 10 == 0 && countOwned(level, boss, MISSILE_ID) < 50) {
                    Player target = randomPlayer(level, boss);
                    if (target != null) {
                        Entity missile = spawn(level, MISSILE_ID, boss,
                            boss.getX() + random(level, 24.0D), boss.getY(), boss.getZ() + random(level, 24.0D));
                        launch(missile, boss, target.position().subtract(missile.position()), 2.0F, 0.0F);
                    }
                }
            }
            default -> {}
        }
    }

    private static void runPhaseTwo(ServerLevel level, Mob boss, int attack, int tick) {
        switch (attack) {
            case 0 -> tickLightning(level, boss, tick);
            case 1 -> {
                if (tick == 1 && countOwned(level, boss, RIFT_ID) < 10) {
                    int count = 4 + level.getRandom().nextInt(5);
                    for (int index = 0; index < count && countOwned(level, boss, RIFT_ID) < 10; index++) {
                        BlockPos ground = level.getHeightmapPos(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES,
                            new BlockPos(boss.getX() + random(level, 50.0D), 0, boss.getZ() + random(level, 50.0D)));
                        spawn(level, RIFT_ID, boss, ground.getX() + 0.5D, ground.getY() + 5 + level.getRandom().nextInt(25),
                            ground.getZ() + 0.5D);
                    }
                }
            }
            case 2 -> {
                if (tick == 1 && countOwned(level, boss, HEALING_ORB_ID) < 3) {
                    int count = 2 + level.getRandom().nextInt(2);
                    for (int index = 0; index < count && countOwned(level, boss, HEALING_ORB_ID) < 3; index++) {
                        spawn(level, HEALING_ORB_ID, boss, boss.getX() + random(level, 24.0D),
                            boss.getY() + boss.getBbHeight() * 0.5D, boss.getZ() + random(level, 24.0D));
                    }
                }
            }
            case 3 -> {
                if (tick < 200) {
                    Player target = randomPlayer(level, boss);
                    if (target != null) {
                        Entity beam = spawn(level, BEAM_ID, boss,
                            boss.getX() + random(level, 48.0D),
                            boss.getY() + boss.getBbHeight() * 0.5D + random(level, boss.getBbHeight() * 0.5D),
                            boss.getZ() + random(level, 48.0D));
                        if (beam != null) launch(beam, boss,
                            target.position().subtract(beam.position()).add(random(level, 10.0D), random(level, 10.0D), random(level, 10.0D)),
                            1.5F, 0.0F);
                    }
                }
            }
            default -> {}
        }
    }

    private static void runPhaseThree(ServerLevel level, Mob boss, int attack, int tick) {
        switch (attack) {
            case 0 -> {
                if (countOwned(level, boss, CLOUD_ID) < 5) {
                    List<Player> candidates = arenaPlayers(level, boss);
                    for (Player player : candidates) {
                        if (countOwnedTarget(level, boss, CLOUD_ID, player.getUUID()) == 0) {
                            Entity cloud = spawn(level, CLOUD_ID, boss, boss.getX(), boss.getY() + boss.getBbHeight() * 0.5D, boss.getZ());
                            if (cloud != null) cloud.getPersistentData().putUUID("modport_cthulhu_target", player.getUUID());
                            if (countOwned(level, boss, CLOUD_ID) >= 5) break;
                        }
                    }
                }
            }
            case 1 -> {
                int tentacles = countOwned(level, boss, PERSIST_TENTACLE_ID);
                int maximum = 8 + tentacles * 2;
                if (tick % 40 == 1 && countOwned(level, boss, BLACK_HOLE_ID) < maximum) {
                    int count = 1 + level.getRandom().nextInt(3) + tentacles * 2;
                    for (int index = 0; index < count && countOwned(level, boss, BLACK_HOLE_ID) < maximum; index++) {
                        BlockPos ground = level.getHeightmapPos(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES,
                            new BlockPos(boss.getX() + random(level, 50.0D), 0, boss.getZ() + random(level, 50.0D)));
                        spawn(level, BLACK_HOLE_ID, boss, ground.getX() + 0.5D,
                            ground.getY() + 5 + level.getRandom().nextInt(25), ground.getZ() + 0.5D);
                    }
                }
            }
            case 2 -> {
                if (tick == 1) {
                    for (int index = 0; index < 2 && countOwned(level, boss, PERSIST_TENTACLE_ID) < 2; index++) {
                        spawn(level, PERSIST_TENTACLE_ID, boss,
                            boss.getX() + random(level, 64.0D), boss.getY() + random(level, 10.0D),
                            boss.getZ() + random(level, 64.0D));
                    }
                }
            }
            case 3 -> {
                if (tick % 20 == 1 && tick <= 101) {
                    for (int index = 0; index < 3; index++) {
                        double dx = random(level, 48.0D);
                        double dz = random(level, 48.0D);
                        BlockPos ground = level.getHeightmapPos(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES,
                            new BlockPos(boss.getX() + dx, 0, boss.getZ() + dz));
                        Entity meteor = spawn(level, METEOR_ID, boss, ground.getX() + 64.0D,
                            ground.getY() + 128.0D, ground.getZ() + 64.0D);
                        launch(meteor, boss, new Vec3(-1.0D, -2.0D, -1.0D), 3.0F, 0.0F);
                    }
                }
            }
            default -> {}
        }
    }

    private static void tickLightning(ServerLevel level, Mob boss, int tick) {
        if (tick % 40 == 1) {
            ListTag marks = new ListTag();
            List<Player> players = arenaPlayers(level, boss);
            int count = players.isEmpty() ? 3 + level.getRandom().nextInt(4)
                : 1 + level.getRandom().nextInt(Math.max(1, players.size()));
            for (int index = 0; index < count; index++) {
                Player target = players.isEmpty() ? null : players.get(index % players.size());
                double x = target == null ? boss.getX() + random(level, 50.0D)
                    : target.getX() + random(level, 5.0D);
                double z = target == null ? boss.getZ() + random(level, 50.0D)
                    : target.getZ() + random(level, 5.0D);
                BlockPos ground = level.getHeightmapPos(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES,
                    new BlockPos(x, 0, z));
                addStrikeMark(marks, ground.getX(), ground.getY() + 5 + level.getRandom().nextInt(20), ground.getZ());
                for (int child = 0; child < 3; child++) {
                    double childX = x + random(level, 10.0D);
                    double childZ = z + random(level, 10.0D);
                    BlockPos childGround = level.getHeightmapPos(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES,
                        new BlockPos(childX, 0, childZ));
                    addStrikeMark(marks, childGround.getX(), childGround.getY() + 5 + level.getRandom().nextInt(20), childGround.getZ());
                }
            }
            boss.getPersistentData().put(STRIKE_LIST_KEY, marks);
        }
        ListTag marks = boss.getPersistentData().getList(STRIKE_LIST_KEY, 10);
        if (tick % 40 > 0 && tick % 40 <= 25 && tick % 4 == 1) {
            for (int i = 0; i < marks.size(); i++) {
                CompoundTag mark = marks.getCompound(i);
                level.sendParticles(ParticleTypes.ELECTRIC_SPARK,
                    mark.getInt("x") + 0.5D, mark.getInt("y") + 2.5D, mark.getInt("z") + 0.5D,
                    8, 0.5D, 2.5D, 0.5D, 0.0D);
            }
        } else if (tick % 40 == 31) {
            for (int i = 0; i < marks.size(); i++) {
                CompoundTag mark = marks.getCompound(i);
                int x = mark.getInt("x"), y = mark.getInt("y"), z = mark.getInt("z");
                LightningBolt bolt = EntityType.LIGHTNING_BOLT.create(level);
                if (bolt != null) {
                    bolt.moveTo(x + 0.5D, y, z + 0.5D);
                    bolt.setVisualOnly(false);
                    level.addFreshEntity(bolt);
                }
                for (Player player : level.getEntitiesOfClass(Player.class,
                    new AABB(x - 5, y - 5, z - 5, x + 6, y + 6, z + 6))) {
                    player.hurt(level.damageSources().magic(), player.getMaxHealth() * 0.3F);
                    player.setRemainingFireTicks(200);
                }
            }
            boss.getPersistentData().remove(STRIKE_LIST_KEY);
        }
    }

    private static void addStrikeMark(ListTag list, int x, int y, int z) {
        CompoundTag mark = new CompoundTag();
        mark.putInt("x", x); mark.putInt("y", y); mark.putInt("z", z);
        list.add(mark);
    }

    private static void knockbackWave(ServerLevel level, Entity boss) {
        for (Player player : arenaPlayers(level, boss)) {
            Vec3 direction = player.position().subtract(boss.position());
            double length = Math.max(0.001D, direction.horizontalDistance());
            int bonus = 1 + countOwned(level, boss, PERSIST_TENTACLE_ID);
            player.setDeltaMovement(direction.x / length * 8.0D * bonus, 4.5D * bonus,
                direction.z / length * 8.0D * bonus);
            player.hasImpulse = true;
        }
    }

    private static void tickTurret(ServerLevel level, Entity turret) {
        if (turret.tickCount % 4 != 0 || TURRET_BULLET_ID == null) return;
        Player target = nearestPlayer(level, turret, 32.0D);
        if (target == null) return;
        Entity bullet = spawn(level, TURRET_BULLET_ID, turret, turret.getX(), turret.getY(), turret.getZ());
        launch(bullet, turret, target.getBoundingBox().getCenter().subtract(turret.position()), 2.0F, 0.0F);
    }

    private static void tickTentacle(ServerLevel level, Entity tentacle, boolean persistent) {
        if (!persistent && tentacle.tickCount > 280) {
            tentacle.discard();
            return;
        }
        if (persistent && tentacle.tickCount % 600 == 0) {
            double x = tentacle.getX() + random(level, 64.0D);
            double z = tentacle.getZ() + random(level, 64.0D);
            tentacle.setPos(x, level.getHeight(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES,
                net.minecraft.util.Mth.floor(x), net.minecraft.util.Mth.floor(z)), z);
        }
        if (tentacle.tickCount % 8 != 0) return;
        for (Player player : level.getEntitiesOfClass(Player.class, tentacle.getBoundingBox().inflate(0.5D))) {
            long last = tentacle.getPersistentData().getLong(MINION_HIT_KEY);
            if (tentacle.tickCount - last < 8) continue;
            tentacle.getPersistentData().putLong(MINION_HIT_KEY, tentacle.tickCount);
            player.hurt(level.damageSources().magic(), player.getMaxHealth() * 0.5F);
            break;
        }
    }

    private static void tickCloud(ServerLevel level, Entity cloud) {
        UUID targetId = cloud.getPersistentData().hasUUID("modport_cthulhu_target")
            ? cloud.getPersistentData().getUUID("modport_cthulhu_target") : null;
        Player target = targetId == null ? nearestPlayer(level, cloud, 40.0D) : level.getPlayerByUUID(targetId);
        if (target == null || !target.isAlive()) return;
        Vec3 direction = target.getBoundingBox().getCenter().subtract(cloud.position());
        if (direction.lengthSqr() > 1.0D) {
            cloud.setDeltaMovement(direction.normalize().scale(0.15D));
            cloud.hasImpulse = true;
        }
        if (cloud.tickCount % 20 == 0 && cloud.distanceToSqr(target) < 16.0D) {
            target.hurt(level.damageSources().magic(), 2.0F);
            target.addEffect(new net.minecraft.world.effect.MobEffectInstance(
                net.minecraft.world.effect.MobEffects.POISON, 100, 0));
        }
    }

    private static void tickBlackHole(ServerLevel level, Entity hole) {
        if (hole.tickCount % 2 != 0) return;
        for (Entity target : level.getEntitiesOfClass(Entity.class, hole.getBoundingBox().inflate(16.0D),
            candidate -> candidate != hole && !(candidate instanceof Player player && player.isSpectator()))) {
            Vec3 pull = hole.position().subtract(target.position());
            double distance = Math.max(1.0D, pull.length());
            if (distance > 1.0D) {
                target.setDeltaMovement(target.getDeltaMovement().add(pull.scale(0.08D / distance)));
                target.hasImpulse = true;
            }
            if (target instanceof Player player && hole.tickCount % 20 == 0) {
                player.hurt(level.damageSources().magic(), 1.0F);
            }
        }
    }

    private static void tickHealingOrb(ServerLevel level, Entity orb) {
        UUID ownerId = orb.getPersistentData().hasUUID(OWNER_KEY)
            ? orb.getPersistentData().getUUID(OWNER_KEY) : null;
        if (ownerId == null) return;
        Entity owner = level.getEntity(ownerId);
        if (owner instanceof LivingEntity living && living.isAlive()
            && living.distanceToSqr(orb) < 16.0D) {
            living.heal(Math.max(1.0F, living.getMaxHealth() * 0.05F));
            orb.discard();
        }
    }

    private static void tickSpearBarrier(ServerLevel level, Entity spear) {
        if (SPEAR_ITEM_ID == null) return;
        Player owner = level.getEntitiesOfClass(Player.class, spear.getBoundingBox().inflate(6.0D),
            player -> isItem(player.getMainHandItem(), SPEAR_ITEM_ID)
                || isItem(player.getOffhandItem(), SPEAR_ITEM_ID)).stream().findFirst().orElse(null);
        if (owner == null) return;
        for (Entity boss : level.getEntitiesOfClass(Entity.class, owner.getBoundingBox().inflate(56.0D),
            entity -> matches(entity, BOSS_ID) && phase(entity) == 2
                && entity.getPersistentData().getBoolean(BARRIER_KEY))) {
            double dx = owner.getX() - boss.getX(), dz = owner.getZ() - boss.getZ();
            double radial = Math.sqrt(dx * dx + dz * dz);
            if (radial < 48.0D || radial > 52.0D) continue;
            int ticks = spear.getPersistentData().getInt(SPEAR_TICK_KEY) + 1;
            spear.getPersistentData().putInt(SPEAR_TICK_KEY, ticks);
            if (ticks >= 40) {
                for (int slot = 1; slot <= 4; slot++) setCooldown(boss, slot, 100);
                spear.getPersistentData().putInt(SPEAR_TICK_KEY, 0);
            }
            return;
        }
        spear.getPersistentData().putInt(SPEAR_TICK_KEY, 0);
    }

    private static void clearOwnedMinions(ServerLevel level, Entity boss) {
        for (Entity entity : level.getEntitiesOfClass(Entity.class, boss.getBoundingBox().inflate(160.0D),
            candidate -> candidate.getPersistentData().hasUUID(OWNER_KEY)
                && boss.getUUID().equals(candidate.getPersistentData().getUUID(OWNER_KEY)))) {
            entity.discard();
        }
    }

    private static Player randomPlayer(ServerLevel level, Entity source) {
        List<Player> candidates = arenaPlayers(level, source).stream()
            .filter(player -> !player.isCreative()).toList();
        return candidates.isEmpty() ? null : candidates.get(level.getRandom().nextInt(candidates.size()));
    }

    private static Player nearestPlayer(ServerLevel level, Entity source, double range) {
        return level.getEntitiesOfClass(Player.class, source.getBoundingBox().inflate(range),
            player -> player.isAlive() && !player.isCreative() && !player.isSpectator())
            .stream().min(java.util.Comparator.comparingDouble(source::distanceToSqr)).orElse(null);
    }

    private static int countOwnedTarget(ServerLevel level, Entity boss, ResourceLocation id, UUID target) {
        if (id == null) return 0;
        return level.getEntitiesOfClass(Entity.class, boss.getBoundingBox().inflate(160.0D),
            entity -> matches(entity, id)
                && entity.getPersistentData().hasUUID(OWNER_KEY)
                && boss.getUUID().equals(entity.getPersistentData().getUUID(OWNER_KEY))
                && entity.getPersistentData().hasUUID("modport_cthulhu_target")
                && target.equals(entity.getPersistentData().getUUID("modport_cthulhu_target"))).size();
    }

    private static void launch(Entity projectile, Entity owner, Vec3 direction, float speed, float inaccuracy) {
        if (projectile == null) return;
        if (projectile instanceof Projectile arrow) {
            arrow.setOwner(owner);
            arrow.shoot(direction.x, direction.y, direction.z, speed, inaccuracy);
        } else if (direction.lengthSqr() > 0.0001D) {
            projectile.setDeltaMovement(direction.normalize().scale(speed));
            projectile.hasImpulse = true;
        }
    }

    private static double random(ServerLevel level, double magnitude) {
        return (level.getRandom().nextDouble() - 0.5D) * 2.0D * magnitude;
    }

    private static boolean isEternoCell(ItemStack stack) {
        return isItem(stack, ETERNO_CELL_ID);
    }

    private static boolean isItem(ItemStack stack, ResourceLocation id) {
        return id != null && !stack.isEmpty()
            && id.equals(BuiltInRegistries.ITEM.getKey(stack.getItem()));
    }

    private static boolean isBlock(Level level, BlockPos pos) {
        return SPAWNER_BLOCK_ID != null
            && SPAWNER_BLOCK_ID.equals(BuiltInRegistries.BLOCK.getKey(level.getBlockState(pos).getBlock()));
    }

    @SPAWNER_SUPPORT@


}
"#;

    let substitutions = [
        ("@PACKAGE@", package.to_owned()),
        ("@SPAWNER_IMPORT@", spawner_import),
        ("@BOSS_CLASS_IMPORT@", String::new()),
        ("@ANIMATION_SYNC@", animation_sync),
        ("@RENDER_STATE_ACCESSORS@", render_state_accessors),
        ("@RENDER_STATE_SYNC@", render_state_sync),
        ("@CLIENT_PART_UPDATE@", boss_class.map(|class| format!(
            "if (entity instanceof {package}.entity.{class} cthulhu) cthulhu.modportUpdateCthulhuParts();"
        )).unwrap_or_default()),
        ("@SPAWNER_SUPPORT@", spawner_support),
        ("@BOSS@", resource(Some(&plan.entity_registry_name))),
        ("@SPAWNER_BLOCK@", resource(plan.spawner_block_registry_name.as_deref())),
        ("@FUEL_ITEM@", resource(plan.fuel_item_registry_name.as_deref())),
        ("@TURRET@", resource(plan.turret_registry_name.as_deref())),
        ("@CLOUD@", resource(plan.cloud_registry_name.as_deref())),
        ("@TENTACLE@", resource(plan.tentacle_registry_name.as_deref())),
        ("@PERSIST_TENTACLE@", resource(plan.persistent_tentacle_registry_name.as_deref())),
        ("@BEAM@", resource(plan.beam_registry_name.as_deref())),
        ("@BLACK_HOLE@", resource(plan.black_hole_registry_name.as_deref())),
        ("@RIFT@", resource(plan.rift_registry_name.as_deref())),
        ("@HEALING_ORB@", resource(plan.healing_orb_registry_name.as_deref())),
        ("@STATUE@", resource(plan.statue_registry_name.as_deref())),
        ("@DEATH_FX@", resource(plan.death_fx_registry_name.as_deref())),
        ("@MISSILE@", resource(plan.missile_registry_name.as_deref())),
        ("@METEOR@", resource(plan.meteor_registry_name.as_deref())),
        ("@TURRET_BULLET@", resource(plan.turret_bullet_registry_name.as_deref())),
        ("@SPEAR_ENTITY@", resource(plan.spear_entity_registry_name.as_deref())),
        ("@SPEAR_ITEM@", resource(plan.spear_item_registry_name.as_deref())),
        ("@SWORD_BALANCE@", resource(plan.sword_balance_item_registry_name.as_deref())),
        ("@SWORD_WAR@", resource(plan.sword_war_item_registry_name.as_deref())),
        ("@SWORD_PEACE@", resource(plan.sword_peace_item_registry_name.as_deref())),
        ("@SWORD_UNCERTAINTY@", resource(plan.sword_uncertainty_item_registry_name.as_deref())),
        ("@PROTECTED_EFFECT@", resource(plan.protected_effect_registry_name.as_deref())),
    ];
    substitutions.into_iter().fold(template.to_owned(), |source, (key, value)| source.replace(key, &value))
}



fn write_cthulhu_part_java(
    output_root: &Path,
    package: &str,
    boss_class: &str,
) -> anyhow::Result<Vec<String>> {
    let entity_relative = format!(
        "src/main/java/{}/entity/{}.java",
        package.replace('.', "/"), boss_class
    );
    let entity_path = output_root.join(&entity_relative);
    if !entity_path.is_file() {
        anyhow::bail!("Cthulhu boss Java class was not generated: {}", entity_path.display());
    }
    let mut entity_java = fs::read_to_string(&entity_path)?;
    let class_anchor = format!("public final class {boss_class} ");
    let Some(class_index) = entity_java.find(&class_anchor) else {
        anyhow::bail!("Generated Cthulhu boss class does not match expected name {boss_class}");
    };
    let Some(body_offset) = entity_java[class_index..].find('{') else {
        anyhow::bail!("Generated Cthulhu boss class has no body");
    };
    let body_start = class_index + body_offset + 1;
    let members = format!(r#"
    private static final net.minecraft.network.syncher.EntityDataAccessor<Integer> MODPORT_CTHULHU_ANIMATION =
        net.minecraft.network.syncher.SynchedEntityData.defineId({boss_class}.class,
            net.minecraft.network.syncher.EntityDataSerializers.INT);
    private static final net.minecraft.network.syncher.EntityDataAccessor<Integer> MODPORT_CTHULHU_ANIMATION_START =
        net.minecraft.network.syncher.SynchedEntityData.defineId({boss_class}.class,
            net.minecraft.network.syncher.EntityDataSerializers.INT);
    private static final net.minecraft.network.syncher.EntityDataAccessor<Boolean> MODPORT_CTHULHU_ACTIVATED =
        net.minecraft.network.syncher.SynchedEntityData.defineId({boss_class}.class,
            net.minecraft.network.syncher.EntityDataSerializers.BOOLEAN);
    private static final net.minecraft.network.syncher.EntityDataAccessor<Boolean> MODPORT_CTHULHU_BARRIER =
        net.minecraft.network.syncher.SynchedEntityData.defineId({boss_class}.class,
            net.minecraft.network.syncher.EntityDataSerializers.BOOLEAN);
    private static final net.minecraft.network.syncher.EntityDataAccessor<Integer> MODPORT_CTHULHU_PHASE =
        net.minecraft.network.syncher.SynchedEntityData.defineId({boss_class}.class,
            net.minecraft.network.syncher.EntityDataSerializers.INT);
    private {package}.combat.CthulhuPart[] modportCthulhuParts;

    public void modportSetCthulhuRenderState(boolean activated, boolean barrier, int phase) {{
        this.entityData.set(MODPORT_CTHULHU_ACTIVATED, activated);
        this.entityData.set(MODPORT_CTHULHU_BARRIER, barrier);
        this.entityData.set(MODPORT_CTHULHU_PHASE, Math.max(1, Math.min(3, phase)));
    }}
    public boolean modportIsCthulhuActivated() {{ return this.entityData.get(MODPORT_CTHULHU_ACTIVATED); }}
    public boolean modportIsCthulhuBarrierActive() {{ return this.entityData.get(MODPORT_CTHULHU_BARRIER); }}
    public int modportCthulhuPhase() {{ return this.entityData.get(MODPORT_CTHULHU_PHASE); }}

    public void modportSetCthulhuAnimation(int animation, int startTick) {{
        this.entityData.set(MODPORT_CTHULHU_ANIMATION, animation);
        this.entityData.set(MODPORT_CTHULHU_ANIMATION_START, startTick);
    }}
    public int modportCthulhuAnimation() {{ return this.entityData.get(MODPORT_CTHULHU_ANIMATION); }}
    public int modportCthulhuAnimationStartTick() {{ return this.entityData.get(MODPORT_CTHULHU_ANIMATION_START); }}

    private {package}.combat.CthulhuPart[] modportGetCthulhuParts() {{
        if (this.modportCthulhuParts == null) {{
            this.modportCthulhuParts = new {package}.combat.CthulhuPart[] {{
                new {package}.combat.CthulhuPart(this, 24.0F, 5.0F, 15.0F),
                new {package}.combat.CthulhuPart(this, 24.0F, 5.0F, 20.0F),
                new {package}.combat.CthulhuPart(this, 24.0F, 5.0F, 25.0F),
                new {package}.combat.CthulhuPart(this, 24.0F, 5.0F, 30.0F),
                new {package}.combat.CthulhuPart(this, 24.0F, 5.0F, 35.0F)
            }};
        }}
        modportUpdateCthulhuParts();
        return this.modportCthulhuParts;
    }}
    public void modportUpdateCthulhuParts() {{
        if (this.modportCthulhuParts == null) this.modportGetCthulhuParts();
        for ({package}.combat.CthulhuPart part : this.modportCthulhuParts) part.updatePosition();
    }}
    @Override public boolean isMultipartEntity() {{ return true; }}
    @Override public net.neoforged.neoforge.entity.PartEntity<?>[] getParts() {{
        return this.modportGetCthulhuParts();
    }}
"#, boss_class = boss_class, package = package);
    if entity_java.contains("protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder)") {
        entity_java.insert_str(body_start, &members);
        let anchor = "super.defineSynchedData(builder);";
        if !entity_java.contains(anchor) {
            anyhow::bail!("Generated Cthulhu boss defineSynchedData override does not call super");
        }
        entity_java = entity_java.replacen(anchor,
            "super.defineSynchedData(builder);\n        builder.define(MODPORT_CTHULHU_ANIMATION, 0);\n        builder.define(MODPORT_CTHULHU_ANIMATION_START, 0);\n        builder.define(MODPORT_CTHULHU_ACTIVATED, false);\n        builder.define(MODPORT_CTHULHU_BARRIER, false);\n        builder.define(MODPORT_CTHULHU_PHASE, 1);",
            1);
    } else {
        let define = r#"
    @Override
    protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(MODPORT_CTHULHU_ANIMATION, 0);
        builder.define(MODPORT_CTHULHU_ANIMATION_START, 0);
        builder.define(MODPORT_CTHULHU_ACTIVATED, false);
        builder.define(MODPORT_CTHULHU_BARRIER, false);
        builder.define(MODPORT_CTHULHU_PHASE, 1);
    }
"#;
        entity_java.insert_str(body_start, &(members + define));
    }
    fs::write(&entity_path, entity_java)?;

    let part_relative = format!("src/main/java/{}/combat/CthulhuPart.java", package.replace('.', "/"));
    let part_path = output_root.join(&part_relative);
    if let Some(parent) = part_path.parent() { fs::create_dir_all(parent)?; }
    let part_java = format!(r#"package {package}.combat;

import net.minecraft.nbt.CompoundTag;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityDimensions;
import net.minecraft.world.entity.Pose;
import net.minecraft.network.syncher.SynchedEntityData;
import net.neoforged.neoforge.entity.PartEntity;

/** One of the five non-persistent body hitboxes attached to Cthulhu. */
public final class CthulhuPart extends PartEntity<Entity> {{
    private final float partWidth;
    private final float partHeight;
    private final float yOffset;

    public CthulhuPart(Entity parent, float width, float height, float yOffset) {{
        super(parent);
        this.partWidth = width;
        this.partHeight = height;
        this.yOffset = yOffset;
        this.noPhysics = true;
        this.noCulling = true;
        updatePosition();
    }}

    public void updatePosition() {{
        Entity parent = this.getParent();
        this.setPos(parent.getX(), parent.getY() + this.yOffset, parent.getZ());
        this.setRot(parent.getYRot(), parent.getXRot());
    }}

    @Override public EntityDimensions getDimensions(Pose pose) {{
        return EntityDimensions.scalable(this.partWidth, this.partHeight);
    }}
    @Override public boolean isPickable() {{ return true; }}
    @Override public boolean hurt(DamageSource source, float amount) {{
        Entity parent = this.getParent();
        return parent.isAlive() && parent.hurt(source, amount);
    }}
    @Override public boolean is(Entity entity) {{
        return entity == this.getParent() || super.is(entity);
    }}
    @Override public boolean shouldBeSaved() {{ return false; }}
    @Override protected void defineSynchedData(SynchedEntityData.Builder builder) {{}}
    @Override protected void readAdditionalSaveData(CompoundTag tag) {{}}
    @Override protected void addAdditionalSaveData(CompoundTag tag) {{}}
}}
"#);
    fs::write(part_path, part_java)?;
    Ok(vec![entity_relative, part_relative])
}



fn animation_java_float(value: f64) -> String {
    let mut formatted = format!("{value:.8}");
    while formatted.contains('.') && formatted.ends_with('0') {
        formatted.pop();
    }
    if formatted.ends_with('.') {
        formatted.push('0');
    }
    if !formatted.contains('.') {
        formatted.push_str(".0");
    }
    formatted.push('F');
    formatted
}

fn animation_java_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

fn animation_clip_field(name: &str) -> String {
    let mut output = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            output.push(ch.to_ascii_uppercase());
        } else if !output.is_empty() && !output.ends_with('_') {
            output.push('_');
        }
    }
    while output.ends_with('_') { output.pop(); }
    if output.is_empty() {
        "CLIP".to_owned()
    } else if output.as_bytes()[0].is_ascii_digit() {
        format!("CLIP_{output}")
    } else {
        output
    }
}

fn bedrock_animation_keyframes(
    value: &serde_json::Value,
    animation_length: f64,
) -> Vec<(f64, [f64; 3], &'static str)> {
    fn vector(value: &serde_json::Value) -> Option<[f64; 3]> {
        let values = value.as_array()?;
        if values.len() != 3 { return None; }
        Some([
            values[0].as_f64()?,
            values[1].as_f64()?,
            values[2].as_f64()?,
        ])
    }

    if let Some(vector) = vector(value) {
        return vec![
            (0.0, vector, "LINEAR"),
            (animation_length.max(0.001), vector, "LINEAR"),
        ];
    }

    let Some(object) = value.as_object() else { return Vec::new() };
    let mut frames = Vec::new();
    for (time, keyframe) in object {
        let Ok(time) = time.parse::<f64>() else { continue };
        let Some(keyframe_object) = keyframe.as_object() else { continue };
        // The original LIS deserializer reads the keyframe's post vector and lerp_mode.
        let Some(vector) = keyframe_object.get("post").and_then(vector) else { continue };
        let interpolation = match keyframe_object.get("lerp_mode").and_then(serde_json::Value::as_str) {
            Some("catmullrom") => "CATMULLROM",
            _ => "LINEAR",
        };
        frames.push((time, vector, interpolation));
    }
    frames.sort_by(|left, right| left.0.total_cmp(&right.0));
    if frames.len() == 1 {
        let single = frames[0];
        if single.0 < animation_length {
            frames.push((animation_length, single.1, single.2));
        }
    }
    frames
}

fn generate_cthulhu_bedrock_animation_java(
    package: &str,
    json: &serde_json::Value,
) -> anyhow::Result<(String, Vec<String>)> {
    let animations = json.get("animations").and_then(serde_json::Value::as_object)
        .ok_or_else(|| anyhow::anyhow!("Cthulhu Bedrock animation JSON has no animations object"))?;
    let required = ["idle", "spawn", "cast_1", "cast_2", "break", "break_idle", "recover"];
    let missing = required.iter().filter(|name| !animations.contains_key(**name)).copied().collect::<Vec<_>>();
    if !missing.is_empty() {
        anyhow::bail!("Cthulhu animation JSON is missing original clips: {}", missing.join(", "));
    }

    let mut source = String::from(r#"package PACKAGE.client.model.animation;

import net.minecraft.client.animation.AnimationChannel;
import net.minecraft.client.animation.AnimationDefinition;
import net.minecraft.client.animation.Keyframe;
import net.minecraft.client.animation.KeyframeAnimations;

/** Original Lost Infinity Cthulhu keyframes translated from Bedrock animation JSON. */
public final class CthulhuAnimations {
    private CthulhuAnimations() {}
"#.replace("PACKAGE", package));

    let mut clip_fields = Vec::new();
    for clip_name in required {
        let clip = &animations[clip_name];
        let length = clip.get("animation_length").and_then(serde_json::Value::as_f64)
            .ok_or_else(|| anyhow::anyhow!("Cthulhu clip '{clip_name}' has no animation_length"))?;
        let looping = match clip.get("loop") {
            Some(serde_json::Value::Bool(value)) => *value,
            Some(serde_json::Value::String(value)) => value.eq_ignore_ascii_case("loop"),
            _ => false,
        };
        let field = animation_clip_field(clip_name);
        let build_method = format!("build{field}");
        let mut helper_names = Vec::new();
        let bones = clip.get("bones").and_then(serde_json::Value::as_object)
            .ok_or_else(|| anyhow::anyhow!("Cthulhu clip '{clip_name}' has no bones object"))?;

        for (bone_index, (bone_name, bone)) in bones.iter().enumerate() {
            let mut channel_sources = Vec::new();
            for (property, target, keyframe_method) in [
                ("rotation", "ROTATION", "degreeVec"),
                ("position", "POSITION", "posVec"),
                ("scale", "SCALE", "scaleVec"),
            ] {
                let Some(value) = bone.get(property) else { continue };
                let frames = bedrock_animation_keyframes(value, length);
                if frames.is_empty() { continue; }
                let mut keyframe_sources = Vec::new();
                for (time, vector, interpolation) in frames {
                    keyframe_sources.push(format!(
                        "new Keyframe({}, KeyframeAnimations.{}({}, {}, {}), AnimationChannel.Interpolations.{})",
                        animation_java_float(time),
                        keyframe_method,
                        animation_java_float(vector[0]),
                        animation_java_float(vector[1]),
                        animation_java_float(vector[2]),
                        interpolation,
                    ));
                }
                channel_sources.push(format!(
                    ".addAnimation({}, new AnimationChannel(AnimationChannel.Targets.{}, {}))",
                    animation_java_string(bone_name),
                    target,
                    keyframe_sources.join(", "),
                ));
            }
            if channel_sources.is_empty() { continue; }
            let helper_name = format!("add{field}Bone{bone_index}");
            helper_names.push(helper_name.clone());
            source.push_str(&format!(
                "\n    private static AnimationDefinition.Builder {helper_name}(AnimationDefinition.Builder builder) {{\n        return builder\n            {}\n        ;\n    }}\n",
                channel_sources.join("\n            ")
            ));
        }

        if helper_names.is_empty() {
            anyhow::bail!("Cthulhu clip '{clip_name}' contains no usable bone channels");
        }
        source.push_str(&format!(
            "\n    private static AnimationDefinition {build_method}() {{\n        AnimationDefinition.Builder builder = AnimationDefinition.Builder.withLength({}){};\n",
            animation_java_float(length),
            if looping { ".looping()" } else { "" }
        ));
        for helper in &helper_names {
            source.push_str(&format!("        builder = {helper}(builder);\n"));
        }
        source.push_str("        return builder.build();\n    }\n");
        clip_fields.push((clip_name.to_owned(), field));
    }

    source.push_str("\n");
    for (clip_name, field) in &clip_fields {
        source.push_str(&format!(
            "    public static final AnimationDefinition {field} = build{field}(); // {clip_name}\n"
        ));
    }
    source.push_str("}\n");
    Ok((source, clip_fields.into_iter().map(|(_, field)| field).collect()))
}

fn patch_cthulhu_animated_model_java(
    output_root: &Path,
    package: &str,
    boss_class: &str,
    animation_json: &serde_json::Value,
) -> anyhow::Result<String> {
    let model_class = format!("{boss_class}Model");
    let relative = format!(
        "src/main/java/{}/client/model/{model_class}.java",
        package.replace('.', "/")
    );
    let path = output_root.join(&relative);
    if !path.is_file() {
        anyhow::bail!(
            "Cthulhu renderer model was not emitted: {}",
            path.display()
        );
    }
    let mut source = fs::read_to_string(&path)?;
    let animations = animation_json.get("animations").and_then(serde_json::Value::as_object)
        .ok_or_else(|| anyhow::anyhow!("Cthulhu animation JSON has no animations object"))?;
    let mut referenced_bones = std::collections::BTreeSet::new();
    for clip in animations.values() {
        if let Some(bones) = clip.get("bones").and_then(serde_json::Value::as_object) {
            referenced_bones.extend(bones.keys().cloned());
        }
    }
    for bone in referenced_bones {
        let child = format!("getChild({})", animation_java_string(&bone));
        if !source.contains(&child) {
            anyhow::bail!(
                "Cthulhu model '{}' does not expose animated bone '{}'",
                model_class, bone
            );
        }
    }

    let marker = "public void setupAnim(";
    let start = source.find(marker)
        .ok_or_else(|| anyhow::anyhow!("Cthulhu model '{}' has no setupAnim method", model_class))?;
    let open = start + source[start..].find('{')
        .ok_or_else(|| anyhow::anyhow!("Cthulhu model setupAnim has no method body"))?;
    let mut depth = 0i32;
    let mut close = None;
    for (offset, ch) in source[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(open + offset);
                    break;
                }
            }
            _ => {}
        }
    }
    let close = close.ok_or_else(|| anyhow::anyhow!("Cthulhu model setupAnim body is unclosed"))?;
    let animation_class = format!("{package}.client.model.animation.CthulhuAnimations");
    let body = format!(r#"
        this.bridgeAgeInTicks = ageInTicks;
        this.root.getAllParts().forEach(ModelPart::resetPose);
        KeyframeAnimations.animate(this, {animation_class}.IDLE,
            (long)(ageInTicks * 50.0F), 1.0F, new Vector3f());

        if (entity instanceof {package}.entity.{boss_class} cthulhu) {{
            long elapsedMillis = Math.max(0L,
                entity.level().getGameTime() - (long)cthulhu.modportCthulhuAnimationStartTick()) * 50L;
            switch (cthulhu.modportCthulhuAnimation()) {{
                case 1 -> {{
                    if (elapsedMillis < 16000L) KeyframeAnimations.animate(this, {animation_class}.SPAWN,
                        elapsedMillis, 1.0F, new Vector3f());
                }}
                case 2 -> {{
                    if (elapsedMillis < 3031L) KeyframeAnimations.animate(this, {animation_class}.BREAK,
                        (long)(elapsedMillis * 0.33F), 1.0F, new Vector3f());
                    KeyframeAnimations.animate(this, {animation_class}.BREAK_IDLE,
                        elapsedMillis, 1.0F, new Vector3f());
                }}
                case 3 -> {{
                    if (elapsedMillis < 500L) KeyframeAnimations.animate(this, {animation_class}.RECOVER,
                        elapsedMillis, 1.0F, new Vector3f());
                }}
                case 4 -> {{
                    if (elapsedMillis < 2000L) KeyframeAnimations.animate(this, {animation_class}.CAST_1,
                        elapsedMillis, 1.0F, new Vector3f());
                }}
                case 5 -> {{
                    if (elapsedMillis < 3000L) KeyframeAnimations.animate(this, {animation_class}.CAST_2,
                        elapsedMillis, 1.0F, new Vector3f());
                }}
                default -> {{ }}
            }}
        }}
    "#);
    source.replace_range(open + 1..close, &body);
    fs::write(&path, source)?;
    Ok(relative)
}

fn write_cthulhu_bedrock_animation_java(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    target_mod_id: &str,
    boss_class: &str,
) -> anyhow::Result<Vec<String>> {
    let relative_asset = format!("assets/{target_mod_id}/animation/cthulhu/cthulhu.json");
    let asset_path = resources_root.join(&relative_asset);
    if !asset_path.is_file() {
        anyhow::bail!(
            "Original Cthulhu animation asset was not copied into the target resources: {}",
            asset_path.display()
        );
    }
    let json: serde_json::Value = serde_json::from_slice(&fs::read(&asset_path)?)
        .map_err(|error| anyhow::anyhow!("Could not parse {}: {error}", asset_path.display()))?;
    let (java, _) = generate_cthulhu_bedrock_animation_java(package, &json)?;
    let animation_relative = format!(
        "src/main/java/{}/client/model/animation/CthulhuAnimations.java",
        package.replace('.', "/")
    );
    let animation_path = output_root.join(&animation_relative);
    if let Some(parent) = animation_path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&animation_path, java)?;
    let model_relative = patch_cthulhu_animated_model_java(
        output_root, package, boss_class, &json
    )?;
    Ok(vec![animation_relative, model_relative])
}


fn write_cthulhu_renderer_effects_java(
    output_root: &Path,
    package: &str,
    target_mod_id: &str,
    boss_class: &str,
) -> anyhow::Result<String> {
    let relative = format!(
        "src/main/java/{}/client/CthulhuBossRenderEffects.java",
        package.replace('.', "/")
    );
    let file = output_root.join(&relative);
    if let Some(parent) = file.parent() { fs::create_dir_all(parent)?; }
    let java = r#"package @PACKAGE@.client;

import @PACKAGE@.combat.CthulhuBossEvents;
import @PACKAGE@.entity.@BOSS_CLASS@;
import com.mojang.blaze3d.vertex.DefaultVertexFormat;
import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexConsumer;
import com.mojang.blaze3d.vertex.VertexFormat;
import com.mojang.math.Axis;
import net.minecraft.client.renderer.LightTexture;
import net.minecraft.client.renderer.MultiBufferSource;
import net.minecraft.client.renderer.OverlayTexture;
import net.minecraft.client.renderer.RenderStateShard;
import net.minecraft.client.renderer.RenderType;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.Mth;
import java.util.HashMap;
import java.util.Map;
import org.joml.Matrix4f;

/**
 * Client-side recreation of the original Lost Infinity RenderCthulhu overlays.
 * These are rendered after MobRenderer returns, so the recovered 4x body scale
 * does not distort the portal or force-field dimensions.
 */
public final class CthulhuBossRenderEffects {
    private static final ResourceLocation PORTAL = ResourceLocation.fromNamespaceAndPath(
        "@MOD_ID@", "textures/entity/cthulhu/cthulhu_portal.png");
    private static final ResourceLocation BARRIER_1 = ResourceLocation.fromNamespaceAndPath(
        "@MOD_ID@", "textures/particles/cthulhu/barrier_1.png");
    private static final ResourceLocation BARRIER_2 = ResourceLocation.fromNamespaceAndPath(
        "@MOD_ID@", "textures/particles/cthulhu/barrier_2.png");
    private static final Map<ResourceLocation, RenderType> ADDITIVE_BARRIER_TYPES = new HashMap<>();

    private CthulhuBossRenderEffects() {}

    public static void render(@BOSS_CLASS@ entity, float partialTick,
            PoseStack poseStack, MultiBufferSource buffers) {
        float ticks = entity.tickCount + partialTick;
        float portalScale = CthulhuBossEvents.isActivatedForRender(entity)
            ? 1.0F : Mth.clamp(ticks / 280.0F, 0.0F, 1.0F);
        renderPortal(ticks, portalScale, poseStack, buffers);

        if (CthulhuBossEvents.isBarrierActiveForRender(entity)) {
            ResourceLocation texture = CthulhuBossEvents.phaseForRender(entity) == 2
                ? BARRIER_1 : BARRIER_2;
            renderBarrier(ticks, texture, poseStack, buffers);
        }
    }

    /** Original spinning 60x60 portal quad, drawn just above the ground. */
    private static void renderPortal(float ticks, float scale,
            PoseStack poseStack, MultiBufferSource buffers) {
        if (scale <= 0.0F) return;
        poseStack.pushPose();
        poseStack.mulPose(Axis.YP.rotationDegrees(ticks * 3.0F));
        Matrix4f matrix = poseStack.last().pose();
        VertexConsumer consumer = buffers.getBuffer(RenderType.entityTranslucent(PORTAL));
        float radius = 30.0F * scale;
        emit(consumer, matrix, radius, 0.1F, -radius, 1.0F, 0.0F, 255, 0.0F, 1.0F, 0.0F);
        emit(consumer, matrix, -radius, 0.1F, -radius, 0.0F, 0.0F, 255, 0.0F, 1.0F, 0.0F);
        emit(consumer, matrix, -radius, 0.1F, radius, 0.0F, 1.0F, 255, 0.0F, 1.0F, 0.0F);
        emit(consumer, matrix, radius, 0.1F, radius, 1.0F, 1.0F, 255, 0.0F, 1.0F, 0.0F);
        poseStack.popPose();
    }

    /** Original 24-sided, 48-block-radius phase barrier with additive alpha fade. */
    private static void renderBarrier(float ticks, ResourceLocation texture,
            PoseStack poseStack, MultiBufferSource buffers) {
        VertexConsumer consumer = buffers.getBuffer(additiveBarrierType(texture));
        Matrix4f matrix = poseStack.last().pose();
        final int segments = 24;
        float offset = ticks * 0.25F * 0.017453292F;
        float delta = ((float) Math.PI * 2.0F) / (float) segments;
        float radius = 48.0F;

        for (int i = 0; i < segments; i++) {
            float a1 = offset + (float) i * delta;
            float a2 = offset + (float) (i + 1) * delta;
            float x1 = Mth.sin(a1) * radius;
            float z1 = Mth.cos(a1) * radius;
            float x2 = Mth.sin(a2) * radius;
            float z2 = Mth.cos(a2) * radius;
            float edgeLength = (float) Math.sqrt(
                (x2 - x1) * (x2 - x1) + (z2 - z1) * (z2 - z1));
            float nx = (x1 + x2) / (2.0F * radius);
            float nz = (z1 + z2) / (2.0F * radius);

            for (float y = -16.0F; y < 256.0F; y += edgeLength) {
                int alpha = Math.round(Mth.clamp((256.0F - y) / 256.0F,
                    0.0F, 1.0F) * 255.0F);
                emit(consumer, matrix, x2, y, z2, 1.0F, 0.0F, alpha, nx, 0.0F, nz);
                emit(consumer, matrix, x1, y, z1, 0.0F, 0.0F, alpha, nx, 0.0F, nz);
                emit(consumer, matrix, x1, y + edgeLength, z1, 0.0F, 1.0F, alpha, nx, 0.0F, nz);
                emit(consumer, matrix, x2, y + edgeLength, z2, 1.0F, 1.0F, alpha, nx, 0.0F, nz);
            }
        }
    }

    private static RenderType additiveBarrierType(ResourceLocation texture) {
        return ADDITIVE_BARRIER_TYPES.computeIfAbsent(texture, location ->
            RenderType.create("lostinfinity_cthulhu_barrier",
                DefaultVertexFormat.NEW_ENTITY, VertexFormat.Mode.QUADS,
                256, false, true,
                RenderType.CompositeState.builder()
                    .setShaderState(RenderStateShard.RENDERTYPE_ENTITY_TRANSLUCENT_SHADER)
                    .setTextureState(new RenderStateShard.TextureStateShard(location, false, false))
                    .setTransparencyState(RenderStateShard.ADDITIVE_TRANSPARENCY)
                    .setCullState(RenderStateShard.NO_CULL)
                    .setDepthTestState(RenderStateShard.LEQUAL_DEPTH_TEST)
                    .setWriteMaskState(RenderStateShard.COLOR_DEPTH_WRITE)
                    .setLightmapState(RenderStateShard.LIGHTMAP)
                    .setOverlayState(RenderStateShard.OVERLAY)
                    .createCompositeState(true)));
    }

    private static void emit(VertexConsumer consumer, Matrix4f matrix,
            float x, float y, float z, float u, float v, int alpha,
            float nx, float ny, float nz) {
        consumer.addVertex(matrix, x, y, z)
            .setColor(255, 255, 255, alpha)
            .setUv(u, v)
            .setOverlay(OverlayTexture.NO_OVERLAY)
            .setLight(LightTexture.FULL_BRIGHT)
            .setNormal(nx, ny, nz);
    }
}
"#
    .replace("@PACKAGE@", package)
    .replace("@MOD_ID@", target_mod_id)
    .replace("@BOSS_CLASS@", boss_class);
    fs::write(&file, java)?;
    Ok(relative)
}

fn patch_cthulhu_entity_renderer_java(
    output_root: &Path,
    package: &str,
    boss_class: &str,
) -> anyhow::Result<String> {
    let relative = format!(
        "src/main/java/{}/client/ModEntityRenderers.java",
        package.replace('.', "/")
    );
    let file = output_root.join(&relative);
    if !file.is_file() {
        anyhow::bail!("Cthulhu renderer registry was not generated: {}", file.display());
    }
    let mut java = fs::read_to_string(&file)?;
    if java.contains("CthulhuBossRenderEffects.render(") {
        return Ok(relative);
    }
    let model_class = format!("{boss_class}Model");
    let constructor = format!(
        "new {model_class}<>(context.bakeLayer({model_class}.LAYER_LOCATION))"
    );
    let model_at = java.find(&constructor).ok_or_else(|| anyhow::anyhow!(
        "Generated entity renderer does not register the original Cthulhu model '{model_class}'"
    ))?;
    let registration_at = java[..model_at].rfind("event.registerEntityRenderer(")
        .ok_or_else(|| anyhow::anyhow!("Could not locate Cthulhu entity renderer registration"))?;
    let close_token = "        });";
    let mut close_at = java[model_at..].find(close_token).map(|offset| model_at + offset)
        .ok_or_else(|| anyhow::anyhow!("Cthulhu renderer registration has no closing boundary"))?;
    if close_at <= registration_at {
        anyhow::bail!("Cthulhu renderer registration boundary is invalid");
    }

    // The original RenderCthulhu.preRenderCallback scales its articulated model
    // by 4x. Respect the recovered generic scale callback when present, but make
    // its exact original value explicit here as a defensive fallback.
    if let Some(scale_call) = java[registration_at..close_at].find("poseStack.scale(") {
        let start = registration_at + scale_call;
        let end = java[start..close_at].find(");").map(|offset| start + offset + 2)
            .ok_or_else(|| anyhow::anyhow!("Cthulhu renderer scale call is incomplete"))?;
        java.replace_range(start..end, "poseStack.scale(4F, 4F, 4F);");
    } else {
        let scale_override = r#"
            @Override
            protected void scale(@BOSS_CLASS@ entity, PoseStack poseStack, float partialTickTime) {
                poseStack.scale(4F, 4F, 4F);
            }
"#
            .replace("@BOSS_CLASS@", boss_class);
        java.insert_str(close_at, &scale_override);
    }

    // Recompute the registration close after the optional scale insertion.
    close_at = java[model_at..].find(close_token).map(|offset| model_at + offset)
        .ok_or_else(|| anyhow::anyhow!("Cthulhu renderer registration lost its closing boundary"))?;
    let render_override = r#"
            @Override
            public void render(@BOSS_CLASS@ entity, float entityYaw, float partialTick,
                    PoseStack poseStack, net.minecraft.client.renderer.MultiBufferSource buffer, int packedLight) {
                super.render(entity, entityYaw, partialTick, poseStack, buffer, packedLight);
                @PACKAGE@.client.CthulhuBossRenderEffects.render(entity, partialTick, poseStack, buffer);
            }
"#
        .replace("@BOSS_CLASS@", boss_class)
        .replace("@PACKAGE@", package);
    java.insert_str(close_at, &render_override);
    fs::write(&file, java)?;
    Ok(relative)
}

fn write_cthulhu_client_animations_java(
    output_root: &Path,
    package: &str,
) -> anyhow::Result<String> {
    let relative = format!("src/main/java/{}/client/CthulhuBossClientAnimations.java", package.replace('.', "/"));
    let file = output_root.join(&relative);
    if let Some(parent) = file.parent() { fs::create_dir_all(parent)?; }
    let java = format!(r#"package {package}.client;

import {package}.NeoForgeMod;
import {package}.combat.CthulhuBossEvents;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.network.PacketDistributor;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME, value = Dist.CLIENT)
public final class CthulhuBossClientAnimations {{
    private CthulhuBossClientAnimations() {{}}

    @SubscribeEvent
    public static void onLeftClickEmpty(PlayerInteractEvent.LeftClickEmpty event) {{
        if (!CthulhuBossEvents.isBarrierSword(event.getItemStack())) return;
        PacketDistributor.sendToServer(new CthulhuBossEvents.BarrierSwingPayload(event.getHand().ordinal()));
    }}
}}
"#);
    fs::write(file, java)?;
    Ok(relative)
}

fn patch_spawner_block_entity(
    output_root: &Path,
    package: &str,
    entity: &NativeBlockEntityPlan,
    fuel_item_id: &str,
) -> anyhow::Result<Option<String>> {
    if entity.gui.is_none() || !entity.associated_blocks.iter().any(|block| path(block) == "cthulhu_spawner") {
        return Ok(None);
    }
    let relative = format!(
        "src/main/java/{}/blockentity/{}.java",
        package.replace('.', "/"), entity.generated_class
    );
    let file = output_root.join(&relative);
    if !file.is_file() { return Ok(None); }
    let mut java = fs::read_to_string(&file)?;
    let class_open = format!("public final class {} ", entity.generated_class);
    let Some(class_index) = java.find(&class_open) else { return Ok(None) };
    let Some(body_start_rel) = java[class_index..].find('{') else { return Ok(None) };
    let body_start = class_index + body_start_rel + 1;
    java.insert_str(body_start, r#"
    private int modportCthulhuBurnTime = 0;
    private boolean modportCthulhuSpawned = false;

    public net.minecraft.world.SimpleContainer modportGetGuiInventory() { return this.guiInventory; }
    public int modportCthulhuBurnTime() { return this.modportCthulhuBurnTime; }
    public void modportSetCthulhuBurnTime(int value) { this.modportCthulhuBurnTime = Math.max(0, value); this.setChanged(); }
    public boolean modportCthulhuSpawned() { return this.modportCthulhuSpawned; }
    public void modportSetCthulhuSpawned(boolean value) { this.modportCthulhuSpawned = value; this.setChanged(); }
"#);

    let save_anchor = "super.saveAdditional(tag, registries);";
    if java.contains(save_anchor) {
        java = java.replacen(save_anchor,
            "super.saveAdditional(tag, registries);\n        tag.putInt(\"modport_cthulhu_burn_time\", this.modportCthulhuBurnTime);\n        tag.putBoolean(\"modport_cthulhu_spawned\", this.modportCthulhuSpawned);",
            1);
    }
    let load_anchor = "super.loadAdditional(tag, registries);";
    if java.contains(load_anchor) {
        java = java.replacen(load_anchor,
            "super.loadAdditional(tag, registries);\n        this.modportCthulhuBurnTime = Math.max(0, tag.getInt(\"modport_cthulhu_burn_time\"));\n        this.modportCthulhuSpawned = tag.getBoolean(\"modport_cthulhu_spawned\");",
            1);
    }

    let tick_anchor = "if (this.level != null && !this.level.isClientSide()) {";
    if java.contains(tick_anchor) {
        java = java.replacen(tick_anchor,
            &format!("if (this.level != null && !this.level.isClientSide()) {{\n            {}.combat.CthulhuBossEvents.tickSpawner(this);", package),
            1);
    } else {
        return Ok(None);
    }
    fs::write(file, java)?;

    let menus_path = output_root.join(format!(
        "src/main/java/{}/registry/ModMenus.java", package.replace('.', "/")
    ));
    if menus_path.is_file() {
        let mut menus = fs::read_to_string(&menus_path)?;
        let gui_key = entity.gui.as_ref().map(|gui| gui.key.as_str()).unwrap_or_default();
        let machine_fuel = format!(
            "ModMachineRecipes.isFuelItem({:?}, stack)", gui_key
        );
        let exact_fuel = format!("stack.is(ModItems.{}.get())", item_field(fuel_item_id));
        if menus.contains(&machine_fuel) {
            menus = menus.replace(&machine_fuel, &exact_fuel);
        }
        // The legacy Cthulhu menu uses an anonymous Slot whose
        // isItemFuel override is not inferable from its class or field names.
        // Apply the exact Eterno Cell rule to the recovered slot.
        let plain_slot = "this.addSlot(new Slot(backing, 0, 80, 28));";
        let filtered_slot = format!(
            "this.addSlot(new Slot(backing, 0, 80, 28) {{\n                @Override public boolean mayPlace(ItemStack stack) {{ return {}; }}\n            }});",
            exact_fuel
        );
        if menus.contains(plain_slot) {
            menus = menus.replace(plain_slot, &filtered_slot);
        }
        fs::write(menus_path, menus)?;
    }
    Ok(Some(relative))
}

pub fn write_cthulhu_boss_events_java(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    target_mod_id: &str,
    plan: &NativeCthulhuBossPlan,
    block_entities: &[NativeBlockEntityPlan],
    boss_class: Option<&str>,
) -> anyhow::Result<Vec<String>> {
    let spawner_entity = plan.spawner_tile_entity_class.as_deref()
        .and_then(|class| block_entities.iter().find(|entity| entity.source_class == class));
    let spawner_class = spawner_entity.map(|entity| entity.generated_class.as_str())
        .filter(|_| plan.spawner_block_registry_name.is_some() && plan.fuel_item_registry_name.is_some());
    let relative = format!(
        "src/main/java/{}/combat/CthulhuBossEvents.java",
        package.replace('.', "/")
    );
    let path = output_root.join(&relative);
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, generate_cthulhu_boss_events_java(package, plan, spawner_class, boss_class))?;
    let mut generated = vec![relative];

    if let Some(class) = boss_class {
        generated.extend(write_cthulhu_part_java(output_root, package, class)?);
        generated.extend(write_cthulhu_bedrock_animation_java(
            output_root, resources_root, package, target_mod_id, class
        )?);
        generated.push(write_cthulhu_client_animations_java(output_root, package)?);
        generated.push(write_cthulhu_renderer_effects_java(
            output_root, package, target_mod_id, class
        )?);
        generated.push(patch_cthulhu_entity_renderer_java(
            output_root, package, class
        )?);
    }

    if let (Some(entity), Some(fuel)) = (spawner_entity, plan.fuel_item_registry_name.as_deref()) {
        if let Some(path) = patch_spawner_block_entity(output_root, package, entity, fuel)? {
            generated.push(path);
        }
    }
    Ok(generated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mods::lost_infinity::cthulhu_boss::NativeCthulhuBossPlan;

    fn sample() -> NativeCthulhuBossPlan {
        NativeCthulhuBossPlan {
            entity_registry_name: "lis:cthulhu".to_owned(),
            spawner_block_registry_name: Some("lis:cthulhu_spawner".to_owned()),
            fuel_item_registry_name: Some("lis:eterno_cell".to_owned()),
            spawner_tile_entity_class: Some("TileEntityCthulhuSpawner".to_owned()),
            turret_registry_name: Some("lis:cthulhu_turret".to_owned()),
            cloud_registry_name: Some("lis:cthulhu_cloud".to_owned()),
            tentacle_registry_name: Some("lis:cthulhu_tentacle".to_owned()),
            persistent_tentacle_registry_name: Some("lis:cthulhu_tentacle_persist".to_owned()),
            beam_registry_name: Some("lis:cthulhu_beam".to_owned()),
            black_hole_registry_name: Some("lis:cthulhu_black_hole".to_owned()),
            rift_registry_name: Some("lis:cthulhu_rift".to_owned()),
            healing_orb_registry_name: Some("lis:cthulhu_healing_orb".to_owned()),
            statue_registry_name: Some("lis:celestial_statue".to_owned()),
            death_fx_registry_name: Some("lis:cthulhu_death_fx".to_owned()),
            missile_registry_name: Some("lis:cthulhu_missile".to_owned()),
            meteor_registry_name: Some("lis:cthulhu_meteor".to_owned()),
            turret_bullet_registry_name: Some("lis:cthulhu_turret_bullet".to_owned()),
            spear_entity_registry_name: Some("lis:cthulhu_spear".to_owned()),
            spear_item_registry_name: Some("lis:cthulhu_spear".to_owned()),
            sword_balance_item_registry_name: Some("lis:cthulhu_sword_of_balance".to_owned()),
            sword_war_item_registry_name: Some("lis:cthulhu_sword_of_war".to_owned()),
            sword_peace_item_registry_name: Some("lis:cthulhu_sword_of_peace".to_owned()),
            sword_uncertainty_item_registry_name: Some("lis:cthulhu_sword_of_uncertainty".to_owned()),
            protected_effect_registry_name: Some("lis:protected".to_owned()),
        }
    }

    #[test]
    fn emits_the_three_phases_four_attack_rotations_and_15000_life_thresholds() {
        let java = generate_cthulhu_boss_events_java("com.example", &sample(), Some("ConvertedTileEntityCthulhuSpawner"), Some("ConvertedEntityCthulhu"));
        for expected in [
            "package com.example.combat;",
            "ModEntities",
            "remaining < 0.6666D",
            "remaining < 0.3333D",
            "tickLightning",
            "runPhaseOne",
            "runPhaseTwo",
            "runPhaseThree",
            "tickTentacle",
            "tickTurret",
            "tickCloud",
            "tickBlackHole",
            "tickHealingOrb",
            "tickSpearBarrier",
            "TURRET_ID",
            "MISSILE_ID",
            "RIFT_ID",
            "HEALING_ORB_ID",
            "CLOUD_ID",
            "BLACK_HOLE_ID",
            "PERSIST_TENTACLE_ID",
            "METEOR_ID",
            "EntityTickEvent.Post",
            "LivingIncomingDamageEvent",
            "PlayerInteractEvent.LeftClickBlock",
            "spawnCthulhu",
            "tileCanSpawn",
            "fuel.shrink(1)",
            "Direction.DOWN",
            "BLOCK",
            "Direction.NORTH",
            "Direction.EAST",
            "Direction.SOUTH",
            "Direction.WEST",
            "public static void tickSpawner",
            "ServerBossEvent",
            "updateBossBar",
            "EntityLeaveLevelEvent",
            "BarrierSwingPayload",
            "cthulhu_barrier_swing",
            "playToServer",
            "animation != 0 && boss instanceof",
            "modportSetCthulhuAnimation",
            "setBossAnimation",
            "beginCommandFight",
            "seals ",
            "cooldown(boss, index) == 0",
            "PROTECTED_EFFECT_ID",
            "MobEffectInstance",
            "case 0 -> stage == 1 ? 60 : stage == 2 ? 200 : 300",
            "case 1 -> stage == 1 ? 150 : stage == 2 ? 200 : 300",
        ] {
            assert!(java.contains(expected), "generated Cthulhu runtime lacks {expected}");
        }
        assert!(!java.contains("@SPAWNER_"), "runtime template has unresolved spawner placeholders");
        assert!(!java.contains("@PROTECTED_EFFECT@"), "runtime template has unresolved protected effect placeholder");
        assert!(!java.contains("@BOSS@"), "runtime template has unresolved boss placeholder");
        assert!(!java.contains("@PACKAGE@"), "runtime template has unresolved package placeholder");
    }

    #[test]
    fn patches_the_native_spawner_block_entity_with_persistent_burn_and_spawn_state() {
        let temp = tempfile::tempdir().unwrap();
        let package = "com.example";
        let class_path = temp.path().join("src/main/java/com/example/blockentity/ConvertedTileEntityCthulhuSpawner.java");
        std::fs::create_dir_all(class_path.parent().unwrap()).unwrap();
        std::fs::write(&class_path, r#"package com.example.blockentity;
public final class ConvertedTileEntityCthulhuSpawner extends BlockEntity {
    private final SimpleContainer guiInventory = new SimpleContainer(1);
    @Override protected void saveAdditional(CompoundTag tag, HolderLookup.Provider registries) {
        super.saveAdditional(tag, registries);
    }
    @Override protected void loadAdditional(CompoundTag tag, HolderLookup.Provider registries) {
        super.loadAdditional(tag, registries);
    }
    public void serverTick() {
        if (this.level != null && !this.level.isClientSide()) {
            if (ModMachineRecipes.tick("cthulhu_spawner", this.guiInventory, this.machineState)) this.setChanged();
        }
    }
}"#).unwrap();

        let menus_path = temp.path().join("src/main/java/com/example/registry/ModMenus.java");
        std::fs::create_dir_all(menus_path.parent().unwrap()).unwrap();
        std::fs::write(&menus_path, "this.addSlot(new Slot(backing, 0, 80, 28));").unwrap();

        let entity = NativeBlockEntityPlan {
            registry_name: "cthulhu_spawner".into(),
            source_class: "TileEntityCthulhuSpawner".into(),
            source_path: "TileEntityCthulhuSpawner.java".into(),
            associated_blocks: vec!["cthulhu_spawner".into()],
            state_fields: Vec::new(),
            integer_grid_sync: None,
            generated_class: "ConvertedTileEntityCthulhuSpawner".into(),
            generated_as: "native menu provider".into(),
            gui: Some(crate::conversion::blocks::gui::NativeGuiPlan {
                key: "cthulhu_spawner".into(),
                source_gui_id: "cthulhu_spawner".into(),
                source_handler_class: "GuiHandler".into(),
                source_screen_class: "GuiCthulhuSpawner".into(),
                source_menu_class: "ContainerCthulhuSpawner".into(),
                source_path: "GuiHandler.java".into(),
                texture_path: None,
                image_width: 176,
                image_height: 166,
                slots: vec![crate::conversion::blocks::gui::NativeGuiSlot {
                    index: 0, x: 80, y: 28, is_output: false, is_fuel: true,
                }],
                buttons: Vec::new(),
                associated_blocks: vec!["cthulhu_spawner".into()],
                associated_items: Vec::new(),
                requires_sneaking: false,
                requires_not_sneaking: true,
                item_potion_effects: None,
                warnings: Vec::new(),
            }),
            warnings: Vec::new(),
        };
        let patched = patch_spawner_block_entity(temp.path(), package, &entity, "lis:eterno_cell")
            .unwrap().expect("generated spawner BE should be patched");
        assert!(patched.ends_with("ConvertedTileEntityCthulhuSpawner.java"));
        let java = std::fs::read_to_string(class_path).unwrap();
        for expected in [
            "modportCthulhuBurnTime", "modportCthulhuSpawned",
            "modportGetGuiInventory", "CthulhuBossEvents.tickSpawner(this)",
            "modport_cthulhu_burn_time", "modport_cthulhu_spawned",
        ] {
            assert!(java.contains(expected), "patched spawner BE lacks {expected}");
        }
        let menu_java = std::fs::read_to_string(menus_path).unwrap();
        assert!(menu_java.contains("mayPlace(ItemStack stack)"));
        assert!(menu_java.contains("stack.is(ModItems."));

    }
    #[test]
    fn writes_five_relay_hitboxes_synced_animation_state_and_client_render_hooks() {
        let temp = tempfile::tempdir().unwrap();
        let package = "com.example";
        let entity_path = temp.path().join(
            "src/main/java/com/example/entity/ConvertedEntityCthulhu.java"
        );
        std::fs::create_dir_all(entity_path.parent().unwrap()).unwrap();
        std::fs::write(&entity_path, r#"package com.example.entity;
public final class ConvertedEntityCthulhu extends PathfinderMob {
    public ConvertedEntityCthulhu(EntityType<? extends PathfinderMob> type, Level level) {
        super(type, level);
    }
}"#).unwrap();

        let generated = write_cthulhu_part_java(
            temp.path(), package, "ConvertedEntityCthulhu"
        ).unwrap();
        assert_eq!(generated.len(), 2);
        let entity_java = std::fs::read_to_string(&entity_path).unwrap();
        for expected in [
            "isMultipartEntity()", "getParts()", "MODPORT_CTHULHU_ANIMATION",
            "modportCthulhuAnimationStartTick()", "defineSynchedData",
            "new com.example.combat.CthulhuPart(this, 24.0F, 5.0F, 15.0F)",
            "new com.example.combat.CthulhuPart(this, 24.0F, 5.0F, 20.0F)",
            "new com.example.combat.CthulhuPart(this, 24.0F, 5.0F, 25.0F)",
            "new com.example.combat.CthulhuPart(this, 24.0F, 5.0F, 30.0F)",
            "new com.example.combat.CthulhuPart(this, 24.0F, 5.0F, 35.0F)",
            "MODPORT_CTHULHU_ACTIVATED",
            "MODPORT_CTHULHU_BARRIER",
            "MODPORT_CTHULHU_PHASE",
            "modportSetCthulhuRenderState",
            "modportIsCthulhuActivated",
            "modportIsCthulhuBarrierActive",
            "modportCthulhuPhase",
            "builder.define(MODPORT_CTHULHU_ACTIVATED, false)",
            "builder.define(MODPORT_CTHULHU_BARRIER, false)",
            "builder.define(MODPORT_CTHULHU_PHASE, 1)",
        ] {
            assert!(entity_java.contains(expected), "patched boss lacks {expected}");
        }

        // Exercise the alternate path where a generated entity already defines
        // synced data before the Cthulhu patch is applied.
        let existing_root = temp.path().join("existing");
        let existing_entity_path = existing_root.join(
            "src/main/java/com/example/entity/ConvertedEntityCthulhu.java"
        );
        std::fs::create_dir_all(existing_entity_path.parent().unwrap()).unwrap();
        std::fs::write(&existing_entity_path, r#"package com.example.entity;
public final class ConvertedEntityCthulhu extends PathfinderMob {
    @Override
    protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
    }
}"#).unwrap();
        write_cthulhu_part_java(&existing_root, package, "ConvertedEntityCthulhu").unwrap();
        let existing_entity_java = std::fs::read_to_string(existing_entity_path).unwrap();
        for expected in [
            "builder.define(MODPORT_CTHULHU_ACTIVATED, false)",
            "builder.define(MODPORT_CTHULHU_BARRIER, false)",
            "builder.define(MODPORT_CTHULHU_PHASE, 1)",
        ] {
            assert!(existing_entity_java.contains(expected),
                "existing defineSynchedData branch omitted {expected}");
        }

        let part_path = temp.path().join(
            "src/main/java/com/example/combat/CthulhuPart.java"
        );
        let part_java = std::fs::read_to_string(part_path).unwrap();
        assert!(part_java.contains("parent.hurt(source, amount)"));
        assert!(part_java.contains("isPickable()"));
        assert!(part_java.contains("shouldBeSaved()"));

        let animation = write_cthulhu_client_animations_java(
            temp.path(), package
        ).unwrap();
        let animation_java = std::fs::read_to_string(temp.path().join(animation)).unwrap();
        assert!(animation_java.contains("PlayerInteractEvent.LeftClickEmpty"));
        assert!(!animation_java.contains("RenderLivingEvent.Pre"));
        assert!(animation_java.contains("PacketDistributor.sendToServer"));
    }

    #[test]
    fn generates_original_bedrock_clips_and_drives_the_native_cthulhu_model() {
        let temp = tempfile::tempdir().unwrap();
        let output = temp.path().join("output");
        let resources = temp.path().join("resources");
        let asset = resources.join("assets/ported/animation/cthulhu/cthulhu.json");
        std::fs::create_dir_all(asset.parent().unwrap()).unwrap();

        let mut clips = serde_json::Map::new();
        for name in ["idle", "spawn", "cast_1", "cast_2", "break", "break_idle", "recover"] {
            let looping = name == "idle" || name == "break_idle";
            let length = match name {
                "idle" | "break_idle" => 3.0,
                "spawn" => 16.0,
                "cast_1" => 2.0,
                "cast_2" => 3.0,
                "break" => 1.0,
                _ => 0.5,
            };
            let rotation = if name == "idle" {
                serde_json::json!({
                    "0.0": {"post": [0.0, 0.0, 0.0], "lerp_mode": "catmullrom"},
                    "1.5": {"post": [5.0, 0.0, 0.0], "lerp_mode": "catmullrom"},
                    "3.0": {"post": [0.0, 0.0, 0.0], "lerp_mode": "catmullrom"}
                })
            } else {
                serde_json::json!([0.0, 0.0, 0.0])
            };
            let mut bone = serde_json::Map::new();
            bone.insert("rotation".to_owned(), rotation);
            if name == "idle" {
                bone.insert("position".to_owned(), serde_json::json!([1.0, 2.0, 3.0]));
                bone.insert("scale".to_owned(), serde_json::json!([1.0, 1.0, 1.0]));
            }
            clips.insert(name.to_owned(), serde_json::json!({
                "loop": looping,
                "animation_length": length,
                "bones": {"Body_2": bone}
            }));
        }
        std::fs::write(
            &asset,
            serde_json::to_vec(&serde_json::json!({
                "format_version": "1.8.0",
                "animations": clips
            })).unwrap()
        ).unwrap();

        let model_path = output.join(
            "src/main/java/com/example/client/model/ConvertedEntityCthulhuModel.java"
        );
        std::fs::create_dir_all(model_path.parent().unwrap()).unwrap();
        std::fs::write(&model_path, r#"package com.example.client.model;
public class ConvertedEntityCthulhuModel<T extends Entity> extends HierarchicalModel<T> {
    private float bridgeAgeInTicks;
    private ModelPart root;
    private ModelPart Body_2;
    public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
        this.bridgeAgeInTicks = ageInTicks;
    }
    public void bind() { this.Body_2 = root.getChild("Body_2"); }
}"#).unwrap();

        let generated = write_cthulhu_bedrock_animation_java(
            &output, &resources, "com.example", "ported", "ConvertedEntityCthulhu"
        ).unwrap();
        assert_eq!(generated.len(), 2);

        let animation_path = output.join(
            "src/main/java/com/example/client/model/animation/CthulhuAnimations.java"
        );
        let animation_java = std::fs::read_to_string(animation_path).unwrap();
        for expected in [
            "AnimationDefinition IDLE",
            "AnimationDefinition SPAWN",
            "AnimationDefinition CAST_1",
            "AnimationDefinition CAST_2",
            "AnimationDefinition BREAK",
            "AnimationDefinition BREAK_IDLE",
            "AnimationDefinition RECOVER",
            "AnimationChannel.Interpolations.CATMULLROM",
            "AnimationChannel.Targets.POSITION",
            "AnimationChannel.Targets.SCALE",
            "KeyframeAnimations.scaleVec",
        ] {
            assert!(animation_java.contains(expected), "missing generated animation feature {expected}");
        }

        let model_java = std::fs::read_to_string(model_path).unwrap();
        for expected in [
            "root.getAllParts().forEach(ModelPart::resetPose)",
            "CthulhuAnimations.IDLE",
            "CthulhuAnimations.SPAWN",
            "CthulhuAnimations.CAST_1",
            "CthulhuAnimations.CAST_2",
            "CthulhuAnimations.BREAK",
            "CthulhuAnimations.BREAK_IDLE",
            "CthulhuAnimations.RECOVER",
            "elapsedMillis * 0.33F",
        ] {
            assert!(model_java.contains(expected), "model does not drive {expected}");
        }
    }

    #[test]
    fn ports_the_real_cthulhu_model_and_all_original_animation_clips() {
        let temp = tempfile::tempdir().unwrap();
        let fixture_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let model_source = fixture_root.join(
            "xol/lostinfinity/mob/model/cthulhu/ModelCthulhu.class"
        );
        let animation_source = fixture_root.join(
            "assets/lostinfinity/animation/cthulhu/cthulhu.json"
        );

        let parsed = crate::targets::mcreator::models::parse_model_source_with_args(
            &model_source, &[]
        ).unwrap();
        assert!(!parsed.parts.is_empty(), "the original Cthulhu model must yield geometry");
        assert!(parsed.parts.len() >= 30,
            "the original articulated body, wings, arms, fingers, and tentacles must be retained");
        for (part, parent) in [
            ("Body_2", "Body_1"),
            ("Wing_Left_1", "Body_2"), ("Wing_Left_2", "Wing_Left_1"),
            ("Wing_Right_1", "Body_2"), ("Wing_Right_2", "Wing_Right_1"),
            ("Arm_Left_1", "Body_2"), ("Arm_Left_2", "Arm_Left_1"),
            ("Arm_Right_1", "Body_2"), ("Arm_Right_2", "Arm_Right_1"),
            ("Finger_Left_1", "Arm_Left_2"), ("Finger_Left_2", "Arm_Left_2"),
            ("Finger_Left_3", "Arm_Left_2"), ("Finger_Left_4", "Arm_Left_2"),
            ("Finger_Right_1", "Arm_Right_2"), ("Finger_Right_2", "Arm_Right_2"),
            ("Finger_Right_3", "Arm_Right_2"), ("Finger_Right_4", "Arm_Right_2"),
            ("Body_3", "Body_2"),
            ("Tentacles_Left_1", "Body_3"), ("Tentacles_Right_1", "Body_3"),
            ("Head_1", "Body_3"), ("head3_r1", "Head_1"),
            ("Head_Tentacle_Left_1", "Head_1"),
            ("Head_Tentacle_Left_2", "Head_Tentacle_Left_1"),
            ("Head_Tentacle_Left_3", "Head_1"),
            ("Head_Tentacle_Left_4", "Head_Tentacle_Left_3"),
            ("Head_Tentacle_Right_1", "Head_1"),
            ("Head_Tentacle_Right_2", "Head_Tentacle_Right_1"),
            ("Head_Tentacle_Right_3", "Head_1"),
            ("Head_Tentacle_Right_4", "Head_Tentacle_Right_3"),
        ] {
            let actual_parent = parsed.parts.iter().find(|model_part| model_part.name == part)
                .and_then(|model_part| model_part.parent.as_deref());
            assert_eq!(actual_parent, Some(parent), "incorrect original bone parent for {part}");
        }

        let generated_model = crate::targets::neoforge::v1_21_1::models::generate_neoforge_entity_model_sources(
            &parsed, "ConvertedEntityCthulhuModel", "ported", "com.example"
        ).unwrap();
        assert_eq!(generated_model.class_name, "ConvertedEntityCthulhuModel");
        let model_path = temp.path().join(
            "src/main/java/com/example/client/model/ConvertedEntityCthulhuModel.java"
        );
        std::fs::create_dir_all(model_path.parent().unwrap()).unwrap();
        std::fs::write(&model_path, generated_model.source).unwrap();

        let resources = temp.path().join("resources");
        let animation_path = resources.join("assets/ported/animation/cthulhu/cthulhu.json");
        std::fs::create_dir_all(animation_path.parent().unwrap()).unwrap();
        std::fs::copy(animation_source, &animation_path).unwrap();

        let generated = write_cthulhu_bedrock_animation_java(
            temp.path(), &resources, "com.example", "ported", "ConvertedEntityCthulhu"
        ).unwrap();
        assert_eq!(generated.len(), 2);
        let animations = std::fs::read_to_string(temp.path().join(
            "src/main/java/com/example/client/model/animation/CthulhuAnimations.java"
        )).unwrap();
        for clip in ["IDLE", "SPAWN", "CAST_1", "CAST_2", "BREAK", "BREAK_IDLE", "RECOVER"] {
            assert!(animations.contains(&format!("AnimationDefinition {clip}")),
                "missing original clip {clip}");
        }
        assert!(animations.contains("AnimationChannel.Interpolations.CATMULLROM"));
        assert!(animations.contains("AnimationChannel.Targets.ROTATION"));

        let model_java = std::fs::read_to_string(model_path).unwrap();
        assert!(model_java.contains("CthulhuAnimations.IDLE"));
        assert!(model_java.contains("CthulhuAnimations.BREAK_IDLE"));
        assert!(model_java.contains("CthulhuAnimations.SPAWN"));
        assert!(model_java.contains("KeyframeAnimations.animate"));
    }

    #[test]
    fn restores_original_cthulhu_portal_and_phase_barrier_rendering() {
        let temp = tempfile::tempdir().unwrap();
        let client_root = temp.path().join("src/main/java/com/example/client");
        std::fs::create_dir_all(&client_root).unwrap();
        let renderers_path = client_root.join("ModEntityRenderers.java");
        std::fs::write(&renderers_path, r#"package com.example.client;
public final class ModEntityRenderers {
    void register() {
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU.get(), context -> new MobRenderer<>(
            context, new ConvertedEntityCthulhuModel<>(context.bakeLayer(ConvertedEntityCthulhuModel.LAYER_LOCATION)), 0.0F) {
            @Override public ResourceLocation getTextureLocation(ConvertedEntityCthulhu entity) { return TEXTURE; }
        });
    }
}
"#).unwrap();

        patch_cthulhu_entity_renderer_java(temp.path(), "com.example", "ConvertedEntityCthulhu").unwrap();
        let renderer = std::fs::read_to_string(renderers_path).unwrap();
        assert!(renderer.contains("poseStack.scale(4F, 4F, 4F)"),
            "the original RenderCthulhu.preRenderCallback 4x model scale must be retained");
        assert!(renderer.contains("super.render(entity, entityYaw, partialTick, poseStack, buffer, packedLight)"));
        assert!(renderer.contains("CthulhuBossRenderEffects.render(entity, partialTick, poseStack, buffer)"));

        let effect_path = write_cthulhu_renderer_effects_java(
            temp.path(), "com.example", "ported", "ConvertedEntityCthulhu"
        ).unwrap();
        let effects = std::fs::read_to_string(temp.path().join(effect_path)).unwrap();
        for token in [
            "textures/entity/cthulhu/cthulhu_portal.png",
            "textures/particles/cthulhu/barrier_1.png",
            "textures/particles/cthulhu/barrier_2.png",
            "Axis.YP.rotationDegrees(ticks * 3.0F)",
            "float radius = 30.0F * scale",
            "final int segments = 24",
            "float radius = 48.0F",
            "RenderStateShard.ADDITIVE_TRANSPARENCY",
            "CthulhuBossEvents.phaseForRender(entity) == 2",
            "LightTexture.FULL_BRIGHT",
        ] {
            assert!(effects.contains(token), "missing original Cthulhu renderer behavior: {token}");
        }

        let plan = NativeCthulhuBossPlan {
            entity_registry_name: "lostinfinity:cthulhu".to_owned(),
            spawner_block_registry_name: None,
            fuel_item_registry_name: None,
            spawner_tile_entity_class: None,
            turret_registry_name: None,
            cloud_registry_name: None,
            tentacle_registry_name: None,
            persistent_tentacle_registry_name: None,
            beam_registry_name: None,
            black_hole_registry_name: None,
            rift_registry_name: None,
            healing_orb_registry_name: None,
            statue_registry_name: None,
            death_fx_registry_name: None,
            missile_registry_name: None,
            meteor_registry_name: None,
            turret_bullet_registry_name: None,
            spear_entity_registry_name: None,
            spear_item_registry_name: None,
            sword_balance_item_registry_name: None,
            sword_war_item_registry_name: None,
            sword_peace_item_registry_name: None,
            sword_uncertainty_item_registry_name: None,
            protected_effect_registry_name: None,
        };
        let event_java = generate_cthulhu_boss_events_java(
            "com.example", &plan, None, Some("ConvertedEntityCthulhu")
        );
        assert!(event_java.contains("isActivatedForRender"));
        assert!(event_java.contains("isBarrierActiveForRender"));
        assert!(event_java.contains("phaseForRender"));
        assert!(event_java.contains("cthulhu.modportIsCthulhuActivated()"));
        assert!(event_java.contains("cthulhu.modportIsCthulhuBarrierActive()"));
        assert!(event_java.contains("cthulhu.modportCthulhuPhase()"));
        assert!(event_java.contains("syncRenderState(boss)"));
        assert!(event_java.contains("cthulhu.modportSetCthulhuRenderState("));
    }

}
