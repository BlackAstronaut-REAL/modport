package com.modport.orespawn.registry;

import com.modport.orespawn.NeoForgeMod;
import com.modport.orespawn.blockentity.*;
import net.minecraft.core.registries.Registries;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModBlockEntities {
    public static final DeferredRegister<BlockEntityType<?>> BLOCK_ENTITY_TYPES =
        DeferredRegister.create(Registries.BLOCK_ENTITY_TYPE, NeoForgeMod.MOD_ID);
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityOrespawnCrystalfurnaceblock>> BLOCK_ENTITY_ORESPAWN_CRYSTALFURNACEBLOCK_CONTAINER =
        BLOCK_ENTITY_TYPES.register("orespawn_crystalfurnaceblock_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityOrespawnCrystalfurnaceblock(ModBlockEntities.BLOCK_ENTITY_ORESPAWN_CRYSTALFURNACEBLOCK_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_ORESPAWN_CRYSTALFURNACEBLOCK.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityOrespawnCrystalfurnaceonblock>> BLOCK_ENTITY_ORESPAWN_CRYSTALFURNACEONBLOCK_CONTAINER =
        BLOCK_ENTITY_TYPES.register("orespawn_crystalfurnaceonblock_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityOrespawnCrystalfurnaceonblock(ModBlockEntities.BLOCK_ENTITY_ORESPAWN_CRYSTALFURNACEONBLOCK_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_ORESPAWN_CRYSTALFURNACEONBLOCK.get()
        ).build(null));
    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<ConvertedGuiBlockEntityOrespawnCrystalworkbenchblock>> BLOCK_ENTITY_ORESPAWN_CRYSTALWORKBENCHBLOCK_CONTAINER =
        BLOCK_ENTITY_TYPES.register("orespawn_crystalworkbenchblock_container", () -> BlockEntityType.Builder.of(
            (pos, state) -> new ConvertedGuiBlockEntityOrespawnCrystalworkbenchblock(ModBlockEntities.BLOCK_ENTITY_ORESPAWN_CRYSTALWORKBENCHBLOCK_CONTAINER.get(), pos, state),
            ModBlocks.BLOCK_ORESPAWN_CRYSTALWORKBENCHBLOCK.get()
        ).build(null));

    private ModBlockEntities() {}

    public static void register(IEventBus modEventBus) {
        BLOCK_ENTITY_TYPES.register(modEventBus);
    }
}
