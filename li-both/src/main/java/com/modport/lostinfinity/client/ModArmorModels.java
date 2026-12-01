package com.modport.lostinfinity.client;

import com.modport.lostinfinity.client.model.ConvertedModelArmorBionicVeggitron;
import com.modport.lostinfinity.client.model.ConvertedModelArmorBlightcyst;
import com.modport.lostinfinity.client.model.ConvertedModelArmorFiltrationMask;
import com.modport.lostinfinity.client.model.ConvertedModelArmorGraviterium;
import com.modport.lostinfinity.client.model.ConvertedModelArmorHeadguard;
import com.modport.lostinfinity.client.model.ConvertedModelArmorPlasmythic;
import com.modport.lostinfinity.client.model.ConvertedModelArmorSpectros;
import com.modport.lostinfinity.client.model.ConvertedModelArmorVampyreon;
import com.modport.lostinfinity.client.model.ConvertedModelArmorVitraliton;
import com.modport.lostinfinity.client.model.ConvertedModelArmorVitralitonPrime;
import com.modport.lostinfinity.NeoForgeMod;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.EntityRenderersEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModArmorModels {
    private ModArmorModels() {}

    @SubscribeEvent
    public static void registerLayerDefinitions(EntityRenderersEvent.RegisterLayerDefinitions event) {
        event.registerLayerDefinition(ConvertedModelArmorBionicVeggitron.LAYER_LOCATION, ConvertedModelArmorBionicVeggitron::createBodyLayer);
        event.registerLayerDefinition(ConvertedModelArmorBlightcyst.LAYER_LOCATION, ConvertedModelArmorBlightcyst::createBodyLayer);
        event.registerLayerDefinition(ConvertedModelArmorFiltrationMask.LAYER_LOCATION, ConvertedModelArmorFiltrationMask::createBodyLayer);
        event.registerLayerDefinition(ConvertedModelArmorGraviterium.LAYER_LOCATION, ConvertedModelArmorGraviterium::createBodyLayer);
        event.registerLayerDefinition(ConvertedModelArmorHeadguard.LAYER_LOCATION, ConvertedModelArmorHeadguard::createBodyLayer);
        event.registerLayerDefinition(ConvertedModelArmorPlasmythic.LAYER_LOCATION, ConvertedModelArmorPlasmythic::createBodyLayer);
        event.registerLayerDefinition(ConvertedModelArmorSpectros.LAYER_LOCATION, ConvertedModelArmorSpectros::createBodyLayer);
        event.registerLayerDefinition(ConvertedModelArmorVampyreon.LAYER_LOCATION, ConvertedModelArmorVampyreon::createBodyLayer);
        event.registerLayerDefinition(ConvertedModelArmorVitraliton.LAYER_LOCATION, ConvertedModelArmorVitraliton::createBodyLayer);
        event.registerLayerDefinition(ConvertedModelArmorVitralitonPrime.LAYER_LOCATION, ConvertedModelArmorVitralitonPrime::createBodyLayer);
    }
}
