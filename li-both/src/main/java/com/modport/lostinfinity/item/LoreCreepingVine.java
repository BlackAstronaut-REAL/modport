package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreCreepingVine extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Shoots a projectile that explodes into pods on impact."),
        Component.literal("The pods travel curve randomly and are able to pass to terrain."),
        Component.literal("Each Pod Deals 75% Health True Damage"),
        Component.literal("Pods take 5 lives off of Multi-Life Creatures")
    );

    public LoreCreepingVine(Item.Properties properties) {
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
