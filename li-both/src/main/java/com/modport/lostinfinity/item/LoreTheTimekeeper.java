package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreTheTimekeeper extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Fires a round that explodes after some time."),
        Component.literal("(Applies Spontaneous Combustion)"),
        Component.literal("Shooting a target with a round in them increases the damage of the round.")
    );

    public LoreTheTimekeeper(Item.Properties properties) {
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
