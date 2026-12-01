package com.modport.orespawn.registry;

import com.modport.orespawn.NeoForgeMod;
import net.minecraft.core.registries.Registries;
import net.minecraft.world.Container;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.ContainerLevelAccess;
import net.minecraft.world.inventory.MenuType;
import net.minecraft.world.inventory.Slot;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.flag.FeatureFlags;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModMenus {
    public static final DeferredRegister<MenuType<?>> MENUS = DeferredRegister.create(Registries.MENU, NeoForgeMod.MOD_ID);

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedOrespawnCrystalfurnaceblock0Menu>> MENU_ORESPAWN_CRYSTALFURNACEBLOCK_0 =
        MENUS.register("orespawn_crystalfurnaceblock_0", () -> new MenuType<>(ConvertedOrespawnCrystalfurnaceblock0Menu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedOrespawnCrystalfurnaceblock0Menu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedOrespawnCrystalfurnaceblock0Menu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(3), ContainerLevelAccess.NULL);
        }

        public ConvertedOrespawnCrystalfurnaceblock0Menu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_ORESPAWN_CRYSTALFURNACEBLOCK_0.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 56, 17));
            this.addSlot(new Slot(backing, 1, 56, 53));
            this.addSlot(new Slot(backing, 2, 116, 35));
            for (int row = 0; row < 3; row++) {
                for (int column = 0; column < 9; column++) {
                    this.addSlot(new Slot(playerInventory, column + row * 9 + 9, 8 + column * 18, 84 + row * 18));
                }
            }
            for (int column = 0; column < 9; column++) {
                this.addSlot(new Slot(playerInventory, column, 8 + column * 18, 142));
            }
        }

        @Override
        public boolean stillValid(Player player) {
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_ORESPAWN_CRYSTALFURNACEBLOCK.get());
        }

        @Override
        public ItemStack quickMoveStack(Player player, int index) {
            if (index < 0 || index >= this.slots.size()) return ItemStack.EMPTY;
            Slot slot = this.slots.get(index);
            if (slot == null || !slot.hasItem()) return ItemStack.EMPTY;
            ItemStack stack = slot.getItem();
            ItemStack original = stack.copy();
            int backingSize = this.backing.getContainerSize();
            if (index < backingSize) {
                if (!this.moveItemStackTo(stack, backingSize, this.slots.size(), true)) return ItemStack.EMPTY;
            } else if (!this.moveItemStackTo(stack, 0, backingSize, false)) {
                return ItemStack.EMPTY;
            }
            if (stack.isEmpty()) slot.set(ItemStack.EMPTY);
            else slot.setChanged();
            return original;
        }
    }

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedOrespawnCrystalfurnaceonblock0Menu>> MENU_ORESPAWN_CRYSTALFURNACEONBLOCK_0 =
        MENUS.register("orespawn_crystalfurnaceonblock_0", () -> new MenuType<>(ConvertedOrespawnCrystalfurnaceonblock0Menu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedOrespawnCrystalfurnaceonblock0Menu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedOrespawnCrystalfurnaceonblock0Menu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(3), ContainerLevelAccess.NULL);
        }

        public ConvertedOrespawnCrystalfurnaceonblock0Menu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_ORESPAWN_CRYSTALFURNACEONBLOCK_0.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 56, 17));
            this.addSlot(new Slot(backing, 1, 56, 53));
            this.addSlot(new Slot(backing, 2, 116, 35));
            for (int row = 0; row < 3; row++) {
                for (int column = 0; column < 9; column++) {
                    this.addSlot(new Slot(playerInventory, column + row * 9 + 9, 8 + column * 18, 84 + row * 18));
                }
            }
            for (int column = 0; column < 9; column++) {
                this.addSlot(new Slot(playerInventory, column, 8 + column * 18, 142));
            }
        }

        @Override
        public boolean stillValid(Player player) {
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_ORESPAWN_CRYSTALFURNACEONBLOCK.get());
        }

        @Override
        public ItemStack quickMoveStack(Player player, int index) {
            if (index < 0 || index >= this.slots.size()) return ItemStack.EMPTY;
            Slot slot = this.slots.get(index);
            if (slot == null || !slot.hasItem()) return ItemStack.EMPTY;
            ItemStack stack = slot.getItem();
            ItemStack original = stack.copy();
            int backingSize = this.backing.getContainerSize();
            if (index < backingSize) {
                if (!this.moveItemStackTo(stack, backingSize, this.slots.size(), true)) return ItemStack.EMPTY;
            } else if (!this.moveItemStackTo(stack, 0, backingSize, false)) {
                return ItemStack.EMPTY;
            }
            if (stack.isEmpty()) slot.set(ItemStack.EMPTY);
            else slot.setChanged();
            return original;
        }
    }

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedOrespawnCrystalworkbenchblock1Menu>> MENU_ORESPAWN_CRYSTALWORKBENCHBLOCK_1 =
        MENUS.register("orespawn_crystalworkbenchblock_1", () -> new MenuType<>(ConvertedOrespawnCrystalworkbenchblock1Menu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedOrespawnCrystalworkbenchblock1Menu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedOrespawnCrystalworkbenchblock1Menu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(1), ContainerLevelAccess.NULL);
        }

        public ConvertedOrespawnCrystalworkbenchblock1Menu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_ORESPAWN_CRYSTALWORKBENCHBLOCK_1.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 124, 35));
            for (int row = 0; row < 3; row++) {
                for (int column = 0; column < 9; column++) {
                    this.addSlot(new Slot(playerInventory, column + row * 9 + 9, 8 + column * 18, 84 + row * 18));
                }
            }
            for (int column = 0; column < 9; column++) {
                this.addSlot(new Slot(playerInventory, column, 8 + column * 18, 142));
            }
        }

        @Override
        public boolean stillValid(Player player) {
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_ORESPAWN_CRYSTALWORKBENCHBLOCK.get());
        }

        @Override
        public ItemStack quickMoveStack(Player player, int index) {
            if (index < 0 || index >= this.slots.size()) return ItemStack.EMPTY;
            Slot slot = this.slots.get(index);
            if (slot == null || !slot.hasItem()) return ItemStack.EMPTY;
            ItemStack stack = slot.getItem();
            ItemStack original = stack.copy();
            int backingSize = this.backing.getContainerSize();
            if (index < backingSize) {
                if (!this.moveItemStackTo(stack, backingSize, this.slots.size(), true)) return ItemStack.EMPTY;
            } else if (!this.moveItemStackTo(stack, 0, backingSize, false)) {
                return ItemStack.EMPTY;
            }
            if (stack.isEmpty()) slot.set(ItemStack.EMPTY);
            else slot.setChanged();
            return original;
        }
    }

    private ModMenus() {}

    public static void register(IEventBus modEventBus) {
        MENUS.register(modEventBus);
    }
}
