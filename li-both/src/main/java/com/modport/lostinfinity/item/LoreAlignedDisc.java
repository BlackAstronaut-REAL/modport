package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreAlignedDisc extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Create a 4x4 of Rift Entangled Tile in the Overworld, then switch to the Infinite Murk and right-click the same Rift Entangled Tiles with a Power Analyzer")
    );

    public LoreAlignedDisc(Item.Properties properties) {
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
