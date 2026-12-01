package com.modport.lostinfinity.registry;

import com.modport.lostinfinity.NeoForgeMod;
import com.modport.lostinfinity.blockentity.*;
import net.minecraft.core.registries.Registries;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModBlockEntities {
    public static final DeferredRegister<BlockEntityType<?>> BLOCK_ENTITY_TYPES =
        DeferredRegister.create(Registries.BLOCK_ENTITY_TYPE, NeoForgeMod.MOD_ID);
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityAugmentor>> BLOCK_ENTITY_AUGMENTOR_CONTAINER =
        BLOCK_ENTITY_TYPES.register("augmentor_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityAugmentor(ModBlockEntities.BLOCK_ENTITY_AUGMENTOR_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_AUGMENTOR.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityChemistryTable>> BLOCK_ENTITY_CHEMISTRY_TABLE_CONTAINER =
        BLOCK_ENTITY_TYPES.register("chemistry_table_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityChemistryTable(ModBlockEntities.BLOCK_ENTITY_CHEMISTRY_TABLE_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_CHEMISTRY_TABLE.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityCombustionEngine>> BLOCK_ENTITY_COMBUSTION_ENGINE_CONTAINER =
        BLOCK_ENTITY_TYPES.register("combustion_engine_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityCombustionEngine(ModBlockEntities.BLOCK_ENTITY_COMBUSTION_ENGINE_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_COMBUSTION_ENGINE.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityCompressiontable>> BLOCK_ENTITY_COMPRESSIONTABLE_CONTAINER =
        BLOCK_ENTITY_TYPES.register("compressiontable_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityCompressiontable(ModBlockEntities.BLOCK_ENTITY_COMPRESSIONTABLE_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_COMPRESSIONTABLE.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityCthulhuSpawner>> BLOCK_ENTITY_CTHULHU_SPAWNER_CONTAINER =
        BLOCK_ENTITY_TYPES.register("cthulhu_spawner_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityCthulhuSpawner(ModBlockEntities.BLOCK_ENTITY_CTHULHU_SPAWNER_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_CTHULHU_SPAWNER.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityDeconstructor>> BLOCK_ENTITY_DECONSTRUCTOR_CONTAINER =
        BLOCK_ENTITY_TYPES.register("deconstructor_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityDeconstructor(ModBlockEntities.BLOCK_ENTITY_DECONSTRUCTOR_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_DECONSTRUCTOR.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityFossilCombiner>> BLOCK_ENTITY_FOSSIL_COMBINER_CONTAINER =
        BLOCK_ENTITY_TYPES.register("fossil_combiner_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityFossilCombiner(ModBlockEntities.BLOCK_ENTITY_FOSSIL_COMBINER_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_FOSSIL_COMBINER.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityFusionTable>> BLOCK_ENTITY_FUSION_TABLE_CONTAINER =
        BLOCK_ENTITY_TYPES.register("fusion_table_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityFusionTable(ModBlockEntities.BLOCK_ENTITY_FUSION_TABLE_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_FUSION_TABLE.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityGearbox>> BLOCK_ENTITY_GEARBOX_CONTAINER =
        BLOCK_ENTITY_TYPES.register("gearbox_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityGearbox(ModBlockEntities.BLOCK_ENTITY_GEARBOX_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_GEARBOX.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityGrinder>> BLOCK_ENTITY_GRINDER_CONTAINER =
        BLOCK_ENTITY_TYPES.register("grinder_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityGrinder(ModBlockEntities.BLOCK_ENTITY_GRINDER_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_GRINDER.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityModulator>> BLOCK_ENTITY_MODULATOR_CONTAINER =
        BLOCK_ENTITY_TYPES.register("modulator_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityModulator(ModBlockEntities.BLOCK_ENTITY_MODULATOR_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_MODULATOR.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityModuleCreator>> BLOCK_ENTITY_MODULE_CREATOR_CONTAINER =
        BLOCK_ENTITY_TYPES.register("module_creator_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityModuleCreator(ModBlockEntities.BLOCK_ENTITY_MODULE_CREATOR_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_MODULE_CREATOR.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityNebulousBeacon>> BLOCK_ENTITY_NEBULOUS_BEACON_CONTAINER =
        BLOCK_ENTITY_TYPES.register("nebulous_beacon_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityNebulousBeacon(ModBlockEntities.BLOCK_ENTITY_NEBULOUS_BEACON_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_NEBULOUS_BEACON.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityNicroniumInfuser>> BLOCK_ENTITY_NICRONIUM_INFUSER_CONTAINER =
        BLOCK_ENTITY_TYPES.register("nicronium_infuser_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityNicroniumInfuser(ModBlockEntities.BLOCK_ENTITY_NICRONIUM_INFUSER_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_NICRONIUM_INFUSER.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityRainfallGenerator>> BLOCK_ENTITY_RAINFALL_GENERATOR_CONTAINER =
        BLOCK_ENTITY_TYPES.register("rainfall_generator_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityRainfallGenerator(ModBlockEntities.BLOCK_ENTITY_RAINFALL_GENERATOR_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_RAINFALL_GENERATOR.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntitySapEvaporator>> BLOCK_ENTITY_SAP_EVAPORATOR_CONTAINER =
        BLOCK_ENTITY_TYPES.register("sap_evaporator_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntitySapEvaporator(ModBlockEntities.BLOCK_ENTITY_SAP_EVAPORATOR_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_SAP_EVAPORATOR.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityShipmentFiller>> BLOCK_ENTITY_SHIPMENT_FILLER_CONTAINER =
        BLOCK_ENTITY_TYPES.register("shipment_filler_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityShipmentFiller(ModBlockEntities.BLOCK_ENTITY_SHIPMENT_FILLER_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_SHIPMENT_FILLER.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityWeldingChamber>> BLOCK_ENTITY_WELDING_CHAMBER_CONTAINER =
        BLOCK_ENTITY_TYPES.register("welding_chamber_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityWeldingChamber(ModBlockEntities.BLOCK_ENTITY_WELDING_CHAMBER_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_WELDING_CHAMBER.get()
        ).build(null));

    private ModBlockEntities() {}

    public static void register(IEventBus modEventBus) {
        BLOCK_ENTITY_TYPES.register(modEventBus);
    }
}
