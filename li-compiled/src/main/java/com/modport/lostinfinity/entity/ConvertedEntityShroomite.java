package com.modport.lostinfinity.entity;

import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.level.Level;

public final class ConvertedEntityShroomite extends PathfinderMob {
    public ConvertedEntityShroomite(EntityType<? extends PathfinderMob> entityType, Level level) {
        super(entityType, level);
    }

    @Override
    protected void registerGoals() {
        super.registerGoals();
        // // TODO: no 1.21 equivalent mapped for EntityAIShroomiteBurrow (priority 1, args ["?"])
        // // TODO: no 1.21 equivalent mapped for EntityAIShroomiteUnburrow (priority 2, args ["?"])
        this.goalSelector.addGoal(3, new net.minecraft.world.entity.ai.goal.MeleeAttackGoal(this, 1.0D, true));
        this.targetSelector.addGoal(2, new net.minecraft.world.entity.ai.goal.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true));
    }
}
