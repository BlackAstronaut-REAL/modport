//! OreSpawn's KingHead and GodzillaHead entities are a second hitbox that the original glued to the head of
//! The King / Mobzilla every tick (`KingHead.onUpdate`): same yaw and motion, a fixed offset in front of and above
//! the body, health mirrored, damage forwarded to the body. The generated mobs were free-roaming flyers instead.

use anyhow::Result;
use std::fs;
use std::path::Path;

const CODE: &str = r#"
    {
        this.noPhysics = true;
    }

    @Override
    protected void registerGoals() {
    }

    @Override
    public boolean isPushable() { return false; }

    @Override
    public void tick() {
        super.tick();
        this.noPhysics = true;
        if (this.level().isClientSide) return;
        var parents = this.level().getEntitiesOfClass({package}.entity.{parent}.class, this.getBoundingBox().inflate(48.0D, 32.0D, 48.0D));
        {package}.entity.{parent} body = null;
        double best = Double.MAX_VALUE;
        for (var p : parents) {
            double d = p.distanceToSqr(this);
            if (d < best) { best = d; body = p; }
        }
        if (body == null) {
            this.discard();
            return;
        }
        double yaw = Math.toRadians(body.yHeadRot);
        this.setPos(body.getX() - {dist} * Math.sin(yaw), body.getY() + {up}, body.getZ() + {dist} * Math.cos(yaw));
        this.setYRot(body.getYRot());
        this.yRotO = body.yRotO;
        this.setXRot(body.getXRot());
        this.yHeadRot = body.yHeadRot;
        this.yBodyRot = body.yBodyRot;
        this.setDeltaMovement(body.getDeltaMovement());
        this.setHealth(Math.min(body.getHealth(), this.getMaxHealth()));
    }

    @Override
    public boolean hurt(net.minecraft.world.damagesource.DamageSource source, float amount) {
        if (source.is(net.minecraft.world.damagesource.DamageTypes.IN_WALL)) return false;
        var attacker = source.getEntity();
        var direct = source.getDirectEntity();
        if (attacker instanceof {package}.entity.{parent} || attacker instanceof {package}.entity.{self}
            || direct instanceof {package}.entity.{parent} || direct instanceof {package}.entity.{self}) return false;
        var parents = this.level().getEntitiesOfClass({package}.entity.{parent}.class, this.getBoundingBox().inflate(48.0D, 32.0D, 48.0D));
        return parents.isEmpty() ? false : parents.get(0).hurt(source, amount);
    }
"#;

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let mut done = 0;
    for (head, parent, dist, up) in [("ConvertedKingHead", "ConvertedTheKing", "30.0D", "12.0D"), ("ConvertedGodzillaHead", "ConvertedGodzilla", "17.0D", "16.0D")] {
        let path = java_root.join(format!("entity/{head}.java"));
        let Ok(mut java) = fs::read_to_string(&path) else { continue };
        if java.contains("body.yHeadRot") { continue; }
        // Drop the generated wandering goals; the body drives this entity.
        if let Some(start) = java.find("    @Override\n    protected void registerGoals() {") {
            if let Some(end) = java[start..].find("\n    }\n") { java.replace_range(start..start + end + "\n    }\n".len(), ""); }
        }
        let Some(close) = java.rfind('}') else { continue };
        let code = CODE.replace("{package}", package).replace("{parent}", parent).replace("{self}", head)
            .replace("{dist}", dist).replace("{up}", up);
        java.insert_str(close, &code);
        fs::write(&path, java)?;
        done += 1;
    }
    Ok(done)
}
