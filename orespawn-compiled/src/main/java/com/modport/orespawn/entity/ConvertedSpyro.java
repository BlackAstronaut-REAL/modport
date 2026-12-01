package com.modport.orespawn.entity;

import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.level.Level;

public final class ConvertedSpyro extends PathfinderMob {
    public ConvertedSpyro(EntityType<? extends PathfinderMob> entityType, Level level) {
        super(entityType, level);
    }

    @Override
    protected void registerGoals() {
        super.registerGoals();
        this.goalSelector.addGoal(1, new net.minecraft.world.entity.ai.goal.FloatGoal(this));
        // // TODO: no 1.21 equivalent mapped for EntityAIAvoidEntity (priority 2, args ["?", "EntityMob", "8", "0.30000001192092896", "0.4000000059604645"])
        // // TODO: no 1.21 equivalent mapped for MyEntityAIFollowOwner (priority 3, args ["?", "1.149999976158142", "12", "2"])
        // // TODO: no 1.21 equivalent mapped for EntityAITempt (priority 4, args ["?", "1.25", "field_151082_bd", "0"])
        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.PanicGoal(this, 1.5D));
        this.goalSelector.addGoal(6, new net.minecraft.world.entity.ai.goal.LookAtPlayerGoal(this, net.minecraft.world.entity.player.Player.class, 6.0F));
        this.goalSelector.addGoal(7, new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)); // approximates custom AI MyEntityAIWander
        this.goalSelector.addGoal(8, new net.minecraft.world.entity.ai.goal.RandomLookAroundGoal(this));
        // // TODO: no 1.21 equivalent mapped for EntityAIMoveIndoors (priority 9, args ["?"])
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
