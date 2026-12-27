//! OreSpawn worms (small / medium / large): burrow-and-emerge behaviour, armour/weapon stealing, and the large
//! worm's brood, hand-ported from the decompiled `WormSmall` / `WormMedium` / `WormLarge`.

use anyhow::Result;
use std::fs;
use std::path::Path;

const HELPER: &str = r#"package {package}.modspecific;

import net.minecraft.core.BlockPos;
import net.minecraft.tags.BlockTags;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.item.ItemEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.block.state.BlockState;

/** Shared worm logic; `size` is 0 small, 1 medium, 2 large. */
public final class WormBehavior {
    public int upcount;
    public int downcount;
    public boolean spawnedBrood;
    private final int size;

    public WormBehavior(int size) {
        this.size = size;
        this.upcount = size == 0 ? 50 : 0;
    }

    private static boolean isAir(Mob m, double x, double y, double z) {
        BlockState s = m.level().getBlockState(BlockPos.containing(x, y, z));
        return s.isAir() || s.canBeReplaced() && s.getFluidState().isEmpty();
    }

    private static boolean isSoil(Mob m, double x, double y, double z) {
        BlockState s = m.level().getBlockState(BlockPos.containing(x, y, z));
        return s.is(BlockTags.DIRT) || s.is(BlockTags.BASE_STONE_OVERWORLD);
    }

    private static void face(Mob m, Player p) {
        float yaw = (float) (Math.atan2(p.getZ() - m.getZ(), p.getX() - m.getX()) * 180.0D / Math.PI) - 90.0F;
        m.setYRot(yaw);
        m.yHeadRot = yaw;
        m.yBodyRot = yaw;
    }

    private void lift(Mob m, double vy, double dy) {
        var v = m.getDeltaMovement();
        m.setDeltaMovement(v.x, v.y + vy, v.z);
        m.setPos(m.getX(), m.getY() + dy, m.getZ());
    }

    private boolean buriedCheck(Mob m, double probeY) {
        if (isAir(m, m.getX(), probeY, m.getZ())) return false;
        if (!isSoil(m, m.getX(), probeY, m.getZ())) m.discard();
        return true;
    }

    private Class<? extends Mob> smaller;
    public void smallerClass(Class<? extends Mob> c) { this.smaller = c; }

    /** Runs every tick on the server (aiStep). */
    public void tick(Mob m, boolean playNicely) {
        if (m.level().isClientSide || m.isRemoved()) return;
        var box = m.getBoundingBox().inflate(8.0D);
        Player target = null;
        boolean smallerNear = false;
        if (smaller != null) smallerNear = !m.level().getEntitiesOfClass(smaller, box, e -> e != m).isEmpty();
        if (!smallerNear) target = m.level().getNearestPlayer(m, 8.0D);
        if (target != null && (target.getBoundingBox().minY > m.getY() + 8.0D || target.getBoundingBox().maxY < m.getY() - 8.0D)) target = null;
        boolean hidden = (smallerNear || target == null) && !playNicely;
        var rnd = m.getRandom();
        if (size == 2) {
            if (hidden) {
                m.noPhysics = true;
                if (buriedCheck(m, m.getY() + 3.5D)) lift(m, 0.1D, 0.05D);
            } else {
                if (target != null) face(m, target);
                if (!isAir(m, m.getX(), m.getY(), m.getZ())) { lift(m, 0.25D, 0.1D); m.noPhysics = true; }
                else m.noPhysics = false;
            }
            if (m.noPhysics) {
                var v = m.getDeltaMovement();
                m.setDeltaMovement(0.0D, v.y - 0.01D, 0.0D);
            }
            m.setDeltaMovement(m.getDeltaMovement().multiply(0.85D, 0.85D, 0.85D));
        } else {
            m.noPhysics = true;
            double probe = size == 0 ? 2.0D : 3.0D;
            if (hidden) {
                this.upcount = rnd.nextInt(50);
                this.downcount = 0;
                if (buriedCheck(m, m.getY() + probe)) lift(m, 0.1D, 0.05D);
            } else if (this.upcount > 0) {
                if (--this.upcount == 0) this.downcount = 100 + rnd.nextInt(150);
                if (target != null) face(m, target);
                if (buriedCheck(m, m.getY() + 0.25D)) lift(m, size == 0 ? 0.15D : 0.2D, 0.1D);
            } else {
                if (this.downcount > 0) --this.downcount;
                else this.upcount = 25 + rnd.nextInt(size == 0 ? 50 : 75);
                if (buriedCheck(m, m.getY() + probe)) lift(m, size == 0 ? 0.2D : 0.1D, 0.05D);
            }
            var v = m.getDeltaMovement();
            m.setDeltaMovement(0.0D, (v.y - 0.01D) * (size == 0 ? 0.75D : 0.65D), 0.0D);
        }
        if (m.isRemoved() || playNicely) return;
        attack(m, smallerNear);
    }

    private void attack(Mob m, boolean smallerNear) {
        if (smallerNear) return;
        double reach = size == 0 ? 1.5D : size == 1 ? 2.25D : 8.0D;
        double reachY = size == 2 ? 6.0D : 4.0D;
        Player p = null;
        var abox = m.getBoundingBox().inflate(reach, reachY, reach);
        for (Player c : m.level().players()) {
            if (c.isCreative() || c.isSpectator() || !c.isAlive() || !c.getBoundingBox().intersects(abox)) continue;
            p = c;
            break;
        }
        if (p == null) return;
        face(m, p);
        if (size == 2) {
            if (!m.noPhysics) m.getNavigation().moveTo(p.getX(), p.getY(), p.getZ(), 1.0D);
            if (m.getRandom().nextInt(10) != 1 || m.distanceTo(p) >= 3.0F) return;
        } else if (this.upcount <= 0 || m.getRandom().nextInt(15) != 1) return;
        m.doHurtTarget(p);
        var rnd = m.getRandom();
        if (size == 2) {
            if (rnd.nextInt(4) == 1 && !steal(m, p, EquipmentSlot.HEAD, 10)) steal(m, p, EquipmentSlot.CHEST, 10);
            if (rnd.nextInt(4) == 1) steal(m, p, EquipmentSlot.MAINHAND, 10);
        } else if (rnd.nextInt(size == 0 ? 6 : 4) == 1) {
            int div = size == 0 ? 20 : 15;
            if (!steal(m, p, EquipmentSlot.FEET, div)) steal(m, p, EquipmentSlot.LEGS, div);
        }
    }

    private boolean steal(Mob m, Player p, EquipmentSlot slot, int div) {
        ItemStack stack = p.getItemBySlot(slot);
        if (stack.isEmpty()) return false;
        p.setItemSlot(slot, ItemStack.EMPTY);
        int left = stack.isDamageableItem() ? stack.getMaxDamage() - stack.getDamageValue() : 1;
        int dmg = left > div ? left / div : 1;
        if (stack.isDamageableItem()) {
            if (stack.getDamageValue() + dmg >= stack.getMaxDamage()) return true;
            stack.setDamageValue(stack.getDamageValue() + dmg);
        }
        var rnd = m.getRandom();
        m.level().addFreshEntity(new ItemEntity(m.level(), m.getX() + rnd.nextInt(5) - rnd.nextInt(5), m.getY() + 3.0D, m.getZ() + rnd.nextInt(5) - rnd.nextInt(5), stack));
        return true;
    }

    /** The large worm brings twenty small and twenty medium worms the first time it is active. */
    public void spawnBrood(Mob m, net.minecraft.world.entity.EntityType<?> small, net.minecraft.world.entity.EntityType<?> medium) {
        if (m.level().isClientSide || this.spawnedBrood) return;
        this.spawnedBrood = true;
        var rnd = m.getRandom();
        for (int i = 0; i < 20; i++) {
            for (int k = 0; k < 2; k++) {
                int r = k == 0 ? 6 : 5;
                var e = (k == 0 ? small : medium).create(m.level());
                if (e == null) continue;
                e.moveTo(m.getX() + rnd.nextInt(r) - rnd.nextInt(r), m.getY(), m.getZ() + rnd.nextInt(r) - rnd.nextInt(r), rnd.nextFloat() * 360.0F, 0.0F);
                m.level().addFreshEntity(e);
            }
        }
    }
}
"#;

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let entity_dir = java_root.join("entity");
    let mut written = 0;
    for (class, size, smaller) in [("WormSmall", 0, None), ("WormMedium", 1, Some("ConvertedWormSmall")), ("WormLarge", 2, Some("ConvertedWormMedium"))] {
        let path = entity_dir.join(format!("Converted{class}.java"));
        let Ok(mut java) = fs::read_to_string(&path) else { continue };
        if java.contains("WormBehavior") { continue; }
        // The legacy worms attack from their own update loop; drop the generic melee goal so they don't hit twice.
        java = java.lines().filter(|line| !line.contains("MeleeAttackGoal")).collect::<Vec<_>>().join("\n") + "\n";
        let Some(close) = java.rfind('}') else { continue };
        let init = smaller.map(|s| format!("        this.worm.smallerClass({s}.class);\n")).unwrap_or_default();
        let brood = if size == 2 {
            format!("        this.worm.spawnBrood(this, {package}.registry.ModEntities.ENTITY_SMALL_WORM.get(), {package}.registry.ModEntities.ENTITY_MEDIUM_WORM.get());\n")
        } else { String::new() };
        let save = if size == 2 {
            "\n    @Override\n    public void addAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {\n        super.addAdditionalSaveData(tag);\n        tag.putBoolean(\"wormsSpawned\", this.worm.spawnedBrood);\n    }\n\n    @Override\n    public void readAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {\n        super.readAdditionalSaveData(tag);\n        this.worm.spawnedBrood = tag.getBoolean(\"wormsSpawned\");\n    }\n"
        } else { "" };
        let code = format!(
            "\n    private final {package}.modspecific.WormBehavior worm = new {package}.modspecific.WormBehavior({size});\n    {{\n{init}    }}\n\n    @Override\n    public void aiStep() {{\n        super.aiStep();\n        this.worm.tick(this, false);\n{brood}    }}\n\n    @Override\n    public boolean isNoGravity() {{ return this.noPhysics; }}\n\n    @Override\n    public boolean hurt(net.minecraft.world.damagesource.DamageSource source, float amount) {{\n        if (source.is(net.minecraft.world.damagesource.DamageTypes.IN_WALL)) return false;\n        return super.hurt(source, amount);\n    }}\n{save}"
        );
        if let Some(start) = java.find("    @Override\n    public boolean isNoGravity() {\n        return true;\n    }\n") {
            java.replace_range(start..start + "    @Override\n    public boolean isNoGravity() {\n        return true;\n    }\n".len(), "");
        }
        let Some(close) = java.rfind('}') else { continue };
        java.insert_str(close, &code);
        fs::write(&path, java)?;
        written += 1;
    }
    if written > 0 {
        let dir = java_root.join("modspecific");
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("WormBehavior.java"), HELPER.replace("{package}", package))?;
    }
    Ok(written)
}
