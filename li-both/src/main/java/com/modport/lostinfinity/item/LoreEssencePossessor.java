package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreEssencePossessor extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Binds up to 3 entities."),
        Component.literal("You can not be damaged by bound entities. The bind lasts 30 seconds."),
        Component.literal("Killing a bound unit gives you an essence charge, up to 10."),
        Component.literal("%d Essence storedessence")
    );

    public LoreEssencePossessor(Item.Properties properties) {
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
