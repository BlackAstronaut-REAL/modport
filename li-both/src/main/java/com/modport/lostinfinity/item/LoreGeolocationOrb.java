package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreGeolocationOrb extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Needs to be taken to 3 Geolocators in the Cartographer's Labyrinth"),
        Component.literal("Geolocators Remaining: geocount"),
        Component.literal("Next Geolocator Type: geolocator"),
        Component.literal("Obtained by right-clicking the Geolocator Core starter block with a Deviant Globe and winning the mini-game in the Top Labyrinth")
    );

    public LoreGeolocationOrb(Item.Properties properties) {
        super(properties);
    }

    @Override
    public void appendHoverText(
        ItemStack stack,
        Item.TooltipContext context,
        List<Component> tooltipComponents,
        TooltipFlag tooltipFlag
    ) {
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(LEGACY_LORE);
    }
}
