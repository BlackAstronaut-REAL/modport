package com.modport.lostinfinity.blockentity;

import com.modport.lostinfinity.registry.ModMenus;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.world.MenuProvider;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.ContainerLevelAccess;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockState;

public final class ConvertedGuiBlockEntityRainfallGenerator extends BlockEntity implements MenuProvider {
    private final SimpleContainer guiInventory = new SimpleContainer(1);

    public ConvertedGuiBlockEntityRainfallGenerator(BlockEntityType<?> type, BlockPos pos, BlockState state) {
        super(type, pos, state);
    }

    @Override
    public Component getDisplayName() {
        return Component.translatable("container.lostinfinity.rainfall_generator_rainfall_generator");
    }

    @Override
    public AbstractContainerMenu createMenu(int containerId, Inventory playerInventory, Player player) {
        ContainerLevelAccess access = this.level == null
            ? ContainerLevelAccess.NULL
            : ContainerLevelAccess.create(this.level, this.worldPosition);
        return new ModMenus.ConvertedRainfallGeneratorRainfallGeneratorMenu(containerId, playerInventory, this.guiInventory, access);
    }
}
