//! OreSpawn LaserBall (raygun / robot laser): hand-written projectile replacing the generic ender-pearl look-alike.
//! Ported from the decompiled `LaserBall`: 16 damage and ignite on hit, robots are immune, the raygun's upgraded
//! shot explodes, smoke and spark particles, and it expires after 200 ticks.

use anyhow::Result;
use std::fs;
use std::path::Path;

const CLASS: &str = r#"package {package}.entity;

import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.projectile.ThrowableItemProjectile;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.EntityHitResult;
import net.minecraft.world.phys.HitResult;

public final class ConvertedProjectileLaserBall extends ThrowableItemProjectile {
    private boolean upgraded;
    private int weaponForm;
    private int ticksAlive;

    public ConvertedProjectileLaserBall(EntityType<? extends ThrowableItemProjectile> entityType, Level level) {
        super(entityType, level);
    }

    public ConvertedProjectileLaserBall(EntityType<? extends ThrowableItemProjectile> entityType, LivingEntity shooter, Level level) {
        super(entityType, shooter, level);
    }

    @Override
    protected Item getDefaultItem() {
        return {package}.registry.ModItems.ITEM_ORESPAWN_LASERBALL.get();
    }

    public void setWeaponForm(int form) { this.weaponForm = form; }
    public int getWeaponForm() { return this.weaponForm; }
    public void setUpgraded() { this.upgraded = true; }
    public boolean getUpgraded() { return this.upgraded; }

    private static boolean isRobot(Entity e) {
        String n = e.getClass().getSimpleName();
        return n.equals("ConvertedRobot2") || n.equals("ConvertedRobot3") || n.equals("ConvertedRobot4") || n.equals("ConvertedRobot5") || n.equals("ConvertedGiantRobot");
    }

    @Override
    public void tick() {
        if (++this.ticksAlive > 200) { this.discard(); return; }
        super.tick();
        if (this.level().isClientSide) {
            int n = this.upgraded ? 10 : 4;
            var r = this.random;
            for (int i = 0; i < n; i++) {
                this.level().addParticle(ParticleTypes.FIREWORK, this.getX(), this.getY(), this.getZ(), r.nextGaussian() / 2.0D, r.nextGaussian() / 2.0D, r.nextGaussian() / 2.0D);
                this.level().addParticle(net.minecraft.core.particles.DustParticleOptions.REDSTONE, this.getX(), this.getY(), this.getZ(), r.nextGaussian() / 10.0D, r.nextGaussian() / 10.0D, r.nextGaussian() / 10.0D);
            }
        }
    }

    @Override
    protected void onHitEntity(EntityHitResult result) {
        super.onHitEntity(result);
        if (this.level().isClientSide()) return;
        Entity target = result.getEntity();
        Entity owner = this.getOwner();
        if (target == owner) return;
        if (isRobot(target) || (target instanceof Player && target.isPassenger())) { this.discard(); return; }
        target.hurt(this.damageSources().thrown(this, owner), 16.0F);
        target.igniteForSeconds(1.0F);
    }

    @Override
    protected void onHit(HitResult result) {
        super.onHit(result);
        if (!(this.level() instanceof ServerLevel level)) return;
        if (result instanceof EntityHitResult hit && (isRobot(hit.getEntity()) || hit.getEntity() == this.getOwner())) return;
        int count = this.upgraded ? 20 : 10;
        var r = level.random;
        for (int i = 0; i < count; i++) {
            level.sendParticles(ParticleTypes.SMOKE, this.getX() + r.nextFloat() - r.nextFloat(), this.getY() + r.nextFloat() - r.nextFloat(), this.getZ() + r.nextFloat(), 1, 0, 0, 0, 0);
            level.sendParticles(ParticleTypes.LARGE_SMOKE, this.getX() + r.nextFloat() - r.nextFloat(), this.getY() + r.nextFloat() - r.nextFloat(), this.getZ() + r.nextFloat() - r.nextFloat(), 1, 0, 0, 0, 0);
            level.sendParticles(ParticleTypes.FIREWORK, this.getX(), this.getY(), this.getZ(), 1, r.nextGaussian() * 0.5D, r.nextGaussian() * 0.5D, r.nextGaussian() * 0.5D, 0.1D);
        }
        level.playSound(null, this.blockPosition(), SoundEvents.GENERIC_EXPLODE.value(), SoundSource.NEUTRAL, 0.5F, 1.0F + (r.nextFloat() - r.nextFloat()) * 0.5F);
        if (this.upgraded) {
            boolean grief = level.getGameRules().getBoolean(net.minecraft.world.level.GameRules.RULE_MOBGRIEFING);
            level.explode(this, this.getX(), this.getY(), this.getZ(), 3.0F, grief ? Level.ExplosionInteraction.MOB : Level.ExplosionInteraction.NONE);
        }
        this.discard();
    }
}
"#;

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let path = java_root.join("entity/ConvertedProjectileLaserBall.java");
    if !path.exists() { return Ok(0); }
    fs::write(&path, CLASS.replace("{package}", package))?;
    // The raygun item's own `use` fired a stray weapon-shaped pearl once durability ran out; the real shot is
    // handled by the right-click hook, so the item itself does nothing.
    let gun = java_root.join("item/ProjectileLauncherOrespawnRaygun.java");
    if let Ok(mut java) = fs::read_to_string(&gun) {
        if !java.contains("if (true) return") {
            java = java.replacen("ItemStack stack = player.getItemInHand(hand);", "ItemStack stack = player.getItemInHand(hand);\n        if (true) return InteractionResultHolder.pass(stack);", 1);
            fs::write(&gun, java)?;
        }
    }
    Ok(1)
}
