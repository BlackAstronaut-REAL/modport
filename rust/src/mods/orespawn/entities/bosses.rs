//! OreSpawn boss combat: the hit/hurt/attack-scaling rules of The King, The Queen, Mobzilla (Godzilla) and
//! the Kraken, ported by hand from the decompiled `attackEntityAsMob` / `attackEntityFrom` / `onUpdate`
//! bodies. Their flight and breath-attack AI is not covered here.

use anyhow::Result;
use std::fs;
use std::path::Path;

const HELPER: &str = r#"package {package}.modspecific;

import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;

/** Shared rules from OreSpawn's MyUtils used by the bosses. */
public final class BossCombat {
    private BossCombat() {}

    private static String name(Entity e) {
        String n = e.getClass().getSimpleName();
        return n.startsWith("Converted") ? n.substring("Converted".length()) : n;
    }

    public static boolean isRoyalty(Entity e) {
        if (!(e instanceof LivingEntity)) return false;
        return switch (name(e)) {
            case "ThePrince", "ThePrinceTeen", "ThePrinceAdult", "ThePrincess", "TheKing", "KingHead", "TheQueen", "QueenHead", "PurplePower" -> true;
            default -> false;
        };
    }

    /** The "large unknown" attackers the King and Mobzilla punish: huge, and not another boss. */
    public static boolean isLargeOutsider(Entity e) {
        if (!(e instanceof LivingEntity)) return false;
        if (e.getBbHeight() * e.getBbWidth() <= 30.0F || isRoyalty(e)) return false;
        return switch (name(e)) {
            case "Godzilla", "GodzillaHead", "PitchBlack", "Kraken" -> false;
            default -> true;
        };
    }

    public static void knock(Entity attacker, Entity target, double strength, double lift) {
        float angle = (float) Math.atan2(target.getZ() - attacker.getZ(), target.getX() - attacker.getX());
        if (!target.isAlive() || target instanceof net.minecraft.world.entity.player.Player) lift *= 1.5D;
        lift += attacker.level().random.nextFloat() * 0.25F;
        target.push(Math.cos(angle) * strength, lift, Math.sin(angle) * strength);
        target.hurtMarked = true;
    }

    public static void dragonHit(net.minecraft.world.entity.Mob attacker, Entity target, float damage) {
        if (target instanceof net.minecraft.world.entity.boss.enderdragon.EnderDragon dragon) {
            net.minecraft.world.damagesource.DamageSource explosion = attacker.level().damageSources().explosion(null, null);
            dragon.hurt(attacker.level().random.nextInt(6) == 1 ? dragon.head : dragon.body, explosion, damage);
        }
    }
}
"#;

const HURT_CAPPED: &str = r#"
    private int legacyHurtTimer = 0;
    private int legacyPlayerHits = 0;
    private boolean legacyLargeSeen = false;

    @Override
    public boolean hurt(net.minecraft.world.damagesource.DamageSource source, float amount) {
        if (legacyHurtTimer > 0) return false;
        float dm = Math.min(amount, 750.0F);
        if (source.is(net.minecraft.world.damagesource.DamageTypes.IN_WALL)) return false;
        net.minecraft.world.entity.Entity attacker = source.getEntity();
        if (attacker instanceof net.minecraft.world.entity.LivingEntity) {
            if ({package}.modspecific.BossCombat.isLargeOutsider(attacker){ROYAL_ONLY_CHECK}) {
                dm /= 10.0F;
                legacyHurtTimer = 50;
                legacyLargeSeen = true;
            }
            if (attacker instanceof net.minecraft.world.entity.monster.Monster && attacker.getBbHeight() * attacker.getBbWidth() < 3.0F) {
                attacker.discard();
                return false;
            }
        }
        if (source.is(net.minecraft.world.damagesource.DamageTypes.CACTUS)) return false;
        legacyHurtTimer = 20;
        boolean result = super.hurt(source, dm);
        if (attacker instanceof net.minecraft.world.entity.player.Player) legacyPlayerHits++;
        return result;
    }
"#;

fn king() -> String {
    format!(r#"
    private double legacyAttackDamage() {{
        double base = this.getAttributeBaseValue(net.minecraft.world.entity.ai.attributes.Attributes.ATTACK_DAMAGE);
        float health = this.getHealth();
        float max = this.getMaxHealth();
        double dmg = base;
        if (legacyPlayerHits < 10) {{
            if (health < (int) (max * 2 / 3)) dmg = base * 2;
            if (health < (int) (max / 2)) dmg = base * 4;
            if (health < (int) (max / 4)) dmg = base * 8;
            if (health < (int) (max / 8)) dmg = base * 16;
        }}
        return dmg;
    }}

    @Override
    public void tick() {{
        super.tick();
        if (legacyHurtTimer > 0) legacyHurtTimer--;
        this.noPhysics = true;
        this.setDeltaMovement(this.getDeltaMovement().multiply(1.0D, 0.6D, 1.0D));
    }}

    @Override
    public boolean doHurtTarget(net.minecraft.world.entity.Entity target) {{
        float attack = (float) legacyAttackDamage();
        if ({{package}}.modspecific.BossCombat.isLargeOutsider(target)) {{
            net.minecraft.world.entity.LivingEntity living = (net.minecraft.world.entity.LivingEntity) target;
            living.setHealth(living.getHealth() / 2.0F);
            living.hurt(this.damageSources().mobAttack(this), attack * 10.0F);
            legacyLargeSeen = true;
        }}
        {{package}}.modspecific.BossCombat.dragonHit(this, target, attack);
        boolean hit = target.hurt(this.damageSources().mobAttack(this), attack);
        if (hit) {{package}}.modspecific.BossCombat.knock(this, target, 3.3D, 0.25D);
        return hit;
    }}
{hurt}"#, hurt = HURT_CAPPED.replace("{ROYAL_ONLY_CHECK}", ""))
}

fn queen() -> String {
    format!(r#"
    private net.minecraft.world.entity.LivingEntity legacyLastVictim = null;
    private float legacyLastVictimHealth = 0.0F;

    private double legacyAttackDamage() {{
        double base = this.getAttributeBaseValue(net.minecraft.world.entity.ai.attributes.Attributes.ATTACK_DAMAGE);
        float health = this.getHealth();
        float max = this.getMaxHealth();
        double dmg = base;
        if (legacyPlayerHits < 10) {{
            if (health < (int) (max * 3 / 4)) dmg = base * 20;
            if (health < (int) (max / 2)) dmg = base * 100;
            if (health < (int) (max / 3)) dmg = base * 500;
            if (health < (int) (max / 4)) dmg = base * 1000;
        }}
        return dmg;
    }}

    @Override
    public void tick() {{
        super.tick();
        if (legacyHurtTimer > 0) legacyHurtTimer--;
        this.noPhysics = true;
        this.setDeltaMovement(this.getDeltaMovement().multiply(1.0D, 0.6D, 1.0D));
    }}

    @Override
    public boolean doHurtTarget(net.minecraft.world.entity.Entity target) {{
        float attack = (float) legacyAttackDamage();
        if (target instanceof net.minecraft.world.entity.LivingEntity victim && !this.level().isClientSide()) {{
            if (victim.isAlive()) {{
                if (legacyLastVictim == victim) {{
                    if (legacyLastVictimHealth < victim.getHealth()) victim.setHealth(legacyLastVictimHealth);
                }} else {{
                    legacyLastVictim = victim;
                }}
                if (victim.getBbWidth() * victim.getBbHeight() > 30.0F) {{
                    victim.setHealth(victim.getHealth() * 3.0F / 4.0F);
                    victim.hurt(this.damageSources().mobAttack(this), attack);
                }}
                legacyLastVictimHealth = victim.getHealth();
                if (legacyLastVictimHealth <= 0.0F) legacyLastVictim.discard();
            }} else {{
                legacyLastVictim = null;
                legacyLastVictimHealth = 0.0F;
            }}
        }}
        {{package}}.modspecific.BossCombat.dragonHit(this, target, attack);
        boolean hit = target.hurt(this.damageSources().mobAttack(this), attack);
        if (hit) {{package}}.modspecific.BossCombat.knock(this, target, 2.75D, 0.2D);
        return hit;
    }}

    private int legacyPlayerHits = 0;
    private int legacyHurtTimer = 0;

    @Override
    public boolean hurt(net.minecraft.world.damagesource.DamageSource source, float amount) {{
        if (legacyHurtTimer > 0) return false;
        float dm = Math.min(amount, 750.0F);
        if (source.is(net.minecraft.world.damagesource.DamageTypes.IN_WALL)) return false;
        if (source.is(net.minecraft.tags.DamageTypeTags.IS_EXPLOSION)) {{
            this.setHealth(Math.min(this.getMaxHealth(), this.getHealth() + amount / 2.0F));
            return false;
        }}
        net.minecraft.world.entity.Entity attacker = source.getEntity();
        if (attacker instanceof net.minecraft.world.entity.LivingEntity) {{
            if ("PurplePower".equals(attacker.getClass().getSimpleName().replace("Converted", ""))) return false;
            if (attacker instanceof net.minecraft.world.entity.monster.Monster && attacker.getBbHeight() * attacker.getBbWidth() < 3.0F) {{
                attacker.discard();
                return false;
            }}
        }}
        if (source.is(net.minecraft.world.damagesource.DamageTypes.CACTUS)) return false;
        legacyHurtTimer = 20;
        boolean result = super.hurt(source, dm);
        if (attacker instanceof net.minecraft.world.entity.player.Player) legacyPlayerHits++;
        return result;
    }}
"#)
}

fn godzilla() -> String {
    format!(r#"
    private int legacyHurtTimer = 0;

    @Override
    public void tick() {{
        super.tick();
        if (legacyHurtTimer > 0) legacyHurtTimer--;
    }}

    @Override
    public boolean doHurtTarget(net.minecraft.world.entity.Entity target) {{
        double attack = this.getAttributeBaseValue(net.minecraft.world.entity.ai.attributes.Attributes.ATTACK_DAMAGE);
        if ({{package}}.modspecific.BossCombat.isLargeOutsider(target)) {{
            net.minecraft.world.entity.LivingEntity living = (net.minecraft.world.entity.LivingEntity) target;
            living.setHealth(living.getHealth() / 2.0F);
            living.hurt(this.damageSources().mobAttack(this), (float) attack * 10.0F);
        }}
        {{package}}.modspecific.BossCombat.dragonHit(this, target, (float) attack / 2.0F);
        if (!super.doHurtTarget(target)) return false;
        if (target instanceof net.minecraft.world.entity.LivingEntity) {{package}}.modspecific.BossCombat.knock(this, target, 3.2D, 0.3D);
        return true;
    }}

    @Override
    public boolean hurt(net.minecraft.world.damagesource.DamageSource source, float amount) {{
        if (legacyHurtTimer > 0) return false;
        float dm = Math.min(amount, 750.0F);
        net.minecraft.world.entity.Entity attacker = source.getEntity();
        if ({{package}}.modspecific.BossCombat.isLargeOutsider(attacker)) {{
            dm /= 10.0F;
            legacyHurtTimer = 50;
        }}
        if (source.is(net.minecraft.world.damagesource.DamageTypes.CACTUS)) return false;
        boolean result = super.hurt(source, dm);
        legacyHurtTimer = Math.max(legacyHurtTimer, 20);
        String attackerName = attacker == null ? "" : attacker.getClass().getSimpleName();
        if (attacker instanceof net.minecraft.world.entity.LivingEntity living && !attackerName.endsWith("Godzilla") && !attackerName.endsWith("GodzillaHead")) {{
            this.setTarget(living);
            this.getNavigation().moveTo(living, 1.2D);
        }}
        return result;
    }}
"#)
}

fn kraken() -> String {
    r#"
    private int legacyHurtTimer = 0;

    @Override
    public void tick() {
        super.tick();
        if (legacyHurtTimer > 0) legacyHurtTimer--;
    }

    @Override
    public boolean hurt(net.minecraft.world.damagesource.DamageSource source, float amount) {
        if (legacyHurtTimer > 0) return false;
        legacyHurtTimer = 30;
        return super.hurt(source, amount);
    }
"#.to_owned()
}

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let entity_dir = java_root.join("entity");
    let mut written = 0;
    for (class, code) in [("TheKing", king()), ("TheQueen", queen()), ("Godzilla", godzilla()), ("Kraken", kraken())] {
        let path = entity_dir.join(format!("Converted{class}.java"));
        let Ok(mut java) = fs::read_to_string(&path) else { continue };
        if java.contains("boolean hurt(") || java.contains("public void tick()") || (class != "Kraken" && java.contains("doHurtTarget(")) { continue; }
        let Some(close) = java.rfind('}') else { continue };
        java.insert_str(close, &code.replace("{package}", package));
        fs::write(&path, java)?;
        written += 1;
    }
    written += write_bird_drops(&entity_dir, package)?;
    if written > 0 {
        let dir = java_root.join("modspecific");
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("BossCombat.java"), HELPER.replace("{package}", package))?;
    }
    Ok(written)
}

/// Cockateil / RubyBird: a feather (0-2), or a ruby one time in three when killed by a player and the bird is the
/// ruby variant. The port has no bird-type state, so the Cockateil's 1-in-6 ruby variant is rolled at death.
fn write_bird_drops(entity_dir: &Path, package: &str) -> Result<usize> {
    let mut written = 0;
    for (class, variant_roll) in [("Cockateil", "this.getRandom().nextInt(6) == 5 && "), ("RubyBird", "")] {
        let path = entity_dir.join(format!("Converted{class}.java"));
        let Ok(mut java) = fs::read_to_string(&path) else { continue };
        if java.contains("dropCustomDeathLoot") { continue; }
        let Some(close) = java.rfind('}') else { continue };
        let method = format!("\n    @Override\n    protected void dropCustomDeathLoot(net.minecraft.server.level.ServerLevel legacyLevel, net.minecraft.world.damagesource.DamageSource legacySource, boolean recentlyHit) {{\n        super.dropCustomDeathLoot(legacyLevel, legacySource, recentlyHit);\n        {package}.registry.LegacyDrops.begin();\n        if (recentlyHit && {variant_roll}this.getRandom().nextInt(3) == 1) {{\n            for (int i = this.getRandom().nextInt(3); i > 0; --i) {package}.registry.LegacyDrops.drop(this, \"orespawn:orespawn_ruby\", 1);\n        }} else {{\n            for (int i = this.getRandom().nextInt(3); i > 0; --i) {package}.registry.LegacyDrops.drop(this, \"minecraft:feather\", 1);\n        }}\n        {package}.registry.LegacyDrops.flush(this);\n    }}\n");
        java.insert_str(close, &method);
        fs::write(&path, java)?;
        written += 1;
    }
    Ok(written)
}
