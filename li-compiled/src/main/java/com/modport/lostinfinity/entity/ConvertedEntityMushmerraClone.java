package com.modport.lostinfinity.entity;

import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.level.Level;

public final class ConvertedEntityMushmerraClone extends PathfinderMob {
    public ConvertedEntityMushmerraClone(EntityType<? extends PathfinderMob> entityType, Level level) {
        super(entityType, level);
    }

    @Override
    protected void registerGoals() {
        super.registerGoals();
        this.goalSelector.addGoal(0, new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D));
    }
}
