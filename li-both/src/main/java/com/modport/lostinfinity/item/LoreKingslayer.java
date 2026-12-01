package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreKingslayer extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 200% Health True Damage if you currently have a higher health % than your target."),
        Component.literal("Otherwise, if you are above 50% life deal 50% Health True Damage"),
        Component.literal("Otherwise, deal 200% Max Health Damage")
    );

    public LoreKingslayer(Tier tier, Item.Properties properties) {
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
