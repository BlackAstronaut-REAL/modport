package com.modport.orespawn.client.model;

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
import com.modport.orespawn.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedGammaMetroidModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_gamma_metroid_model"), "main");
	private final ModelPart Shell3;
	private final ModelPart Shell4;
	private final ModelPart Head;
	private final ModelPart BeakUpper;
	private final ModelPart BeakLower;
	private final ModelPart LeftTusk;
	private final ModelPart MiddleTusk;
	private final ModelPart RightTusk;
	private final ModelPart LeftFrontUpperLeg;
	private final ModelPart LeftFrontLowerLeg;
	private final ModelPart LeftRearUpperLeg;
	private final ModelPart LeftRearLowerLeg;
	private final ModelPart RightFrontUpperLeg;
	private final ModelPart RightFrontLowerLeg;
	private final ModelPart RightRearUpperLeg;
	private final ModelPart RightRearLowerLeg;
	private final ModelPart Core;
	private final ModelPart Bellyinside;
	private final ModelPart Bellyoutside;
	private final ModelPart Shell1;
	private final ModelPart Shell2;

	public ConvertedGammaMetroidModel(ModelPart root) {
		this.root = root;
		this.Shell3 = root.getChild("Shell3");
		this.Shell4 = root.getChild("Shell4");
		this.Head = root.getChild("Head");
		this.BeakUpper = root.getChild("BeakUpper");
		this.BeakLower = root.getChild("BeakLower");
		this.LeftTusk = root.getChild("LeftTusk");
		this.MiddleTusk = root.getChild("MiddleTusk");
		this.RightTusk = root.getChild("RightTusk");
		this.LeftFrontUpperLeg = root.getChild("LeftFrontUpperLeg");
		this.LeftFrontLowerLeg = root.getChild("LeftFrontLowerLeg");
		this.LeftRearUpperLeg = root.getChild("LeftRearUpperLeg");
		this.LeftRearLowerLeg = root.getChild("LeftRearLowerLeg");
		this.RightFrontUpperLeg = root.getChild("RightFrontUpperLeg");
		this.RightFrontLowerLeg = root.getChild("RightFrontLowerLeg");
		this.RightRearUpperLeg = root.getChild("RightRearUpperLeg");
		this.RightRearLowerLeg = root.getChild("RightRearLowerLeg");
		this.Core = root.getChild("Core");
		this.Bellyinside = root.getChild("Bellyinside");
		this.Bellyoutside = root.getChild("Bellyoutside");
		this.Shell1 = root.getChild("Shell1");
		this.Shell2 = root.getChild("Shell2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Shell3 = partdefinition.addOrReplaceChild("Shell3",
				CubeListBuilder.create().texOffs(128, 0).addBox(-6.0F, -6.0F, 0.0F, 12.0F, 12.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 10.0F, -0.9599311F, 0.6283185F, 0.5235988F));

		PartDefinition Shell4 = partdefinition.addOrReplaceChild("Shell4",
				CubeListBuilder.create().texOffs(48, 34).addBox(0.0F, 0.0F, 0.0F, 6.0F, 6.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 9.0F, 13.0F, -0.2792527F, 0.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(48, 48).addBox(0.0F, 0.0F, 0.0F, 16.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, -1.0F, -11.0F));

		PartDefinition BeakUpper = partdefinition.addOrReplaceChild("BeakUpper",
				CubeListBuilder.create().texOffs(114, 44).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, -11.0F, 0.1047198F, 0.7853982F, 0.1047198F));

		PartDefinition BeakLower = partdefinition.addOrReplaceChild("BeakLower",
				CubeListBuilder.create().texOffs(120, 54).addBox(-1.5F, 0.0F, -1.5F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.0F, -12.0F, 0.1396263F, 0.7853982F, 0.1396263F));

		PartDefinition LeftTusk = partdefinition.addOrReplaceChild("LeftTusk",
				CubeListBuilder.create().texOffs(76, 50).addBox(0.0F, 0.0F, -12.0F, 2.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 6.0F, -10.0F, 0.1047198F, 0.0872665F, 0.0F));

		PartDefinition MiddleTusk = partdefinition.addOrReplaceChild("MiddleTusk",
				CubeListBuilder.create().texOffs(76, 50).addBox(-1.0F, 0.0F, -12.0F, 2.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, -10.0F, 0.122173F, 0.0F, 0.0F));

		PartDefinition RightTusk = partdefinition.addOrReplaceChild("RightTusk",
				CubeListBuilder.create().texOffs(76, 50).addBox(-2.0F, 0.0F, -12.0F, 2.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 6.0F, -10.0F, 0.1047198F, -0.0872665F, 0.0F));

		PartDefinition LeftFrontUpperLeg = partdefinition.addOrReplaceChild("LeftFrontUpperLeg",
				CubeListBuilder.create().texOffs(64, 0).addBox(0.0F, 0.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 8.0F, -2.0F, -0.1745329F, 0.0F, -0.6632251F));

		PartDefinition LeftFrontLowerLeg = partdefinition.addOrReplaceChild("LeftFrontLowerLeg",
				CubeListBuilder.create().texOffs(48, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, 13.0F, -3.5F, -0.2617994F, 0.1396263F, 0.0F));

		PartDefinition LeftRearUpperLeg = partdefinition.addOrReplaceChild("LeftRearUpperLeg",
				CubeListBuilder.create().texOffs(64, 0).addBox(-1.0F, 0.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 9.0F, 7.0F, 0.1745329F, 0.0F, -0.8203047F));

		PartDefinition LeftRearLowerLeg = partdefinition.addOrReplaceChild("LeftRearLowerLeg",
				CubeListBuilder.create().texOffs(48, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, 14.0F, 8.5F, 0.3141593F, -0.1570796F, -0.2792527F));

		PartDefinition RightFrontUpperLeg = partdefinition.addOrReplaceChild("RightFrontUpperLeg",
				CubeListBuilder.create().texOffs(64, 0).addBox(-3.0F, 0.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 8.0F, -2.0F, -0.1745329F, 0.0F, 0.6632251F));

		PartDefinition RightFrontLowerLeg = partdefinition.addOrReplaceChild("RightFrontLowerLeg",
				CubeListBuilder.create().texOffs(48, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, 13.0F, -3.5F, -0.2617994F, -0.1396263F, 0.0F));

		PartDefinition RightRearUpperLeg = partdefinition.addOrReplaceChild("RightRearUpperLeg",
				CubeListBuilder.create().texOffs(64, 0).addBox(-2.0F, 0.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 9.0F, 7.0F, 0.1745329F, 0.0F, 0.8203047F));

		PartDefinition RightRearLowerLeg = partdefinition.addOrReplaceChild("RightRearLowerLeg",
				CubeListBuilder.create().texOffs(48, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, 14.0F, 8.5F, 0.3141593F, 0.1570796F, 0.2792527F));

		PartDefinition Core = partdefinition.addOrReplaceChild("Core",
				CubeListBuilder.create().texOffs(82, 33).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 3.0F, -0.122173F, 0.0F, 0.0F));

		PartDefinition Bellyinside = partdefinition.addOrReplaceChild("Bellyinside",
				CubeListBuilder.create().texOffs(150, 3).addBox(-8.0F, -1.0F, -8.0F, 16.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 2.0F, -0.122173F, 0.0F, 0.0F));

		PartDefinition Bellyoutside = partdefinition.addOrReplaceChild("Bellyoutside",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -6.0F, -8.0F, 16.0F, 14.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 2.0F, -0.122173F, 0.0F, 0.0F));

		PartDefinition Shell1 = partdefinition.addOrReplaceChild("Shell1",
				CubeListBuilder.create().texOffs(64, 0).addBox(-10.0F, -10.0F, 2.0F, 19.0F, 19.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.0F, -7.0F, 0.0F, 0.0F, 0.7853982F));

		PartDefinition Shell2 = partdefinition.addOrReplaceChild("Shell2",
				CubeListBuilder.create().texOffs(0, 30).addBox(-9.0F, -9.0F, 0.0F, 16.0F, 16.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.5F, 5.0F, -0.5235988F, 0.3665191F, 0.715585F));

		return LayerDefinition.create(meshdefinition, 256, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedGammaMetroidModelAnimation.ConvertedGammaMetroidModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedGammaMetroidModelAnimation.ConvertedGammaMetroidModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Shell3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shell4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BeakUpper.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BeakLower.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftTusk.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.MiddleTusk.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightTusk.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftFrontUpperLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftFrontLowerLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftRearUpperLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftRearLowerLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightFrontUpperLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightFrontLowerLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightRearUpperLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightRearLowerLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Core.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Bellyinside.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Bellyoutside.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shell1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shell2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
