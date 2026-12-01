package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreGalaxyDragon extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Attract a Galaxy Dragon to be your loyal steed."),
        Component.literal("The dragon would risk its life to protect you from taking any damage."),
        Component.literal("Current mode: Cosmic Inferno"),
        Component.literal("Current mode: Fire Blast")
    );

    public LoreGalaxyDragon(Item.Properties properties) {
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
