//! Player life persistence, Life Vessel behavior, and source-discovered armor set passives.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct NativePlayerLifePlan {
    pub life_vessel_item: Option<String>,
    pub pickle_item: Option<String>,
    pub blightcyst_piece_ids: Vec<String>,
    pub bionic_veggitron_piece_ids: Vec<String>,
    pub pickle_man_entity: Option<String>,
}

fn path_id(value: &str) -> &str {
    value.rsplit(':').next().unwrap_or(value)
}

fn is_armor_piece_id(value: &str, set_name: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.contains(set_name)
        && ["helmet", "helm", "head", "chest", "body", "plate", "leggings", "boots"]
            .iter()
            .any(|part| lower.contains(part))
}

/// Recover item/entity bindings from registration IDs and discovered armor-set records.
pub fn discover_player_life_plan(
    item_registry_names: &[String],
    armor_sets: &[(String, Vec<String>)],
    entity_registry_names: &[String],
) -> NativePlayerLifePlan {
    let life_vessel_item = item_registry_names.iter()
        .find(|id| {
            let lower = path_id(id).to_ascii_lowercase();
            lower == "lifevessel" || lower == "life_vessel"
        })
        .cloned();
    let pickle_item = item_registry_names.iter()
        .find(|id| path_id(id).eq_ignore_ascii_case("pickle"))
        .cloned();

    let mut blightcyst = BTreeSet::new();
    let mut bionic = BTreeSet::new();
    for (prefix, pieces) in armor_sets {
        let lower = prefix.to_ascii_lowercase();
        if lower.contains("blightcyst") && !lower.contains("prime") {
            blightcyst.extend(pieces.iter().cloned());
        }
        if lower.contains("bionic") && lower.contains("veggitron") {
            bionic.extend(pieces.iter().cloned());
        }
    }
    for id in item_registry_names {
        let lower = path_id(id).to_ascii_lowercase();
        if !lower.contains("prime") && is_armor_piece_id(id, "blightcyst") {
            blightcyst.insert(id.clone());
        }
        if is_armor_piece_id(id, "bionicveggitron") || is_armor_piece_id(id, "bionic_veggitron") {
            bionic.insert(id.clone());
        }
    }

    let pickle_man_entity = entity_registry_names.iter()
        .find(|id| {
            let lower = path_id(id).to_ascii_lowercase();
            lower.contains("pickleman") || lower.contains("pickle_man")
        })
        .cloned();

    NativePlayerLifePlan {
        life_vessel_item,
        pickle_item,
        blightcyst_piece_ids: blightcyst.into_iter().collect(),
        bionic_veggitron_piece_ids: bionic.into_iter().collect(),
        pickle_man_entity,
    }
}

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
        "                {life_vessel_burst_damage}"
    } else {
        "                // No Life Vessel is registered in this port."
    };

    format!(r#"package {package}.combat;

import java.util.List;
import java.util.Set;
import java.util.UUID;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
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
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import net.neoforged.bus.api.EventPriority;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingDeathEvent;
import net.neoforged.neoforge.event.entity.living.LivingIncomingDamageEvent;
import net.neoforged.neoforge.event.entity.player.AttackEntityEvent;
import net.neoforged.neoforge.event.entity.player.PlayerEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.minecraft.world.InteractionResult;

@EventBusSubscriber(modid = "{mod_id}", bus = EventBusSubscriber.Bus.GAME)
public final class PlayerLifeEvents {{
    public static final String EXTRA_LIVES_KEY = "modport_player_extra_lives";
    private static final String LIFE_VESSEL_CHARGE_KEY = "modport_life_vessel_charge";
    private static final String LIFE_VESSEL_BOUND_TO_KEY = "modport_life_vessel_bound_to";
    private static final String LIFE_VESSEL_BOUND_BY_KEY = "modport_life_vessel_bound_by";
    private static final String LIFE_VESSEL_REDIRECTING_KEY = "modport_life_vessel_redirecting";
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

    private static boolean ownsLifeVessel(Player player) {{
        if (LIFE_VESSEL_ITEM == null) return false;
        int hotbarSlots = Math.min(9, player.getInventory().items.size());
        for (int slot = 0; slot < hotbarSlots; slot++) {{
            if (isItem(player.getInventory().items.get(slot), LIFE_VESSEL_ITEM)) return true;
        }}
        return false;
    }}

    private static boolean isLifeVessel(ItemStack stack) {{
        return isItem(stack, LIFE_VESSEL_ITEM);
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

    private static float lifeVesselCharge(Player player) {{
        return Math.max(0.0F, Math.min(1.0F, player.getPersistentData().getFloat(LIFE_VESSEL_CHARGE_KEY)));
    }}

    /** One fifth of charge is restored for every successful max-health hit while the item is owned. */
    public static void chargeLifeVessel(LivingEntity target) {{
        if (!(target instanceof Player player) || !ownsLifeVessel(player)) return;
        float charge = Math.min(1.0F, lifeVesselCharge(player) + 0.20F);
        player.getPersistentData().putFloat(LIFE_VESSEL_CHARGE_KEY, charge);
        player.displayClientMessage(Component.literal("Life Vessel: " + Math.round(charge * 100.0F) + "%"), true);
    }}

    private static boolean activateLifeVessel(Player player) {{
        if (player.level().isClientSide) return false;
        if (lifeVesselCharge(player) < 0.999F) {{
            player.displayClientMessage(Component.literal("You do not have enough charge to perform this action."), true);
            return false;
        }}

        if (player.isShiftKeyDown()) {{
            player.getPersistentData().putFloat(LIFE_VESSEL_CHARGE_KEY, 0.0F);
            AABB area = player.getBoundingBox().inflate(20.0D, 10.0D, 20.0D);
            for (LivingEntity target : player.level().getEntitiesOfClass(
                LivingEntity.class, area, entity -> entity != player
            )) {{
                CombatDamage.dealMaxHealthDamage(player, target, 10, 7.0F);
                Vec3 velocity = target.getDeltaMovement();
                if (velocity.x <= 7.0D && velocity.x >= -7.0D
                    && velocity.z <= 7.0D && velocity.z >= -7.0D) {{
                    double xBoost = -Math.signum(player.getX() - target.getX()) * 5.0D;
                    double zBoost = -Math.signum(player.getZ() - target.getZ()) * 5.0D;
                    target.push(xBoost, 1.0D, zBoost);
                }}
            }}
            player.displayClientMessage(Component.literal("Life Vessel discharged"), true);
            return true;
        }}

        if (player.getHealth() >= player.getMaxHealth()) {{
            player.displayClientMessage(Component.literal("You are already at full health."), true);
            return false;
        }}

        player.getPersistentData().putFloat(LIFE_VESSEL_CHARGE_KEY, 0.0F);
        player.setHealth(player.getMaxHealth());
        player.displayClientMessage(Component.literal("Your life force has been replenished"), true);
        return true;
    }}

    private static void clearLifeVesselBond(Player owner) {{
        String boundId = owner.getPersistentData().getString(LIFE_VESSEL_BOUND_TO_KEY);
        if (boundId.isBlank()) return;
        try {{
            UUID targetId = UUID.fromString(boundId);
            if (owner.getServer() != null) {{
                ServerPlayer target = owner.getServer().getPlayerList().getPlayer(targetId);
                if (target != null && target.getPersistentData().getString(LIFE_VESSEL_BOUND_BY_KEY)
                    .equals(owner.getUUID().toString())) {{
                    target.getPersistentData().remove(LIFE_VESSEL_BOUND_BY_KEY);
                }}
            }}
        }} catch (IllegalArgumentException ignored) {{}}
        owner.getPersistentData().remove(LIFE_VESSEL_BOUND_TO_KEY);
    }}

    private static boolean bindLifeVessel(Player owner, Player target) {{
        if (owner == target || owner.level().isClientSide) return false;
        if (lifeVesselCharge(owner) < 0.999F) {{
            owner.displayClientMessage(Component.literal("You do not have enough charge to perform this action."), true);
            return false;
        }}
        if (!owner.getPersistentData().getString(LIFE_VESSEL_BOUND_TO_KEY).isBlank()) {{
            owner.displayClientMessage(Component.literal("You already have a victim bound to you."), true);
            return false;
        }}
        String previousOwner = target.getPersistentData().getString(LIFE_VESSEL_BOUND_BY_KEY);
        if (!previousOwner.isBlank()) {{
            try {{
                UUID previousId = UUID.fromString(previousOwner);
                if (owner.getServer() != null) {{
                    ServerPlayer oldOwner = owner.getServer().getPlayerList().getPlayer(previousId);
                    if (oldOwner != null) oldOwner.getPersistentData().remove(LIFE_VESSEL_BOUND_TO_KEY);
                }}
            }} catch (IllegalArgumentException ignored) {{}}
        }}
        owner.getPersistentData().putString(LIFE_VESSEL_BOUND_TO_KEY, target.getUUID().toString());
        target.getPersistentData().putString(LIFE_VESSEL_BOUND_BY_KEY, owner.getUUID().toString());
        owner.displayClientMessage(Component.literal("Life Vessel soul bound"), true);
        return true;
    }}

    private static boolean redirectBoundDamage(LivingIncomingDamageEvent event, Player owner) {{
        if (owner.getPersistentData().getBoolean(LIFE_VESSEL_REDIRECTING_KEY)) return false;
        String boundId = owner.getPersistentData().getString(LIFE_VESSEL_BOUND_TO_KEY);
        if (boundId.isBlank() || owner.getServer() == null) return false;
        try {{
            UUID targetId = UUID.fromString(boundId);
            ServerPlayer target = owner.getServer().getPlayerList().getPlayer(targetId);
            if (target == null || target.isDeadOrDying()) {{
                clearLifeVesselBond(owner);
                return false;
            }}
            target.getPersistentData().putBoolean(LIFE_VESSEL_REDIRECTING_KEY, true);
            try {{
                target.hurt(event.getSource(), event.getAmount());
            }} finally {{
                target.getPersistentData().remove(LIFE_VESSEL_REDIRECTING_KEY);
            }}
            event.setCanceled(true);
            if (target.isDeadOrDying()) clearLifeVesselBond(owner);
            return true;
        }} catch (IllegalArgumentException ignored) {{
            clearLifeVesselBond(owner);
            return false;
        }}
    }}

    @SubscribeEvent(priority = EventPriority.HIGHEST)
    public static void onIncomingDamage(LivingIncomingDamageEvent event) {{
        LivingEntity victim = event.getEntity();
        if (victim.level().isClientSide || !(victim instanceof Player player)) return;

        if (redirectBoundDamage(event, player)) return;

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
    public static void onAttackEntity(AttackEntityEvent event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide || !isLifeVessel(player.getMainHandItem())
            || !(event.getTarget() instanceof Player target)) return;
        if (bindLifeVessel(player, target)) {{
            player.getPersistentData().putFloat(LIFE_VESSEL_CHARGE_KEY, 0.0F);
            event.setCanceled(true);
        }}
    }}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide || !isLifeVessel(event.getItemStack())) return;
        activateLifeVessel(player);
        event.setCanceled(true);
        event.setCancellationResult(InteractionResult.SUCCESS);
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
            player.getPersistentData().putFloat(LIFE_VESSEL_CHARGE_KEY, lifeVesselCharge(player));
            event.setCanceled(true);
            return;
        }}

        clearLifeVesselBond(player);
        String ownerId = player.getPersistentData().getString(LIFE_VESSEL_BOUND_BY_KEY);
        if (!ownerId.isBlank() && player.getServer() != null) {{
            try {{
                ServerPlayer owner = player.getServer().getPlayerList().getPlayer(UUID.fromString(ownerId));
                if (owner != null) owner.getPersistentData().remove(LIFE_VESSEL_BOUND_TO_KEY);
            }} catch (IllegalArgumentException ignored) {{}}
        }}
        player.getPersistentData().remove(LIFE_VESSEL_BOUND_BY_KEY);
    }}

    @SubscribeEvent
    public static void onPlayerClone(PlayerEvent.Clone event) {{
        var original = event.getOriginal().getPersistentData();
        var clone = event.getEntity().getPersistentData();
        clone.putInt(EXTRA_LIVES_KEY, Math.max(0, original.getInt(EXTRA_LIVES_KEY)));
        clone.putFloat(LIFE_VESSEL_CHARGE_KEY, Math.max(0.0F, Math.min(1.0F, original.getFloat(LIFE_VESSEL_CHARGE_KEY))));
        clone.putFloat(BLIGHTCYST_STORED_DAMAGE_KEY, Math.max(0.0F, original.getFloat(BLIGHTCYST_STORED_DAMAGE_KEY)));
    }}
}}
"#)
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
    Ok(vec![format!("src/main/java/{}/combat/PlayerLifeEvents.java", package.replace('.', "/"))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_life_vessel_armor_sets_and_pickle_man_by_registry_ids() {
        let items = vec![
            "lostinfinity:lifevessel".to_owned(),
            "lostinfinity:pickle".to_owned(),
            "lostinfinity:blightcyst_helmet".to_owned(),
            "lostinfinity:blightcyst_chestplate".to_owned(),
            "lostinfinity:bionicveggitron_helmet".to_owned(),
        ];
        let armor_sets = vec![
            ("Blightcyst".to_owned(), vec![
                "lostinfinity:blightcyst_leggings".to_owned(),
                "lostinfinity:blightcyst_boots".to_owned(),
            ]),
            ("BionicVeggitron".to_owned(), vec![
                "lostinfinity:bionicveggitron_chestplate".to_owned(),
                "lostinfinity:bionicveggitron_leggings".to_owned(),
                "lostinfinity:bionicveggitron_boots".to_owned(),
            ]),
        ];
        let entities = vec!["lostinfinity:pickle_man".to_owned()];
        let plan = discover_player_life_plan(&items, &armor_sets, &entities);
        assert_eq!(plan.life_vessel_item.as_deref(), Some("lostinfinity:lifevessel"));
        assert_eq!(plan.pickle_item.as_deref(), Some("lostinfinity:pickle"));
        assert_eq!(plan.blightcyst_piece_ids.len(), 4);
        assert_eq!(plan.bionic_veggitron_piece_ids.len(), 4);
        assert_eq!(plan.pickle_man_entity.as_deref(), Some("lostinfinity:pickle_man"));
    }

    #[test]
    fn omits_life_vessel_combat_dependency_when_no_life_vessel_is_registered() {
        let java = generate_player_life_events_java(
            "com.example", "example", &NativePlayerLifePlan::default()
        );
        assert!(!java.contains("CombatDamage."));
        assert!(java.contains("LIFE_VESSEL_ITEM = null;"));
    }

    #[test]
    fn generated_runtime_covers_player_lives_vessel_and_first_two_armor_sets() {
        let plan = NativePlayerLifePlan {
            life_vessel_item: Some("lostinfinity:lifevessel".to_owned()),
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
        assert!(java.contains("LIFE_VESSEL_CHARGE_KEY"));
        assert!(java.contains("lifeVesselCharge(player) + 0.20F"));
        assert!(java.contains("player.getInventory().items.size()"));
        assert!(java.contains("AttackEntityEvent event"));
        assert!(java.contains("player.getMainHandItem()"));
        assert!(!java.contains("PlayerInteractEvent.EntityInteract event"));
        assert!(java.contains("player.isShiftKeyDown()"));
        assert!(java.contains("inflate(20.0D, 10.0D, 20.0D)"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, target, 10, 7.0F)"));
        assert!(java.contains("player.getHealth() >= player.getMaxHealth()"));
        assert!(java.contains("You already have a victim bound to you."));
        assert!(java.contains("LIFE_VESSEL_BOUND_TO_KEY"));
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
