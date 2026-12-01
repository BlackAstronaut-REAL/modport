package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreOverchargedCell extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Obtained by right-clicking the Light Tile Game starter block and winning the mini-game then using a Supercharged Cell on the High Powered Charger in the Middle Labyrinth")
    );

    public LoreOverchargedCell(Item.Properties properties) {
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
