//! Behavior-based recovery and runtime support for custom legacy health damage.
//!
//! The generated API separates max-health-scaled damage from fixed-amount true
//! damage. Discovery is based on observed health arithmetic, not source names.
use anyhow::Result;
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct NativeCombatPlan {
    pub source_class: String,
    pub source_path: String,
    pub max_health_fraction: bool,
    pub fixed_true_damage: bool,
    pub result_tracking: bool,
}

pub fn discover_combat_system(roots: &[std::path::PathBuf]) -> Option<NativeCombatPlan> {
    let max_health = Regex::new(r"(?i)(?:getMaxHealth|func_110138_aP)\s*\([^)]*\)\s*/").ok()?;
    let health_read = Regex::new(r"(?i)(?:getHealth|func_110143_aJ)\s*\([^)]*\)\s*-").ok()?;
    let health_write = Regex::new(r"(?i)(?:setHealth|func_70606_j)\s*\(").ok()?;
    let result_tracking = Regex::new(r"(?i)(?:preTargetHealth|postTargetHealth|damageDealt|setIntendedDamage|finishHitData)").ok()?;
    let mut candidates = Vec::new();

    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let max_fraction = max_health.is_match(&source);
            let fixed_true = health_read.is_match(&source) && health_write.is_match(&source);
            if !max_fraction && !fixed_true { continue; }

            let source_class = entry.path().file_stem().and_then(|name| name.to_str())
                .unwrap_or("CombatAdapter").to_owned();
            let plan = NativeCombatPlan {
                source_class,
                source_path: entry.path().to_string_lossy().to_string(),
                max_health_fraction: max_fraction,
                fixed_true_damage: fixed_true,
                result_tracking: result_tracking.is_match(&source),
            };
            let score = (max_fraction as usize) * 4
                + (fixed_true as usize) * 4
                + (plan.result_tracking as usize);
            candidates.push((score, plan));
        }
    }
    candidates.sort_by(|left, right| right.0.cmp(&left.0));
    candidates.into_iter().next().map(|(_, plan)| plan)
}

/// Write the shared runtime classes and its armor-bypassing damage type.
pub fn write_native_combat(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
) -> Result<(Vec<String>, Vec<String>)> {
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/")).join("combat");
    fs::create_dir_all(&java_root)?;
    fs::write(java_root.join("CombatDamage.java"), generate_combat_damage_java(package, mod_id))?;
    fs::write(java_root.join("DamageResult.java"), generate_damage_result_java(package))?;

    let damage_type = resources_root.join("data").join(mod_id).join("damage_type/true_damage.json");
    let damage_tag = resources_root.join("data/minecraft/tags/damage_type/bypasses_armor.json");
    if let Some(parent) = damage_type.parent() { fs::create_dir_all(parent)?; }
    if let Some(parent) = damage_tag.parent() { fs::create_dir_all(parent)?; }
    fs::write(&damage_type, format!("{}\n", serde_json::to_string_pretty(&json!({
        "message_id": format!("{mod_id}.true_damage"),
        "exhaustion": 0.0,
        "scaling": "never"
    }))?))?;

    let mut tag_values = vec![json!(format!("{mod_id}:true_damage"))];
    if damage_tag.is_file() {
        if let Ok(existing) = serde_json::from_slice::<Value>(&fs::read(&damage_tag)?) {
            if let Some(values) = existing.get("values").and_then(Value::as_array) {
                tag_values.extend(values.iter().cloned());
            }
        }
    }
    let mut unique = Vec::<Value>::new();
    for value in tag_values {
        if !unique.contains(&value) { unique.push(value); }
    }
    fs::write(&damage_tag, format!("{}\n", serde_json::to_string_pretty(&json!({
        "replace": false,
        "values": unique
    }))?))?;

    // Merge rather than replace an existing language file from the source mod.
    let lang = resources_root.join("assets").join(mod_id).join("lang/en_us.json");
    if let Some(parent) = lang.parent() { fs::create_dir_all(parent)?; }
    let mut entries = if lang.is_file() {
        serde_json::from_slice::<Value>(&fs::read(&lang)?).ok()
            .and_then(|value| value.as_object().cloned()).unwrap_or_default()
    } else { Map::new() };
    entries.insert(
        format!("death.attack.{mod_id}.true_damage"),
        json!("%1$s was struck by true damage")
    );
    entries.insert(
        format!("death.attack.{mod_id}.true_damage.player"),
        json!("%1$s was struck by true damage while fighting %2$s")
    );
    fs::write(&lang, format!("{}\n", serde_json::to_string_pretty(&Value::Object(entries))?))?;

    Ok((
        vec![
            format!("src/main/java/{}/combat/CombatDamage.java", package.replace('.', "/")),
            format!("src/main/java/{}/combat/DamageResult.java", package.replace('.', "/")),
        ],
        vec![
            format!("data/{mod_id}/damage_type/true_damage.json"),
            "data/minecraft/tags/damage_type/bypasses_armor.json".to_owned(),
            format!("assets/{mod_id}/lang/en_us.json"),
        ],
    ))
}

pub fn generate_combat_damage_java(package: &str, mod_id: &str) -> String {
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
        float amount = (float)(target.getMaxHealth() / (double)divisor) * multiplier;
        return dealTrueDamage(attacker, target, amount, damageClasses);
    }}

    /** Deal a fixed health-point amount using a damage type tagged to bypass armor. */
    public static DamageResult dealTrueDamage(Entity attacker, LivingEntity target, float amount) {{
        return dealTrueDamage(attacker, target, amount, List.of());
    }}

    public static DamageResult dealTrueDamage(
        Entity attacker, LivingEntity target, float amount, Collection<String> damageClasses
    ) {{
        DamageResult result = new DamageResult(attacker, target, amount, damageClasses);
        if (target == null || target.isRemoved() || target.level().isClientSide || amount <= 0.0F) {{
            result.markInvalid();
            return result;
        }}

        Holder<DamageType> type = target.level().registryAccess()
            .registryOrThrow(Registries.DAMAGE_TYPE)
            .getHolderOrThrow(TRUE_DAMAGE);
        DamageSource source = new DamageSource(type, attacker, attacker);
        float before = target.getHealth();
        boolean accepted = target.hurt(source, amount);
        result.finish(before, target.getHealth(), accepted);
        return result;
    }}

    /** Potion-driven fixed damage uses the same true-damage channel by default. */
    public static DamageResult dealPotionDamage(LivingEntity target, float amount) {{
        return dealTrueDamage(null, target, amount);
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
    private final LivingEntity target;
    private final Entity attacker;
    private final float intendedDamage;
    private final float initialTargetHealth;
    private final int initialLivesUsed;
    private float postTargetHealth;
    private float damageDealt;
    private boolean validHit = true;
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
    public void markMissed() {{ this.successfulHit = false; }}
    public void addReduction(float amount) {{ this.damageReductions.add(amount); }}
    public void addAmplification(float amount) {{ this.damageAmplifications.add(amount); }}

    public void finish(float before, float after, boolean accepted) {{
        this.postTargetHealth = after;
        this.damageDealt = accepted ? Math.max(0.0F, Math.min(this.intendedDamage, before)) : 0.0F;
        this.successfulHit = this.validHit && accepted;
        int livesUsed = this.target == null ? this.initialLivesUsed : this.target.getPersistentData().getInt("modport_lives_used");
        boolean consumedLife = livesUsed > this.initialLivesUsed;
        this.targetLifeTaken = consumedLife || (before > 0.0F && after <= 0.0F);
        this.targetKilled = before > 0.0F && after <= 0.0F && !consumedLife;
    }}

    public LivingEntity getDamageTarget() {{ return this.target; }}
    public Entity getAttacker() {{ return this.attacker; }}
    public boolean didSuccessfulHit() {{ return this.successfulHit && this.validHit; }}
    public boolean wasHitValid() {{ return this.validHit; }}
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
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn detects_max_fraction_and_true_damage_without_legacy_names() {
        let dir = tempdir().unwrap();
        let source = r#"
            class StatDamageProcessor {
                float percent(LivingEntity target, int divisor) {
                    return target.getMaxHealth() / (float) divisor;
                }
                void rawHit(LivingEntity target, float amount) {
                    float after = target.getHealth() - amount;
                    target.setHealth(after);
                }
                void remember() { float postTargetHealth = 0; }
            }
        "#;
        fs::write(dir.path().join("StatDamageProcessor.java"), source).unwrap();
        let plan = discover_combat_system(&[dir.path().to_path_buf()]).unwrap();
        assert_eq!(plan.source_class, "StatDamageProcessor");
        assert!(plan.max_health_fraction);
        assert!(plan.fixed_true_damage);
        assert!(plan.result_tracking);
    }

    #[test]
    fn ignores_normal_health_comparisons() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("HealthMath.java"),
            "class HealthMath { float compare(LivingEntity e) { return e.getHealth() - e.getMaxHealth(); } }").unwrap();
        assert!(discover_combat_system(&[dir.path().to_path_buf()]).is_none());
    }

    #[test]
    fn generates_separate_fixed_and_max_health_apis() {
        let java = generate_combat_damage_java("com.example.ported", "ported");
        assert!(java.contains("dealMaxHealthDamage"));
        assert!(java.contains("target.getMaxHealth() / (double)divisor"));
        assert!(java.contains("dealTrueDamage"));
        assert!(java.contains("new DamageSource(type, attacker, attacker)"));
        let result = generate_damage_result_java("com.example.ported");
        assert!(result.contains("getInitialTargetHealth"));
        assert!(result.contains("getTargetEndHealth"));
        assert!(result.contains("damageClassifications"));
    }
}
