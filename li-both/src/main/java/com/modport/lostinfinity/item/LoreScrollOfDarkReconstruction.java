package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreScrollOfDarkReconstruction extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("This scroll can be used within the Infinite Murk"),
        Component.literal("to summon a horrific, ancient terror."),
        Component.literal("Reagents: 6 Whispers")
    );

    public LoreScrollOfDarkReconstruction(Item.Properties properties) {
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
