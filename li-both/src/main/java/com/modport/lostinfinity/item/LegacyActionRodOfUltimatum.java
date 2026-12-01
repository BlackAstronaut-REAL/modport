package com.modport.lostinfinity.item;

import java.util.List;
import java.util.Set;
import net.minecraft.ChatFormatting;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResultHolder;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.level.Level;

public final class LegacyActionRodOfUltimatum extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deviates creatures."),
        Component.literal("Super-mutates deviants."),
        Component.literal("Deviates powerful creatures when near a deviation energy source."),
        Component.literal("Teleporter teleporter_activeEnabledDisabled")
    );

    public LegacyActionRodOfUltimatum(Item.Properties properties) {
        super(properties);
    }

    @Override
    public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand) {
        ItemStack stack = player.getItemInHand(hand);
        if (!level.isClientSide() && player instanceof ServerPlayer serverPlayer) {
            String sourceDimension = serverPlayer.level().dimension().location().toString();
            if (sourceDimension.equals("lostinfinity:celestialvoid") == false) {
                ServerLevel destination = serverPlayer.serverLevel().getServer().getLevel(ResourceKey.create(Registries.DIMENSION, ResourceLocation.fromNamespaceAndPath("lostinfinity", "celestialvoid")));
                if (destination != null) {
                    serverPlayer.teleportTo(destination, 985.0D, 31.0D, 989.0D, Set.of(), serverPlayer.getYRot(), serverPlayer.getXRot());
                    return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());
                }
            }
            if (sourceDimension.equals("lostinfinity:celestialvoid") == true) {
                ServerLevel destination = serverPlayer.serverLevel().getServer().getLevel(Level.OVERWORLD);
                if (destination != null) {
                    serverPlayer.teleportTo(destination, serverPlayer.getX(), serverPlayer.getY(), serverPlayer.getZ(), Set.of(), serverPlayer.getYRot(), serverPlayer.getXRot());
                    return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());
                }
            }
        }
        return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());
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
