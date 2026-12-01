package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreDuskOfEternity extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Twin sword of the Dawn of Eternity."),
        Component.literal("Without its twins, the sword feels strangely heavier..."),
        Component.literal("You can feel their power resonating!"),
        Component.literal("Current mode: Hexcorum"),
        Component.literal("Main hand: Copy all negative effects to your target."),
        Component.literal("50% Health True Damage"),
        Component.literal("Off hand: When receiving a negative effect, cleanse a random negative effect you have."),
        Component.literal("Current mode: Sentinum"),
        Component.literal("Main hand: Send a shockwave behind your target and blast anything away."),
        Component.literal("75% Health True Damage To Target, 33% Health True Damage Shockwave"),
        Component.literal("Off hand: When damaged, destroy all nearby projectiles.")
    );

    public LoreDuskOfEternity(Tier tier, Item.Properties properties) {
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
