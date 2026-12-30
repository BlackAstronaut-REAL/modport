//! NeoForge 1.21.1 owner-reactive minion, summon, and target runtime.

use crate::conversion::combat::plan::{
    NativeHotbarMinionTargetRule, NativeMinionSummonRule, NativeOwnerReactiveMinionRule,
};
use crate::targets::neoforge::v1_21_1::runtime::java::{java_float_literal, java_string_literal};

pub fn generate_owner_reactive_minion_hooks_java(
    package: &str,
    mod_id: &str,
    minion_rules: &[NativeOwnerReactiveMinionRule],
    summon_rules: &[NativeMinionSummonRule],
    hotbar_target_rules: &[NativeHotbarMinionTargetRule],
) -> String {
    let item_location = |id: &str| format!(
        "ResourceLocation.fromNamespaceAndPath({}, {})",
        java_string_literal(mod_id), java_string_literal(id)
    );
    let entity_location = |id: &str| {
        let (namespace, path) = id.split_once(':').unwrap_or((mod_id, id));
        format!(
            "ResourceLocation.fromNamespaceAndPath({}, {})",
            java_string_literal(namespace), java_string_literal(path)
        )
    };
    let owner_entries = minion_rules.iter().map(|rule| {
        let mode_tag = rule.mode_tag.as_deref().map(java_string_literal)
            .unwrap_or_else(|| "null".to_owned());
        let damage_classes = rule.attack_damage_classes.iter().map(|value| java_string_literal(value))
            .collect::<Vec<_>>().join(", ");
        format!(
            "        new OwnerRule({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}L, {}D, {}D, List.of({}))",
            item_location(&rule.registry_name),
            java_string_literal(&rule.entity_class),
            rule.owner_reactive,
            rule.max_health_reactive,
            rule.maximum_lives,
            rule.initial_lives,
            rule.follows_owner,
            mode_tag,
            rule.standby_mode,
            rule.reactive_mode,
            rule.target_mode,
            rule.genocide_mode,
            rule.pose_count,
            rule.attack_divisor,
            rule.attack_cooldown_millis,
            rule.attack_speed,
            rule.genocide_radius,
            damage_classes
        )
    }).collect::<Vec<_>>().join(",\n");
    let summon_entries = summon_rules.iter().map(|rule| format!(
        "        new SummonRule({}, {}, {}, {}, {}, {}L, {}, {}, {}, {}, {}, {}, {}, {})",
        item_location(&rule.item_registry_name),
        entity_location(&rule.entity_registry_name),
        rule.maximum_lives,
        rule.initial_lives,
        rule.added_lives,
        rule.cooldown_millis,
        rule.despawn_previous,
        rule.preserve_existing,
        rule.despawn_on_cooldown,
        rule.spawn_count,
        rule.sets_pose,
        rule.tracks_item_stack,
        rule.sets_hand,
        rule.sets_last_slot
    )).collect::<Vec<_>>().join(",\n");
    let target_entries = hotbar_target_rules.iter().map(|rule| format!(
        "        new HotbarTargetRule({}, {}, {}, {}, {})",
        item_location(&rule.item_registry_name),
        item_location(&rule.minion_registry_name),
        java_string_literal(&rule.mode_tag),
        rule.reactive_mode,
        rule.unwrap_projectile_owner
    )).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.OwnableEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.projectile.Projectile;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.phys.Vec3;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.tick.PlayerTickEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class LegacyMinionHooks {{
    private static final String OWNER_TAG = "modport_legacy_minion_owner";
    private static final String LIVES_TAG = "modport_legacy_minion_lives";
    private static final String TRACKED_ITEM_TAG = "modport_legacy_minion_item";
    private static final String TRACKED_SLOT_TAG = "modport_legacy_minion_slot";
    private static final String POSE_TAG = "modport_legacy_minion_pose";
    private static final String TARGET_TAG = "modport_legacy_minion_target";
    private static final String LAST_ATTACK_TAG = "modport_legacy_minion_last_attack";
    private static final List<OwnerRule> OWNER_RULES = List.of(
{owner_entries}
    );
    private static final List<SummonRule> SUMMON_RULES = List.of(
{summon_entries}
    );
    private static final List<HotbarTargetRule> HOTBAR_TARGET_RULES = List.of(
{target_entries}
    );

    private record OwnerRule(ResourceLocation entity, String entityClass, boolean ownerReactive,
        boolean maxHealthReactive, int maximumLives, int initialLives, boolean followsOwner, String modeTag,
        int standbyMode, int reactiveMode, int targetMode, int genocideMode, int poseCount,
        int attackDivisor, long attackCooldownMillis, double attackSpeed, double genocideRadius,
        List<String> damageClasses) {{}}
    private record SummonRule(ResourceLocation item, ResourceLocation entityType,
        int maximumLives, int initialLives, int addedLives, long cooldownMillis, boolean despawnPrevious,
        boolean preserveExisting, boolean despawnOnCooldown, int spawnCount, boolean setsPose,
        boolean tracksItemStack, boolean setsHand, boolean setsLastSlot) {{}}
    private record HotbarTargetRule(ResourceLocation item, ResourceLocation minion,
        String modeTag, int reactiveMode, boolean unwrapProjectileOwner) {{}}

    private LegacyMinionHooks() {{}}

    @SubscribeEvent
    public static void onSummonItemUse(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide) return;
        ItemStack stack = event.getItemStack();
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        for (SummonRule rule : SUMMON_RULES) {{
            if (!rule.item().equals(itemId)) continue;
            event.setCanceled(true);
            // Resolve the entity only during gameplay, after NeoForge has completed registration.
            if (!BuiltInRegistries.ENTITY_TYPE.containsKey(rule.entityType())) return;
            EntityType<?> entityType = BuiltInRegistries.ENTITY_TYPE.get(rule.entityType());
            if (entityType == null) return;
            long now = System.currentTimeMillis();
            CompoundTag itemData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (now - itemData.getLong("lastUse") <= rule.cooldownMillis()) {{
                if (rule.despawnOnCooldown()) {{
                    for (Entity previous : allOwnedMinions(player)) previous.discard();
                }}
                return;
            }}

            List<Entity> owned = allOwnedMinions(player);
            Entity existing = null;
            if (rule.spawnCount() <= 1 && (!rule.despawnPrevious() || rule.preserveExisting())) {{
                for (Entity minion : owned) {{
                    if (minion.getType() == entityType) {{
                        existing = minion;
                        break;
                    }}
                }}
            }}
            if (rule.despawnPrevious()) {{
                for (Entity previous : owned) {{
                    if (previous != existing) previous.discard();
                }}
            }}
            if (existing != null) {{
                CompoundTag minionData = existing.getPersistentData();
                int lives = minionData.contains(LIVES_TAG) ? minionData.getInt(LIVES_TAG) : rule.initialLives();
                minionData.putInt(LIVES_TAG, Math.min(rule.maximumLives(), lives + rule.addedLives()));
            }} else {{
                int spawnCount = Math.max(1, rule.spawnCount());
                for (int spawnIndex = 0; spawnIndex < spawnCount; spawnIndex++) {{
                    Entity minion = entityType.create(player.level());
                    if (minion == null) continue;
                    minion.setPos(player.getX(), player.getY(), player.getZ());
                    CompoundTag minionData = minion.getPersistentData();
                    minionData.putUUID(OWNER_TAG, player.getUUID());
                    minionData.putInt(LIVES_TAG, rule.initialLives());
                    if (rule.tracksItemStack()) minionData.putString(TRACKED_ITEM_TAG, itemId.toString());
                    if (rule.setsLastSlot()) minionData.putInt(TRACKED_SLOT_TAG, player.getInventory().selected);
                    if (rule.setsHand()) minionData.putInt("modport_legacy_minion_hand", event.getHand().ordinal());
                    if (rule.setsPose()) minionData.putInt(POSE_TAG, spawnIndex);
                    player.level().addFreshEntity(minion);
                }}
            }}
            itemData.putLong("lastUse", now);
            stack.set(DataComponents.CUSTOM_DATA, CustomData.of(itemData));
            return;
        }}
    }}

    @SubscribeEvent
    public static void onOwnerTick(PlayerTickEvent.Post event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide) return;
        for (OwnerRule rule : OWNER_RULES) {{
            for (Entity minion : ownedMinions(player)) {{
                if (!BuiltInRegistries.ENTITY_TYPE.getKey(minion.getType()).equals(rule.entity())) continue;
                CompoundTag minionData = minion.getPersistentData();
                if (minionData.contains(TRACKED_ITEM_TAG) && findTrackedStack(player, minion).isEmpty()) {{
                    minion.discard();
                    continue;
                }}
                if (rule.modeTag() != null && rule.poseCount() > 1 && rule.attackDivisor() > 0) {{
                    tickCommandMinion(player, minion, rule);
                }} else if (rule.followsOwner()) {{
                    minion.setPos(player.getX(), player.getY() + 1.0D, player.getZ());
                    minion.setYRot(0.0F);
                    minion.setXRot(0.0F);
                }}
            }}
        }}
    }}

    private static ItemStack findTrackedStack(Player player, Entity minion) {{
        CompoundTag data = minion.getPersistentData();
        if (!data.contains(TRACKED_ITEM_TAG)) return ItemStack.EMPTY;
        String tracked = data.getString(TRACKED_ITEM_TAG);
        int rememberedSlot = data.getInt(TRACKED_SLOT_TAG);
        if (rememberedSlot >= 0 && rememberedSlot < player.getInventory().items.size()) {{
            ItemStack candidate = player.getInventory().items.get(rememberedSlot);
            if (!candidate.isEmpty() && tracked.equals(BuiltInRegistries.ITEM.getKey(candidate.getItem()).toString())) return candidate;
        }}
        for (ItemStack candidate : player.getInventory().items) {{
            if (!candidate.isEmpty() && tracked.equals(BuiltInRegistries.ITEM.getKey(candidate.getItem()).toString())) return candidate;
        }}
        for (ItemStack candidate : player.getInventory().offhand) {{
            if (!candidate.isEmpty() && tracked.equals(BuiltInRegistries.ITEM.getKey(candidate.getItem()).toString())) return candidate;
        }}
        return ItemStack.EMPTY;
    }}

    private static void tickCommandMinion(Player owner, Entity minion, OwnerRule rule) {{
        ItemStack tracked = findTrackedStack(owner, minion);
        if (tracked.isEmpty()) {{
            minion.discard();
            return;
        }}
        CompoundTag stackData = tracked.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        CompoundTag minionData = minion.getPersistentData();
        int mode = stackData.getInt(rule.modeTag());
        int pose = Math.floorMod(minionData.getInt(POSE_TAG), Math.max(1, rule.poseCount()));
        LivingEntity target = null;

        if (mode == rule.standbyMode()) {{
            minionData.remove(TARGET_TAG);
            positionAtPose(owner, minion, pose);
            minion.setDeltaMovement(Vec3.ZERO);
            return;
        }}
        if (mode == rule.targetMode() && owner.tickCount % 20 == 0) {{
            LivingEntity ownerTarget = owner.getLastHurtMob();
            if (ownerTarget != null && ownerTarget.isAlive()) minionData.putUUID(TARGET_TAG, ownerTarget.getUUID());
            else minionData.remove(TARGET_TAG);
        }}
        if (mode == rule.genocideMode() && owner.tickCount % 20 == 0) {{
            LivingEntity nearest = owner.level().getEntitiesOfClass(
                LivingEntity.class, owner.getBoundingBox().inflate(rule.genocideRadius()),
                candidate -> isValidMinionTarget(owner, candidate)
            ).stream().min((left, right) -> Double.compare(
                left.distanceToSqr(owner), right.distanceToSqr(owner)
            )).orElse(null);
            if (nearest != null) minionData.putUUID(TARGET_TAG, nearest.getUUID());
            else minionData.remove(TARGET_TAG);
        }}
        if (minionData.hasUUID(TARGET_TAG)) {{
            java.util.UUID targetId = minionData.getUUID(TARGET_TAG);
            target = owner.level().getEntitiesOfClass(
                LivingEntity.class, owner.getBoundingBox().inflate(128.0D),
                candidate -> candidate.getUUID().equals(targetId)
            ).stream().findFirst().orElse(null);
        }}
        if (!isValidMinionTarget(owner, target)) {{
            minionData.remove(TARGET_TAG);
            positionAtPose(owner, minion, pose);
            minion.setDeltaMovement(Vec3.ZERO);
            return;
        }}

        Vec3 destination = new Vec3(target.getX(), target.getY() + target.getBbHeight() * 0.5D, target.getZ());
        Vec3 motion = destination.subtract(minion.position());
        if (motion.lengthSqr() > 0.0001D) {{
            minion.setDeltaMovement(motion.normalize().scale(rule.attackSpeed()));
            minion.hasImpulse = true;
        }}
        if (minion.getBoundingBox().inflate(0.35D).intersects(target.getBoundingBox())) {{
            long now = System.currentTimeMillis();
            long previous = minionData.getLong(LAST_ATTACK_TAG);
            if (now - previous >= rule.attackCooldownMillis()) {{
                Vec3 targetMotion = target.getDeltaMovement();
                var hit = CombatDamage.dealMaxHealthDamage(
                    owner, target, rule.attackDivisor(), 1.0F, rule.damageClasses()
                );
                if (hit.didSuccessfulHit() && hit.targetHealthChanged()) {{
                    target.setDeltaMovement(targetMotion);
                }}
                minionData.putLong(LAST_ATTACK_TAG, now);
            }}
        }}
    }}

    private static boolean isValidMinionTarget(Player owner, LivingEntity candidate) {{
        if (candidate == null || candidate == owner || !candidate.isAlive() || candidate.isRemoved()) return false;
        if (candidate instanceof Player player && (player.isCreative() || player.isSpectator())) return false;
        CompoundTag data = candidate.getPersistentData();
        if (data.getBoolean("modport_legacy_imax_attack_immune")) return false;
        if (candidate instanceof OwnableEntity ownable
            && owner.getUUID().equals(ownable.getOwnerUUID())) return false;
        return !data.hasUUID(OWNER_TAG);
    }}

    private static void positionAtPose(Player owner, Entity minion, int pose) {{
        double[][] offsets = {{
            {{0.25D, 1.0D, -0.5D}}, {{0.5D, 1.1D, -0.55D}}, {{0.75D, 1.2D, -0.6D}},
            {{-0.25D, 1.0D, -0.5D}}, {{-0.5D, 1.1D, -0.55D}}, {{-0.75D, 1.2D, -0.6D}}
        }};
        double[] offset = offsets[Math.floorMod(pose, offsets.length)];
        float yaw = owner.getYRot();
        double radians = Math.toRadians(yaw);
        double x = offset[0] * Math.cos(radians) - offset[2] * Math.sin(radians);
        double z = offset[0] * Math.sin(radians) + offset[2] * Math.cos(radians);
        minion.setPos(owner.getX() + x, owner.getY() + offset[1], owner.getZ() + z);
        minion.setYRot(yaw);
        minion.setXRot(0.0F);
    }}

    public static void onMaxHealthHit(Player player, Entity attacker) {{
        if (player == null || player.level().isClientSide || attacker == null || HOTBAR_TARGET_RULES.isEmpty()) return;
        Entity resolved = attacker;
        if (resolved instanceof Projectile projectile && projectile.getOwner() != null) resolved = projectile.getOwner();
        if (!(resolved instanceof LivingEntity livingAttacker)) return;
        for (HotbarTargetRule rule : HOTBAR_TARGET_RULES) {{
            boolean modeActive = false;
            for (int slot = 0; slot < Math.min(9, player.getInventory().items.size()); slot++) {{
                ItemStack stack = player.getInventory().items.get(slot);
                if (stack.isEmpty() || !rule.item().equals(BuiltInRegistries.ITEM.getKey(stack.getItem()))) continue;
                CompoundTag itemData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                if (itemData.getInt(rule.modeTag()) == rule.reactiveMode()) modeActive = true;
                if (modeActive) break;
            }}
            if (!modeActive) continue;
            for (Entity minion : ownedMinions(player)) {{
                if (rule.minion().equals(BuiltInRegistries.ENTITY_TYPE.getKey(minion.getType()))) {{
                    minion.getPersistentData().putUUID(TARGET_TAG, livingAttacker.getUUID());
                }}
            }}
        }}
    }}

    public static void applyMaxHealthOwnerReactions(Player player, DamageResult result) {{
        if (player == null || player.level().isClientSide || OWNER_RULES.isEmpty()) return;
        for (OwnerRule rule : OWNER_RULES) {{
            if (!rule.maxHealthReactive()) continue;
            for (Entity minion : allOwnedMinions(player)) {{
                if (!BuiltInRegistries.ENTITY_TYPE.getKey(minion.getType()).equals(rule.entity())) continue;
                CompoundTag data = minion.getPersistentData();
                int currentLives = data.contains(LIVES_TAG) ? data.getInt(LIVES_TAG) : rule.initialLives();
                int remainingLives = Math.max(0, currentLives - 1);
                data.putInt(LIVES_TAG, remainingLives);
                result.markMissed();
                if (remainingLives <= 0) minion.discard();
            }}
        }}
    }}

    public static void applyTrueDamageOwnerReactions(LivingEntity target, DamageResult result) {{
        if (!(target instanceof Player player) || player.level().isClientSide || OWNER_RULES.isEmpty()) return;
        for (OwnerRule rule : OWNER_RULES) {{
            if (!rule.ownerReactive()) continue;
            for (Entity minion : allOwnedMinions(player)) {{
                if (!BuiltInRegistries.ENTITY_TYPE.getKey(minion.getType()).equals(rule.entity())) continue;
                CompoundTag data = minion.getPersistentData();
                int currentLives = data.contains(LIVES_TAG) ? data.getInt(LIVES_TAG) : rule.initialLives();
                int remainingLives = Math.max(0, currentLives - 1);
                data.putInt(LIVES_TAG, remainingLives);
                result.markMissed();
                if (remainingLives <= 0) minion.discard();
            }}
        }}
    }}

    /** Loaded owner-linked entities are tracked independently of player distance. */
    private static List<Entity> allOwnedMinions(Player player) {{
        if (!(player.level() instanceof ServerLevel serverLevel)) return List.of();
        List<Entity> owned = new ArrayList<>();
        for (Entity candidate : serverLevel.getAllEntities()) {{
            CompoundTag data = candidate.getPersistentData();
            if (data.hasUUID(OWNER_TAG) && player.getUUID().equals(data.getUUID(OWNER_TAG))) {{
                owned.add(candidate);
            }}
        }}
        return owned;
    }}

    private static List<Entity> ownedMinions(Player player) {{
        List<Entity> owned = new ArrayList<>();
        for (Entity candidate : player.level().getEntitiesOfClass(
            Entity.class, player.getBoundingBox().inflate(128.0D)
        )) {{
            CompoundTag data = candidate.getPersistentData();
            if (data.hasUUID(OWNER_TAG) && player.getUUID().equals(data.getUUID(OWNER_TAG))) {{
                owned.add(candidate);
            }}
        }}
        return owned;
    }}
}}
"#,
        owner_entries=if owner_entries.is_empty() {
            "        // No source-backed owner-linked minions were identified.".to_owned()
        } else { owner_entries },
        summon_entries=if summon_entries.is_empty() {
            "        // No source-backed ISummon item creates a minion.".to_owned()
        } else { summon_entries },
        target_entries=if target_entries.is_empty() {
            "        // No source-backed IHotbarHit minion target callbacks were identified.".to_owned()
        } else { target_entries },
    )
}
