package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreEndlessArmy extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("While in the hotbar, passively summon TnT-Strapped Zombies on targets."),
        Component.literal("Zombies deal 150% Max Health on Explosion Instead"),
        Component.literal("Can be turned off.")
    );

    public LoreEndlessArmy(Item.Properties properties) {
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
