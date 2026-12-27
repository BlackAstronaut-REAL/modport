//! OreSpawn Robo-Gunner / Robo-Sniper / Robo-Warrior (Robot3/4/5) and Jeffery (GiantRobot) laser fire, ported from
//! their decompiled `updateAITasks`. The generated mobs only had generic melee goals and never shot.

use anyhow::Result;
use std::fs;
use std::path::Path;

const HELPER: &str = r#"package {package}.modspecific;

import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.MobCategory;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.util.Mth;

/** Laser-ball shooting AI shared by the OreSpawn robots. */
public final class RobotShooter {
    private int reload;
    private final double yoff, xzoff;
    private final float speed, inaccuracy;
    private final double range2;
    private final int reloadFar, reloadNear;
    private final double nearDist2;
    private final int rollOneIn;
    private final float volFar, pitchFar, volNear, pitchNear;
    private final double approachSpeed, approachMin2;
    private final double searchXZ, searchY;
    private final int baseReload;

    public RobotShooter(double yoff, double xzoff, float speed, float inaccuracy, double range2, int reloadFar, int reloadNear, double nearDist2,
                        int rollOneIn, float volFar, float pitchFar, float volNear, float pitchNear, double approachSpeed, double approachMin2,
                        double searchXZ, double searchY, int baseReload) {
        this.yoff = yoff; this.xzoff = xzoff; this.speed = speed; this.inaccuracy = inaccuracy; this.range2 = range2;
        this.reloadFar = reloadFar; this.reloadNear = reloadNear; this.nearDist2 = nearDist2; this.rollOneIn = rollOneIn;
        this.volFar = volFar; this.pitchFar = pitchFar; this.volNear = volNear; this.pitchNear = pitchNear;
        this.approachSpeed = approachSpeed; this.approachMin2 = approachMin2; this.searchXZ = searchXZ; this.searchY = searchY;
        this.baseReload = baseReload;
    }

    private boolean suitable(Mob self, LivingEntity e) {
        if (e == self || !e.isAlive() || !self.hasLineOfSight(e)) return false;
        if (e.getType().getCategory() == MobCategory.MONSTER) return false;
        String n = e.getClass().getSimpleName();
        if (n.startsWith("ConvertedRobot") || n.equals("ConvertedGiantRobot") || n.equals("ConvertedAntRobot") || n.equals("ConvertedSpiderRobot")) return false;
        if (e instanceof Player p) return !p.isCreative() && !p.isSpectator();
        return true;
    }

    /** Called every tick on the server. Returns true when the robot is aiming at something. */
    public boolean tick(Mob self, Class<? extends net.minecraft.world.entity.projectile.ThrowableItemProjectile> ballClass,
                        EntityType<? extends net.minecraft.world.entity.projectile.ThrowableItemProjectile> ballType) {
        if (self.level().isClientSide || self.isRemoved()) return false;
        if (this.reload > 0) { this.reload--; return false; }
        if (this.rollOneIn > 1 && self.getRandom().nextInt(this.rollOneIn) != 1) return false;
        var rnd = self.getRandom();
        if (rnd.nextInt(50) == 1) self.setTarget(null);
        LivingEntity e = self.getTarget();
        if (e != null && !e.isAlive()) { self.setTarget(null); e = null; }
        if (e == null) {
            double best = Double.MAX_VALUE;
            for (var c : self.level().getEntitiesOfClass(LivingEntity.class, self.getBoundingBox().inflate(this.searchXZ, this.searchY, this.searchXZ))) {
                if (!suitable(self, c)) continue;
                double d = self.distanceToSqr(c);
                if (d < best) { best = d; e = c; }
            }
        }
        this.reload = this.baseReload;
        self.setAggressive(false);
        if (e == null) return false;
        self.getLookControl().setLookAt(e, 10.0F, 10.0F);
        double d2 = self.distanceToSqr(e);
        if (d2 >= this.range2) return true;
        double rr = Math.atan2(e.getZ() - self.getZ(), e.getX() - self.getX());
        double head = Math.toRadians((self.yHeadRot + 90.0F) % 360.0F);
        double rdd = Math.abs(rr - head) % (Math.PI * 2.0D);
        if (rdd > Math.PI) rdd -= Math.PI * 2.0D;
        if (Math.abs(rdd) < 0.5D) {
            var ball = ballType.create(self.level());
            if (ball != null) {
                ball.setOwner(self);
                double yaw = Math.toRadians(self.yHeadRot);
                ball.moveTo(self.getX() - this.xzoff * Math.sin(yaw), self.getY() + this.yoff, self.getZ() + this.xzoff * Math.cos(yaw), self.yHeadRot, self.getXRot());
                double dx = e.getX() - ball.getX(), dy = e.getY(0.5D) - ball.getY(), dz = e.getZ() - ball.getZ();
                float arc = Mth.sqrt((float) (dx * dx + dz * dz)) * 0.2F;
                ball.shoot(dx, dy + arc, dz, this.speed, this.inaccuracy);
                boolean far = d2 > this.nearDist2;
                self.level().playSound(null, self.blockPosition(), SoundEvents.FIREWORK_ROCKET_LAUNCH, SoundSource.HOSTILE, far ? this.volFar : this.volNear, far ? this.pitchFar : this.pitchNear);
                self.level().addFreshEntity(ball);
                this.reload = far ? this.reloadFar : this.reloadNear;
                self.setAggressive(true);
            }
        }
        if (this.approachSpeed > 0.0D && d2 > this.approachMin2) self.getNavigation().moveTo(e, this.approachSpeed);
        return true;
    }
}
"#;

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let entity_dir = java_root.join("entity");
    let mut written = 0;
    // (class, constructor args: yoff, xzoff, speed, inacc, range2, reloadFar, reloadNear, nearDist2, rollOneIn,
    //  volFar, pitchFar, volNear, pitchNear, approachSpeed, approachMin2, searchXZ, searchY, baseReload)
    for (class, args) in [
        ("Robot3", "3.0D, 1.75D, 1.4F, 5.0F, 256.0D, 35, 35, 0.0D, 1, 3.0F, 1.0F, 3.0F, 1.0F, 0.5D, 0.0D, 16.0D, 3.0D, 35"),
        ("Robot4", "2.0D, 1.75D, 2.0F, 4.0F, 256.0D, 30, 10, 65.0D, 8, 3.5F, 0.5F, 2.5F, 1.0F, 0.75D, 0.0D, 20.0D, 8.0D, 0"),
        ("Robot5", "1.6D, 1.6D, 1.4F, 5.0F, 900.0D, 20, 20, 0.0D, 1, 3.0F, 1.0F, 3.0F, 1.0F, 0.5D, 36.0D, 20.0D, 3.0D, 20"),
        ("GiantRobot", "10.0D, 3.75D, 2.0F, 4.0F, 256.0D, 25, 10, 100.0D, 1, 3.5F, 0.5F, 2.5F, 1.0F, 0.5D, 0.0D, 24.0D, 10.0D, 25"),
    ] {
        let path = entity_dir.join(format!("Converted{class}.java"));
        let Ok(mut java) = fs::read_to_string(&path) else { continue };
        if java.contains("RobotShooter") { continue; }
        let Some(close) = java.rfind('}') else { continue };
        let code = format!(
            "\n    private final {package}.modspecific.RobotShooter shooter = new {package}.modspecific.RobotShooter({args});\n\n    @Override\n    public void aiStep() {{\n        super.aiStep();\n        this.shooter.tick(this, {package}.entity.ConvertedProjectileLaserBall.class, {package}.registry.ModEntities.PROJECTILE_LASERBALL.get());\n    }}\n"
        );
        java.insert_str(close, &code);
        fs::write(&path, java)?;
        written += 1;
    }
    if written > 0 {
        let dir = java_root.join("modspecific");
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("RobotShooter.java"), HELPER.replace("{package}", package))?;
    }
    Ok(written)
}
