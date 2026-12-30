//! NeoForge 1.21.1 runtime Java for custom combat damage and damage-result tracking.

/// Generate the legacy-compatible combat bridge with Lost Infinity life callbacks.
pub fn generate_combat_damage_java(package: &str, mod_id: &str) -> String {
    generate_combat_damage_java_with_player_life(package, mod_id, true)
}

/// Generate the shared combat bridge, optionally integrating Lost Infinity player-life hooks.
pub fn generate_combat_damage_java_with_player_life(
    package: &str,
    mod_id: &str,
    include_player_life_hooks: bool,
) -> String {
    let player_life_pre_damage_hooks = if include_player_life_hooks {
        r#"        amount = PlayerLifeEvents.applyMaxHealthMitigation(target, amount);
        float blightcystStoredBonus = PlayerLifeEvents.peekBlightcystStoredDamage(attacker);
        if (blightcystStoredBonus > 0.0F) amount += blightcystStoredBonus;
"#
    } else {
        ""
    };
    let player_life_hit_hook = if include_player_life_hooks {
        r#"            if (PlayerLifeEvents.handleLifeVesselMaxHealthHit(player, attacker, amount)) {
                result.markMissed();
                return result;
            }
"#
    } else {
        ""
    };
    let player_life_post_damage_hooks = if include_player_life_hooks {
        r#"            PlayerLifeEvents.onMaxHealthDamage(target, applied.getDamageDealt());
            PlayerLifeEvents.onSuccessfulMaxHealthAttack(attacker, blightcystStoredBonus);
            LegacyArmorSets.onMaxHealthAttack(attacker, target);
"#
    } else {
        ""
    };
    format!(r#"package {package}.combat;

import java.util.Collection;
import java.util.List;
import net.minecraft.core.Holder;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.damagesource.DamageType;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import {package}.NeoForgeMod;

public final class CombatDamage {{
    private static final ResourceKey<DamageType> TRUE_DAMAGE = ResourceKey.create(
        Registries.DAMAGE_TYPE,
        ResourceLocation.fromNamespaceAndPath("{mod_id}", "true_damage")
    );

    private CombatDamage() {{}}

    /** Deal an amount derived from the target's maximum health. */
    public static DamageResult dealMaxHealthDamage(Entity attacker, LivingEntity target, int divisor) {{
        return dealMaxHealthDamage(attacker, target, divisor, 1.0F, List.of());
    }}

    public static DamageResult dealMaxHealthDamage(Entity attacker, LivingEntity target, int divisor, float multiplier) {{
        return dealMaxHealthDamage(attacker, target, divisor, multiplier, List.of());
    }}

    public static DamageResult dealMaxHealthDamage(
        Entity attacker, LivingEntity target, int divisor, float multiplier, Collection<String> damageClasses
    ) {{
        if (divisor <= 0) throw new IllegalArgumentException("divisor must be positive");
        if (target == null || target.isRemoved() || !target.isAlive()
            || target.getPersistentData().getBoolean("modport_legacy_imax_attack_immune")
            || (target instanceof Player player && (player.isCreative() || player.isSpectator()))) {{
            DamageResult invalid = new DamageResult(attacker, target, 0.0F, damageClasses);
            invalid.markInvalid();
            return invalid;
        }}
        float amount = (float)(target.getMaxHealth() / (double)divisor) * multiplier;
        DamageResult result = new DamageResult(attacker, target, amount, damageClasses);
        if (attacker != null && target.getPersistentData().contains("modport_legacy_conditional_damage_owner_only")) {{
            if (!target.getPersistentData().hasUUID("modport_legacy_conditional_owner")) {{
                for (Entity passenger : target.getPassengers()) {{
                    if (passenger instanceof Player) {{
                        target.getPersistentData().putUUID(
                            "modport_legacy_conditional_owner", passenger.getUUID()
                        );
                        break;
                    }}
                }}
            }}
            boolean sameOwner = target.getPersistentData().hasUUID("modport_legacy_conditional_owner")
                ? target.getPersistentData().getUUID("modport_legacy_conditional_owner").equals(attacker.getUUID())
                : target.getPassengers().contains(attacker);
            if (target.getPersistentData().getBoolean("modport_legacy_conditional_damage_owner_only") != sameOwner) {{
                result.markMissed();
                return result;
            }}
        }}
        if (target.level().isClientSide) return result;
        if (target instanceof Player player) {{
            LegacyMinionHooks.applyMaxHealthOwnerReactions(player, result);
            if (result.wasHitMissed()) return result;
        }}
        if (attacker != null && !DamagePolicyRegistry.isBiomeDamageAllowed(
            attacker.level(), attacker.blockPosition(), damageClasses
        )) {{
            result.markMissed();
            return result;
        }}
        amount = EquipmentDamageReduction.apply(target, amount, result);
        if (!result.wasHitValid()) return result;
        {player_life_pre_damage_hooks}
        DamagePolicyRegistry.DamageDecision effects =
            DamagePolicyRegistry.evaluateMaxHealthEffects(target, attacker, damageClasses, amount);
        if (effects.reductionAmount() > 0.0F) result.addReduction(effects.reductionAmount());
        if (effects.amplificationAmount() > 0.0F) result.addAmplification(effects.amplificationAmount());
        if (!effects.allowed()) {{
            result.markMissed();
            return result;
        }}
        amount = effects.amount();
        if (attacker != null) {{
            net.minecraft.sounds.SoundEvent hitSound =
                {package}.registry.LegacySounds.vanilla("ENTITY_PLAYER_ATTACK_CRIT");
            if (hitSound != null) attacker.playSound(hitSound, 2.0F, 3.0F);
        }}
        if (target instanceof Player player) {{
            LegacyMaxAttackCallbacks.onMaxHealthHit(player, attacker, amount);
            LegacyMinionHooks.onMaxHealthHit(player, attacker);
            {player_life_hit_hook}
        }}
        if (HotbarDamageCharge.apply(target, amount)) {{
            result.markMissed();
            return result;
        }}
        if (target instanceof Player player && target.getHealth() - amount <= 0.0F
            && HotbarDeathSave.trySave(player, attacker, amount)) {{
            result.markMissed();
            return result;
        }}
        DamageResult applied = dealTrueDamage(result, attacker, target, amount, damageClasses, true);
        if (applied.didSuccessfulHit()) {{
            {player_life_post_damage_hooks}
        }}
        return applied;
    }}

    /** Deal a fixed health-point amount using a damage type tagged to bypass armor. */
    public static DamageResult dealTrueDamage(Entity attacker, LivingEntity target, float amount) {{
        return dealTrueDamage(attacker, target, amount, List.of());
    }}

    /** IMaxAttack's internal Life Vessel redirect does not replay generic held/hotbar hit callbacks. */
    public static DamageResult dealTrueDamageWithoutHitReactions(Entity attacker, LivingEntity target, float amount) {{
        List<String> damageClasses = List.of();
        return dealTrueDamage(
            new DamageResult(attacker, target, amount, damageClasses),
            attacker, target, amount, damageClasses, true
        );
    }}

    public static DamageResult dealTrueDamage(
        Entity attacker, LivingEntity target, float amount, Collection<String> damageClasses
    ) {{
        return dealTrueDamage(new DamageResult(attacker, target, amount, damageClasses), attacker, target, amount, damageClasses);
    }}

    private static DamageResult dealTrueDamage(
        DamageResult result, Entity attacker, LivingEntity target, float amount, Collection<String> damageClasses
    ) {{
        return dealTrueDamage(result, attacker, target, amount, damageClasses, false);
    }}

    private static DamageResult dealTrueDamage(
        DamageResult result, Entity attacker, LivingEntity target, float amount,
        Collection<String> damageClasses, boolean hitReactionsAlreadyHandled
    ) {{
        if (target != null && attacker != null
            && target.getPersistentData().contains("modport_legacy_conditional_damage_owner_only")) {{
            if (!target.getPersistentData().hasUUID("modport_legacy_conditional_owner")) {{
                for (Entity passenger : target.getPassengers()) {{
                    if (passenger instanceof Player) {{
                        target.getPersistentData().putUUID(
                            "modport_legacy_conditional_owner", passenger.getUUID()
                        );
                        break;
                    }}
                }}
            }}
            boolean sameOwner = target.getPersistentData().hasUUID("modport_legacy_conditional_owner")
                ? target.getPersistentData().getUUID("modport_legacy_conditional_owner").equals(attacker.getUUID())
                : target.getPassengers().contains(attacker);
            if (target.getPersistentData().getBoolean("modport_legacy_conditional_damage_owner_only") != sameOwner) {{
                result.markMissed();
                return result;
            }}
        }}
        if (target == null || target.isRemoved() || !target.isAlive()
            || target.getPersistentData().getBoolean("modport_legacy_imax_attack_immune")
            || (attacker != null && target.getPersistentData().getBoolean("modport_legacy_conditional_damage_immune"))
            || target.level().isClientSide || amount <= 0.0F
            || (target instanceof Player player && (player.isCreative() || player.isSpectator()))) {{
            result.markInvalid();
            return result;
        }}

        DamagePolicyRegistry.DamageDecision decision = DamagePolicyRegistry.evaluate(
            target, attacker, "true_damage", damageClasses, amount
        );
        if (decision.reductionAmount() > 0.0F) result.addReduction(decision.reductionAmount());
        if (decision.amplificationAmount() > 0.0F) result.addAmplification(decision.amplificationAmount());
        if (!decision.allowed()) {{
            result.markMissed();
            return result;
        }}
        amount = decision.amount();
        if (attacker instanceof LivingEntity
            && (target.getPersistentData().contains("modport_legacy_hit_effect_multiplier")
                || target.getPersistentData().contains("modport_legacy_hit_effect_additive"))) {{
            float beforeReaction = amount;
            float multiplier = target.getPersistentData().contains("modport_legacy_hit_effect_multiplier")
                ? target.getPersistentData().getFloat("modport_legacy_hit_effect_multiplier") : 1.0F;
            float additive = target.getPersistentData().contains("modport_legacy_hit_effect_additive")
                ? target.getPersistentData().getFloat("modport_legacy_hit_effect_additive") : 0.0F;
            amount = amount * multiplier + additive;
            if (amount < beforeReaction) result.addReduction(beforeReaction - amount);
            else if (amount > beforeReaction) result.addAmplification(amount - beforeReaction);
        }}
        amount = EquipmentDamageReduction.applyTrueDamage(target, amount, result);
        target = LegacyDamageRouting.redirectTarget(target, result);
        LegacyMinionHooks.applyTrueDamageOwnerReactions(target, result);
        if (result.wasHitMissed() || amount <= 0.0F) {{
            result.markMissed();
            return result;
        }}
        // IMaxAttack invokes held-item and hotbar hit callbacks for every player
        // true-damage hit, including fixed and potion damage. Max-health damage
        // has already dispatched them before death-save/charge checks.
        if (!hitReactionsAlreadyHandled && target instanceof Player player) {{
            LegacyMaxAttackCallbacks.onMaxHealthHit(player, attacker, amount);
            LegacyMinionHooks.onMaxHealthHit(player, attacker);
        }}

        Holder<DamageType> type = target.level().registryAccess()
            .registryOrThrow(Registries.DAMAGE_TYPE)
            .getHolderOrThrow(TRUE_DAMAGE);
        DamageSource source = new DamageSource(type, attacker, attacker);
        float before = target.getHealth();
        net.minecraft.world.phys.Vec3 movementBefore = target.getDeltaMovement();
        boolean accepted = target.hurt(source, amount);
        result.finish(before, target.getHealth(), accepted, amount);
        if (attacker != null && result.didSuccessfulHit() && result.targetHealthChanged()) {{
            net.minecraft.world.phys.Vec3 attackerMovement = attacker.getDeltaMovement();
            double resistance = target.getPersistentData().contains("modport_legacy_knockback_resistance")
                ? target.getPersistentData().getFloat("modport_legacy_knockback_resistance") : 0.0D;
            double x = Math.max(-0.1D, Math.min(0.1D, attackerMovement.x * 0.5D)) * (1.0D - resistance);
            double y = 0.1D * (1.0D - resistance);
            double z = Math.max(-0.1D, Math.min(0.1D, attackerMovement.z * 0.5D)) * (1.0D - resistance);
            target.setDeltaMovement(x, y, z);
            target.hasImpulse = true;
        }}
        return result;
    }}


    @FunctionalInterface
    public interface ExternalDamageApplier {{
        boolean apply(LivingEntity target, DamageSource source, float amount);
    }}

    /**
     * Routes external true damage through LIS's defensive pipeline before the
     * original source is applied. The overload preserves special hit shapes such
     * as Ender Dragon part damage without bypassing LIS mitigation.
     */
    public static DamageResult dealExternalDamage(
        Entity attacker, LivingEntity target, DamageSource source, float incomingAmount, String damageTypePath
    ) {{
        return dealExternalDamage(attacker, target, source, incomingAmount, damageTypePath,
            (victim, damageSource, amount) -> victim.hurt(damageSource, amount));
    }}

    public static DamageResult dealExternalDamage(
        Entity attacker, LivingEntity target, DamageSource source, float incomingAmount,
        String damageTypePath, ExternalDamageApplier damageApplier
    ) {{
        List<String> classifications = damageTypePath == null || damageTypePath.isBlank()
            ? List.of("external")
            : "infinity".equals(damageTypePath)
                ? List.of("infinity", "true_damage") : List.of(damageTypePath);
        float safeMaximum = Float.MAX_VALUE / 1024.0F;
        float intended = Float.isFinite(incomingAmount)
            ? Math.min(safeMaximum, Math.max(0.0F, incomingAmount))
            : incomingAmount > 0.0F ? safeMaximum : 0.0F;
        DamageResult result = new DamageResult(attacker, target, intended, classifications);

        if (attacker != null && target != null
            && target.getPersistentData().contains("modport_legacy_conditional_damage_owner_only")) {{
            if (!target.getPersistentData().hasUUID("modport_legacy_conditional_owner")) {{
                for (Entity passenger : target.getPassengers()) {{
                    if (passenger instanceof Player) {{
                        target.getPersistentData().putUUID(
                            "modport_legacy_conditional_owner", passenger.getUUID()
                        );
                        break;
                    }}
                }}
            }}
            boolean sameOwner = target.getPersistentData().hasUUID("modport_legacy_conditional_owner")
                ? target.getPersistentData().getUUID("modport_legacy_conditional_owner").equals(attacker.getUUID())
                : target.getPassengers().contains(attacker);
            if (target.getPersistentData().getBoolean("modport_legacy_conditional_damage_owner_only") != sameOwner) {{
                result.markMissed();
                return result;
            }}
        }}

        if (target == null || target.isRemoved() || !target.isAlive()
            || target.getPersistentData().getBoolean("modport_legacy_imax_attack_immune")
            || (attacker != null && target.getPersistentData().getBoolean("modport_legacy_conditional_damage_immune"))
            || target.level().isClientSide || source == null || damageApplier == null || intended <= 0.0F
            || (target instanceof Player player && (player.isCreative() || player.isSpectator()))) {{
            result.markInvalid();
            return result;
        }}

        String policyDamageType = "infinity".equals(damageTypePath) ? "true_damage" : damageTypePath;
        DamagePolicyRegistry.DamageDecision decision = DamagePolicyRegistry.evaluate(
            target, attacker, policyDamageType == null ? "external" : policyDamageType,
            classifications, intended
        );
        if (decision.reductionAmount() > 0.0F) result.addReduction(decision.reductionAmount());
        if (decision.amplificationAmount() > 0.0F) result.addAmplification(decision.amplificationAmount());
        if (!decision.allowed()) {{
            result.markMissed();
            return result;
        }}

        float amount = EquipmentDamageReduction.apply(target, decision.amount(), result);
        if (!result.wasHitValid() || amount <= 0.0F) {{
            result.markMissed();
            return result;
        }}
        if (attacker instanceof LivingEntity
            && (target.getPersistentData().contains("modport_legacy_hit_effect_multiplier")
                || target.getPersistentData().contains("modport_legacy_hit_effect_additive"))) {{
            float beforeReaction = amount;
            float multiplier = target.getPersistentData().contains("modport_legacy_hit_effect_multiplier")
                ? target.getPersistentData().getFloat("modport_legacy_hit_effect_multiplier") : 1.0F;
            float additive = target.getPersistentData().contains("modport_legacy_hit_effect_additive")
                ? target.getPersistentData().getFloat("modport_legacy_hit_effect_additive") : 0.0F;
            amount = amount * multiplier + additive;
            if (amount < beforeReaction) result.addReduction(beforeReaction - amount);
            else if (amount > beforeReaction) result.addAmplification(amount - beforeReaction);
        }}

        amount = EquipmentDamageReduction.applyTrueDamage(target, amount, result);
        if (!result.wasHitValid() || amount <= 0.0F) {{
            result.markMissed();
            return result;
        }}

        target = LegacyDamageRouting.redirectTarget(target, result);
        if (target == null || target.isRemoved() || !target.isAlive()) {{
            result.markMissed();
            return result;
        }}
        LegacyMinionHooks.applyTrueDamageOwnerReactions(target, result);
        if (result.wasHitMissed()) return result;

        if (HotbarDamageCharge.apply(target, amount)) {{
            result.markMissed();
            return result;
        }}
        if (target instanceof Player player && target.getHealth() - amount <= 0.0F
            && HotbarDeathSave.trySave(player, attacker, amount)) {{
            result.markMissed();
            return result;
        }}

        float before = target.getHealth();
        boolean hadPreappliedArmorReduction =
            target.getPersistentData().getBoolean("modport_armor_reduction_preapplied");
        target.getPersistentData().putBoolean("modport_armor_reduction_preapplied", true);
        boolean accepted;
        try {{
            accepted = damageApplier.apply(target, source, amount);
        }} finally {{
            if (hadPreappliedArmorReduction) {{
                target.getPersistentData().putBoolean("modport_armor_reduction_preapplied", true);
            }} else {{
                target.getPersistentData().remove("modport_armor_reduction_preapplied");
            }}
        }}
        result.finish(before, target.getHealth(), accepted, amount);
        return result;
    }}

    public static DamageResult dealDamageWithType(
        Entity attacker, LivingEntity target, float amount, String damageTypePath
    ) {{
        DamageResult result = new DamageResult(attacker, target, amount, List.of(damageTypePath));
        if (target == null || target.isRemoved() || target.level().isClientSide || amount <= 0.0F) {{
            result.markInvalid();
            return result;
        }}
        DamagePolicyRegistry.DamageDecision decision = DamagePolicyRegistry.evaluate(
            target, attacker, damageTypePath, List.of(damageTypePath), amount
        );
        if (!decision.allowed()) {{
            result.markMissed();
            return result;
        }}
        result.addReduction(decision.reductionAmount());
        result.addAmplification(decision.amplificationAmount());
        amount = decision.amount();
        ResourceKey<DamageType> key = ResourceKey.create(
            Registries.DAMAGE_TYPE,
            ResourceLocation.fromNamespaceAndPath("{mod_id}", damageTypePath)
        );
        Holder<DamageType> type = target.level().registryAccess()
            .registryOrThrow(Registries.DAMAGE_TYPE)
            .getHolderOrThrow(key);
        DamageSource source = new DamageSource(type, attacker, attacker);
        float before = target.getHealth();
        boolean accepted = target.hurt(source, amount);
        result.finish(before, target.getHealth(), accepted, amount);
        return result;
    }}

    /** Potion-driven fixed damage uses the same true-damage channel by default. */
    public static DamageResult dealPotionDamage(LivingEntity target, float amount) {{
        return dealPotionDamage(null, target, amount, List.of());
    }}

    /** Apply potion-only reductions, then pass the result through true-damage defenses. */
    public static DamageResult dealPotionDamage(
        Entity attacker, LivingEntity target, float amount, Collection<String> classifications
    ) {{
        DamageResult result = new DamageResult(attacker, target, amount, classifications);
        if (target == null || target.isRemoved() || target.level().isClientSide || amount <= 0.0F) {{
            result.markInvalid();
            return result;
        }}
        DamagePolicyRegistry.DamageDecision potionDecision =
            DamagePolicyRegistry.evaluatePotionEffects(target, attacker, classifications, amount);
        if (potionDecision.reductionAmount() > 0.0F) result.addReduction(potionDecision.reductionAmount());
        if (potionDecision.amplificationAmount() > 0.0F) result.addAmplification(potionDecision.amplificationAmount());
        if (!potionDecision.allowed()) {{
            result.markMissed();
            return result;
        }}
        return dealTrueDamage(result, attacker, target, potionDecision.amount(), classifications);
    }}
}}
"#)
}

pub fn generate_damage_result_java(package: &str) -> String {
    format!(r#"package {package}.combat;

import java.util.ArrayList;
import java.util.Collection;
import java.util.List;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;

/** A compact, inspectable result record for a custom damage application. */
public final class DamageResult {{
    private LivingEntity target;
    private final Entity attacker;
    private final float intendedDamage;
    private float initialTargetHealth;
    private int initialLivesUsed;
    private float postTargetHealth;
    private float damageDealt;
    private boolean validHit = true;
    private boolean missedHit;
    private boolean successfulHit;
    private boolean targetLifeTaken;
    private boolean targetKilled;
    private final List<Float> damageReductions = new ArrayList<>();
    private final List<Float> damageAmplifications = new ArrayList<>();
    private final List<String> damageClassifications = new ArrayList<>();

    public DamageResult(Entity attacker, LivingEntity target, float intendedDamage, Collection<String> classes) {{
        this.attacker = attacker;
        this.target = target;
        this.intendedDamage = Math.max(0.0F, intendedDamage);
        this.initialTargetHealth = target == null ? 0.0F : target.getHealth();
        this.initialLivesUsed = target == null ? 0 : target.getPersistentData().getInt("modport_lives_used");
        this.postTargetHealth = this.initialTargetHealth;
        if (classes != null) this.damageClassifications.addAll(classes);
    }}

    public void markInvalid() {{ this.validHit = false; }}
    public void markMissed() {{ this.missedHit = true; this.successfulHit = false; }}
    public void redirectTarget(LivingEntity target) {{
        this.target = target;
        this.initialTargetHealth = target == null ? 0.0F : target.getHealth();
        this.initialLivesUsed = target == null ? 0 : target.getPersistentData().getInt("modport_lives_used");
        this.postTargetHealth = this.initialTargetHealth;
    }}
    public void addReduction(float amount) {{ this.damageReductions.add(amount); }}
    public void addAmplification(float amount) {{ this.damageAmplifications.add(amount); }}

    public void finish(float before, float after, boolean accepted, float appliedAmount) {{
        this.postTargetHealth = after;
        int livesUsed = this.target == null ? this.initialLivesUsed : this.target.getPersistentData().getInt("modport_lives_used");
        boolean consumedLife = livesUsed > this.initialLivesUsed;
        this.damageDealt = !accepted ? 0.0F : consumedLife
            ? Math.max(0.0F, Math.min(appliedAmount, before))
            : Math.max(0.0F, before - after);
        this.successfulHit = this.validHit && !this.missedHit && accepted
            && (this.damageDealt > 0.0F || consumedLife);
        this.targetLifeTaken = consumedLife || (before > 0.0F && after <= 0.0F);
        // A final multi-life death also advances the counter; the zero-health
        // state, not the counter delta, distinguishes it from a revived life.
        this.targetKilled = before > 0.0F && after <= 0.0F;
    }}

    public LivingEntity getDamageTarget() {{ return this.target; }}
    public Entity getAttacker() {{ return this.attacker; }}
    public boolean didSuccessfulHit() {{ return this.successfulHit && this.validHit; }}
    public boolean wasHitValid() {{ return this.validHit; }}
    public boolean wasHitMissed() {{ return this.missedHit; }}
    public boolean hitBlockedOrDodged() {{ return this.validHit && !this.didSuccessfulHit(); }}
    public boolean didTargetLoseLife() {{ return this.targetLifeTaken; }}
    public boolean wasTargetKilled() {{ return this.targetKilled; }}
    public float getIntendedDamage() {{ return this.intendedDamage; }}
    public float getInitialTargetHealth() {{ return this.initialTargetHealth; }}
    public float getTargetEndHealth() {{ return this.postTargetHealth; }}
    public float getDamageDealt() {{ return this.damageDealt; }}
    public boolean targetHealthChanged() {{ return this.initialTargetHealth != this.postTargetHealth; }}
    public int numberOfReductions() {{ return this.damageReductions.size(); }}
    public int numberOfAmplifications() {{ return this.damageAmplifications.size(); }}
    public float extraDamageDealt() {{ return (float)this.damageAmplifications.stream().mapToDouble(Float::doubleValue).sum(); }}
    public float damageReduced() {{ return this.damageReductions.stream().reduce(0.0F, Float::sum); }}
    public List<String> getDamageClassifications() {{ return List.copyOf(this.damageClassifications); }}
}}
"#)
}

#[cfg(test)]
mod tests {
    use super::{generate_combat_damage_java, generate_combat_damage_java_with_player_life};

    #[test]
    fn shared_combat_output_does_not_require_lost_infinity_classes() {
        let generic = generate_combat_damage_java_with_player_life("com.example", "example", false);
        assert!(!generic.contains("PlayerLifeEvents"));
        assert!(generic.contains("EquipmentDamageReduction.apply(target, amount, result)"));

        let lis = generate_combat_damage_java_with_player_life("com.example", "example", true);
        assert!(lis.contains("PlayerLifeEvents.applyMaxHealthMitigation(target, amount)"));
        assert!(lis.contains("PlayerLifeEvents.onSuccessfulMaxHealthAttack(attacker, blightcystStoredBonus)"));
        assert!(lis.contains("dealTrueDamageWithoutHitReactions"));

        let legacy = generate_combat_damage_java("com.example", "example");
        assert!(legacy.contains("PlayerLifeEvents.handleLifeVesselMaxHealthHit(player, attacker, amount)"));
    }
}
