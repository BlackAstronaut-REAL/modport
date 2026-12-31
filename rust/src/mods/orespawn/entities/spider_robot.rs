//! OreSpawn giant robot spider: leg-planting animation, mounting with an iron-ingot heal, and flying-hover driving,
//! ported by hand from the decompiled `SpiderRobot` (the generated mob is otherwise a bare hostile walker).

use anyhow::Result;
use std::fs;
use std::path::Path;

const LEGS: &str = include_str!("../templates/spider_robot_legs.java.txt");
const MODEL_BODY: &str = include_str!("../templates/spider_robot_model.java.txt");

const ENTITY_CODE: &str = r#"
    private {package}.modspecific.SpiderRobotLegs legacyLegs;

    public {package}.modspecific.SpiderRobotLegs legs() {
        if (this.legacyLegs == null) this.legacyLegs = new {package}.modspecific.SpiderRobotLegs(this);
        return this.legacyLegs;
    }

    public int getLegacyAttacking() { return this.isAggressive() ? 1 : 0; }

    @Override
    public boolean isNoGravity() { return true; }

    @Override
    public boolean causeFallDamage(float distance, float multiplier, net.minecraft.world.damagesource.DamageSource source) { return false; }

    @Override
    public boolean hurt(net.minecraft.world.damagesource.DamageSource source, float amount) {
        if (source.is(net.minecraft.tags.DamageTypeTags.IS_FIRE) || source.is(net.minecraft.world.damagesource.DamageTypes.IN_WALL)
            || source.is(net.minecraft.world.damagesource.DamageTypes.CACTUS) || source.is(net.minecraft.world.damagesource.DamageTypes.MAGIC)
            || source.is(net.minecraft.world.damagesource.DamageTypes.STARVE) || source.is(net.minecraft.world.damagesource.DamageTypes.FALL)) return false;
        return super.hurt(source, amount);
    }

    @Override
    public net.minecraft.world.InteractionResult mobInteract(net.minecraft.world.entity.player.Player player, net.minecraft.world.InteractionHand hand) {
        net.minecraft.world.item.ItemStack held = player.getItemInHand(hand);
        if (held.is(net.minecraft.world.item.Items.IRON_INGOT) && this.getHealth() < this.getMaxHealth() && this.distanceToSqr(player) < 25.0D) {
            if (!this.level().isClientSide) {
                this.heal(Math.min(100.0F, this.getMaxHealth() - this.getHealth()));
                if (!player.getAbilities().instabuild) held.shrink(1);
            }
            return net.minecraft.world.InteractionResult.sidedSuccess(this.level().isClientSide);
        }
        if (this.isVehicle()) return net.minecraft.world.InteractionResult.sidedSuccess(this.level().isClientSide);
        if (this.distanceToSqr(player) < 16.0D) {
            if (!this.level().isClientSide) player.startRiding(this);
            return net.minecraft.world.InteractionResult.sidedSuccess(this.level().isClientSide);
        }
        return super.mobInteract(player, hand);
    }

    @Override
    public net.minecraft.world.entity.LivingEntity getControllingPassenger() {
        return this.getFirstPassenger() instanceof net.minecraft.world.entity.player.Player p ? p : null;
    }

    @Override
    protected boolean canAddPassenger(net.minecraft.world.entity.Entity passenger) { return this.getPassengers().isEmpty(); }

    @Override
    public boolean shouldRiderSit() { return false; }

    @Override
    protected void positionRider(net.minecraft.world.entity.Entity passenger, net.minecraft.world.entity.Entity.MoveFunction callback) {
        if (!this.hasPassenger(passenger)) return;
        double yaw = Math.toRadians(this.getYRot());
        double seat = passenger instanceof net.minecraft.world.entity.monster.Spider ? 2.0D : 2.625D;
        double wobble = Math.cos(this.tickCount * 0.15D) * 0.04D;
        callback.accept(passenger, this.getX() + 3.0D * Math.sin(yaw), this.getY() + seat + wobble, this.getZ() - 3.0D * Math.cos(yaw));
    }

    private double groundBelow(double x, double z) {
        net.minecraft.core.BlockPos.MutableBlockPos pos = new net.minecraft.core.BlockPos.MutableBlockPos(Math.floor(x), Math.floor(this.getY()) + 2, Math.floor(z));
        for (int i = 0; i < 24; i++) {
            if (!this.level().getBlockState(pos).getCollisionShape(this.level(), pos).isEmpty()) return pos.getY() + 1.0D;
            pos.move(0, -1, 0);
        }
        return this.getY() - 24.0D;
    }

    @Override
    public void travel(net.minecraft.world.phys.Vec3 input) {
        net.minecraft.world.entity.LivingEntity rider = this.getControllingPassenger();
        boolean ridden = rider != null;
        double yawRad = Math.toRadians(this.getYRot());
        net.minecraft.world.phys.Vec3 vel = this.getDeltaMovement();
        double vx = vel.x, vz = vel.z;
        if (ridden) {
            float targetYaw = rider.getYRot();
            float diff = net.minecraft.util.Mth.wrapDegrees(targetYaw - this.getYRot());
            this.setYRot(this.getYRot() + net.minecraft.util.Mth.clamp(diff, -6.0F, 6.0F));
            this.yRotO = this.getYRot();
            this.yBodyRot = this.getYRot();
            this.yHeadRot = this.getYRot();
            yawRad = Math.toRadians(this.getYRot());
            double speed = Math.sqrt(vx * vx + vz * vz);
            double fx = -Math.sin(yawRad), fz = Math.cos(yawRad);
            double along = vx * fx + vz * fz;
            float zza = rider.zza;
            if (zza > 0.0F) along = Math.min(0.45D, along + 0.05D);
            else if (zza < 0.0F) along = Math.max(-0.25D, along - 0.05D);
            else along *= 0.8D;
            vx = fx * along;
            vz = fz * along;
        } else {
            vx *= 0.8D;
            vz *= 0.8D;
        }
        double hover = ridden ? 4.25D : 1.55D;
        double ahead = Math.max(this.groundBelow(this.getX(), this.getZ()),
            this.groundBelow(this.getX() - Math.sin(yawRad) * 3.0D, this.getZ() + Math.cos(yawRad) * 3.0D));
        double vy = net.minecraft.util.Mth.clamp((ahead + hover - this.getY()) * 0.2D, -0.3D, 0.3D);
        this.setDeltaMovement(vx, vy, vz);
        this.move(net.minecraft.world.entity.MoverType.SELF, this.getDeltaMovement());
        this.calculateEntityAnimation(false);
    }

    @Override
    public void aiStep() {
        super.aiStep();
        if (this.level().isClientSide) {
            this.legs().updateLegs();
            return;
        }
        net.minecraft.world.entity.LivingEntity rider = this.getControllingPassenger();
        if (rider == null) { this.setAggressive(false); return; }
        if (this.tickCount % 15 == 0 && this.level().getDifficulty() != net.minecraft.world.Difficulty.PEACEFUL) {
            net.minecraft.world.entity.LivingEntity best = null;
            double bestDist = Double.MAX_VALUE;
            for (net.minecraft.world.entity.LivingEntity e : this.level().getEntitiesOfClass(net.minecraft.world.entity.LivingEntity.class, this.getBoundingBox().inflate(12.0D, 8.0D, 12.0D))) {
                if (e == this || e == rider || !e.isAlive() || e instanceof ConvertedSpiderRobot || !(e instanceof net.minecraft.world.entity.monster.Enemy || e instanceof net.minecraft.world.entity.Mob m && m.getTarget() == rider)) continue;
                double d = this.distanceToSqr(e);
                if (d < bestDist) { bestDist = d; best = e; }
            }
            this.setAggressive(best != null);
            if (best != null) best.hurt(this.damageSources().mobAttack(this), 20.0F);
        }
    }
"#;

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let path = java_root.join("entity/ConvertedSpiderRobot.java");
    let Ok(mut java) = fs::read_to_string(&path) else { return Ok(0) };
    if java.contains("legacyLegs") { return Ok(0); }
    // Drop the generated melee/target goals: the robot only looks around until somebody climbs on.
    if let Some(start) = java.find("    @Override\n    protected void registerGoals() {") {
        if let Some(end) = java[start..].find("\n    }\n") {
            let replacement = "    @Override\n    protected void registerGoals() {\n        this.goalSelector.addGoal(0, new net.minecraft.world.entity.ai.goal.LookAtPlayerGoal(this, net.minecraft.world.entity.player.Player.class, 12.0F));\n        this.goalSelector.addGoal(1, new net.minecraft.world.entity.ai.goal.RandomLookAroundGoal(this));\n    }\n";
            java.replace_range(start..start + end + "\n    }\n".len(), replacement);
        }
    }
    let Some(close) = java.rfind('}') else { return Ok(0) };
    java.insert_str(close, &ENTITY_CODE.replace("{package}", package));
    fs::write(&path, java)?;

    let dir = java_root.join("modspecific");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("SpiderRobotLegs.java"), LEGS.replace("{package}", package))?;

    let model_path = java_root.join("client/model/ConvertedSpiderRobotModel.java");
    if let Ok(mut model) = fs::read_to_string(&model_path) {
        let call = "this.lm_func_78088_a_0(entity, limbSwing, limbSwingAmount, ageInTicks, netHeadYaw, headPitch, 0.0625F);";
        if model.contains(call) && !model.contains("lm_robotDraw") {
            model = model.replace(call, "this.lm_robotDraw(entity);");
            let method = format!(
                "\n\tprivate void lm_robotDraw(Entity entity) {{\n\t\tif (!(entity instanceof {package}.entity.ConvertedSpiderRobot robot)) return;\n\t\t{package}.modspecific.SpiderRobotLegs.Info r = robot.legs().renderdata;\n\t\tint attacking = robot.getLegacyAttacking();\n{body}\n\t}}\n",
                package = package, body = MODEL_BODY.replace("{package}", package));
            if let Some(close) = model.rfind('}') {
                model.insert_str(close, &method);
                fs::write(&model_path, model)?;
            }
        }
    }
    Ok(1)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pushability_is_emitted_by_the_shared_entity_generator() {
        // Discovery recovers SpiderRobot.isPushable() == false and entity_emit.rs emits it.
        // Keeping a second hand-written override here makes ConvertedSpiderRobot fail javac.
        assert!(!ENTITY_CODE.contains("isPushable"));
    }
}
