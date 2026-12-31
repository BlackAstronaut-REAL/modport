//! Spectros / Spectros Prime summons. The original `EntitySpectre` is a tameable flyer with a synced
//! "prime" flag (own texture), an owner it follows and defends, and persists as a player-owned minion.
//! The generic port only has a hostile flying mob; this patches the converted entity and its renderer.

use anyhow::Result;
use std::{fs, path::Path};

pub fn write(output_root: &Path, package: &str, _mod_id: &str) -> Result<usize> {
    let base = output_root.join("src/main/java").join(package.replace('.', "/"));
    let entity_path = base.join("entity/ConvertedEntitySpectre.java");
    let Ok(source) = fs::read_to_string(&entity_path) else { return Ok(0) };
    if source.contains("FollowOwnerFlyGoal") { return Ok(0) }
    let Some(end) = source.rfind('}') else { return Ok(0) };

    let members = r#"
    private static final net.minecraft.network.syncher.EntityDataAccessor<Boolean> PRIME =
        net.minecraft.network.syncher.SynchedEntityData.defineId(ConvertedEntitySpectre.class, net.minecraft.network.syncher.EntityDataSerializers.BOOLEAN);

    @Override
    protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(PRIME, false);
    }

    public boolean isPrime() {
        return this.entityData.get(PRIME);
    }

    public void setPrime(boolean prime) {
        this.entityData.set(PRIME, prime);
    }

    @Override
    public void addAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {
        super.addAdditionalSaveData(tag);
        tag.putBoolean("SpectreQual", this.isPrime());
    }

    @Override
    public void readAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {
        super.readAdditionalSaveData(tag);
        this.setPrime(tag.getBoolean("SpectreQual"));
    }

    /** UUID of the summoning player, stored by the Spectros armor set. */
    public java.util.UUID ownerId() {
        var data = this.getPersistentData();
        return data.hasUUID("modport_spectre_owner") ? data.getUUID("modport_spectre_owner") : null;
    }

    @Override
    public boolean isAlliedTo(net.minecraft.world.entity.Entity other) {
        java.util.UUID owner = this.ownerId();
        if (owner != null) {
            if (owner.equals(other.getUUID())) return true;
            if (other instanceof ConvertedEntitySpectre sibling && owner.equals(sibling.ownerId())) return true;
        }
        return super.isAlliedTo(other);
    }

    @Override
    public void aiStep() {
        super.aiStep();
        this.fallDistance = 0.0F;
        if (!this.level().isClientSide()) {
            boolean prime = this.getPersistentData().getBoolean("modport_spectre_prime");
            if (prime != this.isPrime()) this.setPrime(prime);
            if (this.level().getDifficulty() == net.minecraft.world.Difficulty.PEACEFUL) this.discard();
        }
    }

    /** Owned spectres drift back to their summoner when idle and teleport after them when far away. */
    private static final class FollowOwnerFlyGoal extends net.minecraft.world.entity.ai.goal.Goal {
        private final ConvertedEntitySpectre spectre;
        private net.minecraft.world.entity.player.Player owner;

        private FollowOwnerFlyGoal(ConvertedEntitySpectre spectre) {
            this.spectre = spectre;
            this.setFlags(java.util.EnumSet.of(Flag.MOVE));
        }

        @Override
        public boolean canUse() {
            java.util.UUID id = this.spectre.ownerId();
            if (id == null || this.spectre.getTarget() != null) return false;
            this.owner = this.spectre.level().getPlayerByUUID(id);
            return this.owner != null && this.spectre.distanceToSqr(this.owner) > 36.0D;
        }

        @Override
        public boolean canContinueToUse() {
            return this.owner != null && this.owner.isAlive() && this.spectre.getTarget() == null
                && this.spectre.distanceToSqr(this.owner) > 9.0D;
        }

        @Override
        public void tick() {
            if (this.spectre.distanceToSqr(this.owner) > 900.0D) {
                this.spectre.moveTo(this.owner.getX(), this.owner.getY() + 1.0D, this.owner.getZ(), this.owner.getYRot(), 0.0F);
                this.spectre.getNavigation().stop();
                return;
            }
            this.spectre.getMoveControl().setWantedPosition(this.owner.getX(), this.owner.getY() + 1.5D, this.owner.getZ(), 1.0D);
            this.spectre.getLookControl().setLookAt(this.owner, 10.0F, 10.0F);
        }
    }
"#;
    let marker = "super.registerGoals();";
    let source = if source.contains(marker) {
        source.replacen(marker, &format!("{marker}\n        this.goalSelector.addGoal(3, new FollowOwnerFlyGoal(this));"), 1)
    } else { return Ok(0) };
    let end = source.rfind('}').unwrap_or(end);
    let mut patched = source.clone();
    patched.insert_str(end, members);
    fs::write(&entity_path, patched)?;

    // Prime spectres use their own texture.
    let renderers = base.join("client/ModEntityRenderers.java");
    if let Ok(text) = fs::read_to_string(&renderers) {
        let old = "return ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"textures/entity/spectre.png\");";
        if text.contains(old) {
            let new = "return ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", entity.isPrime() ? \"textures/entity/spectre_prime.png\" : \"textures/entity/spectre.png\");";
            fs::write(&renderers, text.replacen(old, new, 1))?;
        }
    }
    Ok(1)
}
