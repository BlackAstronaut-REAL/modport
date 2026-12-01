package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreTheStarSoldier extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Shoots a projectile that creates a large explosion on impact."),
        Component.literal("Explosion deals 75% max health damage."),
        Component.literal("Can rocket jump using the explosion, gaining Adrenaline III.")
    );

    public LoreTheStarSoldier(Item.Properties properties) {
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
