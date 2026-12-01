package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreBombDeliveryDrone extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Take control of a bomb drone."),
        Component.literal("Dismounting the drone causes it to explode."),
        Component.literal("Deals 110% Health True Damage To Nearby Targets"),
        Component.literal("Detonating returns you to your starting position.")
    );

    public LoreBombDeliveryDrone(Item.Properties properties) {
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
