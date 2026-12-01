package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreBladeOfTheConqueror extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 60% of target's health as True Damage."),
        Component.literal("Uses AOE ground slam attack."),
        Component.literal("Can toggle duality gravity combo instead, dealing 300% health as True Damage."),
        Component.literal("Special activatable abilities:"),
        Component.literal("Right Click: Dash"),
        Component.literal("Shift-Right Click: Warp nearby enemies in front of you."),
        Component.literal("True damage cannot be blocked or reflected.")
    );

    public LoreBladeOfTheConqueror(Tier tier, Item.Properties properties) {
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
