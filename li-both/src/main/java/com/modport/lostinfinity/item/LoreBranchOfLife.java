package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreBranchOfLife extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Permanently stores the DNA of fully super-mutated deviants."),
        Component.literal("Can summon new lifeforms from the list of stored deviants."),
        Component.literal("Use </setdeviant Name> to set the type of deviant summoned."),
        Component.literal("Summoning: currentdeviant"),
        Component.literal("Mutation Level: deviation_data")
    );

    public LoreBranchOfLife(Item.Properties properties) {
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
