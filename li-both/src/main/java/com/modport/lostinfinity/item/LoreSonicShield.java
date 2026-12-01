package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreSonicShield extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When held in your mainhand, reduces max health damage taken by 10%."),
        Component.literal("When below 33% health, reduce max health damage by 50% instead."),
        Component.literal("Provides immunity to sonic attacks.")
    );

    public LoreSonicShield(Item.Properties properties) {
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
