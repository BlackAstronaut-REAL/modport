package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LorePowerPuncher extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Dashes where you are looking towards."),
        Component.literal("Dashing past entities steals their buffs."),
        Component.literal("Deal 20% Health True Damage Per Buff Stolen"),
        Component.literal("Dashes close nearby dimensional anomalies.")
    );

    public LorePowerPuncher(Item.Properties properties) {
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
