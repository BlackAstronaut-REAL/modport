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

public class ConvertedEntityGlochipperModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_glochipper_model"), "main");
	private final ModelPart mainbody_r1;
	private final ModelPart mainbody_r2;
	private final ModelPart wing_right;
	private final ModelPart cube_r1;
	private final ModelPart wing_left;
	private final ModelPart cube_r2;
	private final ModelPart leg_right;
	private final ModelPart cube_r3;
	private final ModelPart leg_left;
	private final ModelPart cube_r4;
	private final ModelPart arm_right;
	private final ModelPart cube_r5;
	private final ModelPart arm_right2;
	private final ModelPart cube_r6;
	private final ModelPart arm_left;
	private final ModelPart cube_r7;
	private final ModelPart arm_left2;
	private final ModelPart cube_r8;
	private final ModelPart head;

	public ConvertedEntityGlochipperModel(ModelPart root) {
		this.root = root;
		this.mainbody_r1 = root.getChild("mainbody_r1");
		this.mainbody_r2 = root.getChild("mainbody_r2");
		this.wing_right = root.getChild("wing_right");
		this.cube_r1 = this.wing_right.getChild("cube_r1");
		this.wing_left = root.getChild("wing_left");
		this.cube_r2 = this.wing_left.getChild("cube_r2");
		this.leg_right = root.getChild("leg_right");
		this.cube_r3 = this.leg_right.getChild("cube_r3");
		this.leg_left = root.getChild("leg_left");
		this.cube_r4 = this.leg_left.getChild("cube_r4");
		this.arm_right = root.getChild("arm_right");
		this.cube_r5 = this.arm_right.getChild("cube_r5");
		this.arm_right2 = root.getChild("arm_right2");
		this.cube_r6 = this.arm_right2.getChild("cube_r6");
		this.arm_left = root.getChild("arm_left");
		this.cube_r7 = this.arm_left.getChild("cube_r7");
		this.arm_left2 = root.getChild("arm_left2");
		this.cube_r8 = this.arm_left2.getChild("cube_r8");
		this.head = root.getChild("head");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition mainbody_r1 = partdefinition.addOrReplaceChild("mainbody_r1",
				CubeListBuilder.create().texOffs(20, 0).addBox(-1.0F, -2.0F, -1.5F, 4.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -2.0F, 2.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition mainbody_r2 = partdefinition.addOrReplaceChild("mainbody_r2",
				CubeListBuilder.create().texOffs(5, 5).addBox(-3.0F, -4.0F, -1.5F, 6.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition wing_right = partdefinition.addOrReplaceChild("wing_right",
				CubeListBuilder.create(), PartPose.offset(-1.0F, -2.0F, 2.0F));

		PartDefinition cube_r1 = wing_right.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(24, 9).addBox(-4.0F, -1.0F, 0.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.9F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition wing_left = partdefinition.addOrReplaceChild("wing_left",
				CubeListBuilder.create(), PartPose.offset(1.0F, -2.0F, 2.0F));

		PartDefinition cube_r2 = wing_left.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(24, 9).mirror().addBox(1.0F, -1.0F, 0.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.9F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition leg_right = partdefinition.addOrReplaceChild("leg_right",
				CubeListBuilder.create().texOffs(0, 5).addBox(-2.5F, -1.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-2.5F, 21.0F, 2.5F));

		PartDefinition cube_r3 = leg_right.addOrReplaceChild("cube_r3",
				CubeListBuilder.create().texOffs(0, 5).addBox(0.0F, -1.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(-2.0F, 0.0F, 0.0F, 0.0F, 0.0F, -1.0908F));

		PartDefinition leg_left = partdefinition.addOrReplaceChild("leg_left",
				CubeListBuilder.create().texOffs(0, 5).mirror().addBox(1.5F, -1.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(2.5F, 21.0F, 2.5F));

		PartDefinition cube_r4 = leg_left.addOrReplaceChild("cube_r4",
				CubeListBuilder.create().texOffs(0, 5).mirror().addBox(-1.0F, -1.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(2.0F, 0.0F, 0.0F, 0.0F, 0.0F, 1.0908F));

		PartDefinition arm_right = partdefinition.addOrReplaceChild("arm_right",
				CubeListBuilder.create().texOffs(0, 11).addBox(-2.5F, -1.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(-2.5F, 16.0F, 0.5F, -0.7854F, 0.0F, 0.0F));

		PartDefinition cube_r5 = arm_right.addOrReplaceChild("cube_r5",
				CubeListBuilder.create().texOffs(0, 11).addBox(0.0F, -1.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(-2.0F, 0.0F, 0.0F, 0.0F, 0.0F, -1.0908F));

		PartDefinition arm_right2 = partdefinition.addOrReplaceChild("arm_right2",
				CubeListBuilder.create().texOffs(0, 11).addBox(-2.5F, -1.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(-2.5F, 18.0F, 1.5F, -0.7854F, 0.0F, 0.0F));

		PartDefinition cube_r6 = arm_right2.addOrReplaceChild("cube_r6",
				CubeListBuilder.create().texOffs(0, 11).addBox(0.0F, -1.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(-2.0F, 0.0F, 0.0F, 0.0F, 0.0F, -1.0908F));

		PartDefinition arm_left = partdefinition.addOrReplaceChild("arm_left",
				CubeListBuilder.create().texOffs(0, 11).mirror().addBox(1.5F, -1.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offsetAndRotation(2.5F, 16.0F, 0.5F, -0.7854F, 0.0F, 0.0F));

		PartDefinition cube_r7 = arm_left.addOrReplaceChild("cube_r7",
				CubeListBuilder.create().texOffs(0, 11).mirror().addBox(-1.0F, -1.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(2.0F, 0.0F, 0.0F, 0.0F, 0.0F, 1.0908F));

		PartDefinition arm_left2 = partdefinition.addOrReplaceChild("arm_left2",
				CubeListBuilder.create().texOffs(0, 11).mirror().addBox(1.5F, -1.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offsetAndRotation(2.5F, 18.0F, 1.5F, -0.7854F, 0.0F, 0.0F));

		PartDefinition cube_r8 = arm_left2.addOrReplaceChild("cube_r8",
				CubeListBuilder.create().texOffs(0, 11).mirror().addBox(-1.0F, -1.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(2.0F, 0.0F, 0.0F, 0.0F, 0.0F, 1.0908F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -2.0F, -2.5F, 4.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(14, 0).addBox(0.0F, -1.0F, -2.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.35F)).texOffs(14, 0).addBox(-1.0F, -1.0F, -2.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.35F)).texOffs(14, 0).addBox(-1.0F, -1.0F, -2.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.35F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 32, 16);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityGlochipperModelAnimation.ConvertedEntityGlochipperModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("leg_right").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg_left").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("arm_right").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("arm_right2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("arm_left").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("arm_left2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.mainbody_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mainbody_r2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_right.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_left.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_right.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_left.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm_right.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm_right2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm_left.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm_left2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
