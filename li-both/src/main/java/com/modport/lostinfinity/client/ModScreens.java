package com.modport.lostinfinity.client;

import com.modport.lostinfinity.NeoForgeMod;
import com.modport.lostinfinity.registry.ModMenus;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.player.Inventory;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterMenuScreensEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModScreens {
    private ModScreens() {}

    @SubscribeEvent
    public static void register(RegisterMenuScreensEvent event) {
        event.register(ModMenus.MENU_FABRICATION_STATION_FABRICATION_STATION.get(), ConvertedFabricationStationFabricationStationScreen::new);
        event.register(ModMenus.MENU_ITEM_CHARGER_ITEM_CHARGER.get(), ConvertedItemChargerItemChargerScreen::new);
        event.register(ModMenus.MENU_PORTABLE_BEACON_PORTABLE_BEACON.get(), ConvertedPortableBeaconPortableBeaconScreen::new);
        event.register(ModMenus.MENU_SUPPLY_DEPOSIT_SUPPLY_DEPOSIT.get(), ConvertedSupplyDepositSupplyDepositScreen::new);
        event.register(ModMenus.MENU_SUPPLY_STORE_SUPPLY_STORE.get(), ConvertedSupplyStoreSupplyStoreScreen::new);
        event.register(ModMenus.MENU_AUGMENTOR_AUGMENTOR.get(), ConvertedAugmentorAugmentorScreen::new);
        event.register(ModMenus.MENU_CHEMISTRY_TABLE_CHEMISTRY_TABLE.get(), ConvertedChemistryTableChemistryTableScreen::new);
        event.register(ModMenus.MENU_COMBUSTION_ENGINE_COMBUSTION_ENGINE.get(), ConvertedCombustionEngineCombustionEngineScreen::new);
        event.register(ModMenus.MENU_COMPRESSIONTABLE_COMPRESSION_TABLE.get(), ConvertedCompressiontableCompressionTableScreen::new);
        event.register(ModMenus.MENU_CTHULHU_SPAWNER_CTHULHU_SPAWNER.get(), ConvertedCthulhuSpawnerCthulhuSpawnerScreen::new);
        event.register(ModMenus.MENU_DECONSTRUCTOR_DECONSTRUCTOR.get(), ConvertedDeconstructorDeconstructorScreen::new);
        event.register(ModMenus.MENU_FOSSIL_COMBINER_FOSSIL_COMBINER.get(), ConvertedFossilCombinerFossilCombinerScreen::new);
        event.register(ModMenus.MENU_FUSION_TABLE_FUSION_TABLE.get(), ConvertedFusionTableFusionTableScreen::new);
        event.register(ModMenus.MENU_GEARBOX_GEARBOX.get(), ConvertedGearboxGearboxScreen::new);
        event.register(ModMenus.MENU_GRINDER_GRINDER.get(), ConvertedGrinderGrinderScreen::new);
        event.register(ModMenus.MENU_MODULATOR_MODULATOR.get(), ConvertedModulatorModulatorScreen::new);
        event.register(ModMenus.MENU_MODULE_CREATOR_MODULE_CREATOR.get(), ConvertedModuleCreatorModuleCreatorScreen::new);
        event.register(ModMenus.MENU_NEBULOUS_BEACON_NEBULOUS_BEACON.get(), ConvertedNebulousBeaconNebulousBeaconScreen::new);
        event.register(ModMenus.MENU_NICRONIUM_INFUSER_NICRONIUM_INFUSER.get(), ConvertedNicroniumInfuserNicroniumInfuserScreen::new);
        event.register(ModMenus.MENU_RAINFALL_GENERATOR_RAINFALL_GENERATOR.get(), ConvertedRainfallGeneratorRainfallGeneratorScreen::new);
        event.register(ModMenus.MENU_SAP_EVAPORATOR_SAP_EVAPORATOR.get(), ConvertedSapEvaporatorSapEvaporatorScreen::new);
        event.register(ModMenus.MENU_SHIPMENT_FILLER_SHIPMENT_FILLER.get(), ConvertedShipmentFillerShipmentFillerScreen::new);
        event.register(ModMenus.MENU_WELDING_CHAMBER_WELDING_CHAMBER.get(), ConvertedWeldingChamberWeldingChamberScreen::new);
    }

    public static final class ConvertedFabricationStationFabricationStationScreen extends AbstractContainerScreen<ModMenus.ConvertedFabricationStationFabricationStationMenu> {
    private static final ResourceLocation TEXTURE_GUI_FABRICATION_STATION_FABRICATION_STATION = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/fabrication_station.png");
        public ConvertedFabricationStationFabricationStationScreen(ModMenus.ConvertedFabricationStationFabricationStationMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_FABRICATION_STATION_FABRICATION_STATION, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedItemChargerItemChargerScreen extends AbstractContainerScreen<ModMenus.ConvertedItemChargerItemChargerMenu> {
    private static final ResourceLocation TEXTURE_GUI_ITEM_CHARGER_ITEM_CHARGER = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/item_charger.png");
        public ConvertedItemChargerItemChargerScreen(ModMenus.ConvertedItemChargerItemChargerMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_ITEM_CHARGER_ITEM_CHARGER, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedPortableBeaconPortableBeaconScreen extends AbstractContainerScreen<ModMenus.ConvertedPortableBeaconPortableBeaconMenu> {
    private static final ResourceLocation TEXTURE_GUI_PORTABLE_BEACON_PORTABLE_BEACON = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/portable_beacon.png");
        public ConvertedPortableBeaconPortableBeaconScreen(ModMenus.ConvertedPortableBeaconPortableBeaconMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_PORTABLE_BEACON_PORTABLE_BEACON, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedSupplyDepositSupplyDepositScreen extends AbstractContainerScreen<ModMenus.ConvertedSupplyDepositSupplyDepositMenu> {
    private static final ResourceLocation TEXTURE_GUI_SUPPLY_DEPOSIT_SUPPLY_DEPOSIT = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/deposit_box.png");
        public ConvertedSupplyDepositSupplyDepositScreen(ModMenus.ConvertedSupplyDepositSupplyDepositMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_SUPPLY_DEPOSIT_SUPPLY_DEPOSIT, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedSupplyStoreSupplyStoreScreen extends AbstractContainerScreen<ModMenus.ConvertedSupplyStoreSupplyStoreMenu> {
    private static final ResourceLocation TEXTURE_GUI_SUPPLY_STORE_SUPPLY_STORE = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/supply_trader.png");
        public ConvertedSupplyStoreSupplyStoreScreen(ModMenus.ConvertedSupplyStoreSupplyStoreMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_SUPPLY_STORE_SUPPLY_STORE, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedAugmentorAugmentorScreen extends AbstractContainerScreen<ModMenus.ConvertedAugmentorAugmentorMenu> {
    private static final ResourceLocation TEXTURE_GUI_AUGMENTOR_AUGMENTOR = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/augmentor.png");
        public ConvertedAugmentorAugmentorScreen(ModMenus.ConvertedAugmentorAugmentorMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 175;
            this.imageHeight = 165;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_AUGMENTOR_AUGMENTOR, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedChemistryTableChemistryTableScreen extends AbstractContainerScreen<ModMenus.ConvertedChemistryTableChemistryTableMenu> {
    private static final ResourceLocation TEXTURE_GUI_CHEMISTRY_TABLE_CHEMISTRY_TABLE = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/chemistry_table.png");
        public ConvertedChemistryTableChemistryTableScreen(ModMenus.ConvertedChemistryTableChemistryTableMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_CHEMISTRY_TABLE_CHEMISTRY_TABLE, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedCombustionEngineCombustionEngineScreen extends AbstractContainerScreen<ModMenus.ConvertedCombustionEngineCombustionEngineMenu> {
    private static final ResourceLocation TEXTURE_GUI_COMBUSTION_ENGINE_COMBUSTION_ENGINE = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/combustion_engine.png");
        public ConvertedCombustionEngineCombustionEngineScreen(ModMenus.ConvertedCombustionEngineCombustionEngineMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 175;
            this.imageHeight = 165;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_COMBUSTION_ENGINE_COMBUSTION_ENGINE, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedCompressiontableCompressionTableScreen extends AbstractContainerScreen<ModMenus.ConvertedCompressiontableCompressionTableMenu> {
    private static final ResourceLocation TEXTURE_GUI_COMPRESSIONTABLE_COMPRESSION_TABLE = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/compression_table.png");
        public ConvertedCompressiontableCompressionTableScreen(ModMenus.ConvertedCompressiontableCompressionTableMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_COMPRESSIONTABLE_COMPRESSION_TABLE, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedCthulhuSpawnerCthulhuSpawnerScreen extends AbstractContainerScreen<ModMenus.ConvertedCthulhuSpawnerCthulhuSpawnerMenu> {
    private static final ResourceLocation TEXTURE_GUI_CTHULHU_SPAWNER_CTHULHU_SPAWNER = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/cthulhu_spawner.png");
        public ConvertedCthulhuSpawnerCthulhuSpawnerScreen(ModMenus.ConvertedCthulhuSpawnerCthulhuSpawnerMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 175;
            this.imageHeight = 165;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_CTHULHU_SPAWNER_CTHULHU_SPAWNER, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedDeconstructorDeconstructorScreen extends AbstractContainerScreen<ModMenus.ConvertedDeconstructorDeconstructorMenu> {
    private static final ResourceLocation TEXTURE_GUI_DECONSTRUCTOR_DECONSTRUCTOR = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/infinity_deconstructor.png");
        public ConvertedDeconstructorDeconstructorScreen(ModMenus.ConvertedDeconstructorDeconstructorMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_DECONSTRUCTOR_DECONSTRUCTOR, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedFossilCombinerFossilCombinerScreen extends AbstractContainerScreen<ModMenus.ConvertedFossilCombinerFossilCombinerMenu> {
    private static final ResourceLocation TEXTURE_GUI_FOSSIL_COMBINER_FOSSIL_COMBINER = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/fossil_combiner.png");
        public ConvertedFossilCombinerFossilCombinerScreen(ModMenus.ConvertedFossilCombinerFossilCombinerMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_FOSSIL_COMBINER_FOSSIL_COMBINER, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedFusionTableFusionTableScreen extends AbstractContainerScreen<ModMenus.ConvertedFusionTableFusionTableMenu> {
    private static final ResourceLocation TEXTURE_GUI_FUSION_TABLE_FUSION_TABLE = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/fusion_table.png");
        public ConvertedFusionTableFusionTableScreen(ModMenus.ConvertedFusionTableFusionTableMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_FUSION_TABLE_FUSION_TABLE, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedGearboxGearboxScreen extends AbstractContainerScreen<ModMenus.ConvertedGearboxGearboxMenu> {
    private static final ResourceLocation TEXTURE_GUI_GEARBOX_GEARBOX = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/gearbox.png");
        public ConvertedGearboxGearboxScreen(ModMenus.ConvertedGearboxGearboxMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_GEARBOX_GEARBOX, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedGrinderGrinderScreen extends AbstractContainerScreen<ModMenus.ConvertedGrinderGrinderMenu> {
    private static final ResourceLocation TEXTURE_GUI_GRINDER_GRINDER = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/grinder.png");
        public ConvertedGrinderGrinderScreen(ModMenus.ConvertedGrinderGrinderMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_GRINDER_GRINDER, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedModulatorModulatorScreen extends AbstractContainerScreen<ModMenus.ConvertedModulatorModulatorMenu> {
    private static final ResourceLocation TEXTURE_GUI_MODULATOR_MODULATOR = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/modulator.png");
        public ConvertedModulatorModulatorScreen(ModMenus.ConvertedModulatorModulatorMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_MODULATOR_MODULATOR, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedModuleCreatorModuleCreatorScreen extends AbstractContainerScreen<ModMenus.ConvertedModuleCreatorModuleCreatorMenu> {
    private static final ResourceLocation TEXTURE_GUI_MODULE_CREATOR_MODULE_CREATOR = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/module_creator.png");
        public ConvertedModuleCreatorModuleCreatorScreen(ModMenus.ConvertedModuleCreatorModuleCreatorMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_MODULE_CREATOR_MODULE_CREATOR, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedNebulousBeaconNebulousBeaconScreen extends AbstractContainerScreen<ModMenus.ConvertedNebulousBeaconNebulousBeaconMenu> {
    private static final ResourceLocation TEXTURE_GUI_NEBULOUS_BEACON_NEBULOUS_BEACON = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/nebulous_beacon.png");
        public ConvertedNebulousBeaconNebulousBeaconScreen(ModMenus.ConvertedNebulousBeaconNebulousBeaconMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_NEBULOUS_BEACON_NEBULOUS_BEACON, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedNicroniumInfuserNicroniumInfuserScreen extends AbstractContainerScreen<ModMenus.ConvertedNicroniumInfuserNicroniumInfuserMenu> {
    private static final ResourceLocation TEXTURE_GUI_NICRONIUM_INFUSER_NICRONIUM_INFUSER = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/nicronium_infuser.png");
        public ConvertedNicroniumInfuserNicroniumInfuserScreen(ModMenus.ConvertedNicroniumInfuserNicroniumInfuserMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 175;
            this.imageHeight = 165;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_NICRONIUM_INFUSER_NICRONIUM_INFUSER, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedRainfallGeneratorRainfallGeneratorScreen extends AbstractContainerScreen<ModMenus.ConvertedRainfallGeneratorRainfallGeneratorMenu> {
    private static final ResourceLocation TEXTURE_GUI_RAINFALL_GENERATOR_RAINFALL_GENERATOR = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/rainfall_generator.png");
        public ConvertedRainfallGeneratorRainfallGeneratorScreen(ModMenus.ConvertedRainfallGeneratorRainfallGeneratorMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 175;
            this.imageHeight = 165;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_RAINFALL_GENERATOR_RAINFALL_GENERATOR, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedSapEvaporatorSapEvaporatorScreen extends AbstractContainerScreen<ModMenus.ConvertedSapEvaporatorSapEvaporatorMenu> {
    private static final ResourceLocation TEXTURE_GUI_SAP_EVAPORATOR_SAP_EVAPORATOR = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/sap_evaporator.png");
        public ConvertedSapEvaporatorSapEvaporatorScreen(ModMenus.ConvertedSapEvaporatorSapEvaporatorMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 175;
            this.imageHeight = 165;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_SAP_EVAPORATOR_SAP_EVAPORATOR, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedShipmentFillerShipmentFillerScreen extends AbstractContainerScreen<ModMenus.ConvertedShipmentFillerShipmentFillerMenu> {
    private static final ResourceLocation TEXTURE_GUI_SHIPMENT_FILLER_SHIPMENT_FILLER = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/shipment_filler.png");
        public ConvertedShipmentFillerShipmentFillerScreen(ModMenus.ConvertedShipmentFillerShipmentFillerMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_SHIPMENT_FILLER_SHIPMENT_FILLER, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedWeldingChamberWeldingChamberScreen extends AbstractContainerScreen<ModMenus.ConvertedWeldingChamberWeldingChamberMenu> {
    private static final ResourceLocation TEXTURE_GUI_WELDING_CHAMBER_WELDING_CHAMBER = ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/gui/welding_chamber.png");
        public ConvertedWeldingChamberWeldingChamberScreen(ModMenus.ConvertedWeldingChamberWeldingChamberMenu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_WELDING_CHAMBER_WELDING_CHAMBER, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }
}
