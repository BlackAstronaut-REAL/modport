package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.core.Holder;
import net.minecraft.world.item.ArmorItem;
import net.minecraft.world.item.ArmorMaterial;
import net.minecraft.world.item.Item;

public final class LoreVitralitonPrimeChestplate extends ArmorItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Immune to Normal Hits.").withStyle(style -> style.withColor(ChatFormatting.GOLD)),
        Component.literal("2% Max HP Damage Reduction Per Piece").withStyle(style -> style.withColor(ChatFormatting.GREEN)),
        Component.literal("Set Bonuses:").withStyle(style -> style.withBold(true)),
        Component.literal("+22% Max HP Damage Reduction").withStyle(style -> style.withColor(ChatFormatting.GREEN)),
        Component.literal("Increased % Health Regeneration Based on Missing Health").withStyle(style -> style.withColor(ChatFormatting.GREEN)),
        Component.literal("75% Chance To Dodge (Infinity) Damage While On Full Life").withStyle(style -> style.withColor(ChatFormatting.AQUA)),
        Component.literal("While restoring life while below half health:").withStyle(style -> style.withItalic(true)),
        Component.literal("Rapidly restore cooldowns (prioritizing left to right) of items in your hotbar.").withStyle(style -> style.withColor(ChatFormatting.GOLD))
    );

    public LoreVitralitonPrimeChestplate(Holder<ArmorMaterial> material, ArmorItem.Type type, Item.Properties properties) {
        super(material, type, properties);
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
