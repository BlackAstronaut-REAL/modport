package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreTitanRing extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Throws out an unfolding, returning ring."),
        Component.literal("Can deploy as many rings as you can keep in the air."),
        Component.literal("Deals 50% Health True Damage"),
        Component.literal("Hits increase shock level on target, adding 25% Health True Damage per stack"),
        Component.literal("Can enable high velocity throws, throwing faster rings but dealing 30% less damage."),
        Component.literal("Aquatic, Darkborn")
    );

    public LoreTitanRing(Item.Properties properties) {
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
