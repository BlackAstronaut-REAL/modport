package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreBladeOfTheDead extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 20% Max Health Damage"),
        Component.literal("Right click to teleport up to 45 blocks to an entity."),
        Component.literal("Deal 33% Max Health Damage To Enemies Near The Trail"),
        Component.literal("On Arrival:"),
        Component.literal("Deal up to 75% Max Health Damage to Targeted Entity"),
        Component.literal("Damage based on distance travelled.")
    );

    public LoreBladeOfTheDead(Tier tier, Item.Properties properties) {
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
