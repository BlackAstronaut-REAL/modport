package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreSuperShocker extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Shocks a target that you are looking at."),
        Component.literal("Increases level of shock if target is already shocked."),
        Component.literal("While AOE mode is enabled, spread shock in an area around target."),
        Component.literal("Radius of shock spread depends on target's number of shock stacks."),
        Component.literal("Deals (Single: 20%, AOE: 10%) Max Health Damage per stack of shock.")
    );

    public LoreSuperShocker(Item.Properties properties) {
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
