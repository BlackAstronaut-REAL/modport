package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LoreDeployableMortarCannon extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("A deployable cannon."),
        Component.literal("Mortar deals 100% Max Health Damage"),
        Component.literal("Mortar Applies Shattered III")
    );

    public LoreDeployableMortarCannon(Item.Properties properties) {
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
