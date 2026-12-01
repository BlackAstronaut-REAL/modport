package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreTheApex extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Shoots piercing projectiles."),
        Component.literal("The projectile deals 60% Max Health Damage To Each Entity Hit upon hitting a block."),
        Component.literal("Add 30% Max Health Damage For Each Additional Entity Hit")
    );

    public LoreTheApex(Item.Properties properties) {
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
