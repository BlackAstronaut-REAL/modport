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

public class ConvertedEntityBarulModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_barul_model"), "main");
	private final ModelPart Head;
	private final ModelPart Body;
	private final ModelPart LeftArm;
	private final ModelPart LeftLeg;
	private final ModelPart RightLeg;
	private final ModelPart RightArm;
	private final ModelPart Tail;
	private final ModelPart Body_r1;
	private final ModelPart Body_r2;
	private final ModelPart Tail2;
	private final ModelPart Body_r3;
	private final ModelPart Body_r4;
	private final ModelPart Tail3;
	private final ModelPart Body_r5;
	private final ModelPart Body_r6;

	public ConvertedEntityBarulModel(ModelPart root) {
		this.root = root;
		this.Head = root.getChild("Head");
		this.Body = root.getChild("Body");
		this.LeftArm = root.getChild("LeftArm");
		this.LeftLeg = root.getChild("LeftLeg");
		this.RightLeg = root.getChild("RightLeg");
		this.RightArm = root.getChild("RightArm");
		this.Tail = root.getChild("Tail");
		this.Body_r1 = this.Tail.getChild("Body_r1");
		this.Body_r2 = this.Tail.getChild("Body_r2");
		this.Tail2 = root.getChild("Tail2");
		this.Body_r3 = this.Tail2.getChild("Body_r3");
		this.Body_r4 = this.Tail2.getChild("Body_r4");
		this.Tail3 = root.getChild("Tail3");
		this.Body_r5 = this.Tail3.getChild("Body_r5");
		this.Body_r6 = this.Tail3.getChild("Body_r6");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -12.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(32, 0).addBox(-4.0F, -12.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.2F)).texOffs(39, 17).addBox(-1.0F, -16.0F, -4.0F, 2.0F, 4.0F, 8.0F, new CubeDeformation(0.1F)), PartPose.offset(0.0F, -7.0F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 16).addBox(-6.0F, -13.5F, -3.0F, 12.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(0, 33).addBox(-5.0F, -4.5F, -3.0F, 10.0F, 10.0F, 6.0F, new CubeDeformation(-0.2F)).texOffs(34, 33).addBox(-5.0F, -4.5F, -3.0F, 10.0F, 10.0F, 6.0F, new CubeDeformation(-0.1F)), PartPose.offset(0.0F, 2.5F, 0.0F));

		PartDefinition LeftArm = partdefinition.addOrReplaceChild("LeftArm",
				CubeListBuilder.create().texOffs(67, 0).mirror().addBox(-2.0F, 0.0F, -2.5F, 5.0F, 12.0F, 5.0F, new CubeDeformation(0.1F)).mirror(false).texOffs(89, 3).mirror().addBox(-1.5F, 11.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(8.0F, -10.0F, 0.0F));

		PartDefinition LeftLeg = partdefinition.addOrReplaceChild("LeftLeg",
				CubeListBuilder.create().texOffs(68, 18).mirror().addBox(-2.0F, 0.0F, -2.5F, 5.0F, 18.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(93, 25).mirror().addBox(-1.0F, 14.0F, -3.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(93, 25).mirror().addBox(-1.0F, 9.0F, -3.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(93, 25).mirror().addBox(-1.0F, 4.0F, -3.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(95, 22).mirror().addBox(0.0F, 5.0F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(95, 22).mirror().addBox(0.0F, 10.0F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(95, 22).mirror().addBox(0.0F, 15.0F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.9000001F, 6.0F, 0.0F));

		PartDefinition RightLeg = partdefinition.addOrReplaceChild("RightLeg",
				CubeListBuilder.create().texOffs(68, 18).addBox(-3.0F, 0.0F, -2.5F, 5.0F, 18.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(93, 25).addBox(-2.0F, 14.0F, -3.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(93, 25).addBox(-2.0F, 9.0F, -3.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(93, 25).addBox(-2.0F, 4.0F, -3.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(95, 22).addBox(-1.0F, 5.0F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(95, 22).addBox(-1.0F, 10.0F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(95, 22).addBox(-1.0F, 15.0F, -4.5F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.9000001F, 6.0F, 0.0F));

		PartDefinition RightArm = partdefinition.addOrReplaceChild("RightArm",
				CubeListBuilder.create().texOffs(67, 0).addBox(-3.0F, 0.0F, -2.5F, 5.0F, 12.0F, 5.0F, new CubeDeformation(0.1F)).texOffs(89, 3).addBox(-2.5F, 11.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(93, 5).addBox(-1.5F, 18.0F, -16.0F, 2.0F, 2.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(95, 22).addBox(-4.5F, 15.0F, -24.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, -10.0F, 0.0F));

		PartDefinition Tail = partdefinition.addOrReplaceChild("Tail",
				CubeListBuilder.create().texOffs(67, 42).addBox(-2.0F, -12.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 2.0F, -0.5236F, 0.0F, 0.0F));

		PartDefinition Body_r1 = Tail.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(105, 42).addBox(-2.0F, -16.0F, -3.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(-0.3F)), PartPose.offsetAndRotation(0.0F, -18.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition Body_r2 = Tail.addOrReplaceChild("Body_r2",
				CubeListBuilder.create().texOffs(86, 42).addBox(-2.0F, -5.0F, -4.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, -18.0F, 0.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Tail2 = partdefinition.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(67, 42).addBox(-2.0F, -12.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 7.0F, 2.0F, -0.5236F, 0.0F, -0.5236F));

		PartDefinition Body_r3 = Tail2.addOrReplaceChild("Body_r3",
				CubeListBuilder.create().texOffs(105, 42).addBox(-2.0F, -16.0F, -3.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(-0.3F)), PartPose.offsetAndRotation(0.0F, -18.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition Body_r4 = Tail2.addOrReplaceChild("Body_r4",
				CubeListBuilder.create().texOffs(86, 42).addBox(-2.0F, -5.0F, -4.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, -18.0F, 0.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Tail3 = partdefinition.addOrReplaceChild("Tail3",
				CubeListBuilder.create().texOffs(67, 42).mirror().addBox(-2.0F, -12.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(3.0F, 7.0F, 2.0F, -0.5236F, 0.0F, 0.5236F));

		PartDefinition Body_r5 = Tail3.addOrReplaceChild("Body_r5",
				CubeListBuilder.create().texOffs(105, 42).mirror().addBox(-2.0F, -16.0F, -3.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(-0.3F)).mirror(false), PartPose.offsetAndRotation(0.0F, -18.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition Body_r6 = Tail3.addOrReplaceChild("Body_r6",
				CubeListBuilder.create().texOffs(86, 42).mirror().addBox(-2.0F, -5.0F, -4.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(0.0F, -18.0F, 0.0F, 0.2618F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityBarulModelAnimation.ConvertedEntityBarulModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityBarulModelAnimation.ConvertedEntityBarulModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
