package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreDawnOfEternity extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Twin sword of the Dusk of Eternity."),
        Component.literal("Without its twins, the sword feels strangely heavier..."),
        Component.literal("You can feel their power resonating!"),
        Component.literal("Current mode: Ascentrum"),
        Component.literal("Main hand: If your target is airborne. deals true damage."),
        Component.literal("Deals 150% Health Damage"),
        Component.literal("Off hand: 50% chance dodging (infinity) damage dealt by airborne enemies."),
        Component.literal("Current mode: Restorum"),
        Component.literal("Main hand: Restore all your health on hit."),
        Component.literal("Deal 50% Health True Damage"),
        Component.literal("Off hand: 50% chance to block max health damage, and restore all your health.")
    );

    public LoreDawnOfEternity(Tier tier, Item.Properties properties) {
        super(tier, properties);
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
