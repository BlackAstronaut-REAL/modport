package com.modport.lostinfinity.item;

import java.util.List;
import java.util.function.Consumer;
import net.minecraft.core.Holder;
import net.minecraft.client.Minecraft;
import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.Model;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.ChatFormatting;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.item.ArmorItem;
import net.minecraft.world.item.ArmorMaterial;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import com.modport.lostinfinity.client.model.ConvertedModelArmorVitralitonPrime;
import net.neoforged.neoforge.client.extensions.common.IClientItemExtensions;

public final class CustomArmorVitralitonPrimeChestplate extends ArmorItem {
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

    public CustomArmorVitralitonPrimeChestplate(Holder<ArmorMaterial> material, ArmorItem.Type type, Item.Properties properties) {
        super(material, type, properties);
    }

    @Override
    public void initializeClient(Consumer<IClientItemExtensions> consumer) {
        consumer.accept(new IClientItemExtensions() {
            private ConvertedModelArmorVitralitonPrime<LivingEntity> animationModel;
            private HumanoidModel<LivingEntity> humanoidModel;

            @Override
            public HumanoidModel<?> getHumanoidArmorModel(
                LivingEntity livingEntity,
                ItemStack itemStack,
                EquipmentSlot equipmentSlot,
                HumanoidModel<?> original
            ) {
                if (this.humanoidModel == null) {
                    ModelPart root = Minecraft.getInstance().getEntityModels().bakeLayer(ConvertedModelArmorVitralitonPrime.LAYER_LOCATION);
                    this.animationModel = new ConvertedModelArmorVitralitonPrime<>(root);
                    this.humanoidModel = new HumanoidModel<>(root);
                }
                this.animationModel.setArmorSlot(equipmentSlot);
                this.applySlotVisibility(equipmentSlot);
                return this.humanoidModel;
            }

            // Legacy armor models attach all of a set's geometry to the biped parts and the
            // 1.7/1.12 item decided per slot which parts to show. NeoForge's pose copy does not
            // carry visibility over, so every slot would otherwise draw the whole set.
            private void applySlotVisibility(EquipmentSlot slot) {
                if (this.humanoidModel == null) {
                    return;
                }
                this.humanoidModel.head.visible = slot == EquipmentSlot.HEAD;
                // Legacy custom armor models hid bipedHeadwear (its default box samples
                // an unrelated region of the custom texture), so keep the hat off.
                this.humanoidModel.hat.visible = false;
                this.humanoidModel.body.visible = slot == EquipmentSlot.CHEST;
                this.humanoidModel.rightArm.visible = slot == EquipmentSlot.CHEST;
                this.humanoidModel.leftArm.visible = slot == EquipmentSlot.CHEST;
                this.humanoidModel.rightLeg.visible = slot == EquipmentSlot.LEGS || slot == EquipmentSlot.FEET;
                this.humanoidModel.leftLeg.visible = slot == EquipmentSlot.LEGS || slot == EquipmentSlot.FEET;
            }

            @Override
            public void setupModelAnimations(
                LivingEntity livingEntity,
                ItemStack itemStack,
                EquipmentSlot equipmentSlot,
                Model model,
                float limbSwing,
                float limbSwingAmount,
                float partialTick,
                float ageInTicks,
                float netHeadYaw,
                float headPitch
            ) {
                if (this.humanoidModel != null) {
                    this.applySlotVisibility(equipmentSlot);
                    this.humanoidModel.setupAnim(livingEntity, limbSwing, limbSwingAmount, ageInTicks, netHeadYaw, headPitch);
                }
                if (this.animationModel != null) {
                    this.animationModel.setArmorSlot(equipmentSlot);
                    this.animationModel.setupAnim(livingEntity, limbSwing, limbSwingAmount, ageInTicks, netHeadYaw, headPitch);
                }
            }
        });
    }

    @Override
    public void appendHoverText(ItemStack stack, Item.TooltipContext context, List<Component> tooltipComponents, TooltipFlag tooltipFlag) {
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(LEGACY_LORE);
    }

    
    @Override
    public ResourceLocation getArmorTexture(ItemStack stack, Entity entity, EquipmentSlot slot, ArmorMaterial.Layer layer, boolean innerModel) {
        return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/armor/prime/vitraliton_prime_armor_0.png");
    }

}
