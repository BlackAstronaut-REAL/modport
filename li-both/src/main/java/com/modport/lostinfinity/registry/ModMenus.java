package com.modport.lostinfinity.registry;

import com.modport.lostinfinity.NeoForgeMod;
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedFabricationStationFabricationStationMenu>> MENU_FABRICATION_STATION_FABRICATION_STATION =
        MENUS.register("fabrication_station_fabrication_station", () -> new MenuType<>(ConvertedFabricationStationFabricationStationMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedFabricationStationFabricationStationMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedFabricationStationFabricationStationMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(7), ContainerLevelAccess.NULL);
        }

        public ConvertedFabricationStationFabricationStationMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_FABRICATION_STATION_FABRICATION_STATION.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 29, 11));
            this.addSlot(new Slot(backing, 1, 57, 11));
            this.addSlot(new Slot(backing, 2, 15, 35));
            this.addSlot(new Slot(backing, 3, 43, 35));
            this.addSlot(new Slot(backing, 4, 71, 35));
            this.addSlot(new Slot(backing, 5, 29, 59));
            this.addSlot(new Slot(backing, 6, 57, 59));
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
            return true;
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedItemChargerItemChargerMenu>> MENU_ITEM_CHARGER_ITEM_CHARGER =
        MENUS.register("item_charger_item_charger", () -> new MenuType<>(ConvertedItemChargerItemChargerMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedItemChargerItemChargerMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedItemChargerItemChargerMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(4), ContainerLevelAccess.NULL);
        }

        public ConvertedItemChargerItemChargerMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_ITEM_CHARGER_ITEM_CHARGER.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 66, 13));
            this.addSlot(new Slot(backing, 1, 94, 13));
            this.addSlot(new Slot(backing, 2, 66, 42));
            this.addSlot(new Slot(backing, 3, 94, 42));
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
            return true;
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedPortableBeaconPortableBeaconMenu>> MENU_PORTABLE_BEACON_PORTABLE_BEACON =
        MENUS.register("portable_beacon_portable_beacon", () -> new MenuType<>(ConvertedPortableBeaconPortableBeaconMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedPortableBeaconPortableBeaconMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedPortableBeaconPortableBeaconMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(2), ContainerLevelAccess.NULL);
        }

        public ConvertedPortableBeaconPortableBeaconMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_PORTABLE_BEACON_PORTABLE_BEACON.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 65, 37));
            this.addSlot(new Slot(backing, 1, 95, 37));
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
            return true;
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedSupplyDepositSupplyDepositMenu>> MENU_SUPPLY_DEPOSIT_SUPPLY_DEPOSIT =
        MENUS.register("supply_deposit_supply_deposit", () -> new MenuType<>(ConvertedSupplyDepositSupplyDepositMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedSupplyDepositSupplyDepositMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedSupplyDepositSupplyDepositMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(1), ContainerLevelAccess.NULL);
        }

        public ConvertedSupplyDepositSupplyDepositMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_SUPPLY_DEPOSIT_SUPPLY_DEPOSIT.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 80, 35));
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
            return true;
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedSupplyStoreSupplyStoreMenu>> MENU_SUPPLY_STORE_SUPPLY_STORE =
        MENUS.register("supply_store_supply_store", () -> new MenuType<>(ConvertedSupplyStoreSupplyStoreMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedSupplyStoreSupplyStoreMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedSupplyStoreSupplyStoreMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(1), ContainerLevelAccess.NULL);
        }

        public ConvertedSupplyStoreSupplyStoreMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_SUPPLY_STORE_SUPPLY_STORE.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 120, 33));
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
            return true;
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedAugmentorAugmentorMenu>> MENU_AUGMENTOR_AUGMENTOR =
        MENUS.register("augmentor_augmentor", () -> new MenuType<>(ConvertedAugmentorAugmentorMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedAugmentorAugmentorMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedAugmentorAugmentorMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(0), ContainerLevelAccess.NULL);
        }

        public ConvertedAugmentorAugmentorMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_AUGMENTOR_AUGMENTOR.get(), containerId);
            this.backing = backing;
            this.access = access;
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_AUGMENTOR.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedChemistryTableChemistryTableMenu>> MENU_CHEMISTRY_TABLE_CHEMISTRY_TABLE =
        MENUS.register("chemistry_table_chemistry_table", () -> new MenuType<>(ConvertedChemistryTableChemistryTableMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedChemistryTableChemistryTableMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedChemistryTableChemistryTableMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(4), ContainerLevelAccess.NULL);
        }

        public ConvertedChemistryTableChemistryTableMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_CHEMISTRY_TABLE_CHEMISTRY_TABLE.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 18, 12));
            this.addSlot(new Slot(backing, 1, 18, 34));
            this.addSlot(new Slot(backing, 2, 18, 56));
            this.addSlot(new Slot(backing, 3, 142, 35));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_CHEMISTRY_TABLE.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedCombustionEngineCombustionEngineMenu>> MENU_COMBUSTION_ENGINE_COMBUSTION_ENGINE =
        MENUS.register("combustion_engine_combustion_engine", () -> new MenuType<>(ConvertedCombustionEngineCombustionEngineMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedCombustionEngineCombustionEngineMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedCombustionEngineCombustionEngineMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(1), ContainerLevelAccess.NULL);
        }

        public ConvertedCombustionEngineCombustionEngineMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_COMBUSTION_ENGINE_COMBUSTION_ENGINE.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 80, 28));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_COMBUSTION_ENGINE.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedCompressiontableCompressionTableMenu>> MENU_COMPRESSIONTABLE_COMPRESSION_TABLE =
        MENUS.register("compressiontable_compression_table", () -> new MenuType<>(ConvertedCompressiontableCompressionTableMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedCompressiontableCompressionTableMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedCompressiontableCompressionTableMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(2), ContainerLevelAccess.NULL);
        }

        public ConvertedCompressiontableCompressionTableMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_COMPRESSIONTABLE_COMPRESSION_TABLE.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 39, 35));
            this.addSlot(new Slot(backing, 1, 116, 35));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_COMPRESSIONTABLE.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedCthulhuSpawnerCthulhuSpawnerMenu>> MENU_CTHULHU_SPAWNER_CTHULHU_SPAWNER =
        MENUS.register("cthulhu_spawner_cthulhu_spawner", () -> new MenuType<>(ConvertedCthulhuSpawnerCthulhuSpawnerMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedCthulhuSpawnerCthulhuSpawnerMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedCthulhuSpawnerCthulhuSpawnerMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(1), ContainerLevelAccess.NULL);
        }

        public ConvertedCthulhuSpawnerCthulhuSpawnerMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_CTHULHU_SPAWNER_CTHULHU_SPAWNER.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 80, 28));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_CTHULHU_SPAWNER.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedDeconstructorDeconstructorMenu>> MENU_DECONSTRUCTOR_DECONSTRUCTOR =
        MENUS.register("deconstructor_deconstructor", () -> new MenuType<>(ConvertedDeconstructorDeconstructorMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedDeconstructorDeconstructorMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedDeconstructorDeconstructorMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(5), ContainerLevelAccess.NULL);
        }

        public ConvertedDeconstructorDeconstructorMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_DECONSTRUCTOR_DECONSTRUCTOR.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 80, 35));
            this.addSlot(new Slot(backing, 1, 152, 7));
            this.addSlot(new Slot(backing, 2, 152, 26));
            this.addSlot(new Slot(backing, 3, 152, 45));
            this.addSlot(new Slot(backing, 4, 152, 64));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_DECONSTRUCTOR.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedFossilCombinerFossilCombinerMenu>> MENU_FOSSIL_COMBINER_FOSSIL_COMBINER =
        MENUS.register("fossil_combiner_fossil_combiner", () -> new MenuType<>(ConvertedFossilCombinerFossilCombinerMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedFossilCombinerFossilCombinerMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedFossilCombinerFossilCombinerMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(15), ContainerLevelAccess.NULL);
        }

        public ConvertedFossilCombinerFossilCombinerMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_FOSSIL_COMBINER_FOSSIL_COMBINER.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 9, 14));
            this.addSlot(new Slot(backing, 1, 28, 14));
            this.addSlot(new Slot(backing, 2, 47, 14));
            this.addSlot(new Slot(backing, 3, 66, 14));
            this.addSlot(new Slot(backing, 4, 85, 14));
            this.addSlot(new Slot(backing, 5, 9, 35));
            this.addSlot(new Slot(backing, 6, 28, 35));
            this.addSlot(new Slot(backing, 7, 47, 35));
            this.addSlot(new Slot(backing, 8, 66, 35));
            this.addSlot(new Slot(backing, 9, 85, 35));
            this.addSlot(new Slot(backing, 10, 9, 56));
            this.addSlot(new Slot(backing, 11, 28, 56));
            this.addSlot(new Slot(backing, 12, 47, 56));
            this.addSlot(new Slot(backing, 13, 66, 56));
            this.addSlot(new Slot(backing, 14, 85, 56));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_FOSSIL_COMBINER.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedFusionTableFusionTableMenu>> MENU_FUSION_TABLE_FUSION_TABLE =
        MENUS.register("fusion_table_fusion_table", () -> new MenuType<>(ConvertedFusionTableFusionTableMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedFusionTableFusionTableMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedFusionTableFusionTableMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(3), ContainerLevelAccess.NULL);
        }

        public ConvertedFusionTableFusionTableMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_FUSION_TABLE_FUSION_TABLE.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 19, 10));
            this.addSlot(new Slot(backing, 1, 19, 30));
            this.addSlot(new Slot(backing, 2, 142, 15));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_FUSION_TABLE.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedGearboxGearboxMenu>> MENU_GEARBOX_GEARBOX =
        MENUS.register("gearbox_gearbox", () -> new MenuType<>(ConvertedGearboxGearboxMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedGearboxGearboxMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedGearboxGearboxMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(0), ContainerLevelAccess.NULL);
        }

        public ConvertedGearboxGearboxMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_GEARBOX_GEARBOX.get(), containerId);
            this.backing = backing;
            this.access = access;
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_GEARBOX.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedGrinderGrinderMenu>> MENU_GRINDER_GRINDER =
        MENUS.register("grinder_grinder", () -> new MenuType<>(ConvertedGrinderGrinderMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedGrinderGrinderMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedGrinderGrinderMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(2), ContainerLevelAccess.NULL);
        }

        public ConvertedGrinderGrinderMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_GRINDER_GRINDER.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 17, 27));
            this.addSlot(new Slot(backing, 1, 143, 27));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_GRINDER.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedModulatorModulatorMenu>> MENU_MODULATOR_MODULATOR =
        MENUS.register("modulator_modulator", () -> new MenuType<>(ConvertedModulatorModulatorMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedModulatorModulatorMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedModulatorModulatorMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(6), ContainerLevelAccess.NULL);
        }

        public ConvertedModulatorModulatorMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_MODULATOR_MODULATOR.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 13, 25));
            this.addSlot(new Slot(backing, 1, 13, 45));
            this.addSlot(new Slot(backing, 2, 46, 35));
            this.addSlot(new Slot(backing, 3, 79, 14));
            this.addSlot(new Slot(backing, 4, 79, 35));
            this.addSlot(new Slot(backing, 5, 79, 56));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_MODULATOR.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedModuleCreatorModuleCreatorMenu>> MENU_MODULE_CREATOR_MODULE_CREATOR =
        MENUS.register("module_creator_module_creator", () -> new MenuType<>(ConvertedModuleCreatorModuleCreatorMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedModuleCreatorModuleCreatorMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedModuleCreatorModuleCreatorMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(4), ContainerLevelAccess.NULL);
        }

        public ConvertedModuleCreatorModuleCreatorMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_MODULE_CREATOR_MODULE_CREATOR.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 17, 17));
            this.addSlot(new Slot(backing, 1, 43, 17));
            this.addSlot(new Slot(backing, 2, 69, 17));
            this.addSlot(new Slot(backing, 3, 43, 54));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_MODULE_CREATOR.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedNebulousBeaconNebulousBeaconMenu>> MENU_NEBULOUS_BEACON_NEBULOUS_BEACON =
        MENUS.register("nebulous_beacon_nebulous_beacon", () -> new MenuType<>(ConvertedNebulousBeaconNebulousBeaconMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedNebulousBeaconNebulousBeaconMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedNebulousBeaconNebulousBeaconMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(0), ContainerLevelAccess.NULL);
        }

        public ConvertedNebulousBeaconNebulousBeaconMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_NEBULOUS_BEACON_NEBULOUS_BEACON.get(), containerId);
            this.backing = backing;
            this.access = access;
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_NEBULOUS_BEACON.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedNicroniumInfuserNicroniumInfuserMenu>> MENU_NICRONIUM_INFUSER_NICRONIUM_INFUSER =
        MENUS.register("nicronium_infuser_nicronium_infuser", () -> new MenuType<>(ConvertedNicroniumInfuserNicroniumInfuserMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedNicroniumInfuserNicroniumInfuserMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedNicroniumInfuserNicroniumInfuserMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(3), ContainerLevelAccess.NULL);
        }

        public ConvertedNicroniumInfuserNicroniumInfuserMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_NICRONIUM_INFUSER_NICRONIUM_INFUSER.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 17, 21));
            this.addSlot(new Slot(backing, 1, 17, 57));
            this.addSlot(new Slot(backing, 2, 98, 39));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_NICRONIUM_INFUSER.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedRainfallGeneratorRainfallGeneratorMenu>> MENU_RAINFALL_GENERATOR_RAINFALL_GENERATOR =
        MENUS.register("rainfall_generator_rainfall_generator", () -> new MenuType<>(ConvertedRainfallGeneratorRainfallGeneratorMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedRainfallGeneratorRainfallGeneratorMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedRainfallGeneratorRainfallGeneratorMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(1), ContainerLevelAccess.NULL);
        }

        public ConvertedRainfallGeneratorRainfallGeneratorMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_RAINFALL_GENERATOR_RAINFALL_GENERATOR.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 80, 28));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_RAINFALL_GENERATOR.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedSapEvaporatorSapEvaporatorMenu>> MENU_SAP_EVAPORATOR_SAP_EVAPORATOR =
        MENUS.register("sap_evaporator_sap_evaporator", () -> new MenuType<>(ConvertedSapEvaporatorSapEvaporatorMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedSapEvaporatorSapEvaporatorMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedSapEvaporatorSapEvaporatorMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(3), ContainerLevelAccess.NULL);
        }

        public ConvertedSapEvaporatorSapEvaporatorMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_SAP_EVAPORATOR_SAP_EVAPORATOR.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 17, 21));
            this.addSlot(new Slot(backing, 1, 17, 57));
            this.addSlot(new Slot(backing, 2, 98, 39));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_SAP_EVAPORATOR.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedShipmentFillerShipmentFillerMenu>> MENU_SHIPMENT_FILLER_SHIPMENT_FILLER =
        MENUS.register("shipment_filler_shipment_filler", () -> new MenuType<>(ConvertedShipmentFillerShipmentFillerMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedShipmentFillerShipmentFillerMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedShipmentFillerShipmentFillerMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(30), ContainerLevelAccess.NULL);
        }

        public ConvertedShipmentFillerShipmentFillerMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_SHIPMENT_FILLER_SHIPMENT_FILLER.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 8, 6));
            this.addSlot(new Slot(backing, 1, 8, 63));
            this.addSlot(new Slot(backing, 2, 38, 6));
            this.addSlot(new Slot(backing, 3, 57, 6));
            this.addSlot(new Slot(backing, 4, 76, 6));
            this.addSlot(new Slot(backing, 5, 95, 6));
            this.addSlot(new Slot(backing, 6, 114, 6));
            this.addSlot(new Slot(backing, 7, 133, 6));
            this.addSlot(new Slot(backing, 8, 152, 6));
            this.addSlot(new Slot(backing, 9, 38, 25));
            this.addSlot(new Slot(backing, 10, 57, 25));
            this.addSlot(new Slot(backing, 11, 76, 25));
            this.addSlot(new Slot(backing, 12, 95, 25));
            this.addSlot(new Slot(backing, 13, 114, 25));
            this.addSlot(new Slot(backing, 14, 133, 25));
            this.addSlot(new Slot(backing, 15, 152, 25));
            this.addSlot(new Slot(backing, 16, 38, 44));
            this.addSlot(new Slot(backing, 17, 57, 44));
            this.addSlot(new Slot(backing, 18, 76, 44));
            this.addSlot(new Slot(backing, 19, 95, 44));
            this.addSlot(new Slot(backing, 20, 114, 44));
            this.addSlot(new Slot(backing, 21, 133, 44));
            this.addSlot(new Slot(backing, 22, 152, 44));
            this.addSlot(new Slot(backing, 23, 38, 63));
            this.addSlot(new Slot(backing, 24, 57, 63));
            this.addSlot(new Slot(backing, 25, 76, 63));
            this.addSlot(new Slot(backing, 26, 95, 63));
            this.addSlot(new Slot(backing, 27, 114, 63));
            this.addSlot(new Slot(backing, 28, 133, 63));
            this.addSlot(new Slot(backing, 29, 152, 63));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_SHIPMENT_FILLER.get());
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

    public static final DeferredHolder<MenuType<?>, MenuType<ConvertedWeldingChamberWeldingChamberMenu>> MENU_WELDING_CHAMBER_WELDING_CHAMBER =
        MENUS.register("welding_chamber_welding_chamber", () -> new MenuType<>(ConvertedWeldingChamberWeldingChamberMenu::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class ConvertedWeldingChamberWeldingChamberMenu extends AbstractContainerMenu {
        private final Container backing;
        private final ContainerLevelAccess access;

        public ConvertedWeldingChamberWeldingChamberMenu(int containerId, Inventory playerInventory) {
            this(containerId, playerInventory, new SimpleContainer(2), ContainerLevelAccess.NULL);
        }

        public ConvertedWeldingChamberWeldingChamberMenu(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {
            super(MENU_WELDING_CHAMBER_WELDING_CHAMBER.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.addSlot(new Slot(backing, 0, 17, 27));
            this.addSlot(new Slot(backing, 1, 143, 27));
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
            return AbstractContainerMenu.stillValid(this.access, player, ModBlocks.BLOCK_WELDING_CHAMBER.get());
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
