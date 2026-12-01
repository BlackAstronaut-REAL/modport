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

public class ConvertedSpyroModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_spyro_model"), "main");
	private final ModelPart RightFrontPaw;
	private final ModelPart WingLeft;
	private final ModelPart LegRightFrontTop;
	private final ModelPart LegRightFrontBottom;
	private final ModelPart LegRightBackTop;
	private final ModelPart LegRightBackBottom;
	private final ModelPart RightBackPaw;
	private final ModelPart LegLeftFrontTop;
	private final ModelPart SnoutRight;
	private final ModelPart LeftFrontPaw;
	private final ModelPart LegLeftBackTop;
	private final ModelPart LegLeftBackBottom;
	private final ModelPart LeftBackPaw;
	private final ModelPart LegLeftFrontBottom;
	private final ModelPart TailPieceSmall;
	private final ModelPart JawPiece;
	private final ModelPart HeadPieceBottom;
	private final ModelPart HeadPieceTop;
	private final ModelPart HornRightBottom;
	private final ModelPart HornLeftBottom;
	private final ModelPart HornRightTop;
	private final ModelPart HornLeftTop;
	private final ModelPart Torso;
	private final ModelPart SnoutLeft;
	private final ModelPart WingPieceLeft;
	private final ModelPart WingRight;
	private final ModelPart WingPieceRight;
	private final ModelPart Neck;
	private final ModelPart TailBack;
	private final ModelPart TailFront;
	private final ModelPart ScaleBackHead;
	private final ModelPart TailPieceLarge;
	private final ModelPart ScaleTailPiece;
	private final ModelPart ScaleHead;
	private final ModelPart ScaleTop1;
	private final ModelPart ScaleBackPiece1;
	private final ModelPart ScaleBackPiece2;

	public ConvertedSpyroModel(ModelPart root) {
		this.root = root;
		this.RightFrontPaw = root.getChild("RightFrontPaw");
		this.WingLeft = root.getChild("WingLeft");
		this.LegRightFrontTop = root.getChild("LegRightFrontTop");
		this.LegRightFrontBottom = root.getChild("LegRightFrontBottom");
		this.LegRightBackTop = root.getChild("LegRightBackTop");
		this.LegRightBackBottom = root.getChild("LegRightBackBottom");
		this.RightBackPaw = root.getChild("RightBackPaw");
		this.LegLeftFrontTop = root.getChild("LegLeftFrontTop");
		this.SnoutRight = root.getChild("SnoutRight");
		this.LeftFrontPaw = root.getChild("LeftFrontPaw");
		this.LegLeftBackTop = root.getChild("LegLeftBackTop");
		this.LegLeftBackBottom = root.getChild("LegLeftBackBottom");
		this.LeftBackPaw = root.getChild("LeftBackPaw");
		this.LegLeftFrontBottom = root.getChild("LegLeftFrontBottom");
		this.TailPieceSmall = root.getChild("TailPieceSmall");
		this.JawPiece = root.getChild("JawPiece");
		this.HeadPieceBottom = root.getChild("HeadPieceBottom");
		this.HeadPieceTop = root.getChild("HeadPieceTop");
		this.HornRightBottom = root.getChild("HornRightBottom");
		this.HornLeftBottom = root.getChild("HornLeftBottom");
		this.HornRightTop = root.getChild("HornRightTop");
		this.HornLeftTop = root.getChild("HornLeftTop");
		this.Torso = root.getChild("Torso");
		this.SnoutLeft = root.getChild("SnoutLeft");
		this.WingPieceLeft = root.getChild("WingPieceLeft");
		this.WingRight = root.getChild("WingRight");
		this.WingPieceRight = root.getChild("WingPieceRight");
		this.Neck = root.getChild("Neck");
		this.TailBack = root.getChild("TailBack");
		this.TailFront = root.getChild("TailFront");
		this.ScaleBackHead = root.getChild("ScaleBackHead");
		this.TailPieceLarge = root.getChild("TailPieceLarge");
		this.ScaleTailPiece = root.getChild("ScaleTailPiece");
		this.ScaleHead = root.getChild("ScaleHead");
		this.ScaleTop1 = root.getChild("ScaleTop1");
		this.ScaleBackPiece1 = root.getChild("ScaleBackPiece1");
		this.ScaleBackPiece2 = root.getChild("ScaleBackPiece2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition RightFrontPaw = partdefinition.addOrReplaceChild("RightFrontPaw",
				CubeListBuilder.create().texOffs(12, 31).addBox(0.0F, 5.0F, -4.0F, 2.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 18.0F, -2.0F));

		PartDefinition WingLeft = partdefinition.addOrReplaceChild("WingLeft",
				CubeListBuilder.create().texOffs(2, 51).addBox(-10.0F, -1.0F, -2.0F, 10.0F, 0.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 16.0F, 0.0F, 0.1745329F, 0.0F, -0.1745329F));

		PartDefinition LegRightFrontTop = partdefinition.addOrReplaceChild("LegRightFrontTop",
				CubeListBuilder.create().texOffs(20, 19).addBox(0.0F, 0.0F, -2.0F, 2.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 18.0F, -2.0F, -0.0872665F, 0.0F, 0.0F));

		PartDefinition LegRightFrontBottom = partdefinition.addOrReplaceChild("LegRightFrontBottom",
				CubeListBuilder.create().texOffs(0, 25).addBox(0.0F, 2.0F, -1.5F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 18.0F, -2.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition LegRightBackTop = partdefinition.addOrReplaceChild("LegRightBackTop",
				CubeListBuilder.create().texOffs(30, 19).addBox(0.0F, 0.0F, -2.0F, 2.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 18.0F, 3.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition LegRightBackBottom = partdefinition.addOrReplaceChild("LegRightBackBottom",
				CubeListBuilder.create().texOffs(16, 25).addBox(0.0F, 2.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 18.0F, 3.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition RightBackPaw = partdefinition.addOrReplaceChild("RightBackPaw",
				CubeListBuilder.create().texOffs(36, 31).addBox(0.0F, 5.0F, -3.0F, 2.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 18.0F, 3.0F));

		PartDefinition LegLeftFrontTop = partdefinition.addOrReplaceChild("LegLeftFrontTop",
				CubeListBuilder.create().texOffs(0, 19).addBox(-2.0F, 0.0F, -1.0F, 2.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 18.0F, -3.0F, -0.0872665F, 0.0F, 0.0F));

		PartDefinition SnoutRight = partdefinition.addOrReplaceChild("SnoutRight",
				CubeListBuilder.create().texOffs(48, 2).addBox(1.0F, -3.0F, -5.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 16.0F, -3.0F));

		PartDefinition LeftFrontPaw = partdefinition.addOrReplaceChild("LeftFrontPaw",
				CubeListBuilder.create().texOffs(0, 31).addBox(-2.0F, 5.0F, -3.0F, 2.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 18.0F, -3.0F));

		PartDefinition LegLeftBackTop = partdefinition.addOrReplaceChild("LegLeftBackTop",
				CubeListBuilder.create().texOffs(10, 19).addBox(-2.0F, 0.0F, -2.0F, 2.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 18.0F, 3.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition LegLeftBackBottom = partdefinition.addOrReplaceChild("LegLeftBackBottom",
				CubeListBuilder.create().texOffs(24, 25).addBox(-2.0F, 2.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 18.0F, 3.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition LeftBackPaw = partdefinition.addOrReplaceChild("LeftBackPaw",
				CubeListBuilder.create().texOffs(24, 31).addBox(-2.0F, 5.0F, -3.0F, 2.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 18.0F, 3.0F));

		PartDefinition LegLeftFrontBottom = partdefinition.addOrReplaceChild("LegLeftFrontBottom",
				CubeListBuilder.create().texOffs(8, 25).addBox(-2.0F, 2.0F, -0.5F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 18.0F, -3.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition TailPieceSmall = partdefinition.addOrReplaceChild("TailPieceSmall",
				CubeListBuilder.create().texOffs(28, 36).addBox(0.0F, -0.5F, 4.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 7.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition JawPiece = partdefinition.addOrReplaceChild("JawPiece",
				CubeListBuilder.create().texOffs(52, 0).addBox(-2.0F, -1.0F, -4.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 16.0F, -3.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition HeadPieceBottom = partdefinition.addOrReplaceChild("HeadPieceBottom",
				CubeListBuilder.create().texOffs(30, 7).addBox(-3.0F, -2.0F, -5.0F, 5.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 16.0F, -3.0F));

		PartDefinition HeadPieceTop = partdefinition.addOrReplaceChild("HeadPieceTop",
				CubeListBuilder.create().texOffs(30, 0).addBox(-3.0F, -5.0F, -3.0F, 5.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 16.0F, -3.0F));

		PartDefinition HornRightBottom = partdefinition.addOrReplaceChild("HornRightBottom",
				CubeListBuilder.create().texOffs(8, 14).addBox(0.0F, -6.0F, -3.5F, 2.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 16.0F, -3.0F, -0.7853982F, 0.7853982F, 0.0F));

		PartDefinition HornLeftBottom = partdefinition.addOrReplaceChild("HornLeftBottom",
				CubeListBuilder.create().texOffs(0, 14).addBox(-2.75F, -6.5F, -3.0F, 2.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 16.0F, -3.0F, -0.7853982F, -0.7853982F, 0.0F));

		PartDefinition HornRightTop = partdefinition.addOrReplaceChild("HornRightTop",
				CubeListBuilder.create().texOffs(20, 14).addBox(0.5F, -9.0F, -3.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 16.0F, -3.0F, -0.7853982F, 0.7853982F, 0.0F));

		PartDefinition HornLeftTop = partdefinition.addOrReplaceChild("HornLeftTop",
				CubeListBuilder.create().texOffs(16, 14).addBox(-2.2F, -9.5F, -2.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 16.0F, -3.0F, -0.7853982F, -0.7853982F, 0.0F));

		PartDefinition Torso = partdefinition.addOrReplaceChild("Torso",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -2.0F, -5.0F, 5.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, 0.0F));

		PartDefinition SnoutLeft = partdefinition.addOrReplaceChild("SnoutLeft",
				CubeListBuilder.create().texOffs(48, 0).addBox(-3.0F, -3.0F, -5.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 16.0F, -3.0F));

		PartDefinition WingPieceLeft = partdefinition.addOrReplaceChild("WingPieceLeft",
				CubeListBuilder.create().texOffs(4, 42).addBox(-1.0F, -2.0F, -1.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.2000008F, 0.0F, 0.1745329F, 0.0F, -0.1745329F));

		PartDefinition WingRight = partdefinition.addOrReplaceChild("WingRight",
				CubeListBuilder.create().texOffs(2, 45).addBox(0.0F, -1.0F, -2.0F, 10.0F, 0.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 16.0F, 0.0F, 0.1745329F, 0.0F, 0.1745329F));

		PartDefinition WingPieceRight = partdefinition.addOrReplaceChild("WingPieceRight",
				CubeListBuilder.create().texOffs(0, 42).addBox(-1.0F, -2.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 17.5F, -1.0F, 0.1745329F, 0.0F, 0.1745329F));

		PartDefinition Neck = partdefinition.addOrReplaceChild("Neck",
				CubeListBuilder.create().texOffs(52, 7).addBox(-1.0F, -2.0F, -1.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, -4.0F, 0.4537856F, 0.0F, 0.0F));

		PartDefinition TailBack = partdefinition.addOrReplaceChild("TailBack",
				CubeListBuilder.create().texOffs(0, 36).addBox(-1.0F, -1.0F, -1.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.5F, 17.5F, 5.0F, 0.4537856F, 0.0F, 0.0F));

		PartDefinition TailFront = partdefinition.addOrReplaceChild("TailFront",
				CubeListBuilder.create().texOffs(12, 36).addBox(0.0F, 0.0F, -1.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 7.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition ScaleBackHead = partdefinition.addOrReplaceChild("ScaleBackHead",
				CubeListBuilder.create().texOffs(38, 36).addBox(-1.0F, -3.0F, 2.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 16.0F, -4.0F));

		PartDefinition TailPieceLarge = partdefinition.addOrReplaceChild("TailPieceLarge",
				CubeListBuilder.create().texOffs(22, 36).addBox(0.0F, -1.0F, 2.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 7.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition ScaleTailPiece = partdefinition.addOrReplaceChild("ScaleTailPiece",
				CubeListBuilder.create().texOffs(48, 36).addBox(-0.5F, -2.0F, 0.2F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.5F, 17.5F, 5.0F, 0.4537856F, 0.0F, 0.0F));

		PartDefinition ScaleHead = partdefinition.addOrReplaceChild("ScaleHead",
				CubeListBuilder.create().texOffs(42, 36).addBox(-1.0F, -6.0F, 0.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 16.0F, -3.0F));

		PartDefinition ScaleTop1 = partdefinition.addOrReplaceChild("ScaleTop1",
				CubeListBuilder.create().texOffs(48, 36).addBox(-1.0F, -6.0F, -4.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 16.0F, -2.0F));

		PartDefinition ScaleBackPiece1 = partdefinition.addOrReplaceChild("ScaleBackPiece1",
				CubeListBuilder.create().texOffs(48, 36).addBox(0.0F, -1.0F, -1.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition ScaleBackPiece2 = partdefinition.addOrReplaceChild("ScaleBackPiece2",
				CubeListBuilder.create().texOffs(48, 36).addBox(0.0F, -1.0F, -1.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 3.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedSpyroModelAnimation.ConvertedSpyroModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedSpyroModelAnimation.ConvertedSpyroModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("HeadPieceBottom").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.RightFrontPaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingLeft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LegRightFrontTop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LegRightFrontBottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LegRightBackTop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LegRightBackBottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightBackPaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LegLeftFrontTop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.SnoutRight.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftFrontPaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LegLeftBackTop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LegLeftBackBottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftBackPaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LegLeftFrontBottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailPieceSmall.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.JawPiece.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HeadPieceBottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HeadPieceTop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HornRightBottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HornLeftBottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HornRightTop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HornLeftTop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Torso.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.SnoutLeft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingPieceLeft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingRight.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingPieceRight.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailBack.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailFront.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ScaleBackHead.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailPieceLarge.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ScaleTailPiece.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ScaleHead.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ScaleTop1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ScaleBackPiece1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ScaleBackPiece2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
