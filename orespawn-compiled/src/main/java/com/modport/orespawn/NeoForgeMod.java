package com.modport.orespawn;

import com.modport.orespawn.registry.ModBlockEntities;
import com.modport.orespawn.registry.ModBlocks;
import com.modport.orespawn.registry.ModEntities;
import com.modport.orespawn.registry.ModItems;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.fml.common.Mod;
import com.modport.orespawn.entity.ModEntityAttributes;
import com.modport.orespawn.registry.ModMenus;

@Mod("orespawn")
public final class NeoForgeMod {
    public static final String MOD_ID = "orespawn";

    public NeoForgeMod(IEventBus modEventBus) {
        ModBlocks.register(modEventBus);
        ModItems.register(modEventBus);
        ModEntities.register(modEventBus);
        ModBlockEntities.register(modEventBus);
        modEventBus.addListener(ModEntityAttributes::createAttributes);
        ModMenus.register(modEventBus);
    }
}
