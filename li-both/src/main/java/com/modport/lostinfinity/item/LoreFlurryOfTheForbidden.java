package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreFlurryOfTheForbidden extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Shoots a projectile that explode on impact."),
        Component.literal("Deal damage to all entities within the explosion radius."),
        Component.literal("Deals 40% Max Health Damage + 30% For Each Additional Entity"),
        Component.literal("Shot Splits Into Several Copies After 1s in flight.")
    );

    public LoreFlurryOfTheForbidden(Item.Properties properties) {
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
