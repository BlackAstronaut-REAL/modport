package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreClayTerraformer extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Harvest Mode: Collects clay from active sea clay nodes."),
        Component.literal("Deploy Mode: Places sea clay at targeted location."),
        Component.literal("Right Click: Mode Action"),
        Component.literal("Shift-Right Click: Change Mode"),
        Component.literal("Stored Clay: stored_clay")
    );

    public LoreClayTerraformer(Item.Properties properties) {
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
