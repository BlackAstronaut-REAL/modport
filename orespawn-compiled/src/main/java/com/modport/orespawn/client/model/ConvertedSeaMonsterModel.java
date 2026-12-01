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

public class ConvertedSeaMonsterModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_sea_monster_model"), "main");
	private final ModelPart TailTip;
	private final ModelPart TailBase;
	private final ModelPart Tail2;
	private final ModelPart Tail3;
	private final ModelPart BodyBack;
	private final ModelPart Neck6;
	private final ModelPart BodyFront;
	private final ModelPart NeckBase;
	private final ModelPart Neck2;
	private final ModelPart Neck3;
	private final ModelPart Neck4;
	private final ModelPart Neck5;
	private final ModelPart BottomJaw;
	private final ModelPart FinBackRight;
	private final ModelPart FinBackLeft;
	private final ModelPart FinFrontLeft;
	private final ModelPart FinFrontRight;
	private final ModelPart Tail4;
	private final ModelPart Tail5;
	private final ModelPart Tail6;
	private final ModelPart TopJaw;
	private final ModelPart RightEye;
	private final ModelPart LeftEye;

	public ConvertedSeaMonsterModel(ModelPart root) {
		this.root = root;
		this.TailTip = root.getChild("TailTip");
		this.TailBase = root.getChild("TailBase");
		this.Tail2 = root.getChild("Tail2");
		this.Tail3 = root.getChild("Tail3");
		this.BodyBack = root.getChild("BodyBack");
		this.Neck6 = root.getChild("Neck6");
		this.BodyFront = root.getChild("BodyFront");
		this.NeckBase = root.getChild("NeckBase");
		this.Neck2 = root.getChild("Neck2");
		this.Neck3 = root.getChild("Neck3");
		this.Neck4 = root.getChild("Neck4");
		this.Neck5 = root.getChild("Neck5");
		this.BottomJaw = root.getChild("BottomJaw");
		this.FinBackRight = root.getChild("FinBackRight");
		this.FinBackLeft = root.getChild("FinBackLeft");
		this.FinFrontLeft = root.getChild("FinFrontLeft");
		this.FinFrontRight = root.getChild("FinFrontRight");
		this.Tail4 = root.getChild("Tail4");
		this.Tail5 = root.getChild("Tail5");
		this.Tail6 = root.getChild("Tail6");
		this.TopJaw = root.getChild("TopJaw");
		this.RightEye = root.getChild("RightEye");
		this.LeftEye = root.getChild("LeftEye");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition TailTip = partdefinition.addOrReplaceChild("TailTip",
				CubeListBuilder.create().texOffs(158, 36).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 70.0F));

		PartDefinition TailBase = partdefinition.addOrReplaceChild("TailBase",
				CubeListBuilder.create().texOffs(68, 64).addBox(-7.0F, -7.0F, 0.0F, 14.0F, 14.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 26.0F));

		PartDefinition Tail2 = partdefinition.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(74, 90).addBox(-6.0F, -6.0F, 0.0F, 12.0F, 12.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 38.0F));

		PartDefinition Tail3 = partdefinition.addOrReplaceChild("Tail3",
				CubeListBuilder.create().texOffs(78, 110).addBox(-5.0F, -5.0F, 0.0F, 10.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 46.0F));

		PartDefinition BodyBack = partdefinition.addOrReplaceChild("BodyBack",
				CubeListBuilder.create().texOffs(62, 32).addBox(-8.0F, -8.0F, 0.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 10.0F));

		PartDefinition Neck6 = partdefinition.addOrReplaceChild("Neck6",
				CubeListBuilder.create().texOffs(20, 28).addBox(-2.0F, -6.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -21.0F, -25.0F, 1.22173F, 0.0F, 0.0F));

		PartDefinition BodyFront = partdefinition.addOrReplaceChild("BodyFront",
				CubeListBuilder.create().texOffs(62, 0).addBox(-8.0F, -8.0F, -16.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 10.0F));

		PartDefinition NeckBase = partdefinition.addOrReplaceChild("NeckBase",
				CubeListBuilder.create().texOffs(8, 96).addBox(-5.0F, -10.0F, -5.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition Neck2 = partdefinition.addOrReplaceChild("Neck2",
				CubeListBuilder.create().texOffs(14, 78).addBox(-3.0F, -10.0F, -4.0F, 6.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, -9.0F, 0.6981317F, 0.0F, 0.0F));

		PartDefinition Neck3 = partdefinition.addOrReplaceChild("Neck3",
				CubeListBuilder.create().texOffs(16, 62).addBox(-3.0F, -10.0F, -3.0F, 6.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -15.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition Neck4 = partdefinition.addOrReplaceChild("Neck4",
				CubeListBuilder.create().texOffs(20, 48).addBox(-2.0F, -10.0F, -2.0F, 4.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, -20.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition Neck5 = partdefinition.addOrReplaceChild("Neck5",
				CubeListBuilder.create().texOffs(20, 38).addBox(-2.0F, -6.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -17.6000004F, -22.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition BottomJaw = partdefinition.addOrReplaceChild("BottomJaw",
				CubeListBuilder.create().texOffs(10, 0).addBox(-4.0F, 0.0F, -10.0F, 8.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -23.0F, -29.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition FinBackRight = partdefinition.addOrReplaceChild("FinBackRight",
				CubeListBuilder.create().texOffs(132, 95).addBox(-8.0F, 0.0F, 0.0F, 8.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 16.0F, 16.0F, -0.5235988F, -0.6981317F, 0.0F));

		PartDefinition FinBackLeft = partdefinition.addOrReplaceChild("FinBackLeft",
				CubeListBuilder.create().texOffs(132, 61).addBox(0.0F, 0.0F, 0.0F, 8.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 16.0F, 16.0F, -0.5235988F, 0.6981317F, 0.0F));

		PartDefinition FinFrontLeft = partdefinition.addOrReplaceChild("FinFrontLeft",
				CubeListBuilder.create().texOffs(132, 44).addBox(0.0F, 0.0F, 0.0F, 8.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 16.0F, -1.0F, -0.5235988F, 0.6981317F, 0.0F));

		PartDefinition FinFrontRight = partdefinition.addOrReplaceChild("FinFrontRight",
				CubeListBuilder.create().texOffs(132, 78).addBox(-8.0F, 0.0F, 0.0F, 8.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 16.0F, -1.0F, -0.5235988F, -0.6981317F, 0.0F));

		PartDefinition Tail4 = partdefinition.addOrReplaceChild("Tail4",
				CubeListBuilder.create().texOffs(152, 0).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 52.0F));

		PartDefinition Tail5 = partdefinition.addOrReplaceChild("Tail5",
				CubeListBuilder.create().texOffs(154, 14).addBox(-3.0F, -3.0F, 0.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 58.0F));

		PartDefinition Tail6 = partdefinition.addOrReplaceChild("Tail6",
				CubeListBuilder.create().texOffs(156, 26).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 64.0F));

		PartDefinition TopJaw = partdefinition.addOrReplaceChild("TopJaw",
				CubeListBuilder.create().texOffs(10, 13).addBox(-4.0F, -4.0F, -10.0F, 8.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -23.0F, -29.0F));

		PartDefinition RightEye = partdefinition.addOrReplaceChild("RightEye",
				CubeListBuilder.create().texOffs(46, 16).addBox(-3.0F, -6.0F, -5.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -23.0F, -29.0F));

		PartDefinition LeftEye = partdefinition.addOrReplaceChild("LeftEye",
				CubeListBuilder.create().texOffs(4, 16).addBox(1.0F, -6.0F, -5.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -23.0F, -29.0F));

		return LayerDefinition.create(meshdefinition, 256, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedSeaMonsterModelAnimation.ConvertedSeaMonsterModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedSeaMonsterModelAnimation.ConvertedSeaMonsterModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.TailTip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyBack.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyFront.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BottomJaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FinBackRight.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FinBackLeft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FinFrontLeft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FinFrontRight.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TopJaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightEye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftEye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
