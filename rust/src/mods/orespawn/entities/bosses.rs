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
            String partName = attacker.level().random.nextInt(6) == 1 ? "head" : "body";
            for (var part : dragon.getSubEntities()) {
                if (part.name.equals(partName)) {
                    dragon.hurt(part, explosion, damage);
                    break;
                }
            }
        }
    }
}
"#;

const GODZILLA_AI: &str = r#"
    private int legacyTicker = 0;
    private int legacyStreamCount = 0;
    private int legacyJumpTimer = 0;
    private int legacyJumped = 0;
    private boolean legacyHeadFound = false;
    private static final java.util.Set<String> LEGACY_KEEP = java.util.Set.of(
        "grass_block", "dirt", "stone", "farmland", "water", "lava", "bedrock", "obsidian", "sand", "gravel",
        "iron_block", "diamond_block", "emerald_block", "gold_block", "netherrack", "end_stone",
        "orespawn_blockamethystblock", "orespawn_blockrubyblock", "orespawn_blockuraniumblock", "orespawn_blocktitaniumblock",
        "orespawn_orecrystalstoneblock", "orespawn_orecrystalgrassblock");

    private boolean legacyCrushable(net.minecraft.world.level.block.state.BlockState state) {
        if (state.isAir() || !state.getFluidState().isEmpty()) return false;
        if (!this.level().getGameRules().getBoolean(net.minecraft.world.level.GameRules.RULE_MOBGRIEFING)) return false;
        return !LEGACY_KEEP.contains(net.minecraft.core.registries.BuiltInRegistries.BLOCK.getKey(state.getBlock()).getPath())
            && state.getDestroySpeed(this.level(), net.minecraft.core.BlockPos.ZERO) >= 0.0F;
    }

    private void legacyCrushLayer(double cx, double cz, int y, int range) {
        boolean griefing = this.level().getGameRules().getBoolean(net.minecraft.world.level.GameRules.RULE_MOBGRIEFING);
        for (int i = -range; i <= range; ++i) {
            for (int j = -range; j <= range; ++j) {
                net.minecraft.core.BlockPos pos = new net.minecraft.core.BlockPos((int) cx + i, y, (int) cz + j);
                net.minecraft.world.level.block.state.BlockState state = this.level().getBlockState(pos);
                if (legacyCrushable(state)) {
                    net.minecraft.world.item.Item item = state.getBlock().asItem();
                    this.level().setBlockAndUpdate(pos, net.minecraft.world.level.block.Blocks.AIR.defaultBlockState());
                    if (item != net.minecraft.world.item.Items.AIR && this.getRandom().nextInt(15) == 1) {
                        this.level().addFreshEntity(new net.minecraft.world.entity.item.ItemEntity(this.level(),
                            cx + this.getRandom().nextInt(10) - this.getRandom().nextInt(10), this.getY() + 4.0D,
                            cz + this.getRandom().nextInt(10) - this.getRandom().nextInt(10), new net.minecraft.world.item.ItemStack(item)));
                    }
                } else if (griefing && (state.is(net.minecraft.world.level.block.Blocks.GRASS_BLOCK) || state.is(net.minecraft.world.level.block.Blocks.FARMLAND))) {
                    this.level().setBlockAndUpdate(pos, net.minecraft.world.level.block.Blocks.DIRT.defaultBlockState());
                }
            }
        }
    }

    private boolean legacyIgnoredTarget(net.minecraft.world.entity.LivingEntity e) {
        String n = e.getClass().getSimpleName().replace("Converted", "");
        if (n.equals("Godzilla") || n.equals("GodzillaHead") || n.equals("Ghost") || n.equals("GhostSkelly")) return true;
        return false;
    }

    private void legacyJumpDamage(double x, double y, double z, double dist, double damage, boolean knock) {
        net.minecraft.world.phys.AABB box = new net.minecraft.world.phys.AABB(x - dist, y - 10.0D, z - dist, x + dist, y + 10.0D, z + dist);
        for (net.minecraft.world.entity.LivingEntity victim : this.level().getEntitiesOfClass(net.minecraft.world.entity.LivingEntity.class, box)) {
            if (victim == this || !victim.isAlive() || legacyIgnoredTarget(victim)) continue;
            victim.hurt(this.damageSources().explosion(null, this), (float) damage / 2.0F);
            victim.hurt(this.damageSources().fall(), (float) damage / 2.0F);
            this.level().playSound(null, victim.blockPosition(), net.minecraft.sounds.SoundEvents.GENERIC_EXPLODE.value(), net.minecraft.sounds.SoundSource.HOSTILE, 0.85F, 1.0F + (this.getRandom().nextFloat() - this.getRandom().nextFloat()) * 0.5F);
            if (knock) {package}.modspecific.BossCombat.knock(this, victim, 3.5D, 0.75D);
        }
    }

    private net.minecraft.world.entity.LivingEntity legacyFindTarget() {
        net.minecraft.world.phys.AABB box = this.getBoundingBox().inflate(64.0D, 40.0D, 64.0D);
        java.util.List<net.minecraft.world.entity.LivingEntity> all = this.level().getEntitiesOfClass(net.minecraft.world.entity.LivingEntity.class, box);
        all.sort(java.util.Comparator.comparingDouble(e -> e.distanceToSqr(this)));
        legacyHeadFound = false;
        net.minecraft.world.entity.LivingEntity best = null;
        for (net.minecraft.world.entity.LivingEntity e : all) {
            if (e.getClass().getSimpleName().endsWith("GodzillaHead")) legacyHeadFound = true;
            if (e == this || !e.isAlive() || !this.hasLineOfSight(e)) continue;
            if (e instanceof net.minecraft.world.entity.npc.Villager) return e;
            if (best != null) continue;
            if (legacyIgnoredTarget(e) || e instanceof net.minecraft.world.entity.monster.Creeper || e instanceof net.minecraft.world.entity.monster.Zombie
                || e instanceof net.minecraft.world.entity.monster.Spider || e instanceof net.minecraft.world.entity.monster.Skeleton) continue;
            if (e instanceof net.minecraft.world.entity.player.Player p && (p.isCreative() || p.isSpectator())) continue;
            best = e;
        }
        return best;
    }

    private double legacyDistSq(net.minecraft.world.entity.Entity e) {
        double dx = this.getX() - e.getX();
        double dy = e.getY() - this.getY();
        double dz = this.getZ() - e.getZ();
        if (dy > 0.0D && dy < 20.0D) dy = 0.0D;
        if (dy > 20.0D) dy -= 10.0D;
        return dx * dx + dy * dy + dz * dz;
    }

    private void legacyLightning(net.minecraft.world.entity.LivingEntity e) {
        e.hurt(this.damageSources().mobAttack(this), 100.0F);
        e.setRemainingFireTicks(100);
        this.level().playSound(null, e.blockPosition(), net.minecraft.sounds.SoundEvents.GENERIC_EXPLODE.value(), net.minecraft.sounds.SoundSource.HOSTILE, 0.5F, 1.0F + (this.getRandom().nextFloat() - this.getRandom().nextFloat()) * 0.5F);
        boolean griefing = this.level().getGameRules().getBoolean(net.minecraft.world.level.GameRules.RULE_MOBGRIEFING);
        this.level().explode(this, e.getX(), e.getY(), e.getZ(), 3.0F, griefing ? net.minecraft.world.level.Level.ExplosionInteraction.MOB : net.minecraft.world.level.Level.ExplosionInteraction.NONE);
        net.minecraft.world.entity.LightningBolt a = net.minecraft.world.entity.EntityType.LIGHTNING_BOLT.create(this.level());
        if (a != null) { a.moveTo(e.getX(), e.getY() + 1.0D, e.getZ()); this.level().addFreshEntity(a); }
        net.minecraft.world.entity.LightningBolt b = net.minecraft.world.entity.EntityType.LIGHTNING_BOLT.create(this.level());
        if (b != null) { b.moveTo(this.getX(), this.getY() + 15.0D, this.getZ()); this.level().addFreshEntity(b); }
    }

    private void legacyFireCannon(net.minecraft.world.entity.LivingEntity e) {
        if (legacyStreamCount <= 0) return;
        double yoff = 19.0D;
        double cx = this.getX() - 22.0D * Math.sin(Math.toRadians(this.getYRot()));
        double cz = this.getZ() + 22.0D * Math.cos(Math.toRadians(this.getYRot()));
        double ty = e.getY() + e.getBbHeight() / 2.0D - (this.getY() + yoff);
        spawnFireball(cx, this.getY() + yoff, cz, new net.minecraft.world.phys.Vec3(e.getX() - cx, ty, e.getZ() - cz), 3);
        this.level().playSound(null, this.blockPosition(), net.minecraft.sounds.SoundEvents.TNT_PRIMED, net.minecraft.sounds.SoundSource.HOSTILE, 1.0F, 1.0F / (this.getRandom().nextFloat() * 0.4F + 0.8F));
        for (int i = 0; i < 5; ++i) {
            float r1 = 5.0F * (this.getRandom().nextFloat() - this.getRandom().nextFloat());
            float r2 = 3.0F * (this.getRandom().nextFloat() - this.getRandom().nextFloat());
            float r3 = 5.0F * (this.getRandom().nextFloat() - this.getRandom().nextFloat());
            spawnFireball(cx, this.getY() + yoff, cz, new net.minecraft.world.phys.Vec3(e.getX() - cx + r1, ty + r2, e.getZ() - cz + r3), this.getRandom().nextInt(2) == 1 ? 1 : 2);
            this.level().playSound(null, this.blockPosition(), net.minecraft.sounds.SoundEvents.ARROW_SHOOT, net.minecraft.sounds.SoundSource.HOSTILE, 1.0F, 1.0F / (this.getRandom().nextFloat() * 0.4F + 0.8F));
        }
        --legacyStreamCount;
    }

    private void spawnFireball(double x, double y, double z, net.minecraft.world.phys.Vec3 aim, int power) {
        {package}.entity.ConvertedProjectileBetterFireball ball = new {package}.entity.ConvertedProjectileBetterFireball(
            {package}.registry.ModEntities.PROJECTILE_BETTER_FIREBALL.get(), this.level(), this, aim, power);
        ball.setPos(x, y, z);
        this.level().addFreshEntity(ball);
    }

    private void legacyGodzillaStep() {
        if (++legacyTicker > 30000) legacyTicker = 0;
        if (legacyTicker % 100 == 0) legacyStreamCount = 8;
        if (legacyJumpTimer > 0) --legacyJumpTimer;
        if (this.getRandom().nextInt(200) == 0) this.setTarget(null);

        double dy = this.getDeltaMovement().y;
        if (dy < -0.95D) legacyJumped = 1;
        if (dy < -1.5D) legacyJumped = 2;
        if (legacyJumped != 0 && dy > -0.1D) {
            double df = legacyJumped == 2 ? 1.5D : 1.0D;
            double attack = this.getAttributeBaseValue(net.minecraft.world.entity.ai.attributes.Attributes.ATTACK_DAMAGE);
            legacyJumpDamage(this.getX(), this.getY(), this.getZ(), 10.0D, attack * df, false);
            legacyJumpDamage(this.getX(), this.getY(), this.getZ(), 15.0D, (int) (attack / 2) * df, false);
            legacyJumpDamage(this.getX(), this.getY(), this.getZ(), 25.0D, (int) (attack / 4) * df, false);
            legacyJumped = 0;
        }

        int range = this.isAggressive() ? 16 : 12;
        legacyCrushLayer(this.getX(), this.getZ(), (int) this.getY() - 3 + legacyTicker % 30, range);
        double dx = this.getX() + 16.0D * Math.sin(Math.toRadians(this.yHeadRot));
        double dz = this.getZ() - 16.0D * Math.cos(Math.toRadians(this.yHeadRot));
        int k = -3 + legacyTicker % 12;
        legacyCrushLayer(dx, dz, (int) this.getY() + k, range);
        if (k == 0) legacyJumpDamage(dx, this.getY(), dz, 15.0D, (int) (this.getAttributeBaseValue(net.minecraft.world.entity.ai.attributes.Attributes.ATTACK_DAMAGE) / 2), true);

        if (this.getRandom().nextInt(5 - legacyLarge) == 1) {
            net.minecraft.world.entity.LivingEntity e = this.getTarget();
            if (e != null && (!e.isAlive() || legacyIgnoredTarget(e))) { this.setTarget(null); e = null; }
            if (e == null) {
                e = legacyFindTarget();
                if (!legacyHeadFound) {
                    {package}.entity.ConvertedGodzillaHead head = {package}.registry.ModEntities.ENTITY_MOBZILLAHEAD.get().create(this.level());
                    if (head != null) { head.moveTo(this.getX(), this.getY() + 20.0D, this.getZ(), this.getRandom().nextFloat() * 360.0F, 0.0F); this.level().addFreshEntity(head); }
                }
            }
            if (e != null) {
                this.setTarget(e);
                this.getLookControl().setLookAt(e, 10.0F, 10.0F);
                if (this.getRandom().nextInt(65) == 1 && legacyDistSq(e) > 300.0D) {
                    legacyLightning(e);
                } else if (this.getRandom().nextInt(20 - legacyLarge * 5) == 1 && legacyJumpTimer == 0) {
                    double d1 = e.getX() - this.getX();
                    double d2 = e.getZ() - this.getZ();
                    float ang = (float) Math.atan2(d2, d1);
                    this.setYRot((float) (ang * 180.0D / Math.PI) - 90.0F);
                    double hd = Math.sqrt(d1 * d1 + d2 * d2);
                    net.minecraft.world.phys.Vec3 v = this.getDeltaMovement();
                    this.setDeltaMovement(v.x + hd * 0.05D * Math.cos(ang), v.y + 1.0D, v.z + hd * 0.05D * Math.sin(ang));
                    this.setPos(this.getX(), this.getY() + 1.0D, this.getZ());
                    this.hasImpulse = true;
                    this.getNavigation().stop();
                    legacyJumpTimer = 30;
                } else if (legacyDistSq(e) < 300.0D + (e.getBbWidth() / 2.0F) * (e.getBbWidth() / 2.0F)) {
                    this.setAggressive(true);
                    this.getNavigation().moveTo(e, 1.0D);
                    if (this.getRandom().nextInt(4 - legacyLarge) == 0 || this.getRandom().nextInt(3 - legacyLarge) == 1) this.doHurtTarget(e);
                } else {
                    this.getNavigation().moveTo(e, 1.0D);
                    double hx = e.getZ() - this.getZ();
                    double hz = e.getX() - this.getX();
                    if (hx * hx + hz * hz > 625.0D) {
                        if (legacyStreamCount > 0) {
                            this.setAggressive(true);
                            double rr = Math.atan2(e.getZ() - this.getZ(), e.getX() - this.getX());
                            double rhdir = Math.toRadians((this.yHeadRot + 90.0F) % 360.0F);
                            double rdd = Math.abs(rr - rhdir) % (Math.PI * 2.0D);
                            if (rdd > Math.PI) rdd -= Math.PI * 2.0D;
                            if (Math.abs(rdd) < 0.5D) legacyFireCannon(e);
                        } else this.setAggressive(false);
                    } else this.setAggressive(false);
                }
            } else {
                this.setAggressive(false);
                legacyStreamCount = 8;
            }
        }
        if (this.getRandom().nextInt(35) == 1 && this.getHealth() < this.getMaxHealth()) this.heal(5.0F);
    }
"#;

const ROYAL_AI: &str = r#"
    private static final boolean LEGACY_QUEEN = {QUEEN};
    private double legacyFlyX, legacyFlyY, legacyFlyZ;
    private boolean legacyFlySet = false;
    private int legacyHomeX, legacyHomeZ;
    private int legacyRoyalTicker = 0;
    private int legacyStreamFire = 0, legacyStreamBolt = 0;
    private int legacyBackoff = 0;
    private int legacyMood = 0;
    private int legacyAttackLevel = 0;
    private int legacyLargeFlag = 0;
    private boolean legacyHeadSeen = false;
    private net.minecraft.world.entity.LivingEntity legacyRevenge = null;

    private void legacyOnAttacked(net.minecraft.world.entity.Entity attacker) {
        if (attacker instanceof net.minecraft.world.entity.LivingEntity living && legacyFlySet && !{package}.modspecific.BossCombat.isRoyalty(attacker)) {
            legacyRevenge = living;
            legacyFlyX = attacker.getX(); legacyFlyY = Math.min(attacker.getY(), 230.0D); legacyFlyZ = attacker.getZ();
        }
    }

    private net.minecraft.world.entity.LivingEntity legacyFindTarget() {
        net.minecraft.world.phys.AABB box = this.getBoundingBox().inflate(64.0D, 40.0D, 64.0D);
        java.util.List<net.minecraft.world.entity.LivingEntity> all = this.level().getEntitiesOfClass(net.minecraft.world.entity.LivingEntity.class, box);
        all.sort(java.util.Comparator.comparingDouble(e -> e.distanceToSqr(this)));
        legacyHeadSeen = false;
        net.minecraft.world.entity.LivingEntity best = null;
        for (net.minecraft.world.entity.LivingEntity e : all) {
            String n = e.getClass().getSimpleName();
            if (n.endsWith(LEGACY_QUEEN ? "QueenHead" : "KingHead")) legacyHeadSeen = true;
            if (best != null || e == this || !e.isAlive() || {package}.modspecific.BossCombat.isRoyalty(e)) continue;
            if (e instanceof net.minecraft.world.entity.player.Player p) { if (!p.isCreative() && !p.isSpectator()) best = e; }
            else if (e instanceof net.minecraft.world.entity.monster.Enemy) best = e;
        }
        return best;
    }

    private void legacyJumpDamage(double x, double y, double z, double dist, double damage, boolean knock) {
        net.minecraft.world.phys.AABB box = new net.minecraft.world.phys.AABB(x - dist, y - 10.0D, z - dist, x + dist, y + 10.0D, z + dist);
        for (net.minecraft.world.entity.LivingEntity victim : this.level().getEntitiesOfClass(net.minecraft.world.entity.LivingEntity.class, box)) {
            if (victim == this || !victim.isAlive() || {package}.modspecific.BossCombat.isRoyalty(victim)) continue;
            victim.hurt(this.damageSources().explosion(null, this), (float) damage / 2.0F);
            victim.hurt(this.damageSources().fall(), (float) damage / 2.0F);
            this.level().playSound(null, victim.blockPosition(), net.minecraft.sounds.SoundEvents.GENERIC_EXPLODE.value(), net.minecraft.sounds.SoundSource.HOSTILE, 0.85F, 1.0F + (this.getRandom().nextFloat() - this.getRandom().nextFloat()) * 0.5F);
            if (knock) {package}.modspecific.BossCombat.knock(this, victim, 3.5D, 0.75D);
        }
    }

    private void legacySpawnBall(double x, double y, double z, net.minecraft.world.phys.Vec3 aim, int power) {
        {package}.entity.ConvertedProjectileBetterFireball ball = new {package}.entity.ConvertedProjectileBetterFireball(
            {package}.registry.ModEntities.PROJECTILE_BETTER_FIREBALL.get(), this.level(), this, aim, power);
        ball.setPos(x, y, z);
        this.level().addFreshEntity(ball);
    }

    private void legacyFireCannon(net.minecraft.world.entity.LivingEntity e) {
        if (legacyStreamFire <= 0) return;
        double yoff = 14.0D;
        double cx = this.getX() - 32.0D * Math.sin(Math.toRadians(this.getYRot()));
        double cz = this.getZ() + 32.0D * Math.cos(Math.toRadians(this.getYRot()));
        double ty = e.getY() + e.getBbHeight() / 2.0D - (this.getY() + yoff);
        legacySpawnBall(cx, this.getY() + yoff, cz, new net.minecraft.world.phys.Vec3(e.getX() - cx, ty, e.getZ() - cz), 5);
        this.level().playSound(null, this.blockPosition(), net.minecraft.sounds.SoundEvents.TNT_PRIMED, net.minecraft.sounds.SoundSource.HOSTILE, 1.0F, 1.0F / (this.getRandom().nextFloat() * 0.4F + 0.8F));
        for (int i = 0; i < 6; ++i) {
            float r1 = 5.0F * (this.getRandom().nextFloat() - this.getRandom().nextFloat());
            float r2 = 3.0F * (this.getRandom().nextFloat() - this.getRandom().nextFloat());
            float r3 = 5.0F * (this.getRandom().nextFloat() - this.getRandom().nextFloat());
            legacySpawnBall(cx, this.getY() + yoff, cz, new net.minecraft.world.phys.Vec3(e.getX() - cx + r1, ty + r2, e.getZ() - cz + r3), this.getRandom().nextInt(2) == 1 ? 1 : 3);
            this.level().playSound(null, this.blockPosition(), net.minecraft.sounds.SoundEvents.ARROW_SHOOT, net.minecraft.sounds.SoundSource.HOSTILE, 1.0F, 1.0F / (this.getRandom().nextFloat() * 0.4F + 0.8F));
        }
        --legacyStreamFire;
    }

    private void legacyBoltCannon(net.minecraft.world.entity.LivingEntity e) {
        if (legacyStreamBolt <= 0) return;
        double yoff = 14.0D;
        double cx = this.getX() - 32.0D * Math.sin(Math.toRadians(this.getYRot()));
        double cz = this.getZ() + 32.0D * Math.cos(Math.toRadians(this.getYRot()));
        this.level().playSound(null, this.blockPosition(), net.minecraft.sounds.SoundEvents.ARROW_SHOOT, net.minecraft.sounds.SoundSource.HOSTILE, 1.0F, 1.0F / (this.getRandom().nextFloat() * 0.4F + 0.8F));
        for (int i = 0; i < 3; ++i) {
            {package}.entity.ConvertedProjectileThunderBolt bolt = new {package}.entity.ConvertedProjectileThunderBolt(
                {package}.registry.ModEntities.PROJECTILE_THUNDER_BOLT.get(), this, this.level());
            bolt.setPos(cx, this.getY() + yoff, cz);
            double dx = e.getX() - cx, dy = e.getY() + 0.25D - (this.getY() + yoff), dz = e.getZ() - cz;
            float lift = (float) Math.sqrt(dx * dx + dz * dz) * 0.2F;
            bolt.shoot(dx, dy + lift, dz, 4.2F, 4.0F);
            this.level().addFreshEntity(bolt);
        }
        --legacyStreamBolt;
    }

    private boolean legacyFacing(net.minecraft.world.entity.LivingEntity e) {
        double rr = Math.atan2(e.getZ() - this.getZ(), e.getX() - this.getX());
        double rhdir = Math.toRadians((this.yHeadRot + 90.0F) % 360.0F);
        double rdd = Math.abs(rr - rhdir) % (Math.PI * 2.0D);
        if (rdd > Math.PI) rdd -= Math.PI * 2.0D;
        return Math.abs(rdd) < 0.5D;
    }

    private void legacyPickWander(int range) {
        int xdir = this.getRandom().nextInt(range), zdir = this.getRandom().nextInt(range);
        if (this.getRandom().nextBoolean()) xdir = -xdir;
        if (this.getRandom().nextBoolean()) zdir = -zdir;
        legacyFlyX = legacyHomeX + xdir; legacyFlyZ = legacyHomeZ + zdir;
        legacyFlyY = Math.min(this.getY() + 2 + this.getRandom().nextInt(3) - 1, 230.0D);
    }

    private void legacyTerraform() {
        if (!this.level().getGameRules().getBoolean(net.minecraft.world.level.GameRules.RULE_MOBGRIEFING)) return;
        net.minecraft.world.level.block.Block[] flowers = {
            net.minecraft.world.level.block.Blocks.POPPY, net.minecraft.world.level.block.Blocks.DANDELION,
            {package}.registry.ModBlocks.BLOCK_ORESPAWN_FLOWERBLUE.get(), {package}.registry.ModBlocks.BLOCK_ORESPAWN_FLOWERPINK.get(),
            {package}.registry.ModBlocks.BLOCK_ORESPAWN_CRYSTALFLOWERRED.get(), {package}.registry.ModBlocks.BLOCK_ORESPAWN_CRYSTALFLOWERGREEN.get(),
            {package}.registry.ModBlocks.BLOCK_ORESPAWN_CRYSTALFLOWERBLUE.get(), {package}.registry.ModBlocks.BLOCK_ORESPAWN_CRYSTALFLOWERYELLOW.get()};
        for (int m = 0; m < 25; ++m) {
            int i = this.getRandom().nextInt(25) - this.getRandom().nextInt(25);
            int k = this.getRandom().nextInt(25) - this.getRandom().nextInt(25);
            for (int j = -20; j < 20; ++j) {
                net.minecraft.core.BlockPos pos = net.minecraft.core.BlockPos.containing(this.getX() + i, this.getY() + j, this.getZ() + k);
                net.minecraft.world.level.block.state.BlockState state = this.level().getBlockState(pos);
                boolean airAbove = this.level().getBlockState(pos.above()).isAir();
                if (state.is(net.minecraft.world.level.block.Blocks.GRASS_BLOCK)) {
                    if (airAbove) this.level().setBlockAndUpdate(pos.above(), flowers[this.getRandom().nextInt(8)].defaultBlockState());
                    break;
                }
                if (state.is(net.minecraft.world.level.block.Blocks.DIRT) && airAbove) {
                    this.level().setBlockAndUpdate(pos, net.minecraft.world.level.block.Blocks.GRASS_BLOCK.defaultBlockState());
                    break;
                }
                if (state.is(net.minecraft.world.level.block.Blocks.STONE) && airAbove) {
                    this.level().setBlockAndUpdate(pos.above(), net.minecraft.world.level.block.Blocks.DIRT.defaultBlockState());
                    break;
                }
                if (state.is(net.minecraft.world.level.block.Blocks.SAND) && airAbove) {
                    if (this.getRandom().nextInt(2) == 0) this.level().setBlockAndUpdate(pos.above(), net.minecraft.world.level.block.Blocks.CACTUS.defaultBlockState());
                    else this.level().setBlockAndUpdate(pos, net.minecraft.world.level.block.Blocks.DIRT.defaultBlockState());
                    break;
                }
                if (state.is(net.minecraft.world.level.block.Blocks.LAVA) && airAbove) {
                    this.level().setBlockAndUpdate(pos, net.minecraft.world.level.block.Blocks.WATER.defaultBlockState());
                    break;
                }
                if (state.isAir() && j > 0) break;
            }
        }
    }

    private void legacyMoodStep() {
        if (this.getHealth() > this.getMaxHealth() - 2 && this.getRandom().nextInt(500) == 1) legacyMood = 0;
        if (legacyMood == 0) legacyAttackLevel += 10;
        if (legacyAttackLevel > 1000) {
            if (legacyMood == 1) {
                int n = legacyPlayerHits < 10 ? 45 : 15;
                for (int i = 0; i < n; ++i) {
                    net.minecraft.world.entity.Entity p = {package}.registry.ModEntities.ENTITY_PURPLEPOWER.get().create(this.level());
                    if (p != null) {
                        p.moveTo(this.getX() - 8.0D * Math.sin(Math.toRadians(this.getYRot())), this.getY() + 14.0D, this.getZ() + 8.0D * Math.cos(Math.toRadians(this.getYRot())), this.getRandom().nextFloat() * 360.0F, 0.0F);
                        p.setDeltaMovement(this.getDeltaMovement().multiply(3.0D, 0.0D, 3.0D));
                        this.level().addFreshEntity(p);
                    }
                }
            } else {
                legacyTerraform();
                for (int m = 0; m < 10; ++m) {
                    int i = this.getRandom().nextInt(15) - this.getRandom().nextInt(15), k = this.getRandom().nextInt(15) - this.getRandom().nextInt(15), j = this.getRandom().nextInt(20);
                    net.minecraft.core.BlockPos pos = this.blockPosition().offset(i, j, k);
                    if (!this.level().getBlockState(pos).isAir()) continue;
                    net.minecraft.world.entity.EntityType<?> type = net.minecraft.core.registries.BuiltInRegistries.ENTITY_TYPE.get(net.minecraft.resources.ResourceLocation.parse(this.getRandom().nextBoolean() ? "orespawn:butterfly" : "orespawn:bird"));
                    net.minecraft.world.entity.Entity bug = type.create(this.level());
                    if (bug != null) { bug.moveTo(pos.getX() + 0.5D, pos.getY(), pos.getZ() + 0.5D, this.getRandom().nextFloat() * 360.0F, 0.0F); this.level().addFreshEntity(bug); }
                }
            }
            legacyAttackLevel = 1;
        }
        if (legacyAttackLevel > 1) --legacyAttackLevel;
    }

    private void legacyRoyalStep() {
        if (!legacyFlySet) {
            legacyFlyX = this.getX(); legacyFlyY = this.getY(); legacyFlyZ = this.getZ();
            legacyHomeX = (int) this.getX(); legacyHomeZ = (int) this.getZ();
            legacyFlySet = true;
        }
        if (LEGACY_QUEEN) legacyMoodStep();
        if (++legacyRoyalTicker > 30000) legacyRoyalTicker = 0;
        if (legacyRoyalTicker % (LEGACY_QUEEN ? 60 : 80) == 0) legacyStreamFire = 10;
        if (legacyRoyalTicker % (LEGACY_QUEEN ? 70 : 90) == 0) legacyStreamBolt = LEGACY_QUEEN ? 6 : 5;
        if (legacyBackoff > 0) --legacyBackoff;
        int attrand = (legacyPlayerHits < 10 && this.getHealth() < this.getMaxHealth() / 2) ? 3 : 5;
        double homeDist = Math.hypot(this.getX() - legacyHomeX, this.getZ() - legacyHomeZ);
        double flyDist = this.distanceToSqr(legacyFlyX, legacyFlyY, legacyFlyZ);

        if (homeDist <= 120.0D && this.getRandom().nextInt(200) != 0 && flyDist >= 9.1D) {
            if (this.getRandom().nextInt(attrand) == 0) {
                net.minecraft.world.entity.LivingEntity e = (LEGACY_QUEEN && legacyMood == 0) ? null : legacyRevenge;
                if (e != null && (e.getClass().getSimpleName().contains("King") || e.getClass().getSimpleName().contains("Queen"))) { legacyRevenge = null; e = null; }
                if (e != null && (!e.isAlive() || this.getRandom().nextInt(LEGACY_QUEEN ? 450 : 250) == 1 || !this.hasLineOfSight(e))) { if (!e.isAlive()) legacyRevenge = null; e = null; }
                net.minecraft.world.entity.LivingEntity f = (LEGACY_QUEEN && legacyMood == 0) ? null : legacyFindTarget();
                if (!legacyHeadSeen && (!LEGACY_QUEEN || legacyMood == 1)) {
                    net.minecraft.world.entity.Mob head = (net.minecraft.world.entity.Mob) (LEGACY_QUEEN
                        ? {package}.registry.ModEntities.ENTITY_QUEENHEAD.get().create(this.level())
                        : {package}.registry.ModEntities.ENTITY_KINGHEAD.get().create(this.level()));
                    if (head != null) { head.moveTo(this.getX(), this.getY() + 20.0D, this.getZ(), this.getRandom().nextFloat() * 360.0F, 0.0F); this.level().addFreshEntity(head); legacyHeadSeen = true; }
                }
                if (e == null) e = f;
                if (e != null) {
                    this.setTarget(e);
                    this.setAggressive(true);
                    if (legacyBackoff == 0) {
                        legacyFlyX = e.getX(); legacyFlyY = Math.min(e.getY() + e.getBbHeight() / 2.0D + 1.0D, 230.0D); legacyFlyZ = e.getZ();
                        if (this.getRandom().nextInt(70) == 1) legacyBackoff = 80 + this.getRandom().nextInt(80);
                    } else {
                        int xdir = this.getRandom().nextInt(20) + 30, zdir = this.getRandom().nextInt(20) + 30;
                        if (this.getRandom().nextBoolean()) xdir = -xdir;
                        if (this.getRandom().nextBoolean()) zdir = -zdir;
                        legacyFlyX = e.getX() + xdir; legacyFlyY = Math.min(this.getY() + 2, 230.0D); legacyFlyZ = e.getZ() + zdir;
                    }
                    if (this.distanceToSqr(e) < 900.0D) {
                        double attack = this.getAttributeBaseValue(net.minecraft.world.entity.ai.attributes.Attributes.ATTACK_DAMAGE);
                        if (this.getRandom().nextInt(2) == 1) legacyJumpDamage(this.getX(), this.getY(), this.getZ(), 15.0D, (int) (attack / 4), false);
                        this.doHurtTarget(e);
                    }
                    double dx = this.getX() + 20.0D * Math.sin(Math.toRadians(this.yHeadRot));
                    double dz = this.getZ() - 20.0D * Math.cos(Math.toRadians(this.yHeadRot));
                    if (this.getRandom().nextInt(3) == 1) legacyJumpDamage(dx, this.getY() + 10.0D, dz, 15.0D, (int) (this.getAttributeBaseValue(net.minecraft.world.entity.ai.attributes.Attributes.ATTACK_DAMAGE) / 2), true);
                    double hx = e.getX() - this.getX(), hz = e.getZ() - this.getZ();
                    if (hx * hx + hz * hz > 900.0D && legacyFacing(e)) {
                        int which = this.getRandom().nextInt(LEGACY_QUEEN ? 2 : 3);
                        if (which == 1) legacyBoltCannon(e); else legacyFireCannon(e);
                    }
                } else {
                    this.setAggressive(false);
                    legacyStreamFire = 10; legacyStreamBolt = LEGACY_QUEEN ? 6 : 5;
                }
            }
        } else {
            legacyPickWander(120);
        }

        double vx = legacyFlyX + 0.5D - this.getX(), vy = legacyFlyY + 0.1D - this.getY(), vz = legacyFlyZ + 0.5D - this.getZ();
        double speed = LEGACY_QUEEN ? 0.65D : 0.7D;
        net.minecraft.world.phys.Vec3 m = this.getDeltaMovement();
        double mx = m.x + (Math.signum(vx) * speed - m.x) * 0.35D;
        double my = m.y + (Math.signum(vy) * 0.69999D - m.y) * 0.3D;
        double mz = m.z + (Math.signum(vz) * speed - m.z) * 0.35D;
        this.setDeltaMovement(mx, my, mz);
        float want = (float) (Math.atan2(mz, mx) * 180.0D / Math.PI) - 90.0F;
        this.setYRot(this.getYRot() + net.minecraft.util.Mth.wrapDegrees(want - this.getYRot()) / 8.0F);
        this.yBodyRot = this.getYRot();
        this.yHeadRot = this.getYRot();

        if (this.getRandom().nextInt(LEGACY_QUEEN ? 32 : 30) == 1 && this.getHealth() < this.getMaxHealth()) {
            this.heal(5.0F);
            if (LEGACY_QUEEN) { if (legacyPlayerHits < 10) this.heal(50.0F); }
            else if (legacyLargeSeen) this.heal(200.0F);
        }
        if (legacyPlayerHits < 10 && this.getHealth() < 2000.0F) this.heal(2000.0F - this.getHealth());
    }
"#;

const HURT_CAPPED: &str = r#"
    private int legacyHurtTimer = 0;
    private int legacyPlayerHits = 0;
    private boolean legacyLargeSeen = false;

    @Override
    public boolean hurt(net.minecraft.world.damagesource.DamageSource source, float amount) {
        if (amount >= 100000.0F) legacyPlayerHits = 10;
        if (amount >= 100000.0F || source.is(net.minecraft.tags.DamageTypeTags.BYPASSES_INVULNERABILITY)) return super.hurt(source, amount);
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
        legacyOnAttacked(attacker);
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
        // Anything that empties the health bar directly (weapons that set health instead of dealing damage) still kills.
        if (!this.level().isClientSide() && this.getHealth() <= 0.0F && !this.isRemoved() && !this.dead) this.die(this.damageSources().genericKill());
        if (!this.level().isClientSide() && this.isAlive()) legacyRoyalStep();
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
    private boolean legacyLargeSeen = false;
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
        // Anything that empties the health bar directly (weapons that set health instead of dealing damage) still kills.
        if (!this.level().isClientSide() && this.getHealth() <= 0.0F && !this.isRemoved() && !this.dead) this.die(this.damageSources().genericKill());
        if (!this.level().isClientSide() && this.isAlive()) legacyRoyalStep();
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
        if (amount >= 100000.0F) legacyPlayerHits = 10;
        if (amount >= 100000.0F || source.is(net.minecraft.tags.DamageTypeTags.BYPASSES_INVULNERABILITY)) return super.hurt(source, amount);
        if (legacyHurtTimer > 0) return false;
        float dm = Math.min(amount, 750.0F);
        if (source.is(net.minecraft.world.damagesource.DamageTypes.IN_WALL)) return false;
        legacyMood = 1;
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
        legacyOnAttacked(attacker);
        return result;
    }}
"#)
}

fn godzilla() -> String {
    format!(r#"
    private int legacyHurtTimer = 0;
    private int legacyLarge = 0;

    @Override
    public void tick() {{
        super.tick();
        if (legacyHurtTimer > 0) legacyHurtTimer--;
        if (!this.level().isClientSide() && this.isAlive()) legacyGodzillaStep();
    }}

    @Override
    public boolean doHurtTarget(net.minecraft.world.entity.Entity target) {{
        double attack = this.getAttributeBaseValue(net.minecraft.world.entity.ai.attributes.Attributes.ATTACK_DAMAGE);
        if ({{package}}.modspecific.BossCombat.isLargeOutsider(target)) {{
            net.minecraft.world.entity.LivingEntity living = (net.minecraft.world.entity.LivingEntity) target;
            living.setHealth(living.getHealth() / 2.0F);
            living.hurt(this.damageSources().mobAttack(this), (float) attack * 10.0F);
            legacyLarge = 1;
        }}
        {{package}}.modspecific.BossCombat.dragonHit(this, target, (float) attack / 2.0F);
        if (!super.doHurtTarget(target)) return false;
        if (target instanceof net.minecraft.world.entity.LivingEntity) {{package}}.modspecific.BossCombat.knock(this, target, 3.2D, 0.3D);
        return true;
    }}

    @Override
    public boolean hurt(net.minecraft.world.damagesource.DamageSource source, float amount) {{
        if (amount >= 100000.0F || source.is(net.minecraft.tags.DamageTypeTags.BYPASSES_INVULNERABILITY)) return super.hurt(source, amount);
        if (legacyHurtTimer > 0) return false;
        float dm = Math.min(amount, 750.0F);
        net.minecraft.world.entity.Entity attacker = source.getEntity();
        if ({{package}}.modspecific.BossCombat.isLargeOutsider(attacker)) {{
            dm /= 10.0F;
            legacyHurtTimer = 50;
            legacyLarge = 1;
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
    private double legacyFlyX, legacyFlyY, legacyFlyZ;
    private boolean legacyFlySet = false;
    private net.minecraft.world.entity.LivingEntity legacyCaught = null;
    private int legacyRelease = 0;
    private int legacyNewTarget = 0;
    private int legacyLongEnough = 3600;
    private int legacyReinforce = 0;
    private boolean legacyHitByPlayer = false;
    private int legacyStraightDown = 1;
    private int legacyWeatherSet = 10;

    @Override
    public void tick() {
        super.tick();
        if (legacyHurtTimer > 0) legacyHurtTimer--;
        if (!this.level().isClientSide() && this.isAlive()) legacyKrakenStep();
    }

    @Override
    public boolean hurt(net.minecraft.world.damagesource.DamageSource source, float amount) {
        if (amount >= 100000.0F || source.is(net.minecraft.tags.DamageTypeTags.BYPASSES_INVULNERABILITY)) return super.hurt(source, amount);
        net.minecraft.world.entity.Entity attacker = source.getEntity();
        if (legacyFlySet && attacker instanceof net.minecraft.world.entity.player.Player && this.getHealth() > this.getMaxHealth() / 4) {
            legacyHitByPlayer = true;
            legacyFlyX = attacker.getX(); legacyFlyY = attacker.getY() + 15.0D; legacyFlyZ = attacker.getZ();
        }
        if (legacyHurtTimer > 0) return false;
        legacyHurtTimer = 30;
        boolean result = super.hurt(source, amount);
        if (this.getRandom().nextInt(2) == 1) legacyRelease = 1;
        return result;
    }

    private boolean legacyKrakenTarget(net.minecraft.world.entity.LivingEntity e) {
        if (e == this || !e.isAlive() || !this.hasLineOfSight(e)) return false;
        if (e instanceof net.minecraft.world.entity.player.Player p) return !p.isCreative() && !p.isSpectator() && !p.getAbilities().flying;
        if (!e.onGround() && !e.isInWater()) return false;
        String n = e.getClass().getSimpleName().replace("Converted", "");
        if (e instanceof net.minecraft.world.entity.animal.Squid || e instanceof net.minecraft.world.entity.animal.Chicken) return false;
        return switch (n) {
            case "AttackSquid", "Kraken", "Spyro", "Chipmunk", "StinkBug", "Mothra" -> false;
            case "Dragon", "Cephadrome", "Leon", "ThePrinceTeen", "ThePrinceAdult" -> !e.isVehicle();
            default -> true;
        };
    }

    private void legacyKrakenGrab(net.minecraft.world.entity.LivingEntity e) {
        if (legacyCaught != null) return;
        double dy = this.getY() - e.getY() - 15.0D;
        double dist = (this.getX() - e.getX()) * (this.getX() - e.getX()) + (this.getZ() - e.getZ()) * (this.getZ() - e.getZ()) + dy * dy;
        if (dist < 30.0D) { legacyCaught = e; legacyRelease = 0; this.setAggressive(true); }
    }

    private void legacyKrakenStep() {
        if (!legacyFlySet) { legacyFlyX = this.getX(); legacyFlyY = this.getY() - 10.0D; legacyFlyZ = this.getZ(); legacyFlySet = true; }
        else if (this.getY() < legacyFlyY) this.setDeltaMovement(this.getDeltaMovement().multiply(1.0D, 0.72D, 1.0D));
        else this.setDeltaMovement(this.getDeltaMovement().multiply(1.0D, 0.5D, 1.0D));
        if (legacyLongEnough > 0) --legacyLongEnough;
        if (legacyWeatherSet > 0) {
            --legacyWeatherSet;
            if (legacyWeatherSet == 0 && this.level() instanceof net.minecraft.server.level.ServerLevel serverLevel) {
                if (!serverLevel.isRaining()) serverLevel.setWeatherParameters(0, 300, true, true);
                else serverLevel.setWeatherParameters(0, 300, true, serverLevel.isThundering());
                legacyWeatherSet = 100;
            }
        }
        if (this.getRandom().nextInt(400) == 1) {
            net.minecraft.world.entity.LightningBolt bolt = net.minecraft.world.entity.EntityType.LIGHTNING_BOLT.create(this.level());
            if (bolt != null) { bolt.moveTo(this.getX(), this.getY() - 16.0D, this.getZ()); this.level().addFreshEntity(bolt); }
        }

        boolean arrived = this.distanceToSqr(legacyFlyX, legacyFlyY, legacyFlyZ) < 9.1D;
        if (legacyNewTarget == 0 && this.getRandom().nextInt(250) != 1 && !arrived) {
            if (legacyCaught == null && this.getRandom().nextInt(8) == 1) {
                net.minecraft.world.entity.player.Player p = this.level().getNearestPlayer(this, 25.0D);
                if (p != null && !p.isCreative() && !p.isSpectator() && Math.abs(p.getY() - this.getY()) < 40.0D && this.hasLineOfSight(p)) {
                    legacyFlyX = p.getX(); legacyFlyY = p.getY() + 15.0D; legacyFlyZ = p.getZ();
                    legacyKrakenGrab(p);
                } else if (this.getRandom().nextInt(2) == 0) {
                    java.util.List<net.minecraft.world.entity.LivingEntity> all = this.level().getEntitiesOfClass(net.minecraft.world.entity.LivingEntity.class, this.getBoundingBox().inflate(20.0D, 40.0D, 20.0D));
                    all.sort(java.util.Comparator.comparingDouble(x -> x.distanceToSqr(this)));
                    for (net.minecraft.world.entity.LivingEntity e : all) {
                        if (!legacyKrakenTarget(e)) continue;
                        legacyFlyX = e.getX(); legacyFlyY = e.getY() + 15.0D; legacyFlyZ = e.getZ();
                        legacyKrakenGrab(e);
                        break;
                    }
                }
            }
        } else {
            legacyNewTarget = 0;
            int ground = 0;
            for (; ground < 31; ++ground) {
                if (!this.level().getBlockState(this.blockPosition().below(ground)).isAir()) { legacyStraightDown = 0; break; }
            }
            ground = 20 - ground;
            for (int tries = 50; tries > 0; --tries) {
                int zdir = this.getRandom().nextInt(6) + 12, xdir = this.getRandom().nextInt(6) + 12;
                if (this.getRandom().nextBoolean()) zdir = -zdir;
                if (this.getRandom().nextBoolean()) xdir = -xdir;
                if (legacyStraightDown != 0) { xdir = 0; zdir = 0; }
                legacyFlyX = (int) this.getX() + xdir; legacyFlyY = (int) this.getY() + ground + this.getRandom().nextInt(9) - 6; legacyFlyZ = (int) this.getZ() + zdir;
                if (this.level().getBlockState(net.minecraft.core.BlockPos.containing(legacyFlyX, legacyFlyY, legacyFlyZ)).isAir()) break;
            }
            if (legacyLongEnough <= 0 || (this.getY() < 200.0D && this.getHealth() < this.getMaxHealth() / 4)) {
                legacyFlyY += 30.0D;
                if (legacyHitByPlayer && legacyReinforce == 0 && this.getHealth() < this.getMaxHealth() / 8 && this.getY() > 130.0D) {
                    legacyReinforce = 1;
                    for (int i = 0; i < 10; ++i) {
                        net.minecraft.world.entity.Entity k = {package}.registry.ModEntities.ENTITY_THE_KRAKEN.get().create(this.level());
                        if (k != null) {
                            k.moveTo(this.getX() + this.getRandom().nextInt(10) - this.getRandom().nextInt(10), this.getY() + this.getRandom().nextInt(5), this.getZ() + this.getRandom().nextInt(10) - this.getRandom().nextInt(10), this.getRandom().nextFloat() * 360.0F, 0.0F);
                            this.level().addFreshEntity(k);
                        }
                    }
                }
            }
        }

        if (legacyCaught != null) {
            if (legacyCaught.isAlive()) {
                legacyFlyX = this.getX(); legacyFlyY = 200.0D; legacyFlyZ = this.getZ();
                if (this.getY() > 190.0D) legacyRelease = 1;
                double lift = this.getDeltaMovement().y;
                if (this.getY() - legacyCaught.getY() > 16.0D) lift += 0.25D;
                legacyCaught.setDeltaMovement(this.getDeltaMovement().x, lift, this.getDeltaMovement().z);
                legacyCaught.teleportTo(this.getX(), this.getY() - 15.0D, this.getZ());
                legacyCaught.fallDistance = 0.0F;
                legacyCaught.hurtMarked = true;
                if (this.getRandom().nextInt(50) == 1) this.doHurtTarget(legacyCaught);
                if (legacyRelease != 0 || this.getRandom().nextInt(250) == 1) {
                    legacyCaught = null; legacyNewTarget = 1; legacyRelease = 0; this.setAggressive(false);
                }
            } else {
                legacyCaught = null; legacyNewTarget = 1; legacyRelease = 0; this.setAggressive(false);
            }
        }

        double vx = legacyFlyX + 0.3D - this.getX(), vy = legacyFlyY + 0.1D - this.getY(), vz = legacyFlyZ + 0.3D - this.getZ();
        net.minecraft.world.phys.Vec3 m = this.getDeltaMovement();
        double mx = m.x + (Math.signum(vx) * 0.45D - m.x) * 0.15D;
        double my = m.y + (Math.signum(vy) * 0.70999D - m.y) * 0.202D;
        double mz = m.z + (Math.signum(vz) * 0.45D - m.z) * 0.15D;
        float want = (float) (Math.atan2(mz, mx) * 180.0D / Math.PI) - 90.0F;
        float turn = net.minecraft.util.Mth.wrapDegrees(want - this.getYRot());
        if (Math.abs(mx) + Math.abs(mz) < 0.15D) turn = 0.0F;
        this.setYRot(this.getYRot() + turn / 5.0F);
        this.yBodyRot = this.getYRot();
        this.yHeadRot = this.getYRot();

        double obstruction = 0.0D;
        for (int k = -20; k < 18; k += 2) {
            for (int i = 1; i < 10; i += 2) {
                double dx = i * Math.cos(Math.toRadians(this.getYRot() + 90.0F)), dz = i * Math.sin(Math.toRadians(this.getYRot() + 90.0F));
                if (!this.level().getBlockState(net.minecraft.core.BlockPos.containing(this.getX() + dx, this.getY() + k, this.getZ() + dz)).isAir()) obstruction += 0.1D;
            }
        }
        this.setDeltaMovement(mx, my + obstruction * 0.08D, mz);
        this.setPos(this.getX(), this.getY() + obstruction * 0.08D, this.getZ());
        if (this.getY() > 256.0D && !this.isPersistenceRequired()) this.discard();
    }
"#.to_owned()
}

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let entity_dir = java_root.join("entity");
    let mut written = 0;
    for (class, code) in [("TheKing", king() + &ROYAL_AI.replace("{QUEEN}", "false")), ("TheQueen", queen() + &ROYAL_AI.replace("{QUEEN}", "true")), ("Godzilla", godzilla() + GODZILLA_AI), ("Kraken", kraken())] {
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

#[cfg(test)]
mod tests {
    use super::HELPER;

    #[test]
    fn dragon_combat_uses_accessible_part_apis() {
        assert!(HELPER.contains("dragon.getSubEntities()"));
        assert!(HELPER.contains("dragon.hurt(part, explosion, damage);"));
        assert!(!HELPER.contains("dragon.body"));
        assert!(!HELPER.contains("dragon.head"));
    }
}
