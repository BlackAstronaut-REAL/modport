//! OreSpawn CaterKiller: hunts anything hostile, throws cobwebs at its target, eats leaves/logs to heal, and
//! pupates into a Brutalfly plus butterflies after being hurt for two minutes. Ported from the decompiled `CaterKiller`.

use anyhow::Result;
use std::fs;
use std::path::Path;

const CODE: &str = r#"
    private int legacyTicker;


    // --- multipart hitbox: head and rear segments follow the rendered body ---
    private final Seg[] legacySegs = new Seg[] { new Seg(this, 1.6F, 1.8F), new Seg(this, 2.6F, 2.4F), new Seg(this, 2.6F, 2.4F) };

    public static final class Seg extends net.neoforged.neoforge.entity.PartEntity<ConvertedCaterKiller> {
        private final net.minecraft.world.entity.EntityDimensions size;

        public Seg(ConvertedCaterKiller parent, float w, float h) {
            super(parent);
            this.size = net.minecraft.world.entity.EntityDimensions.scalable(w, h);
            this.refreshDimensions();
        }

        @Override protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder) { }
        @Override protected void readAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) { }
        @Override protected void addAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) { }
        @Override public boolean isPickable() { return true; }
        @Override public boolean hurt(net.minecraft.world.damagesource.DamageSource source, float amount) {
            return !this.isInvulnerableTo(source) && this.getParent().hurt(source, amount);
        }
        @Override public boolean is(net.minecraft.world.entity.Entity other) { return this == other || this.getParent() == other; }
        @Override public net.minecraft.world.entity.EntityDimensions getDimensions(net.minecraft.world.entity.Pose pose) { return this.size; }
        @Override public boolean shouldBeSaved() { return false; }
    }

    @Override
    public boolean isMultipartEntity() { return true; }

    @Override
    public net.neoforged.neoforge.entity.PartEntity<?>[] getParts() { return this.legacySegs; }

    @Override
    public void setId(int id) {
        super.setId(id);
        for (int i = 0; i < this.legacySegs.length; i++) this.legacySegs[i].setId(id + i + 1);
    }

    private void moveSegments() {
        double yaw = Math.toRadians(this.yBodyRot);
        double fx = -Math.sin(yaw), fz = Math.cos(yaw);
        double[] along = { 1.7D, -1.0D, -2.2D };
        for (int i = 0; i < this.legacySegs.length; i++) {
            Seg seg = this.legacySegs[i];
            seg.xo = seg.getX(); seg.yo = seg.getY(); seg.zo = seg.getZ();
            seg.setPos(this.getX() + fx * along[i], this.getY(), this.getZ() + fz * along[i]);
            seg.xOld = seg.xo; seg.yOld = seg.yo; seg.zOld = seg.zo;
        }
    }

    @Override
    public void aiStep() {
        super.aiStep();
        this.moveSegments();
        if (this.level().isClientSide || this.isRemoved()) return;
        var level = (net.minecraft.server.level.ServerLevel) this.level();
        var rnd = this.getRandom();
        if (this.getHealth() + 1.0F < this.getMaxHealth() && ++this.legacyTicker > 2400) {
            for (var type : new net.minecraft.world.entity.EntityType<?>[] { {package}.registry.ModEntities.ENTITY_BRUTALFLY.get() }) {
                var e = type.create(level);
                if (e != null) { e.moveTo(this.getX(), this.getY() + 4.0D, this.getZ(), rnd.nextFloat() * 360.0F, 0.0F); level.addFreshEntity(e); }
            }
            level.playSound(null, this.blockPosition(), net.minecraft.sounds.SoundEvents.GENERIC_EXPLODE.value(), net.minecraft.sounds.SoundSource.HOSTILE, 1.0F, rnd.nextFloat() * 0.2F + 0.9F);
            for (int i = 0; i < 10; i++) {
                var b = {package}.registry.ModEntities.ENTITY_BUTTERFLY.get().create(level);
                if (b != null) { b.moveTo(this.getX(), this.getY() + 1.0D + rnd.nextInt(4), this.getZ(), rnd.nextFloat() * 360.0F, 0.0F); level.addFreshEntity(b); }
            }
            this.discard();
            return;
        }
        // Shake off any cobweb it is standing in.
        if (level.getBlockState(this.blockPosition()).is(net.minecraft.world.level.block.Blocks.COBWEB)) {
            for (int i = -2; i <= 2; i++) for (int j = -1; j < 5; j++) for (int k = -2; k <= 2; k++) {
                var p = this.blockPosition().offset(i, j, k);
                if (level.getBlockState(p).is(net.minecraft.world.level.block.Blocks.COBWEB)) level.setBlockAndUpdate(p, net.minecraft.world.level.block.Blocks.AIR.defaultBlockState());
            }
        }
        if (rnd.nextInt(4) == 0) {
            var e = this.getTarget();
            if (e != null && !e.isAlive()) { this.setTarget(null); e = null; }
            if (rnd.nextInt(200) == 0) { this.setTarget(null); e = null; }
            if (e == null) e = findPrey(level);
            if (e != null) {
                this.legacyFoundMob = true;
                this.getLookControl().setLookAt(e, 10.0F, 10.0F);
                double reach = 5.0D + e.getBbWidth() / 2.0D;
                if (this.distanceToSqr(e) < reach * reach) {
                    this.setAggressive(true);
                    if (rnd.nextInt(3) == 0 || rnd.nextInt(4) == 1) this.doHurtTarget(e);
                } else {
                    this.setAggressive(false);
                    this.getNavigation().moveTo(e, 1.25D);
                    if (rnd.nextInt(4) == 0) {
                        int dx = (int) Math.floor(e.getX() + (rnd.nextFloat() - rnd.nextFloat()) * 2.0F);
                        int dz = (int) Math.floor(e.getZ() + (rnd.nextFloat() - rnd.nextFloat()) * 2.0F);
                        int ey = (int) Math.floor(e.getY());
                        for (int i = 2; i > -2; i--) {
                            var above = new net.minecraft.core.BlockPos(dx, ey + i + 1, dz);
                            if (level.getBlockState(above).isAir() && !level.getBlockState(above.below()).isAir()) {
                                level.setBlockAndUpdate(above, net.minecraft.world.level.block.Blocks.COBWEB.defaultBlockState());
                                break;
                            }
                        }
                    }
                }
            } else {
                this.setAggressive(false);
                this.legacyFoundMob = false;
            }
        }
        if (rnd.nextInt(8) == 0 && this.getHealth() < this.getMaxHealth() || rnd.nextInt(30) == 0) eatNearbyFoliage(level);
    }

    private boolean legacyFoundMob;

    private net.minecraft.world.entity.LivingEntity findPrey(net.minecraft.server.level.ServerLevel level) {
        net.minecraft.world.entity.LivingEntity best = null;
        double bestDist = Double.MAX_VALUE;
        for (var e : level.getEntitiesOfClass(net.minecraft.world.entity.LivingEntity.class, this.getBoundingBox().inflate(20.0D, 8.0D, 20.0D))) {
            if (e == this || !e.isAlive() || e instanceof ConvertedCaterKiller || !this.hasLineOfSight(e)) continue;
            boolean ok = e instanceof net.minecraft.world.entity.player.Player p ? !p.isCreative() && !p.isSpectator() : e instanceof net.minecraft.world.entity.monster.Enemy;
            if (!ok) continue;
            double d = this.distanceToSqr(e);
            if (d < bestDist) { bestDist = d; best = e; }
        }
        return best;
    }

    private static boolean isFood(net.minecraft.world.level.block.state.BlockState s) {
        if (s.is(net.minecraft.tags.BlockTags.LEAVES) || s.is(net.minecraft.tags.BlockTags.LOGS) || s.is(net.minecraft.world.level.block.Blocks.VINE)) return true;
        var key = net.minecraft.core.registries.BuiltInRegistries.BLOCK.getKey(s.getBlock());
        return key.getNamespace().equals("{modid}") && (key.getPath().contains("leaves") || key.getPath().endsWith("_dt"));
    }

    private void eatNearbyFoliage(net.minecraft.server.level.ServerLevel level) {
        var origin = this.blockPosition().above();
        net.minecraft.core.BlockPos best = null;
        int bestD = Integer.MAX_VALUE;
        for (int dx = -12; dx <= 12; dx++) for (int dz = -12; dz <= 12; dz++) for (int dy = -9; dy <= 9; dy++) {
            int d = dx * dx + dy * dy + dz * dz;
            if (d >= bestD) continue;
            var p = origin.offset(dx, dy, dz);
            if (isFood(level.getBlockState(p))) { best = p; bestD = d; }
        }
        if (best == null) return;
        if (!this.legacyFoundMob) this.getNavigation().moveTo(best.getX(), best.getY(), best.getZ(), 1.0D);
        if (bestD < 81) {
            if (level.getGameRules().getBoolean(net.minecraft.world.level.GameRules.RULE_MOBGRIEFING)) level.destroyBlock(best, false);
            this.heal(2.0F);
            if (this.getRandom().nextInt(20) == 1) level.playSound(null, this.blockPosition(), net.minecraft.sounds.SoundEvents.PLAYER_BURP, net.minecraft.sounds.SoundSource.HOSTILE, 1.0F, this.getRandom().nextFloat() * 0.2F + 0.9F);
        }
    }

    @Override
    public boolean doHurtTarget(net.minecraft.world.entity.Entity target) {
        if (!super.doHurtTarget(target)) return false;
        if (target instanceof net.minecraft.world.entity.LivingEntity) {
            double inair = 0.1D;
            if (!target.isAlive() || target instanceof net.minecraft.world.entity.player.Player) inair *= 2.0D;
            float angle = (float) Math.atan2(target.getZ() - this.getZ(), target.getX() - this.getX());
            target.push(Math.cos(angle) * 1.2D, inair, Math.sin(angle) * 1.2D);
            target.hurtMarked = true;
        }
        return true;
    }
"#;

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let path = output_root.join("src/main/java").join(package.replace('.', "/")).join("entity/ConvertedCaterKiller.java");
    let Ok(mut java) = fs::read_to_string(&path) else { return Ok(0) };
    if java.contains("legacyTicker") { return Ok(0); }
    java = java.lines().filter(|l| !l.contains("MeleeAttackGoal") && !l.contains("NearestAttackableTargetGoal")).collect::<Vec<_>>().join("\n") + "\n";
    let Some(close) = java.rfind('}') else { return Ok(0) };
    java.insert_str(close, &CODE.replace("{package}", package).replace("{modid}", mod_id));
    fs::write(&path, java)?;
    Ok(1)
}
