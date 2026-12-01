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

public class ConvertedUrchinModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_urchin_model"), "main");
	private final ModelPart if1;
	private final ModelPart if2;
	private final ModelPart if3;
	private final ModelPart if4;
	private final ModelPart of1;
	private final ModelPart of2;
	private final ModelPart of3;
	private final ModelPart of4;
	private final ModelPart center;
	private final ModelPart tis1;
	private final ModelPart tis2;
	private final ModelPart tis3;
	private final ModelPart tis4;
	private final ModelPart tos1;
	private final ModelPart tos2;
	private final ModelPart tos3;
	private final ModelPart tos4;

	public ConvertedUrchinModel(ModelPart root) {
		this.root = root;
		this.if1 = root.getChild("if1");
		this.if2 = root.getChild("if2");
		this.if3 = root.getChild("if3");
		this.if4 = root.getChild("if4");
		this.of1 = root.getChild("of1");
		this.of2 = root.getChild("of2");
		this.of3 = root.getChild("of3");
		this.of4 = root.getChild("of4");
		this.center = root.getChild("center");
		this.tis1 = root.getChild("tis1");
		this.tis2 = root.getChild("tis2");
		this.tis3 = root.getChild("tis3");
		this.tis4 = root.getChild("tis4");
		this.tos1 = root.getChild("tos1");
		this.tos2 = root.getChild("tos2");
		this.tos3 = root.getChild("tos3");
		this.tos4 = root.getChild("tos4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition if1 = partdefinition.addOrReplaceChild("if1",
				CubeListBuilder.create().texOffs(0, 35).addBox(0.0F, 0.0F, 0.0F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition if2 = partdefinition.addOrReplaceChild("if2",
				CubeListBuilder.create().texOffs(5, 35).addBox(0.0F, 0.0F, 0.0F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 0.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition if3 = partdefinition.addOrReplaceChild("if3",
				CubeListBuilder.create().texOffs(10, 35).addBox(0.0F, 0.0F, 0.0F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 0.0F, 0.0F, 0.0F, 0.2617994F));

		PartDefinition if4 = partdefinition.addOrReplaceChild("if4",
				CubeListBuilder.create().texOffs(15, 35).addBox(0.0F, 0.0F, 0.0F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 0.0F, 0.0F, 0.0F, -0.2617994F));

		PartDefinition of1 = partdefinition.addOrReplaceChild("of1",
				CubeListBuilder.create().texOffs(0, 45).addBox(0.0F, 0.0F, 0.0F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 16.0F, 0.0F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition of2 = partdefinition.addOrReplaceChild("of2",
				CubeListBuilder.create().texOffs(5, 45).addBox(0.0F, 0.0F, 0.0F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 16.0F, 0.0F, 0.0F, 0.0F, 0.5235988F));

		PartDefinition of3 = partdefinition.addOrReplaceChild("of3",
				CubeListBuilder.create().texOffs(10, 45).addBox(0.0F, 0.0F, 0.0F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, -2.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition of4 = partdefinition.addOrReplaceChild("of4",
				CubeListBuilder.create().texOffs(15, 45).addBox(0.0F, 0.0F, 0.0F, 1.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 2.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition center = partdefinition.addOrReplaceChild("center",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -30.0F, 0.0F, 1.0F, 30.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition tis1 = partdefinition.addOrReplaceChild("tis1",
				CubeListBuilder.create().texOffs(25, 0).addBox(0.0F, -25.0F, 0.0F, 1.0F, 25.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition tis2 = partdefinition.addOrReplaceChild("tis2",
				CubeListBuilder.create().texOffs(30, 0).addBox(0.0F, -25.0F, 0.0F, 1.0F, 25.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 0.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition tis3 = partdefinition.addOrReplaceChild("tis3",
				CubeListBuilder.create().texOffs(35, 0).addBox(0.0F, -25.0F, 0.0F, 1.0F, 25.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 0.0F, 0.0F, 0.0F, 0.2617994F));

		PartDefinition tis4 = partdefinition.addOrReplaceChild("tis4",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, -25.0F, 0.0F, 1.0F, 25.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 0.0F, 0.0F, 0.0F, -0.2617994F));

		PartDefinition tos1 = partdefinition.addOrReplaceChild("tos1",
				CubeListBuilder.create().texOffs(5, 0).addBox(0.0F, -20.0F, 0.0F, 1.0F, 20.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 2.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition tos2 = partdefinition.addOrReplaceChild("tos2",
				CubeListBuilder.create().texOffs(10, 0).addBox(-2.0F, -20.0F, 0.0F, 1.0F, 20.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 0.0F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition tos3 = partdefinition.addOrReplaceChild("tos3",
				CubeListBuilder.create().texOffs(15, 0).addBox(0.0F, -20.0F, 0.0F, 1.0F, 20.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 16.0F, 0.0F, 0.0F, 0.0F, 0.5235988F));

		PartDefinition tos4 = partdefinition.addOrReplaceChild("tos4",
				CubeListBuilder.create().texOffs(20, 0).addBox(0.0F, -20.0F, 0.0F, 1.0F, 20.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, -2.0F, 0.5235988F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedUrchinModelAnimation.ConvertedUrchinModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedUrchinModelAnimation.ConvertedUrchinModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.if1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.if2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.if3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.if4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.of1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.of2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.of3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.of4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.center.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tis1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tis2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tis3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tis4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tos1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tos2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tos3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tos4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
