package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreBrewOfForbiddenArts extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When drunk, grants you Plane-Split."),
        Component.literal("Your health pool is limited while Plane-Split."),
        Component.literal("Plane-Split grants a chance to dodge ANY damage."),
        Component.literal("Can select level of Plane-Split to grant.")
    );

    public LoreBrewOfForbiddenArts(Item.Properties properties) {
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
