package com.modport.orespawn.entity;

import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.level.Level;

public final class ConvertedGirlfriend extends PathfinderMob {
    public ConvertedGirlfriend(EntityType<? extends PathfinderMob> entityType, Level level) {
        super(entityType, level);
    }

    @Override
    protected void registerGoals() {
        super.registerGoals();
        // // TODO: no 1.21 equivalent mapped for MyEntityAIFollowOwner (priority 1, args ["?", "1.399999976158142", "12", "1.5"])
        // // TODO: no 1.21 equivalent mapped for EntityAITempt (priority 2, args ["?", "1.25", "?", "0"])
        this.goalSelector.addGoal(4, new net.minecraft.world.entity.ai.goal.MeleeAttackGoal(this, 1.0D, true));
        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.FloatGoal(this));
        this.goalSelector.addGoal(6, new net.minecraft.world.entity.ai.goal.PanicGoal(this, 1.5D));
        this.goalSelector.addGoal(7, new net.minecraft.world.entity.ai.goal.LookAtPlayerGoal(this, net.minecraft.world.entity.player.Player.class, 6.0F));
        this.goalSelector.addGoal(8, new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)); // approximates custom AI MyEntityAIWander
        this.goalSelector.addGoal(9, new net.minecraft.world.entity.ai.goal.RandomLookAroundGoal(this));
        this.goalSelector.addGoal(10, new net.minecraft.world.entity.ai.goal.OpenDoorGoal(this, true));
        // // TODO: no 1.21 equivalent mapped for EntityAIMoveIndoors (priority 11, args ["?"])
        this.targetSelector.addGoal(1, new net.minecraft.world.entity.ai.goal.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true)); // approximates custom AI MyValentineTarget
        this.targetSelector.addGoal(2, new net.minecraft.world.entity.ai.goal.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true)); // approximates custom AI MyValentineTarget
        this.targetSelector.addGoal(2, new net.minecraft.world.entity.ai.goal.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true)); // approximates custom AI MyEntityAINearestAttackableTarget
        this.targetSelector.addGoal(3, new net.minecraft.world.entity.ai.goal.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true)); // approximates custom AI MyEntityAINearestAttackableTarget
        // // TODO: no 1.21 equivalent mapped for MyEntityAIJealousy (priority 4, args ["?", "Girlfriend", "6", "5", "1"])
        // // TODO: no 1.21 equivalent mapped for MyEntityAIJealousy (priority 5, args ["?", "Girlfriend", "3", "15", "1"])
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getAmbientSound() {
        return com.modport.orespawn.registry.ModEntities.SND_O_WATER.get();
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getHurtSound(net.minecraft.world.damagesource.DamageSource source) {
        return com.modport.orespawn.registry.ModEntities.SND_O_OW.get();
    }

    @Override
    protected net.minecraft.sounds.SoundEvent getDeathSound() {
        return com.modport.orespawn.registry.ModEntities.SND_O_DEATH_GIRLFRIEND.get();
    }
}
