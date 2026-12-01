package com.modport.lostinfinity;

import com.modport.lostinfinity.worldgen.LegacyGridChunkGenerator;

import com.modport.lostinfinity.registry.ModBlockEntities;
import com.modport.lostinfinity.registry.ModBlocks;
import com.modport.lostinfinity.registry.ModEntities;
import com.modport.lostinfinity.registry.ModItems;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.fml.common.Mod;
import com.modport.lostinfinity.registry.ModArmorMaterials;
import com.modport.lostinfinity.entity.ModEntityAttributes;
import com.modport.lostinfinity.registry.ModMenus;

@Mod("lostinfinity")
public final class NeoForgeMod {
    public static final String MOD_ID = "lostinfinity";

    public NeoForgeMod(IEventBus modEventBus) {
        LegacyGridChunkGenerator.register(modEventBus);
        ModBlocks.register(modEventBus);
        ModArmorMaterials.register(modEventBus);
        ModItems.register(modEventBus);
        ModEntities.register(modEventBus);
        ModBlockEntities.register(modEventBus);
        modEventBus.addListener(ModEntityAttributes::createAttributes);
        ModMenus.register(modEventBus);
    }
}
