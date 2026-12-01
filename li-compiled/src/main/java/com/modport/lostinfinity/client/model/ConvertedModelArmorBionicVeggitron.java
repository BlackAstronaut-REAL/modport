package com.modport.lostinfinity.client.model;

import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexConsumer;
import com.mojang.math.Axis;
import net.minecraft.client.animation.KeyframeAnimations;
import net.minecraft.client.model.HierarchicalModel;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import net.minecraft.client.model.geom.builders.CubeListBuilder;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.model.geom.builders.MeshDefinition;
import net.minecraft.client.model.geom.builders.PartDefinition;
import net.minecraft.client.model.geom.PartPose;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.Mth;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EquipmentSlot;
import com.modport.lostinfinity.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedModelArmorBionicVeggitron<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_model_armor_bionic_veggitron"), "main");
	private final ModelPart field_78116_c;
	private final ModelPart field_178720_f;
	private final ModelPart field_78115_e;
	private final ModelPart field_178723_h;
	private final ModelPart field_178724_i;
	private final ModelPart field_178721_j;
	private final ModelPart field_178722_k;
	private final ModelPart BodyLayer_r1;
	private final ModelPart BodyLayer_r2;
	private final ModelPart WingL;
	private final ModelPart WingLSub;
	private final ModelPart WingR;
	private final ModelPart WingRSub;

	public ConvertedModelArmorBionicVeggitron(ModelPart root) {
		this.root = root;
		this.field_78116_c = root.getChild("head").getChild("head");
		this.field_178720_f = root.getChild("hat");
		this.field_78115_e = root.getChild("body").getChild("body");
		this.field_178723_h = root.getChild("right_arm").getChild("right_arm");
		this.field_178724_i = root.getChild("left_arm").getChild("left_arm");
		this.field_178721_j = root.getChild("right_leg").getChild("right_leg");
		this.field_178722_k = root.getChild("left_leg").getChild("left_leg");
		this.BodyLayer_r1 = this.field_78115_e.getChild("BodyLayer_r1");
		this.BodyLayer_r2 = this.field_78115_e.getChild("BodyLayer_r2");
		this.WingL = this.field_78115_e.getChild("WingL");
		this.WingLSub = this.WingL.getChild("WingLSub");
		this.WingR = this.field_78115_e.getChild("WingR");
		this.WingRSub = this.WingR.getChild("WingRSub");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();
		PartDefinition bridgeHeadAnchor = partdefinition.addOrReplaceChild("head", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeHatAnchor = partdefinition.addOrReplaceChild("hat", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeBodyAnchor = partdefinition.addOrReplaceChild("body", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeRightArmAnchor = partdefinition.addOrReplaceChild("right_arm", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeLeftArmAnchor = partdefinition.addOrReplaceChild("left_arm", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeRightLegAnchor = partdefinition.addOrReplaceChild("right_leg", CubeListBuilder.create(), PartPose.ZERO);
		PartDefinition bridgeLeftLegAnchor = partdefinition.addOrReplaceChild("left_leg", CubeListBuilder.create(), PartPose.ZERO);

		PartDefinition field_78116_c = bridgeHeadAnchor.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(64, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.6F)).texOffs(118, 20).addBox(-2.0F, -7.0F, -5.0F, 4.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(103, 21).addBox(-3.0F, -8.0F, -5.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(122, 28).addBox(3.0F, -7.0F, -5.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(112, 27).addBox(4.0F, -7.0F, -4.5F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(88, 21).addBox(4.0F, -4.0F, -4.5F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(122, 31).addBox(3.0F, -4.0F, -5.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(122, 28).mirror().addBox(-5.0F, -7.0F, -5.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(112, 27).mirror().addBox(-5.0F, -7.0F, -4.5F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(88, 21).mirror().addBox(-5.0F, -4.0F, -4.5F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(122, 31).mirror().addBox(-5.0F, -4.0F, -5.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(103, 24).addBox(-3.0F, -3.0F, -5.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(98, 21).addBox(2.0F, -7.0F, -5.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(98, 21).mirror().addBox(-3.0F, -7.0F, -5.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(96, 10).addBox(-4.0F, -9.5F, -4.0F, 8.0F, 1.0F, 8.0F, new CubeDeformation(0.4F)).texOffs(96, 0).addBox(-4.0F, -10.5F, -4.0F, 8.0F, 1.0F, 8.0F, new CubeDeformation(0.1F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178720_f = partdefinition.addOrReplaceChild("hat",
				CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_78115_e = bridgeBodyAnchor.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178723_h = bridgeRightArmAnchor.addOrReplaceChild("right_arm",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(69, 55).mirror().addBox(-3.0F, 3.0F, -2.0F, 4.0F, 5.0F, 4.0F, new CubeDeformation(0.25F)).mirror(false).texOffs(73, 46).mirror().addBox(-3.2F, 3.5F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.3F)).mirror(false).texOffs(48, 54).mirror().addBox(-4.0F, -2.5F, -2.5F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.25F)).mirror(false).texOffs(68, 43).mirror().addBox(-5.0F, -3.2F, 1.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(68, 43).mirror().addBox(-5.0F, -3.2F, -2.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(68, 43).mirror().addBox(-5.0F, -3.2F, -1.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(68, 43).mirror().addBox(-5.0F, -3.2F, 0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(68, 43).mirror().addBox(-5.0F, -3.2F, -0.5F, 6.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178724_i = bridgeLeftArmAnchor.addOrReplaceChild("left_arm",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(69, 55).addBox(-1.0F, 3.0F, -2.0F, 4.0F, 5.0F, 4.0F, new CubeDeformation(0.25F)).texOffs(73, 46).addBox(-0.8F, 3.5F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.3F)).texOffs(48, 54).addBox(-1.0F, -2.5F, -2.5F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.25F)).texOffs(54, 42).addBox(0.5F, -2.7F, -3.0F, 3.0F, 5.0F, 6.0F, new CubeDeformation(0.25F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178721_j = bridgeRightLegAnchor.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 48).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.25F)).mirror(false).texOffs(0, 36).mirror().addBox(-2.2F, 6.0F, -2.2F, 4.0F, 5.0F, 4.0F, new CubeDeformation(0.25F)).mirror(false).texOffs(42, 39).mirror().addBox(-2.0F, 2.0F, -3.0F, 4.0F, 3.0F, 1.0F, new CubeDeformation(0.24F)).mirror(false).texOffs(41, 50).mirror().addBox(-2.0F, -1.0F, -4.0F, 4.0F, 3.0F, 2.0F, new CubeDeformation(0.23F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178722_k = bridgeLeftLegAnchor.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 48).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.25F)).texOffs(0, 36).addBox(-1.8F, 6.0F, -2.2F, 4.0F, 5.0F, 4.0F, new CubeDeformation(0.25F)).texOffs(42, 39).addBox(-2.0F, 2.0F, -3.0F, 4.0F, 3.0F, 1.0F, new CubeDeformation(0.24F)).texOffs(41, 50).addBox(-2.0F, -1.0F, -4.0F, 4.0F, 3.0F, 2.0F, new CubeDeformation(0.23F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition BodyLayer_r1 = field_78115_e.addOrReplaceChild("BodyLayer_r1",
				CubeListBuilder.create().texOffs(85, 43).addBox(-2.5F, -5.0F, 1.3F, 5.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(116, 38).addBox(-2.0F, -7.0F, 1.2F, 4.0F, 6.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(16, 36).addBox(-4.0F, -6.0F, -6.0F, 8.0F, 4.0F, 8.0F, new CubeDeformation(0.3F)), PartPose.offsetAndRotation(0.0F, 14.0F, 0.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition BodyLayer_r2 = field_78115_e.addOrReplaceChild("BodyLayer_r2",
				CubeListBuilder.create().texOffs(85, 43).addBox(-2.5F, -4.0F, 2.8F, 5.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(85, 43).addBox(-2.5F, -1.0F, 2.8F, 5.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(98, 34).mirror().addBox(3.5F, -4.0F, -5.0F, 2.0F, 2.0F, 7.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(82, 17).mirror().addBox(1.5F, -4.0F, -6.0F, 4.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(98, 34).mirror().addBox(3.5F, 2.0F, -5.0F, 2.0F, 2.0F, 7.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(98, 34).mirror().addBox(3.5F, -1.0F, -5.0F, 2.0F, 2.0F, 7.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(82, 17).mirror().addBox(1.5F, -1.0F, -6.0F, 4.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(104, 28).mirror().addBox(0.5F, 2.0F, -6.0F, 5.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false).texOffs(98, 34).addBox(-5.5F, 2.0F, -5.0F, 2.0F, 2.0F, 7.0F, new CubeDeformation(-0.5F)).texOffs(98, 34).addBox(-5.5F, -1.0F, -5.0F, 2.0F, 2.0F, 7.0F, new CubeDeformation(-0.5F)).texOffs(98, 34).addBox(-5.5F, -4.0F, -5.0F, 2.0F, 2.0F, 7.0F, new CubeDeformation(-0.5F)).texOffs(82, 17).addBox(-5.5F, -4.0F, -6.0F, 4.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(82, 17).addBox(-5.5F, -1.0F, -6.0F, 4.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(104, 28).addBox(-5.5F, 2.0F, -6.0F, 5.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(85, 43).addBox(-2.5F, 2.0F, 2.8F, 5.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(116, 47).addBox(-2.0F, -5.0999999F, 2.7F, 4.0F, 10.0F, 2.0F, new CubeDeformation(-0.5F)).texOffs(16, 48).addBox(-4.0F, -4.0F, -4.5F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)), PartPose.offsetAndRotation(0.0F, 4.0F, 0.0F, -0.0873F, 0.0F, 0.0F));

		PartDefinition WingL = field_78115_e.addOrReplaceChild("WingL",
				CubeListBuilder.create().texOffs(68, 18).addBox(-1.5F, -1.0F, 3.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.2F)).texOffs(68, 25).addBox(-1.5F, -1.0F, 0.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.5F)), PartPose.offset(3.0F, 1.0F, 3.0F));

		PartDefinition WingLSub = WingL.addOrReplaceChild("WingLSub",
				CubeListBuilder.create().texOffs(64, 16).addBox(-0.5F, -5.0F, 1.0F, 1.0F, 10.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(86, 49).addBox(-0.5F, 0.0F, -8.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).texOffs(88, 45).addBox(-1.5F, -6.0F, -1.0F, 2.0F, 1.0F, 18.0F, new CubeDeformation(0.0F)).texOffs(97, 48).addBox(-1.5F, -5.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 7.0F));

		PartDefinition WingR = field_78115_e.addOrReplaceChild("WingR",
				CubeListBuilder.create().texOffs(68, 18).mirror().addBox(-0.5F, -1.0F, 3.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.2F)).mirror(false).texOffs(68, 25).mirror().addBox(-0.5F, -1.0F, 0.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.5F)).mirror(false), PartPose.offset(-3.0F, 1.0F, 3.0F));

		PartDefinition WingRSub = WingR.addOrReplaceChild("WingRSub",
				CubeListBuilder.create().texOffs(64, 16).mirror().addBox(-0.5F, -5.0F, 1.0F, 1.0F, 10.0F, 16.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(86, 49).mirror().addBox(-0.5F, 0.0F, -8.0F, 1.0F, 5.0F, 9.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(88, 45).mirror().addBox(-0.5F, -6.0F, -1.0F, 2.0F, 1.0F, 18.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(97, 48).mirror().addBox(-0.5F, -5.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 7.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.field_78116_c.resetPose();
		this.field_178720_f.resetPose();
		this.field_78115_e.resetPose();
		this.field_178723_h.resetPose();
		this.field_178724_i.resetPose();
		this.field_178721_j.resetPose();
		this.field_178722_k.resetPose();
		this.BodyLayer_r1.resetPose();
		this.BodyLayer_r2.resetPose();
		this.WingL.resetPose();
		this.WingLSub.resetPose();
		this.WingR.resetPose();
		this.WingRSub.resetPose();
		KeyframeAnimations.animate(this, ConvertedModelArmorBionicVeggitronAnimation.ConvertedModelArmorBionicVeggitronIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("right_arm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("left_arm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("right_leg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("left_leg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.field_78116_c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178720_f.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_78115_e.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178723_h.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178724_i.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178721_j.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178722_k.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
	public void setArmorSlot(EquipmentSlot equipmentSlot) {
         		// HumanoidArmorLayer controls visibility on the seven vanilla anchor parts.
         		// Keep nested custom geometry visible; filtering it again here hides shared-set helmets.
         	}

}
