package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LorePotionPolarizer extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("While in the hotbar, adjusts potion effects added to you."),
        Component.literal("Positive potion effects become 50% stronger and last 50% longer."),
        Component.literal("Negative potion effects become half as strong and last half as long.")
    );

    public LorePotionPolarizer(Item.Properties properties) {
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
