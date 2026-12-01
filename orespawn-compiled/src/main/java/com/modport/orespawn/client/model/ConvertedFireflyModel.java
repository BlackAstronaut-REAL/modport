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

public class ConvertedFireflyModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_firefly_model"), "main");
	private final ModelPart body;
	private final ModelPart wing_left;
	private final ModelPart wing_right;
	private final ModelPart head;
	private final ModelPart mouth;
	private final ModelPart eye_left;
	private final ModelPart eye_right;
	private final ModelPart front_leg_left_;
	private final ModelPart front_leg_right;
	private final ModelPart back_leg_left;
	private final ModelPart back_leg_right;
	private final ModelPart TailLight;

	public ConvertedFireflyModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.wing_left = root.getChild("wing_left");
		this.wing_right = root.getChild("wing_right");
		this.head = root.getChild("head");
		this.mouth = root.getChild("mouth");
		this.eye_left = root.getChild("eye_left");
		this.eye_right = root.getChild("eye_right");
		this.front_leg_left_ = root.getChild("front_leg_left_");
		this.front_leg_right = root.getChild("front_leg_right");
		this.back_leg_left = root.getChild("back_leg_left");
		this.back_leg_right = root.getChild("back_leg_right");
		this.TailLight = root.getChild("TailLight");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(38, 12).addBox(-3.0F, -3.0F, -3.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 9.0F, -1.0F));

		PartDefinition wing_left = partdefinition.addOrReplaceChild("wing_left",
				CubeListBuilder.create().texOffs(46, 0).addBox(0.0F, -6.0F, 0.0F, 0.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 6.0F, -2.0F, 0.0F, 0.0174533F, 0.6981317F));

		PartDefinition wing_right = partdefinition.addOrReplaceChild("wing_right",
				CubeListBuilder.create().texOffs(53, 0).addBox(0.0F, -6.0F, 0.0F, 0.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 6.0F, -2.0F, 0.0F, 0.0F, -0.6981317F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(3, 14).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 7.0F, -7.0F, 0.2230717F, 0.0F, 0.0F));

		PartDefinition mouth = partdefinition.addOrReplaceChild("mouth",
				CubeListBuilder.create().texOffs(26, 15).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 9.0F, -8.0F, 0.2117115F, 0.0F, 0.0F));

		PartDefinition eye_left = partdefinition.addOrReplaceChild("eye_left",
				CubeListBuilder.create().texOffs(18, 12).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 6.5F, -6.0F, 0.0174533F, 0.2602503F, -0.2230717F));

		PartDefinition eye_right = partdefinition.addOrReplaceChild("eye_right",
				CubeListBuilder.create().texOffs(18, 18).addBox(1.0F, -0.6F, -0.6F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 6.5F, -6.0F, 0.0F, -0.2602503F, 0.2230717F));

		PartDefinition front_leg_left_ = partdefinition.addOrReplaceChild("front_leg_left_",
				CubeListBuilder.create().texOffs(32, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 10.0F, -3.0F, -0.2792527F, 0.0F, -0.2792527F));

		PartDefinition front_leg_right = partdefinition.addOrReplaceChild("front_leg_right",
				CubeListBuilder.create().texOffs(22, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 10.0F, -3.0F, -0.2792527F, 0.0F, 0.2792527F));

		PartDefinition back_leg_left = partdefinition.addOrReplaceChild("back_leg_left",
				CubeListBuilder.create().texOffs(11, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 10.0F, -1.0F, 0.2792527F, 0.0F, -0.2792527F));

		PartDefinition back_leg_right = partdefinition.addOrReplaceChild("back_leg_right",
				CubeListBuilder.create().texOffs(2, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 10.0F, -1.0F, 0.2792527F, 0.0F, 0.2792527F));

		PartDefinition TailLight = partdefinition.addOrReplaceChild("TailLight",
				CubeListBuilder.create().texOffs(10, 27).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 6.0F, 1.0F));

		return LayerDefinition.create(meshdefinition, 64, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedFireflyModelAnimation.ConvertedFireflyModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("front_leg_left_").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("front_leg_right").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("back_leg_left").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("back_leg_right").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("TailLight").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_left.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_right.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye_left.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye_right.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.front_leg_left_.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.front_leg_right.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back_leg_left.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back_leg_right.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailLight.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
