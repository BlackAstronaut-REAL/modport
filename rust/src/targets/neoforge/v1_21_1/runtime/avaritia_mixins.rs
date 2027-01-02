//! NeoForge 1.21.1 Avaritia compatibility Mixin and refmap generation.

//! Optional NeoForge mixins that keep Re-Avaritia's Sword of the Cosmos inside LIS defenses.

use anyhow::Result;
use std::fs;
use std::path::Path;

pub fn generate_infinity_sword_mixin_java(package: &str) -> String {
    format!(r#"package {package}.combat.compat;

import {package}.combat.CombatDamage;
import {package}.combat.DamageResult;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.boss.enderdragon.EnderDragon;
import net.minecraft.world.entity.boss.EnderDragonPart;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Pseudo;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.Redirect;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/**
 * Replaces InfinitySwordItem's raw setHealth subtraction with the LIS damage pipeline.
 * A saved life is remembered until Avaritia's endless-mode follow-up death call is reached.
 */
@Pseudo
@Mixin(targets = "committee.nova.mods.avaritia.common.item.tools.infinity.InfinitySwordItem")
public abstract class AvaritiaInfinitySwordMixin {{
    @Unique private static final String modport$SAVED_LIFE_KEY = "modport_avaritia_saved_life";

    @Inject(
        method = "hurt(Lnet/minecraft/world/entity/LivingEntity;Lnet/minecraft/world/damagesource/DamageSource;F)Z",
        at = @At("HEAD"), cancellable = true, require = 0
    )
    private void modport$routeDirectDamage(
        LivingEntity victim, DamageSource source, float amount, CallbackInfoReturnable<Boolean> callback
    ) {{
        if (victim == null || victim.level().isClientSide) return;
        DamageResult result = CombatDamage.dealExternalDamage(
            source == null ? null : source.getEntity(), victim, source, amount, "infinity"
        );
        // Any target that survives LIS evaluation must also survive Avaritia's endless-mode
        // follow-up. This covers life saves, death saves, invulnerability and explicit denials.
        if (victim.isAlive()) {{
            victim.getPersistentData().putBoolean(modport$SAVED_LIFE_KEY, true);
        }}
        callback.setReturnValue(result.didSuccessfulHit());
    }}

    @Redirect(
        method = "onLeftClickEntity(Lnet/minecraft/world/item/ItemStack;Lnet/minecraft/world/entity/player/Player;Lnet/minecraft/world/entity/Entity;)Z",
        at = @At(
            value = "INVOKE",
            target = "Lnet/minecraft/world/entity/boss/enderdragon/EnderDragon;hurt(Lnet/minecraft/world/entity/boss/EnderDragonPart;Lnet/minecraft/world/damagesource/DamageSource;F)Z"
        ),
        require = 0
    )
    private boolean modport$routeDragonPartDamage(
        EnderDragon dragon, EnderDragonPart part, DamageSource source, float amount
    ) {{
        DamageResult result = CombatDamage.dealExternalDamage(
            source == null ? null : source.getEntity(), dragon, source, amount, "infinity",
            (target, damageSource, appliedAmount) -> target == dragon
                ? dragon.hurt(part, damageSource, appliedAmount)
                : target.hurt(damageSource, appliedAmount)
        );
        if (dragon.isAlive()) {{
            dragon.getPersistentData().putBoolean(modport$SAVED_LIFE_KEY, true);
        }}
        return result.didSuccessfulHit();
    }}

    /**
     * Avaritia's endless-mode wrapper calls its own die() after the LIS life-save event
     * has restored health. Consume that follow-up without posting a second death event.
     */
    @Inject(
        method = "die(Lnet/minecraft/world/entity/LivingEntity;Lnet/minecraft/world/damagesource/DamageSource;)V",
        at = @At("HEAD"), cancellable = true, require = 0
    )
    private void modport$honorSavedLife(
        LivingEntity victim, DamageSource source, CallbackInfo callback
    ) {{
        if (victim == null || victim.level().isClientSide
            || !victim.getPersistentData().getBoolean(modport$SAVED_LIFE_KEY)) return;
        victim.getPersistentData().remove(modport$SAVED_LIFE_KEY);
        if (victim.getHealth() <= 0.0F) victim.setHealth(victim.getMaxHealth());
        callback.cancel();
    }}

    @Inject(
        method = "onLeftClickEntity(Lnet/minecraft/world/item/ItemStack;Lnet/minecraft/world/entity/player/Player;Lnet/minecraft/world/entity/Entity;)Z",
        at = @At("RETURN"), require = 0
    )
    private void modport$clearSavedLifeMarker(
        ItemStack stack, Player player, Entity target, CallbackInfoReturnable<Boolean> callback
    ) {{
        if (target instanceof LivingEntity victim) {{
            victim.getPersistentData().remove(modport$SAVED_LIFE_KEY);
        }}
    }}
}}
"#)
}

pub fn generate_tool_utils_mixin_java(package: &str) -> String {
    format!(r#"package {package}.combat.compat;

import {package}.combat.CombatDamage;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.boss.enderdragon.EnderDragon;
import net.minecraft.world.entity.boss.wither.WitherBoss;
import net.minecraft.world.entity.player.Player;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Pseudo;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.Redirect;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import java.util.function.Predicate;

/** Routes Sword of the Cosmos AoE hits, including Avaritia's dragon/wither shortcuts, through LIS. */
@Pseudo
@Mixin(targets = "committee.nova.mods.avaritia.util.ToolUtils")
public abstract class AvaritiaToolUtilsMixin {{
    @Unique private static final ThreadLocal<Entity> modport$activeAoeAttacker = new ThreadLocal<>();

    private static DamageSource modport$infinitySource(Entity attacker, LivingEntity victim) {{
        if (attacker != null) {{
            try {{
                Class<?> sourceTypes = Class.forName(
                    "committee.nova.mods.avaritia.init.registry.ModDamageTypes"
                );
                java.lang.reflect.Method factory = sourceTypes.getMethod("causeRandomDamage", Entity.class);
                Object source = factory.invoke(null, attacker);
                if (source instanceof DamageSource damageSource) return damageSource;
            }} catch (ReflectiveOperationException ignored) {{
                // Fall back when an Avaritia build changes or omits its helper.
            }}
        }}
        return attacker instanceof Player player
            ? player.damageSources().playerAttack(player)
            : victim.damageSources().magic();
    }}

    @Unique private static final String modport$AOE_METHOD =
        "aoeAttack(Lnet/minecraft/world/entity/player/Player;FFZZLjava/util/function/Predicate;)V";

    @Inject(method = modport$AOE_METHOD, at = @At("HEAD"), require = 0)
    private static void modport$beginAoe(
        Player player, float range, float damage, boolean hurtAnimal, boolean lightOn,
        Predicate<Entity> targetFilter, CallbackInfo callback
    ) {{
        modport$activeAoeAttacker.set(player);
    }}

    @Inject(method = modport$AOE_METHOD, at = @At("RETURN"), require = 0)
    private static void modport$endAoe(
        Player player, float range, float damage, boolean hurtAnimal, boolean lightOn,
        Predicate<Entity> targetFilter, CallbackInfo callback
    ) {{
        modport$activeAoeAttacker.remove();
    }}

    @Redirect(
        method = modport$AOE_METHOD,
        at = @At(
            value = "INVOKE",
            target = "Lnet/minecraft/world/entity/LivingEntity;hurt(Lnet/minecraft/world/damagesource/DamageSource;F)Z"
        ),
        require = 0
    )
    private static boolean modport$routeAoeLivingDamage(
        LivingEntity victim, DamageSource source, float amount
    ) {{
        return CombatDamage.dealExternalDamage(
            source == null ? null : source.getEntity(), victim, source, amount, "infinity"
        ).didSuccessfulHit();
    }}

    @Redirect(
        method = modport$AOE_METHOD,
        at = @At(
            value = "INVOKE",
            target = "Lnet/minecraft/world/entity/boss/wither/WitherBoss;hurt(Lnet/minecraft/world/damagesource/DamageSource;F)Z"
        ),
        require = 0
    )
    private static boolean modport$routeAoeWitherDamage(
        WitherBoss victim, DamageSource source, float amount
    ) {{
        return CombatDamage.dealExternalDamage(
            source == null ? null : source.getEntity(), victim, source, amount, "infinity"
        ).didSuccessfulHit();
    }}

    @Redirect(
        method = modport$AOE_METHOD,
        at = @At(
            value = "INVOKE",
            target = "Lnet/minecraft/world/entity/boss/enderdragon/EnderDragon;setHealth(F)V"
        ),
        require = 0
    )
    private static void modport$routeAoeDragonExecution(EnderDragon victim, float ignoredHealth) {{
        Entity attacker = modport$activeAoeAttacker.get();
        DamageSource source = modport$infinitySource(attacker, victim);
        CombatDamage.dealExternalDamage(attacker, victim, source, Float.MAX_VALUE / 1024.0F, "infinity",
            (target, damageSource, amount) -> target == victim
                ? victim.hurt(victim.head, damageSource, amount)
                : target.hurt(damageSource, amount));
    }}
}}
"#)
}

pub fn generate_avaritia_mixin_config(package: &str, mod_id: &str) -> String {
    format!(r#"{{
  "required": false,
  "minVersion": "0.8",
  "package": "{package}.combat.compat",
  "refmap": "{mod_id}.refmap.json",
  "compatibilityLevel": "JAVA_21",
  "mixins": [
    "AvaritiaInfinitySwordMixin",
    "AvaritiaToolUtilsMixin"
  ],
  "injectors": {{
    "defaultRequire": 0
  }}
}}
"#)
}

pub fn write_avaritia_mixins(output_root: &Path, resources_root: &Path, package: &str, mod_id: &str) -> Result<Vec<String>> {
    fs::create_dir_all(resources_root)?;
    let mixin_root = output_root.join("src/main/java")
        .join(package.replace('.', "/")).join("combat/compat");
    fs::create_dir_all(&mixin_root)?;
    fs::write(mixin_root.join("AvaritiaInfinitySwordMixin.java"),
        generate_infinity_sword_mixin_java(package))?;
    fs::write(mixin_root.join("AvaritiaToolUtilsMixin.java"),
        generate_tool_utils_mixin_java(package))?;
    fs::write(resources_root.join(format!("{mod_id}.mixins.json")), generate_avaritia_mixin_config(package, mod_id))?;
    let java_root = format!("src/main/java/{}/combat/compat", package.replace('.', "/"));
    Ok(vec![
        format!("{java_root}/AvaritiaInfinitySwordMixin.java"),
        format!("{java_root}/AvaritiaToolUtilsMixin.java"),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_avaritia_mixins_route_sword_and_aoe_damage_through_lis() {
        let sword = generate_infinity_sword_mixin_java("com.example");
        assert!(sword.contains("InfinitySwordItem"));
        assert!(sword.contains("CombatDamage.dealExternalDamage"));
        assert!(sword.contains("if (victim.isAlive())"));
        assert!(sword.contains("EnderDragonPart"));
        assert!(sword.contains("Lnet/minecraft/world/entity/boss/EnderDragonPart;"));
        assert!(!sword.contains("Lnet/minecraft/world/entity/boss/enderdragon/EnderDragonPart;"));
        assert!(sword.contains("modport$routeDragonPartDamage"));
        assert!(sword.contains("modport$honorSavedLife"));
        assert!(sword.contains("callback.cancel()"));

        let aoe = generate_tool_utils_mixin_java("com.example");
        assert!(aoe.contains("ToolUtils"));
        assert!(aoe.contains("WitherBoss;hurt"));
        assert!(aoe.contains("EnderDragon;setHealth"));
        assert!(aoe.contains("victim.head"));
        assert!(aoe.contains("causeRandomDamage"));
        assert!(aoe.contains("ModDamageTypes"));
        assert!(aoe.contains("source.getEntity()"));

        let config = generate_avaritia_mixin_config("com.example", "example");
        assert!(config.contains("AvaritiaInfinitySwordMixin"));
        assert!(config.contains("AvaritiaToolUtilsMixin"));
        assert!(config.contains("\"required\": false"));
    }

    #[test]
    fn external_damage_api_keeps_defense_policy_before_vanilla_hurt() {
        let java = crate::targets::neoforge::v1_21_1::runtime::combat_damage::generate_combat_damage_java("com.example", "example");
        let start = java.find("dealExternalDamage(").unwrap();
        let end = java[start..].find("dealDamageWithType(").unwrap() + start;
        let adapter = &java[start..end];
        assert!(adapter.contains("DamagePolicyRegistry.evaluate"));
        assert!(adapter.contains("policyDamageType == null ? \"external\" : policyDamageType"));
        assert!(adapter.contains("EquipmentDamageReduction.apply(target, decision.amount(), result)"));
        assert!(adapter.contains("EquipmentDamageReduction.applyTrueDamage"));
        assert!(adapter.contains("modport_legacy_conditional_damage_owner_only"));
        assert!(adapter.contains("modport_legacy_conditional_damage_immune"));
        assert!(adapter.contains("modport_legacy_hit_effect_multiplier"));
        assert!(adapter.contains("modport_legacy_hit_effect_additive"));
        assert!(adapter.contains("LegacyDamageRouting.redirectTarget"));
        assert!(adapter.contains("LegacyMinionHooks.applyTrueDamageOwnerReactions"));
        assert!(adapter.contains("HotbarDeathSave.trySave"));
        assert!(adapter.contains("damageApplier.apply(target, source, amount)"));
    }
}
