package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreLifeReconfigurator extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Fires a projectile that destabilizes nearby life."),
        Component.literal("Nearby aggressive creatures into Lost Deviants."),
        Component.literal("Every 4 nearby creatures summon a Super-mutated Amalgam."),
        Component.literal("Excess creatures turn into Lost Deviants."),
        Component.literal("Destabilized creatures attack players hit by the projectile.")
    );

    public LoreLifeReconfigurator(Item.Properties properties) {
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
