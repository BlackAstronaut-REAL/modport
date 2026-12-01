package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LorePhantomBlade extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 75% Max Health Damage"),
        Component.literal("Right click to teleport up to 20 blocks to an entity through walls."),
        Component.literal("Teleporting to an entity transfers ALL negative potion effects to them."),
        Component.literal("Teleporting deals 10% Max Health Damage per effect transferred.")
    );

    public LorePhantomBlade(Tier tier, Item.Properties properties) {
        super(tier, properties);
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
