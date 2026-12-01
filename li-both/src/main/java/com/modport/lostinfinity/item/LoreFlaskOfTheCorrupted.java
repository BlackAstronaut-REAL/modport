package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreFlaskOfTheCorrupted extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When taking max health damage that would kill you, activate this flask instead."),
        Component.literal("The flask does the following:"),
        Component.literal("Heal for 100% Maximum Life"),
        Component.literal("Grants Potion Affinity III"),
        Component.literal("Gives you Last Breath I and everything else nearby Blighted I."),
        Component.literal("If you already have Last Breath, increase the strength of both effects by 1."),
        Component.literal("You die if you go beyond Last Breath V.")
    );

    public LoreFlaskOfTheCorrupted(Item.Properties properties) {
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
