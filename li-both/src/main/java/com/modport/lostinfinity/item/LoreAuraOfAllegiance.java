package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreAuraOfAllegiance extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Summon the Lost Infinity Stones to protect you."),
        Component.literal("Each use creates 2 more stones, up to 6 maximum."),
        Component.literal("While the stones are active, you take no Max Health and True damage, at the cost of losing 1 stone.")
    );

    public LoreAuraOfAllegiance(Item.Properties properties) {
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
