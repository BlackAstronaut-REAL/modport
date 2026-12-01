package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreFluxlantern extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Shift+Right Click: Mark a location and dimension for fluxation."),
        Component.literal("Shoot a projectile that fluxes players."),
        Component.literal("Fluxes hit players on melee hit."),
        Component.literal("Flux Marked:"),
        Component.literal("Dimension: flux_dimension_id"),
        Component.literal("X:flux_pos_x"),
        Component.literal("Y:flux_pos_y"),
        Component.literal("Z:flux_pos_z"),
        Component.literal("NO FLUX LOCATION SET")
    );

    public LoreFluxlantern(Item.Properties properties) {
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
