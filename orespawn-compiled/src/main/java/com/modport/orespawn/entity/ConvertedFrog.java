package com.modport.orespawn.entity;

import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.level.Level;

public final class ConvertedFrog extends PathfinderMob {
    public ConvertedFrog(EntityType<? extends PathfinderMob> entityType, Level level) {
        super(entityType, level);
    }

    @Override
    protected void registerGoals() {
        super.registerGoals();
        this.goalSelector.addGoal(0, new net.minecraft.world.entity.ai.goal.FloatGoal(this));
        this.goalSelector.addGoal(1, new net.minecraft.world.entity.ai.goal.PanicGoal(this, 1.4D));
        this.goalSelector.addGoal(2, new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)); // approximates custom AI MyEntityAIWander
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getAmbientSound() {
        return com.modport.orespawn.registry.ModEntities.SND_FROG.get();
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getHurtSound(net.minecraft.world.damagesource.DamageSource source) {
        return com.modport.orespawn.registry.ModEntities.SND_SCORPION_HIT.get();
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getDeathSound() {
        return com.modport.orespawn.registry.ModEntities.SND_BIG_SPLAT.get();
    }
}
