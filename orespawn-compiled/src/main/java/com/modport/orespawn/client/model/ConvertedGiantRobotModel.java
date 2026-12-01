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

public class ConvertedGiantRobotModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_giant_robot_model"), "main");
	private final ModelPart Hip;
	private final ModelPart Thigh;
	private final ModelPart Shin;
	private final ModelPart Foot1;
	private final ModelPart Foot2;
	private final ModelPart Foot3;
	private final ModelPart Thigh2;
	private final ModelPart Thigh3;
	private final ModelPart Back1;
	private final ModelPart Back2;
	private final ModelPart Back3;
	private final ModelPart Shoulders;
	private final ModelPart Neck;
	private final ModelPart Head;
	private final ModelPart Arm1;
	private final ModelPart Arm2;
	private final ModelPart Arm3;
	private final ModelPart Knuckles;

	public ConvertedGiantRobotModel(ModelPart root) {
		this.root = root;
		this.Hip = root.getChild("Hip");
		this.Thigh = root.getChild("Thigh");
		this.Shin = root.getChild("Shin");
		this.Foot1 = root.getChild("Foot1");
		this.Foot2 = root.getChild("Foot2");
		this.Foot3 = root.getChild("Foot3");
		this.Thigh2 = root.getChild("Thigh2");
		this.Thigh3 = root.getChild("Thigh3");
		this.Back1 = root.getChild("Back1");
		this.Back2 = root.getChild("Back2");
		this.Back3 = root.getChild("Back3");
		this.Shoulders = root.getChild("Shoulders");
		this.Neck = root.getChild("Neck");
		this.Head = root.getChild("Head");
		this.Arm1 = root.getChild("Arm1");
		this.Arm2 = root.getChild("Arm2");
		this.Arm3 = root.getChild("Arm3");
		this.Knuckles = root.getChild("Knuckles");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Hip = partdefinition.addOrReplaceChild("Hip",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -15.0F, 8.0F, 8.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -60.0F, 0.0F));

		PartDefinition Thigh = partdefinition.addOrReplaceChild("Thigh",
				CubeListBuilder.create().texOffs(0, 115).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 43.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -58.0F, 0.0F));

		PartDefinition Shin = partdefinition.addOrReplaceChild("Shin",
				CubeListBuilder.create().texOffs(0, 167).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 43.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -18.0F, 0.0F));

		PartDefinition Foot1 = partdefinition.addOrReplaceChild("Foot1",
				CubeListBuilder.create().texOffs(0, 282).addBox(-7.0F, 38.0F, -11.0F, 14.0F, 4.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -18.0F, 0.0F));

		PartDefinition Foot2 = partdefinition.addOrReplaceChild("Foot2",
				CubeListBuilder.create().texOffs(0, 246).addBox(-6.0F, 19.0F, -8.0F, 12.0F, 19.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -18.0F, 0.0F));

		PartDefinition Foot3 = partdefinition.addOrReplaceChild("Foot3",
				CubeListBuilder.create().texOffs(0, 219).addBox(-5.0F, 5.0F, -5.0F, 10.0F, 14.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -18.0F, 0.0F));

		PartDefinition Thigh2 = partdefinition.addOrReplaceChild("Thigh2",
				CubeListBuilder.create().texOffs(0, 43).addBox(-7.0F, -8.0F, -7.0F, 14.0F, 24.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -58.0F, 0.0F));

		PartDefinition Thigh3 = partdefinition.addOrReplaceChild("Thigh3",
				CubeListBuilder.create().texOffs(0, 84).addBox(-5.0F, 16.0F, -5.0F, 10.0F, 17.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -58.0F, 0.0F));

		PartDefinition Back1 = partdefinition.addOrReplaceChild("Back1",
				CubeListBuilder.create().texOffs(125, 138).addBox(-4.0F, -20.0F, -4.0F, 8.0F, 24.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -60.0F, 0.0F));

		PartDefinition Back2 = partdefinition.addOrReplaceChild("Back2",
				CubeListBuilder.create().texOffs(125, 95).addBox(-13.0F, -42.0F, -10.0F, 26.0F, 24.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -60.0F, 0.0F));

		PartDefinition Back3 = partdefinition.addOrReplaceChild("Back3",
				CubeListBuilder.create().texOffs(125, 43).addBox(-17.0F, -68.0F, -13.0F, 34.0F, 26.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -60.0F, 0.0F));

		PartDefinition Shoulders = partdefinition.addOrReplaceChild("Shoulders",
				CubeListBuilder.create().texOffs(60, 200).addBox(-22.0F, -64.0F, -4.0F, 44.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -60.0F, 0.0F));

		PartDefinition Neck = partdefinition.addOrReplaceChild("Neck",
				CubeListBuilder.create().texOffs(125, 29).addBox(-4.0F, -70.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -60.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(127, 0).addBox(-7.0F, -82.0F, -7.0F, 14.0F, 12.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -60.0F, 0.0F));

		PartDefinition Arm1 = partdefinition.addOrReplaceChild("Arm1",
				CubeListBuilder.create().texOffs(77, 250).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 21.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(28.0F, -120.0F, 0.0F));

		PartDefinition Arm2 = partdefinition.addOrReplaceChild("Arm2",
				CubeListBuilder.create().texOffs(73, 300).addBox(-4.0F, 15.0F, -4.0F, 8.0F, 24.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(28.0F, -120.0F, 0.0F));

		PartDefinition Arm3 = partdefinition.addOrReplaceChild("Arm3",
				CubeListBuilder.create().texOffs(61, 350).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 33.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(28.0F, -81.0F, 0.0F));

		PartDefinition Knuckles = partdefinition.addOrReplaceChild("Knuckles",
				CubeListBuilder.create().texOffs(56, 400).addBox(-7.0F, 30.0F, -5.0F, 14.0F, 12.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(28.0F, -81.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 256, 512);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedGiantRobotModelAnimation.ConvertedGiantRobotModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedGiantRobotModelAnimation.ConvertedGiantRobotModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Hip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Thigh.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Foot1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Foot2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Foot3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Thigh2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Thigh3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Back1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Back2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Back3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shoulders.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Arm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Arm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Arm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Knuckles.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
