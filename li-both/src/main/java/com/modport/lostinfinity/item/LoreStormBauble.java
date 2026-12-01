package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreStormBauble extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("While in the hotbar, if you've taken damage recently:"),
        Component.literal("Create storm bombs that deal 50% health true damage around you."),
        Component.literal("Push living entities away.")
    );

    public LoreStormBauble(Item.Properties properties) {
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
