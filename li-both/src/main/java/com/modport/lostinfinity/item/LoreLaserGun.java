package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LoreLaserGun extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("The Super-Mega-Ultimate Laser Gun"),
        Component.literal("Charges up a high damage, terrain-piercing laser."),
        Component.literal("Also Deals 50% Health True Damage"),
        Component.literal("Also takes off 50% of remaining lives from multi-life creatures (max 10)")
    );

    public LoreLaserGun(Item.Properties properties) {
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
