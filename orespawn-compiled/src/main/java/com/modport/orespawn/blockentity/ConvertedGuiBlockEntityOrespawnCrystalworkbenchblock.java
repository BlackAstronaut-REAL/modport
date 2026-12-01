package com.modport.orespawn.blockentity;

import com.modport.orespawn.registry.ModMenus;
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

public final class ConvertedGuiBlockEntityOrespawnCrystalworkbenchblock extends BlockEntity implements MenuProvider {
    private final SimpleContainer guiInventory = new SimpleContainer(1);

    public ConvertedGuiBlockEntityOrespawnCrystalworkbenchblock(BlockEntityType<?> type, BlockPos pos, BlockState state) {
        super(type, pos, state);
    }

    @Override
    public Component getDisplayName() {
        return Component.translatable("container.orespawn.orespawn_crystalworkbenchblock_1");
    }

    @Override
    public AbstractContainerMenu createMenu(int containerId, Inventory playerInventory, Player player) {
        ContainerLevelAccess access = this.level == null
            ? ContainerLevelAccess.NULL
            : ContainerLevelAccess.create(this.level, this.worldPosition);
        return new ModMenus.ConvertedOrespawnCrystalworkbenchblock1Menu(containerId, playerInventory, this.guiInventory, access);
    }
}
