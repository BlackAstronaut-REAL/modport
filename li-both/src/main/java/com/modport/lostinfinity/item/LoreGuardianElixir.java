package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreGuardianElixir extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When drunk, grants the Ironheart buff."),
        Component.literal("When taking max health damage that would kill you, activate this elixir instead."),
        Component.literal("Ironheart grants immunity to max health damage.")
    );

    public LoreGuardianElixir(Item.Properties properties) {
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
