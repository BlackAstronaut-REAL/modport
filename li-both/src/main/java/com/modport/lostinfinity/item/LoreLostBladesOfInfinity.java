package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LoreLostBladesOfInfinity extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Summons the Blades of Infinity to fight alongside you."),
        Component.literal("Each blade deals 20% Max Health Damage every 0.4 seconds."),
        Component.literal("Current Mode: Standby"),
        Component.literal("Your blades would not attack anything."),
        Component.literal("Current Mode: Reactive"),
        Component.literal("Your blades would attack anything that damaged you."),
        Component.literal("Current Mode: Targeted"),
        Component.literal("Your blades would attack your target."),
        Component.literal("Current Mode: Genocide"),
        Component.literal("Your blades would search and destroy anything within 24 blocks."),
        Component.literal("Aquatic")
    );

    public LoreLostBladesOfInfinity(Item.Properties properties) {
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
