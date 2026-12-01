package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreUltimatumAnalyzerEmpty extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Use near the following all at once to charge this:"),
        Component.literal("Fully Super-mutated Vex"),
        Component.literal("Fully Super-mutated Stray"),
        Component.literal("Fully Super-mutated Creeper"),
        Component.literal("Fully Super-mutated Witch"),
        Component.literal("Fully Super-mutated Magma Cube"),
        Component.literal("Fully Super-mutated Slime Strider"),
        Component.literal("Fully Super-mutated Slime"),
        Component.literal("Fully Super-mutated Piglin"),
        Component.literal("Fully Super-mutated Skeleton"),
        Component.literal("Fully Super-mutated Llama")
    );

    public LoreUltimatumAnalyzerEmpty(Item.Properties properties) {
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
