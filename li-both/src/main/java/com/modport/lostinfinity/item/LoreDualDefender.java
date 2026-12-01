package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreDualDefender extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Grants effects while held in offhand."),
        Component.literal("While on full life:"),
        Component.literal("Take 50% Reduced Max Health Damage"),
        Component.literal("Reflect 25% of Max Health Damage"),
        Component.literal("While not on full life:"),
        Component.literal("Take 10% Reduced Max Health Damage"),
        Component.literal("Reflect 125% of Max Health Damage")
    );

    public LoreDualDefender(Item.Properties properties) {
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
