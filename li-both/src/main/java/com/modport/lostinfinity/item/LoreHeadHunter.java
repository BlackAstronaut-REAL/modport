package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreHeadHunter extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Shoot a bullet that travels in the 4th dimension."),
        Component.literal("While holding this gun, you can sense the location of other players."),
        Component.literal("Dimensional bullets deal 200% Health True Damage")
    );

    public LoreHeadHunter(Item.Properties properties) {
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
