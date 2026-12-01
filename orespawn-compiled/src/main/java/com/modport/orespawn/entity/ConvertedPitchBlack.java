package com.modport.orespawn.entity;

import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.level.Level;

public final class ConvertedPitchBlack extends PathfinderMob {
    public ConvertedPitchBlack(EntityType<? extends PathfinderMob> entityType, Level level) {
        super(entityType, level);
    }

    @Override
    protected void registerGoals() {
        super.registerGoals();
        this.goalSelector.addGoal(0, new net.minecraft.world.entity.ai.goal.FloatGoal(this));
        // // TODO: no 1.21 equivalent mapped for EntityAIMoveThroughVillage (priority 1, args ["?", "1", "0"])
        this.goalSelector.addGoal(2, new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)); // approximates custom AI MyEntityAIWanderALot
        this.goalSelector.addGoal(3, new net.minecraft.world.entity.ai.goal.LookAtPlayerGoal(this, net.minecraft.world.entity.player.Player.class, 10.0F));
        this.goalSelector.addGoal(4, new net.minecraft.world.entity.ai.goal.RandomLookAroundGoal(this));
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getAmbientSound() {
        return com.modport.orespawn.registry.ModEntities.SND_PITCHBLACK_LIVING.get();
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getHurtSound(net.minecraft.world.damagesource.DamageSource source) {
        return com.modport.orespawn.registry.ModEntities.SND_PITCHBLACK_HIT.get();
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getDeathSound() {
        return com.modport.orespawn.registry.ModEntities.SND_PITCHBLACK_DEAD.get();
    }
}
