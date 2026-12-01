package com.modport.orespawn.entity;

import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.level.Level;

public final class ConvertedBandP extends PathfinderMob {
    public ConvertedBandP(EntityType<? extends PathfinderMob> entityType, Level level) {
        super(entityType, level);
    }

    @Override
    protected void registerGoals() {
        super.registerGoals();
        // // TODO: no 1.21 equivalent mapped for EntityAIMoveThroughVillage (priority 0, args ["?", "0.5", "0"])
        this.goalSelector.addGoal(1, new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)); // approximates custom AI MyEntityAIWanderALot
        this.goalSelector.addGoal(2, new net.minecraft.world.entity.ai.goal.LookAtPlayerGoal(this, net.minecraft.world.entity.player.Player.class, 10.0F));
        this.goalSelector.addGoal(3, new net.minecraft.world.entity.ai.goal.RandomLookAroundGoal(this));
        this.goalSelector.addGoal(4, new net.minecraft.world.entity.ai.goal.OpenDoorGoal(this, true));
        // // TODO: no 1.21 equivalent mapped for EntityAIMoveIndoors (priority 5, args ["?"])
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getAmbientSound() {
        return com.modport.orespawn.registry.LegacySounds.vanilla("ENTITY_VILLAGER_AMBIENT");
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getHurtSound(net.minecraft.world.damagesource.DamageSource source) {
        return com.modport.orespawn.registry.LegacySounds.vanilla("ENTITY_VILLAGER_HURT");
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getDeathSound() {
        return com.modport.orespawn.registry.LegacySounds.vanilla("ENTITY_VILLAGER_DEATH");
    }
}
