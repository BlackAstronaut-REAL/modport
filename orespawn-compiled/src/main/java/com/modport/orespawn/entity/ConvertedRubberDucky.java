package com.modport.orespawn.entity;

import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.level.Level;

public final class ConvertedRubberDucky extends PathfinderMob {
    public ConvertedRubberDucky(EntityType<? extends PathfinderMob> entityType, Level level) {
        super(entityType, level);
    }

    @Override
    protected void registerGoals() {
        super.registerGoals();
        this.goalSelector.addGoal(0, new net.minecraft.world.entity.ai.goal.FloatGoal(this));
        // // TODO: no 1.21 equivalent mapped for EntityAIMate (priority 1, args ["?", "1"])
        // // TODO: no 1.21 equivalent mapped for MyEntityAIFollowOwner (priority 1, args ["?", "2", "10", "2"])
        // // TODO: no 1.21 equivalent mapped for EntityAIMate (priority 2, args ["?", "1"])
        // // TODO: no 1.21 equivalent mapped for EntityAITempt (priority 3, args ["?", "1.25", "field_151115_aP", "0"])
        this.goalSelector.addGoal(4, new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)); // approximates custom AI MyEntityAIWanderALot
        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.LookAtPlayerGoal(this, net.minecraft.world.entity.LivingEntity.class, 6.0F));
        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.RandomLookAroundGoal(this));
        this.targetSelector.addGoal(1, new net.minecraft.world.entity.ai.goal.target.HurtByTargetGoal(this));
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getAmbientSound() {
        return com.modport.orespawn.registry.ModEntities.SND_DUCK_HURT.get();
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getHurtSound(net.minecraft.world.damagesource.DamageSource source) {
        return com.modport.orespawn.registry.ModEntities.SND_DUCK_HURT.get();
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getDeathSound() {
        return com.modport.orespawn.registry.ModEntities.SND_DUCK_HURT.get();
    }
}
