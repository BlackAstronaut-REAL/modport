//! NeoForge 1.21.1 player-life, Life Vessel, and armor passive event writer.

use std::fs;
use std::path::Path;

use anyhow::Context;
use crate::conversion::entities::player_life::NativePlayerLifePlan;

fn resource_location_expression(id: &str, default_namespace: &str) -> String {
    let (namespace, path) = id.split_once(':').unwrap_or((default_namespace, id));
    format!(
        "ResourceLocation.fromNamespaceAndPath(\"{}\", \"{}\")",
        namespace.replace('\\', "\\\\").replace('"', "\\\""),
        path.replace('\\', "\\\\").replace('"', "\\\""),
    )
}

fn resource_set_expression(ids: &[String], default_namespace: &str) -> String {
    if ids.is_empty() {
        return "Set.of()".to_owned();
    }
    let entries = ids.iter()
        .map(|id| resource_location_expression(id, default_namespace))
        .collect::<Vec<_>>()
        .join(", ");
    format!("Set.of({entries})")
}

pub fn generate_player_life_events_java(
    package: &str,
    mod_id: &str,
    plan: &NativePlayerLifePlan,
) -> String {
    let life_vessel = plan.life_vessel_item.as_deref()
        .map(|id| resource_location_expression(id, mod_id))
        .unwrap_or_else(|| "null".to_owned());
    let blightcyst = resource_set_expression(&plan.blightcyst_piece_ids, mod_id);
    let pickle_item = plan.pickle_item.as_deref()
        .map(|id| resource_location_expression(id, mod_id))
        .unwrap_or_else(|| "null".to_owned());
    let bionic = resource_set_expression(&plan.bionic_veggitron_piece_ids, mod_id);
    let pickle_man = plan.pickle_man_entity.as_deref()
        .map(|id| resource_location_expression(id, mod_id))
        .unwrap_or_else(|| "null".to_owned());
    let life_vessel_burst_damage = if plan.life_vessel_item.is_some() {
        "                CombatDamage.dealMaxHealthDamage(player, target, 10, 7.0F);"
    } else {
        "                // No Life Vessel is registered in this port."
    };
    let life_vessel_max_health_hit = if plan.life_vessel_item.is_some() {
        r#"    /** Source IMaxAttack hook: charge the vessel or forward max-health damage to its bound player. */
    public static boolean handleLifeVesselMaxHealthHit(Player owner, Entity attacker, float effectiveDamage) {
        if (owner == null || owner.level().isClientSide || effectiveDamage <= 0.0F) return false;
        ItemStack vessel = findLifeVessel(owner);
        if (vessel.isEmpty()) return false;

        CompoundTag data = vesselData(vessel);
        if (!data.contains("charge")) data.putFloat("charge", 0.0F);
        float charge = vesselCharge(data);
        if (charge == 100.0F) return false;

        if (data.hasUUID("target")) {
            UUID targetId = data.getUUID("target");
            ServerPlayer victim = owner.getServer() == null ? null
                : owner.getServer().getPlayerList().getPlayer(targetId);
            if (victim == null) {
                clearLifeVesselStack(vessel);
                return false;
            }
            if (!victim.isRemoved()) {
                if (victim.getHealth() - effectiveDamage <= 0.0F) {
                    clearLifeVesselStack(vessel);
                    owner.level().playSound(null, owner.blockPosition(), SoundEvents.PLAYER_DEATH,
                        SoundSource.MASTER, 1.0F, 1.0F);
                }
                CombatDamage.dealTrueDamageWithoutHitReactions(owner, victim, effectiveDamage);
                return true;
            }
            return false;
        }

        if (owner.getMaxHealth() > 0.0F) {
            float nextCharge = charge + effectiveDamage / owner.getMaxHealth() * 50.0F;
            if (nextCharge >= 100.0F) {
                nextCharge = 100.0F;
                owner.level().playSound(null, owner.blockPosition(), SoundEvents.EXPERIENCE_ORB_PICKUP,
                    SoundSource.MASTER, 1.0F, 1.0F);
            }
            data.putFloat("charge", nextCharge);
            saveVesselData(vessel, data);
        }
        return false;
    }"#
        .to_owned()
    } else {
        "    public static boolean handleLifeVesselMaxHealthHit(Player owner, Entity attacker, float effectiveDamage) { return false; }".to_owned()
    };

    format!(r#"package {package}.combat;

import java.util.List;
import java.util.Set;
import java.util.UUID;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.particles.DustParticleOptions;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.ChatFormatting;
import org.joml.Vector3f;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import net.neoforged.bus.api.EventPriority;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingDeathEvent;
import net.neoforged.neoforge.event.entity.living.LivingIncomingDamageEvent;
import net.neoforged.neoforge.event.entity.player.ItemTooltipEvent;
import net.neoforged.neoforge.event.entity.player.PlayerEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.minecraft.world.InteractionResult;

@EventBusSubscriber(modid = "{mod_id}", bus = EventBusSubscriber.Bus.GAME)
public final class PlayerLifeEvents {{
    public static final String EXTRA_LIVES_KEY = "modport_player_extra_lives";

    private static final String BLIGHTCYST_STORED_DAMAGE_KEY = "modport_blightcyst_stored_damage";
    private static final String BIONIC_MINION_OWNER_KEY = "modport_bionic_veggitron_owner";
    private static final ResourceLocation LIFE_VESSEL_ITEM = {life_vessel};
    private static final ResourceLocation PICKLE_ITEM = {pickle_item};
    private static final ResourceLocation PICKLE_MAN_TYPE = {pickle_man};
    private static final Set<ResourceLocation> BLIGHTCYST_PIECES = {blightcyst};
    private static final Set<ResourceLocation> BIONIC_VEGGITRON_PIECES = {bionic};
    private static final ResourceLocation TRUE_DAMAGE_TYPE =
        ResourceLocation.fromNamespaceAndPath("{mod_id}", "true_damage");

    private PlayerLifeEvents() {{}}

    /** Player lives are persistent and may be granted by any recovered item or effect adapter. */
    public static int getExtraLives(Player player) {{
        return Math.max(0, player.getPersistentData().getInt(EXTRA_LIVES_KEY));
    }}

    public static void setExtraLives(Player player, int lives) {{
        player.getPersistentData().putInt(EXTRA_LIVES_KEY, Math.max(0, lives));
    }}

    public static void grantExtraLives(Player player, int amount) {{
        if (amount <= 0) return;
        long total = (long)getExtraLives(player) + (long)amount;
        setExtraLives(player, (int)Math.min(Integer.MAX_VALUE, total));
    }}

    private static boolean isItem(ItemStack stack, ResourceLocation id) {{
        return id != null && stack != null && !stack.isEmpty()
            && id.equals(BuiltInRegistries.ITEM.getKey(stack.getItem()));
    }}

    private static ItemStack findLifeVessel(Player player) {{
        if (LIFE_VESSEL_ITEM == null) return ItemStack.EMPTY;
        int slots = Math.min(9, player.getInventory().items.size());
        for (int slot = 0; slot < slots; slot++) {{
            ItemStack stack = player.getInventory().items.get(slot);
            if (isLifeVessel(stack)) return stack;
        }}
        return ItemStack.EMPTY;
    }}

    private static boolean isLifeVessel(ItemStack stack) {{
        return isItem(stack, LIFE_VESSEL_ITEM);
    }}

    private static CompoundTag vesselData(ItemStack stack) {{
        return stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
    }}

    private static void saveVesselData(ItemStack stack, CompoundTag data) {{
        if (!stack.isEmpty()) stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
    }}

    private static CompoundTag ensureVesselData(ItemStack stack) {{
        CompoundTag data = vesselData(stack);
        if (!data.contains("charge")) {{
            data.putFloat("charge", 0.0F);
            saveVesselData(stack, data);
        }}
        return data;
    }}

    @SubscribeEvent
    public static void onLifeVesselTooltip(ItemTooltipEvent event) {{
        ItemStack stack = event.getItemStack();
        if (!isLifeVessel(stack)) return;
        CompoundTag data = vesselData(stack);
        event.getToolTip().removeIf(line -> {{
            String text = line.getString();
            return text.contains("While in hotbar this charges when you take max health damage.")
                || text.contains("Current Charge:")
                || text.contains("Right Click: Heal to full.")
                || text.contains("Shift Right Click: Deal 70% max hp to anything in range, uses all charge.")
                || text.contains("Attack: Bind a player.")
                || text.contains("Currently Bound To:");
        }});
        event.getToolTip().add(Component.literal(
            "While in hotbar this charges when you take max health damage.").withStyle(ChatFormatting.GOLD));
        event.getToolTip().add(Component.literal(
            "Current Charge: " + Math.round(vesselCharge(data)) + "%").withStyle(ChatFormatting.GOLD));
        event.getToolTip().add(Component.literal(
            "Right Click: Heal to full.").withStyle(ChatFormatting.GREEN));
        event.getToolTip().add(Component.literal(
            "Shift Right Click: Deal 70% max hp to anything in range, uses all charge.")
            .withStyle(ChatFormatting.DARK_PURPLE));
        event.getToolTip().add(Component.literal(
            "Attack: Bind a player. They take damage on your behalf until their untimely passing.")
            .withStyle(ChatFormatting.YELLOW));
        String boundName = data.hasUUID("target") ? data.getString("targetName") : "Nobody";
        event.getToolTip().add(Component.literal(
            "Currently Bound To: " + boundName).withStyle(data.hasUUID("target") ? ChatFormatting.RED : ChatFormatting.GRAY));
    }}

    private static float vesselCharge(CompoundTag data) {{
        return Math.max(0.0F, Math.min(100.0F, data.getFloat("charge")));
    }}

    private static void clearLifeVesselStack(ItemStack stack) {{
        if (!isLifeVessel(stack)) return;
        CompoundTag data = vesselData(stack);
        data.remove("target");
        data.remove("targetMost");
        data.remove("targetLeast");
        saveVesselData(stack, data);
    }}

    private static int countWorn(Player player, Set<ResourceLocation> pieces) {{
        if (pieces.isEmpty()) return 0;
        int count = 0;
        for (ItemStack stack : player.getArmorSlots()) {{
            if (!stack.isEmpty() && pieces.contains(BuiltInRegistries.ITEM.getKey(stack.getItem()))) count++;
        }}
        return count;
    }}

    private static boolean hasFullSet(Player player, Set<ResourceLocation> pieces) {{
        return pieces.size() >= 4 && countWorn(player, pieces) >= 4;
    }}

    /** Applies the legacy per-piece and full-set max-health damage reductions. */
    public static float applyMaxHealthMitigation(LivingEntity target, float amount) {{
        if (!(target instanceof Player player) || amount <= 0.0F) return amount;
        int blightcystPieces = countWorn(player, BLIGHTCYST_PIECES);
        int bionicPieces = countWorn(player, BIONIC_VEGGITRON_PIECES);
        float reduction = blightcystPieces * 0.02F + bionicPieces * 0.02F;
        if (blightcystPieces >= 4 && hasFullSet(player, BLIGHTCYST_PIECES)) reduction += 0.25F;
        if (bionicPieces >= 4 && hasFullSet(player, BIONIC_VEGGITRON_PIECES)) reduction += 0.07F;
        return Math.max(0.0F, amount * (1.0F - Math.min(0.95F, reduction)));
    }}

    public static float peekBlightcystStoredDamage(Entity attacker) {{
        if (!(attacker instanceof Player player) || !hasFullSet(player, BLIGHTCYST_PIECES)) return 0.0F;
        return Math.max(0.0F, player.getPersistentData().getFloat(BLIGHTCYST_STORED_DAMAGE_KEY));
    }}

    /** Store 25% of actual max-health damage after reductions have been applied. */
    public static void onMaxHealthDamage(LivingEntity target, float actualDamage) {{
        if (!(target instanceof Player player) || actualDamage <= 0.0F
            || !hasFullSet(player, BLIGHTCYST_PIECES)) return;
        float stored = player.getPersistentData().getFloat(BLIGHTCYST_STORED_DAMAGE_KEY);
        player.getPersistentData().putFloat(BLIGHTCYST_STORED_DAMAGE_KEY, stored + actualDamage * 0.25F);
    }}

    /** Consume a Blightcyst store on a successful max-health attack; an empty store hurts its wearer. */
    public static void onSuccessfulMaxHealthAttack(Entity attacker, float storedBonus) {{
        if (!(attacker instanceof Player player) || !hasFullSet(player, BLIGHTCYST_PIECES)) return;
        if (storedBonus > 0.0F) {{
            float remaining = Math.max(0.0F, player.getPersistentData().getFloat(BLIGHTCYST_STORED_DAMAGE_KEY) - storedBonus);
            player.getPersistentData().putFloat(BLIGHTCYST_STORED_DAMAGE_KEY, remaining);
        }} else {{
            float penalty = Math.max(1.0F, player.getMaxHealth() * 0.25F);
            dealDirectTrueDamage(player, penalty);
        }}
    }}

    private static boolean isTrueDamage(DamageSource source) {{
        ResourceLocation id = source.typeHolder().unwrapKey().map(ResourceKey::location).orElse(null);
        return TRUE_DAMAGE_TYPE.equals(id)
            || (id != null && id.getNamespace().equals("minecraft") && id.getPath().equals("magic"));
    }}

    private static void dealDirectTrueDamage(LivingEntity target, float amount) {{
        if (target == null || target.isRemoved() || target.level().isClientSide || amount <= 0.0F) return;
        target.hurt(target.damageSources().magic(), amount);
    }}

    private static Mob findOwnedPickleMan(Player owner) {{
        if (!(owner.level() instanceof ServerLevel level) || PICKLE_MAN_TYPE == null) return null;
        AABB search = owner.getBoundingBox().inflate(64.0D);
        for (Mob mob : level.getEntitiesOfClass(Mob.class, search)) {{
            if (mob.getPersistentData().hasUUID(BIONIC_MINION_OWNER_KEY)
                && owner.getUUID().equals(mob.getPersistentData().getUUID(BIONIC_MINION_OWNER_KEY))) return mob;
        }}
        return null;
    }}

    private static boolean consumeSpacePickle(Player owner) {{
        if (PICKLE_ITEM == null) return false;
        for (ItemStack stack : owner.getInventory().items) {{
            if (isItem(stack, PICKLE_ITEM)) {{ stack.shrink(1); return true; }}
        }}
        for (ItemStack stack : owner.getInventory().offhand) {{
            if (isItem(stack, PICKLE_ITEM)) {{ stack.shrink(1); return true; }}
        }}
        return false;
    }}

    private static void summonPickleMan(Player owner) {{
        if (PICKLE_MAN_TYPE == null || !(owner.level() instanceof ServerLevel level)) return;
        EntityType<?> type = BuiltInRegistries.ENTITY_TYPE.get(PICKLE_MAN_TYPE);
        if (type == null) return;
        Entity minion = type.create(level);
        if (minion == null || !consumeSpacePickle(owner)) return;
        minion.moveTo(owner.getX() + 1.0D, owner.getY(), owner.getZ(), owner.getYRot(), 0.0F);
        minion.getPersistentData().putUUID(BIONIC_MINION_OWNER_KEY, owner.getUUID());
        level.addFreshEntity(minion);
    }}

    private static void playLifeVesselSound(Player player, String soundId, SoundSource source, float volume, float pitch) {{
        SoundEvent sound = BuiltInRegistries.SOUND_EVENT.get(
            ResourceLocation.fromNamespaceAndPath("{mod_id}", soundId)
        );
        if (sound != null) player.level().playSound(null, player.blockPosition(), sound, source, volume, pitch);
    }}

{life_vessel_max_health_hit}

    private static boolean activateLifeVessel(Player player, ItemStack vessel) {{
        if (player.level().isClientSide || !isLifeVessel(vessel)) return false;
        CompoundTag data = ensureVesselData(vessel);
        if (vesselCharge(data) != 100.0F) {{
            player.displayClientMessage(Component.literal("You do not have enough charge to perform this action."), true);
            return false;
        }}

        if (player.isShiftKeyDown()) {{
            playLifeVesselSound(player, "lifevessel_damage", SoundSource.MASTER, 3.0F, 1.0F);
            AABB area = player.getBoundingBox().inflate(20.0D, 10.0D, 20.0D);
            for (LivingEntity target : player.level().getEntitiesOfClass(
                LivingEntity.class, area, entity -> !entity.getUUID().equals(player.getUUID())
            )) {{
                {life_vessel_burst_damage}
                Vec3 velocity = target.getDeltaMovement();
                if (velocity.x <= 7.0D && velocity.x >= -7.0D
                    && velocity.z <= 7.0D && velocity.z >= -7.0D) {{
                    double xBoost = -Math.signum(player.getX() - target.getX()) * 5.0D;
                    double zBoost = -Math.signum(player.getZ() - target.getZ()) * 5.0D;
                    target.push(xBoost, 1.0D, zBoost);
                    target.hurtMarked = true;
                }}
            }}
            data.putFloat("charge", 0.0F);
            saveVesselData(vessel, data);
            return true;
        }}

        playLifeVesselSound(player, "lifevessel_heal", SoundSource.MASTER, 3.0F, 1.0F);
        if (player.getHealth() >= player.getMaxHealth()) {{
            player.displayClientMessage(Component.literal("You are already at full health."), true);
            return true;
        }}

        player.setHealth(player.getMaxHealth());
        data.putFloat("charge", 0.0F);
        saveVesselData(vessel, data);
        if (player.level() instanceof ServerLevel level) {{
            level.sendParticles(ParticleTypes.HEART, player.getX(), player.getY() + 1.0D, player.getZ(),
                20, player.getBbWidth(), 0.5D, player.getBbWidth(), 0.0D);
        }}
        player.displayClientMessage(Component.literal("Your life force has been replenished"), true);
        return true;
    }}

    /** Exact legacy onLeftClickEntity callback; true cancels the ordinary melee attack. */
    public static boolean bindLifeVessel(Player owner, Entity targetEntity, ItemStack vessel) {{
        if (!(targetEntity instanceof Player target) || owner == target || !isLifeVessel(vessel)) return false;
        CompoundTag data = ensureVesselData(vessel);
        if (vesselCharge(data) != 100.0F) {{
            if (owner.level().isClientSide) {{
                owner.displayClientMessage(Component.literal("You do not have enough charge to perform this action."), true);
            }}
            return false;
        }}
        if (data.hasUUID("target")) {{
            if (owner.level().isClientSide) {{
                owner.displayClientMessage(Component.literal("You already have a victim bound to you."), true);
            }}
            return false;
        }}

        data.putUUID("target", target.getUUID());
        data.putString("targetName", target.getDisplayName().getString());
        data.putFloat("charge", 0.0F);
        saveVesselData(vessel, data);

        playLifeVesselSound(owner, "lifevessel_bind", SoundSource.MASTER, 3.0F, 1.0F);
        owner.playSound(SoundEvents.EXPERIENCE_ORB_PICKUP, 1.0F, 1.0F);
        target.playSound(SoundEvents.EXPERIENCE_ORB_PICKUP, 1.0F, 1.0F);
        DustParticleOptions red = new DustParticleOptions(new Vector3f(1.0F, 0.0F, 0.0F), 1.0F);
        if (owner.level() instanceof ServerLevel level) {{
            for (Player bound : List.of(owner, target)) {{
                for (int degree = 0; degree < 360; degree++) {{
                    double angle = Math.toRadians(degree);
                    level.sendParticles(red, bound.getX() + Math.cos(angle), bound.getY() + 1.0D,
                        bound.getZ() + Math.sin(angle), 1, 0.0D, 0.0D, 0.0D, 0.0D);
                }}
            }}
            target.displayClientMessage(Component.literal(
                "Your soul has been bound to " + owner.getDisplayName().getString() + "."), true);
        }} else if (owner.level().isClientSide) {{
            owner.displayClientMessage(Component.literal(
                target.getDisplayName().getString() + " has been bound to this vessel."), true);
        }}
        return true;
    }}

    @SubscribeEvent(priority = EventPriority.HIGHEST)
    public static void onIncomingDamage(LivingIncomingDamageEvent event) {{
        LivingEntity victim = event.getEntity();
        if (victim.level().isClientSide || !(victim instanceof Player player)) return;

        boolean trueDamage = isTrueDamage(event.getSource());
        boolean hasBlightcyst = countWorn(player, BLIGHTCYST_PIECES) > 0;
        boolean hasBionic = countWorn(player, BIONIC_VEGGITRON_PIECES) > 0;

        // Both legacy sets reject ordinary hit damage, but max-health/true damage follows their set rules.
        if ((hasBlightcyst || hasBionic) && !trueDamage) {{
            event.setCanceled(true);
            return;
        }}

        // A Bionic Veggitron Pickle Man is sacrificed to nullify one max-health/true-damage hit.
        if (hasBionic && trueDamage) {{
            Mob minion = findOwnedPickleMan(player);
            if (minion != null) {{
                minion.discard();
                event.setCanceled(true);
            }}
        }}
    }}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide || !isLifeVessel(event.getItemStack())) return;
        boolean activated = activateLifeVessel(player, event.getItemStack());
        event.setCanceled(true);
        event.setCancellationResult(activated ? InteractionResult.SUCCESS : InteractionResult.PASS);
    }}

    @SubscribeEvent
    public static void onLivingDeath(LivingDeathEvent event) {{
        Entity killer = event.getSource().getEntity();
        if (killer instanceof Player player && hasFullSet(player, BIONIC_VEGGITRON_PIECES)) {{
            summonPickleMan(player);
        }}

        if (!(event.getEntity() instanceof Player player)) return;

        int lives = getExtraLives(player);
        if (lives > 0) {{
            setExtraLives(player, lives - 1);
            player.setHealth(Math.max(1.0F, player.getMaxHealth()));
            event.setCanceled(true);
            return;
        }}

    }}

    @SubscribeEvent
    public static void onPlayerClone(PlayerEvent.Clone event) {{
        var original = event.getOriginal().getPersistentData();
        var clone = event.getEntity().getPersistentData();
        clone.putInt(EXTRA_LIVES_KEY, Math.max(0, original.getInt(EXTRA_LIVES_KEY)));
        clone.putFloat(BLIGHTCYST_STORED_DAMAGE_KEY, Math.max(0.0F, original.getFloat(BLIGHTCYST_STORED_DAMAGE_KEY)));
    }}
}}
"#)
}

fn write_life_vessel_item_override(
    output_root: &Path,
    package: &str,
    registry_name: &str,
) -> anyhow::Result<Vec<String>> {
    let package_path = package.replace('.', "/");
    let registry_path = registry_name.rsplit(':').next().unwrap_or(registry_name);
    let registry_file = output_root.join("src/main/java").join(&package_path).join("registry/ModItems.java");
    let mut registry_source = fs::read_to_string(&registry_file)
        .with_context(|| format!("reading {}", registry_file.display()))?;

    let registry_keys = [registry_path, registry_name];
    let line_start = registry_source
        .match_indices('\n')
        .map(|(index, _)| index + 1)
        .chain(std::iter::once(0))
        .filter(|start| *start < registry_source.len())
        .find(|start| {
            let end = registry_source[*start..].find('\n').map(|offset| *start + offset).unwrap_or(registry_source.len());
            let line = &registry_source[*start..end];
            registry_keys.iter().any(|key| {
                line.contains(&format!("register(\"{key}\""))
                    || line.contains(&format!("registerSimpleItem(\"{key}\""))
            })
        })
        .context("Life Vessel was discovered but its ModItems registration was not emitted")?;
    let line_end = registry_source[line_start..]
        .find('\n')
        .map(|offset| line_start + offset)
        .unwrap_or(registry_source.len());
    let line = registry_source[line_start..line_end].to_owned();
    let item_class = "LifeVesselItem";
    let qualified_class = format!("{package}.item.{item_class}");

    let matched_registry_key = registry_keys.iter().copied().find(|key| {
        line.contains(&format!("ITEMS.registerSimpleItem(\"{key}\", "))
            || line.contains(&format!("ITEMS.register(\"{key}\", "))
    }).context("Life Vessel registration line did not contain a supported DeferredRegister call")?;
    let simple_prefix = format!("ITEMS.registerSimpleItem(\"{matched_registry_key}\", ");
    let register_prefix = format!("ITEMS.register(\"{matched_registry_key}\", ");
    let parent_class;
    let replacement;
    if let Some(prefix_index) = line.find(&simple_prefix) {
        let properties_start = prefix_index + simple_prefix.len();
        let properties = line[properties_start..]
            .strip_suffix(");")
            .context("could not parse Life Vessel simple-item properties")?
            .trim();
        parent_class = "Item".to_owned();
        replacement = format!(
            "{}ITEMS.register(\"{matched_registry_key}\", () -> new {qualified_class}({properties}));",
            &line[..prefix_index]
        );
    } else if let Some(prefix_index) = line.find(&register_prefix) {
        let supplier_marker = "() -> new ";
        let supplier_start = line[prefix_index + register_prefix.len()..]
            .find(supplier_marker)
            .map(|offset| prefix_index + register_prefix.len() + offset)
            .context("Life Vessel registration does not use a supported item factory")?;
        let class_start = supplier_start + supplier_marker.len();
        let class_end = line[class_start..]
            .find('(')
            .map(|offset| class_start + offset)
            .context("Life Vessel item factory has no constructor call")?;
        parent_class = line[class_start..class_end].to_owned();
        replacement = format!(
            "{}{}{}",
            &line[..class_start],
            qualified_class,
            &line[class_end..]
        );
    } else {
        anyhow::bail!("could not locate a supported Life Vessel ModItems registration");
    }

    registry_source.replace_range(line_start..line_end, &replacement);
    fs::write(&registry_file, registry_source)?;

    let item_root = output_root.join("src/main/java").join(&package_path).join("item");
    fs::create_dir_all(&item_root)?;
    let item_java = format!(r#"package {package}.item;

import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import {package}.combat.PlayerLifeEvents;

public final class {item_class} extends {parent_class} {{
    public {item_class}(Item.Properties properties) {{
        super(properties);
    }}

    @Override
    public boolean onLeftClickEntity(ItemStack stack, Player player, Entity entity) {{
        return PlayerLifeEvents.bindLifeVessel(player, entity, stack);
    }}
}}
"#);
    fs::write(item_root.join(format!("{item_class}.java")), item_java)?;
    Ok(vec![
        format!("src/main/java/{package_path}/item/{item_class}.java"),
        format!("src/main/java/{package_path}/registry/ModItems.java"),
    ])
}

pub fn write_player_life_events_java(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    plan: &NativePlayerLifePlan,
) -> anyhow::Result<Vec<String>> {
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/")).join("combat");
    fs::create_dir_all(&java_root)?;
    fs::write(
        java_root.join("PlayerLifeEvents.java"),
        generate_player_life_events_java(package, mod_id, plan),
    )?;
    let mut generated = vec![format!("src/main/java/{}/combat/PlayerLifeEvents.java", package.replace('.', "/"))];
    if let Some(item_id) = plan.life_vessel_item.as_deref() {
        generated.extend(write_life_vessel_item_override(output_root, package, item_id)?);
    }
    if let Some(item_id) = plan.puppet_master_item.as_deref() {
        generated.extend(crate::targets::neoforge::v1_21_1::runtime::puppet_master::write_puppet_master_runtime_java(
            output_root, package, mod_id, item_id,
        )?);
    }
    Ok(generated)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omits_life_vessel_combat_dependency_when_no_life_vessel_is_registered() {
        let java = generate_player_life_events_java(
            "com.example", "example", &NativePlayerLifePlan::default()
        );
        assert!(!java.contains("CombatDamage."));
        assert!(java.contains("LIFE_VESSEL_ITEM = null;"));
    }

    #[test]
    fn emits_life_vessel_left_click_item_override_for_simple_registration() {
        let temp = tempfile::tempdir().unwrap();
        let registry_dir = temp.path().join("src/main/java/com/example/registry");
        std::fs::create_dir_all(&registry_dir).unwrap();
        std::fs::write(
            registry_dir.join("ModItems.java"),
            r#"package com.example.registry;
public final class ModItems {
    public static final DeferredItem<Item> LIFE_VESSEL =
        ITEMS.registerSimpleItem("lifevessel", new Item.Properties().stacksTo(1));
}
"#,
        ).unwrap();

        let generated = write_life_vessel_item_override(
            temp.path(), "com.example", "lostinfinity:lifevessel"
        ).unwrap();
        assert!(generated.iter().any(|path| path.ends_with("item/LifeVesselItem.java")));

        let registry = std::fs::read_to_string(registry_dir.join("ModItems.java")).unwrap();
        assert!(registry.contains(
            "ITEMS.register(\"lifevessel\", () -> new com.example.item.LifeVesselItem(new Item.Properties().stacksTo(1)))"
        ));
        assert!(!registry.contains("registerSimpleItem(\"lifevessel\""));

        let item = std::fs::read_to_string(
            temp.path().join("src/main/java/com/example/item/LifeVesselItem.java")
        ).unwrap();
        assert!(item.contains("public final class LifeVesselItem extends Item"));
        assert!(item.contains("boolean onLeftClickEntity(ItemStack stack, Player player, Entity entity)"));
        assert!(item.contains("PlayerLifeEvents.bindLifeVessel(player, entity, stack)"));
    }

    #[test]
    fn wraps_existing_custom_life_vessel_item_parent() {
        let temp = tempfile::tempdir().unwrap();
        let registry_dir = temp.path().join("src/main/java/com/example/registry");
        std::fs::create_dir_all(&registry_dir).unwrap();
        std::fs::write(
            registry_dir.join("ModItems.java"),
            r#"package com.example.registry;
public final class ModItems {
    public static final DeferredItem<com.example.item.LoreLifeVessel> LIFE_VESSEL =
        ITEMS.register("lifevessel", () -> new com.example.item.LoreLifeVessel(new Item.Properties()));
}
"#,
        ).unwrap();

        write_life_vessel_item_override(temp.path(), "com.example", "lostinfinity:lifevessel").unwrap();
        let registry = std::fs::read_to_string(registry_dir.join("ModItems.java")).unwrap();
        assert!(registry.contains("new com.example.item.LifeVesselItem(new Item.Properties())"));
        let item = std::fs::read_to_string(
            temp.path().join("src/main/java/com/example/item/LifeVesselItem.java")
        ).unwrap();
        assert!(item.contains("extends com.example.item.LoreLifeVessel"));
    }

    #[test]
    fn emits_life_vessel_left_click_item_override_for_simple_registration() {
        let temp = tempfile::tempdir().unwrap();
        let registry_dir = temp.path().join("src/main/java/com/example/registry");
        std::fs::create_dir_all(&registry_dir).unwrap();
        std::fs::write(
            registry_dir.join("ModItems.java"),
            r#"package com.example.registry;
public final class ModItems {
    public static final DeferredItem<Item> LIFE_VESSEL =
        ITEMS.registerSimpleItem("lifevessel", new Item.Properties().stacksTo(1));
}
"#,
        ).unwrap();

        let generated = write_life_vessel_item_override(
            temp.path(), "com.example", "lostinfinity:lifevessel"
        ).unwrap();
        assert!(generated.iter().any(|path| path.ends_with("item/LifeVesselItem.java")));

        let registry = std::fs::read_to_string(registry_dir.join("ModItems.java")).unwrap();
        assert!(registry.contains(
            "ITEMS.register(\"lifevessel\", () -> new com.example.item.LifeVesselItem(new Item.Properties().stacksTo(1)))"
        ));
        assert!(!registry.contains("registerSimpleItem(\"lifevessel\""));

        let item = std::fs::read_to_string(
            temp.path().join("src/main/java/com/example/item/LifeVesselItem.java")
        ).unwrap();
        assert!(item.contains("public final class LifeVesselItem extends Item"));
        assert!(item.contains("boolean onLeftClickEntity(ItemStack stack, Player player, Entity entity)"));
        assert!(item.contains("PlayerLifeEvents.bindLifeVessel(player, entity, stack)"));
    }

    #[test]
    fn wraps_existing_custom_life_vessel_item_parent() {
        let temp = tempfile::tempdir().unwrap();
        let registry_dir = temp.path().join("src/main/java/com/example/registry");
        std::fs::create_dir_all(&registry_dir).unwrap();
        std::fs::write(
            registry_dir.join("ModItems.java"),
            r#"package com.example.registry;
public final class ModItems {
    public static final DeferredItem<com.example.item.LoreLifeVessel> LIFE_VESSEL =
        ITEMS.register("lifevessel", () -> new com.example.item.LoreLifeVessel(new Item.Properties()));
}
"#,
        ).unwrap();

        write_life_vessel_item_override(temp.path(), "com.example", "lostinfinity:lifevessel").unwrap();
        let registry = std::fs::read_to_string(registry_dir.join("ModItems.java")).unwrap();
        assert!(registry.contains("new com.example.item.LifeVesselItem(new Item.Properties())"));
        let item = std::fs::read_to_string(
            temp.path().join("src/main/java/com/example/item/LifeVesselItem.java")
        ).unwrap();
        assert!(item.contains("extends com.example.item.LoreLifeVessel"));
    }

    #[test]
    fn generated_runtime_covers_player_lives_vessel_and_first_two_armor_sets() {
        let plan = NativePlayerLifePlan {
            life_vessel_item: Some("lostinfinity:lifevessel".to_owned()),
            puppet_master_item: Some("lostinfinity:puppet_master".to_owned()),
            pickle_item: Some("lostinfinity:pickle".to_owned()),
            blightcyst_piece_ids: vec![
                "lostinfinity:blightcyst_helmet".to_owned(),
                "lostinfinity:blightcyst_chestplate".to_owned(),
                "lostinfinity:blightcyst_leggings".to_owned(),
                "lostinfinity:blightcyst_boots".to_owned(),
            ],
            bionic_veggitron_piece_ids: vec![
                "lostinfinity:bionicveggitron_helmet".to_owned(),
                "lostinfinity:bionicveggitron_chestplate".to_owned(),
                "lostinfinity:bionicveggitron_leggings".to_owned(),
                "lostinfinity:bionicveggitron_boots".to_owned(),
            ],
            pickle_man_entity: Some("lostinfinity:pickle_man".to_owned()),
        };
        let java = generate_player_life_events_java("com.example.ported", "lostinfinity", &plan);
        assert!(java.contains("grantExtraLives(Player player, int amount)"));
        assert!(java.contains("LivingDeathEvent event"));
        assert!(java.contains("handleLifeVesselMaxHealthHit"));
        assert!(java.contains("data.putFloat(\"charge\", nextCharge)"));
        assert!(java.contains("data.hasUUID(\"target\")"));
        assert!(java.contains("vesselData(vessel)"));
        assert!(!java.contains("modport_life_vessel_charge"));
        assert!(java.contains("player.getInventory().items.size()"));
        assert!(!java.contains("AttackEntityEvent"));
        assert!(!java.contains("onAttackEntity"));
        assert!(java.contains("bindLifeVessel(Player owner, Entity targetEntity, ItemStack vessel)"));
        assert!(!java.contains("PlayerInteractEvent.EntityInteract event"));
        assert!(java.contains("player.isShiftKeyDown()"));
        assert!(java.contains("inflate(20.0D, 10.0D, 20.0D)"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, target, 10, 7.0F)"));
        assert!(java.contains("player.getHealth() == player.getMaxHealth()"));
        assert!(java.contains("You already have a victim bound to you."));
        assert!(java.contains("data.putUUID(\"target\", target.getUUID())"));
        assert!(java.contains("public static boolean bindLifeVessel(Player owner, Entity targetEntity, ItemStack vessel)"));
        assert!(!java.contains("AttackEntityEvent"));
        assert!(!java.contains("onAttackEntity"));
        assert!(java.contains("ensureVesselData(ItemStack stack)"));
        assert!(java.contains("CompoundTag data = ensureVesselData(vessel)"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, target, 10, 7.0F)"));
        assert!(java.contains("CombatDamage.dealTrueDamageWithoutHitReactions(owner, victim, effectiveDamage)"));
        assert!(java.contains("onLifeVesselTooltip(ItemTooltipEvent event)"));
        assert!(java.contains("While in hotbar this charges when you take max health damage."));
        assert!(java.contains("Shift Right Click: Deal 70% max hp"));
        assert!(java.contains("Attack: Bind a player."));
        assert!(java.contains("DustParticleOptions"));
        assert!(java.contains("event.setCanceled(true)"));
        assert!(java.contains("BLIGHTCYST_STORED_DAMAGE_KEY"));
        assert!(java.contains("actualDamage * 0.25F"));
        assert!(java.contains("reduction += 0.25F"));
        assert!(java.contains("reduction += 0.07F"));
        assert!(java.contains("source.typeHolder().unwrapKey()"));
        assert!(java.contains("BIONIC_MINION_OWNER_KEY"));
        assert!(java.contains("consumeSpacePickle(owner)"));
        assert!(java.contains("summonPickleMan"));
    }
}
