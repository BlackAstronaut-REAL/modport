package com.modport.orespawn.entity;

import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.level.Level;

public final class ConvertedThePrincess extends PathfinderMob {
    public ConvertedThePrincess(EntityType<? extends PathfinderMob> entityType, Level level) {
        super(entityType, level);
    }

    @Override
    protected void registerGoals() {
        super.registerGoals();
        this.goalSelector.addGoal(1, new net.minecraft.world.entity.ai.goal.FloatGoal(this));
        // // TODO: no 1.21 equivalent mapped for MyEntityAIFollowOwner (priority 2, args ["?", "1.149999976158142", "12", "2"])
        // // TODO: no 1.21 equivalent mapped for EntityAITempt (priority 3, args ["?", "1.25", "field_151082_bd", "0"])
        this.goalSelector.addGoal(4, new net.minecraft.world.entity.ai.goal.LookAtPlayerGoal(this, net.minecraft.world.entity.LivingEntity.class, 6.0F));
        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)); // approximates custom AI MyEntityAIWander
        this.goalSelector.addGoal(6, new net.minecraft.world.entity.ai.goal.RandomLookAroundGoal(this));
        // // TODO: no 1.21 equivalent mapped for EntityAIMoveIndoors (priority 7, args ["?"])
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getAmbientSound() {
        return com.modport.orespawn.registry.ModEntities.SND_ROAR.get();
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getHurtSound(net.minecraft.world.damagesource.DamageSource source) {
        return com.modport.orespawn.registry.ModEntities.SND_DUCK_HURT.get();
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getDeathSound() {
        return com.modport.orespawn.registry.ModEntities.SND_CRYO_DEATH.get();
    }
}
