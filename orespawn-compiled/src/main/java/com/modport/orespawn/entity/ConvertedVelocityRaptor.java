package com.modport.orespawn.entity;

import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.level.Level;

public final class ConvertedVelocityRaptor extends PathfinderMob {
    public ConvertedVelocityRaptor(EntityType<? extends PathfinderMob> entityType, Level level) {
        super(entityType, level);
    }

    @Override
    protected void registerGoals() {
        super.registerGoals();
        this.goalSelector.addGoal(0, new net.minecraft.world.entity.ai.goal.FloatGoal(this));
        // // TODO: no 1.21 equivalent mapped for EntityAIMate (priority 1, args ["?", "1"])
        // // TODO: no 1.21 equivalent mapped for MyEntityAIFollowOwner (priority 2, args ["?", "1.5", "10", "2"])
        // // TODO: no 1.21 equivalent mapped for MyEntityAIAvoidEntity (priority 3, args ["?", "EntityMob", "8", "1", "1.399999976158142"])
        // // TODO: no 1.21 equivalent mapped for EntityAITempt (priority 4, args ["?", "1.25", "field_151034_e", "0"])
        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.PanicGoal(this, 1.600000023841858D));
        this.goalSelector.addGoal(6, new net.minecraft.world.entity.ai.goal.LookAtPlayerGoal(this, net.minecraft.world.entity.player.Player.class, 6.0F));
        this.goalSelector.addGoal(7, new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)); // approximates custom AI MyEntityAIWander
        this.goalSelector.addGoal(8, new net.minecraft.world.entity.ai.goal.RandomLookAroundGoal(this));
        // // TODO: no 1.21 equivalent mapped for EntityAIMoveIndoors (priority 9, args ["?"])
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getHurtSound(net.minecraft.world.damagesource.DamageSource source) {
        return com.modport.orespawn.registry.ModEntities.SND_CRYO_HURT.get();
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getDeathSound() {
        return com.modport.orespawn.registry.ModEntities.SND_CRYO_DEATH.get();
    }
}
