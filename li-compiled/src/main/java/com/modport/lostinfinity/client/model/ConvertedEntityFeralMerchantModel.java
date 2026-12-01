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
import com.modport.lostinfinity.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedEntityFeralMerchantModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_feral_merchant_model"), "main");
	private final ModelPart body;
	private final ModelPart head;
	private final ModelPart lower_mouth;
	private final ModelPart upper_mouth;
	private final ModelPart RightArm;
	private final ModelPart arms_r1;
	private final ModelPart LeftArm;
	private final ModelPart arms_r2;
	private final ModelPart RightLeg;
	private final ModelPart LeftLeg;

	public ConvertedEntityFeralMerchantModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.head = this.body.getChild("head");
		this.lower_mouth = this.head.getChild("lower_mouth");
		this.upper_mouth = this.head.getChild("upper_mouth");
		this.RightArm = this.body.getChild("RightArm");
		this.arms_r1 = this.RightArm.getChild("arms_r1");
		this.LeftArm = this.body.getChild("LeftArm");
		this.arms_r2 = this.LeftArm.getChild("arms_r2");
		this.RightLeg = this.body.getChild("RightLeg");
		this.LeftLeg = this.body.getChild("LeftLeg");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 20).addBox(-4.0F, -24.0F, -3.0F, 8.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(0, 38).addBox(-4.0F, -24.0F, -3.0F, 8.0F, 18.0F, 6.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition head = body.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(30, 8).addBox(-1.0F, -16.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(24, 1).addBox(-1.5F, -19.0F, -1.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(37, 1).addBox(-1.5F, -15.0F, -1.5F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(37, 1).addBox(-1.5F, -13.0F, -1.5F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(39, 6).addBox(-4.0F, -10.0F, 0.0F, 8.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -24.0F, 0.0F));

		PartDefinition lower_mouth = head.addOrReplaceChild("lower_mouth",
				CubeListBuilder.create().texOffs(0, 11).addBox(-4.0F, -1.0F, -3.0F, 8.0F, 4.0F, 4.0F, new CubeDeformation(-0.1F)).texOffs(0, 11).addBox(2.0F, -2.0F, -2.7F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.1F)).texOffs(0, 11).addBox(1.0F, -2.0F, -2.7F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.1F)).texOffs(0, 11).addBox(-3.0F, -2.0F, -2.7F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.1F)).texOffs(0, 11).addBox(-2.0F, -2.0F, -2.7F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.1F)).texOffs(0, 11).addBox(-1.0F, -2.0F, -2.7F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.1F)).texOffs(0, 11).addBox(0.0F, -2.0F, -2.7F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.1F)), PartPose.offset(0.0F, -3.0F, -1.0F));

		PartDefinition upper_mouth = head.addOrReplaceChild("upper_mouth",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -5.0F, -4.0F, 8.0F, 6.0F, 4.0F, new CubeDeformation(-0.05F)).texOffs(0, 0).addBox(2.5F, 0.0F, -3.7F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.05F)).texOffs(0, 0).addBox(-3.5F, 0.0F, -3.7F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.05F)).texOffs(0, 0).addBox(-1.5F, 0.0F, -3.7F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.05F)).texOffs(0, 0).addBox(0.5F, 0.0F, -3.7F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.05F)), PartPose.offset(0.0F, -5.0F, 0.0F));

		PartDefinition RightArm = body.addOrReplaceChild("RightArm",
				CubeListBuilder.create().texOffs(44, 22).addBox(-4.0F, -1.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -23.0F, 0.0F));

		PartDefinition arms_r1 = RightArm.addOrReplaceChild("arms_r1",
				CubeListBuilder.create().texOffs(45, 47).addBox(-2.5F, 13.0F, -2.5F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(45, 35).addBox(-2.5F, 5.0F, -2.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 1.0F, 0.0F, 0.1745F, 0.0F, 0.0F));

		PartDefinition LeftArm = body.addOrReplaceChild("LeftArm",
				CubeListBuilder.create().texOffs(44, 22).mirror().addBox(0.0F, -1.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(4.0F, -23.0F, 0.0F));

		PartDefinition arms_r2 = LeftArm.addOrReplaceChild("arms_r2",
				CubeListBuilder.create().texOffs(45, 47).mirror().addBox(-0.5F, 13.0F, -2.5F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(45, 35).mirror().addBox(-0.5F, 5.0F, -2.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(1.0F, 1.0F, 0.0F, 0.1745F, 0.0F, 0.0F));

		PartDefinition RightLeg = body.addOrReplaceChild("RightLeg",
				CubeListBuilder.create().texOffs(0, 22).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, -12.0F, 0.0F));

		PartDefinition LeftLeg = body.addOrReplaceChild("LeftLeg",
				CubeListBuilder.create().texOffs(0, 22).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.0F, -12.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityFeralMerchantModelAnimation.ConvertedEntityFeralMerchantModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityFeralMerchantModelAnimation.ConvertedEntityFeralMerchantModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
