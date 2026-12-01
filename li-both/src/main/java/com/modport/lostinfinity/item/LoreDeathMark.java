package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreDeathMark extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("A powerful bow that marks enemies for death."),
        Component.literal("The projectile marks any enemies within 15 blocks of itself."),
        Component.literal("Upon Collision:"),
        Component.literal("Marked entities take 8% Health True Damage Per Marked Entity"),
        Component.literal("Darkborne, Aquatic")
    );

    public LoreDeathMark(Item.Properties properties) {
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
