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

public class ConvertedOstrichModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_ostrich_model"), "main");
	private final ModelPart Body1;
	private final ModelPart body2;
	private final ModelPart LLeg1;
	private final ModelPart Rleg1;
	private final ModelPart LLeg2;
	private final ModelPart Lfoot1;
	private final ModelPart RLeg2;
	private final ModelPart Lfoot2;
	private final ModelPart Lfoot3;
	private final ModelPart LClaw1;
	private final ModelPart LClaw2;
	private final ModelPart LClaw3;
	private final ModelPart Lfoot4;
	private final ModelPart LClaw4;
	private final ModelPart Rfoot1;
	private final ModelPart Rfoot2;
	private final ModelPart Rclaw1;
	private final ModelPart Rfoot3;
	private final ModelPart Rclaw3;
	private final ModelPart Rfoot4;
	private final ModelPart Rclaw2;
	private final ModelPart Rclaw4;
	private final ModelPart Body3;
	private final ModelPart Tail1;
	private final ModelPart Tail2;
	private final ModelPart Tail3;
	private final ModelPart Body4;
	private final ModelPart head;
	private final ModelPart leftleg;
	private final ModelPart Neck1;
	private final ModelPart Head1;
	private final ModelPart mouth1;
	private final ModelPart neck2;
	private final ModelPart rightleg;
	private final ModelPart Lwing;
	private final ModelPart Rwing;
	private final ModelPart Hat1;
	private final ModelPart Hat2;

	public ConvertedOstrichModel(ModelPart root) {
		this.root = root;
		this.Body1 = root.getChild("Body1");
		this.body2 = root.getChild("body2");
		this.LLeg1 = root.getChild("LLeg1");
		this.Rleg1 = root.getChild("Rleg1");
		this.LLeg2 = root.getChild("LLeg2");
		this.Lfoot1 = root.getChild("Lfoot1");
		this.RLeg2 = root.getChild("RLeg2");
		this.Lfoot2 = root.getChild("Lfoot2");
		this.Lfoot3 = root.getChild("Lfoot3");
		this.LClaw1 = root.getChild("LClaw1");
		this.LClaw2 = root.getChild("LClaw2");
		this.LClaw3 = root.getChild("LClaw3");
		this.Lfoot4 = root.getChild("Lfoot4");
		this.LClaw4 = root.getChild("LClaw4");
		this.Rfoot1 = root.getChild("Rfoot1");
		this.Rfoot2 = root.getChild("Rfoot2");
		this.Rclaw1 = root.getChild("Rclaw1");
		this.Rfoot3 = root.getChild("Rfoot3");
		this.Rclaw3 = root.getChild("Rclaw3");
		this.Rfoot4 = root.getChild("Rfoot4");
		this.Rclaw2 = root.getChild("Rclaw2");
		this.Rclaw4 = root.getChild("Rclaw4");
		this.Body3 = root.getChild("Body3");
		this.Tail1 = root.getChild("Tail1");
		this.Tail2 = root.getChild("Tail2");
		this.Tail3 = root.getChild("Tail3");
		this.Body4 = root.getChild("Body4");
		this.head = root.getChild("head");
		this.leftleg = root.getChild("leftleg");
		this.Neck1 = root.getChild("Neck1");
		this.Head1 = root.getChild("Head1");
		this.mouth1 = root.getChild("mouth1");
		this.neck2 = root.getChild("neck2");
		this.rightleg = root.getChild("rightleg");
		this.Lwing = root.getChild("Lwing");
		this.Rwing = root.getChild("Rwing");
		this.Hat1 = root.getChild("Hat1");
		this.Hat2 = root.getChild("Hat2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body1 = partdefinition.addOrReplaceChild("Body1",
				CubeListBuilder.create().texOffs(0, 28).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 9.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -6.0F, -0.2230717F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(25, 111).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 2.0F, -1.0F));

		PartDefinition LLeg1 = partdefinition.addOrReplaceChild("LLeg1",
				CubeListBuilder.create().texOffs(25, 70).addBox(-1.0F, 3.0F, -5.0F, 2.0F, 7.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 8.0F, 1.0F, 0.4833219F, 0.0F, 0.0F));

		PartDefinition Rleg1 = partdefinition.addOrReplaceChild("Rleg1",
				CubeListBuilder.create().texOffs(25, 70).addBox(-2.0F, 3.0F, -5.0F, 2.0F, 7.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 8.0F, 1.0F, 0.4833219F, 0.0F, 0.0F));

		PartDefinition LLeg2 = partdefinition.addOrReplaceChild("LLeg2",
				CubeListBuilder.create().texOffs(29, 59).addBox(-1.0F, 7.0F, 4.0F, 2.0F, 7.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 8.0F, 1.0F, -0.4370552F, 0.0F, 0.0F));

		PartDefinition Lfoot1 = partdefinition.addOrReplaceChild("Lfoot1",
				CubeListBuilder.create().texOffs(29, 50).addBox(-1.0F, 14.0F, -5.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 8.0F, 1.0F));

		PartDefinition RLeg2 = partdefinition.addOrReplaceChild("RLeg2",
				CubeListBuilder.create().texOffs(29, 59).addBox(-2.0F, 7.0F, 4.0F, 2.0F, 7.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 8.0F, 1.0F, -0.4370552F, 0.0F, 0.0F));

		PartDefinition Lfoot2 = partdefinition.addOrReplaceChild("Lfoot2",
				CubeListBuilder.create().texOffs(0, 9).addBox(-1.0F, 15.0F, -4.0F, 2.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 8.0F, 1.0F, 0.0F, 0.2602503F, 0.0F));

		PartDefinition Lfoot3 = partdefinition.addOrReplaceChild("Lfoot3",
				CubeListBuilder.create().texOffs(0, 9).addBox(-1.0F, 15.0F, -4.0F, 2.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 8.0F, 1.0F, 0.0F, -0.260246F, 0.0F));

		PartDefinition LClaw1 = partdefinition.addOrReplaceChild("LClaw1",
				CubeListBuilder.create().texOffs(16, 10).addBox(0.0F, 14.0F, -7.0F, 0.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 8.0F, 1.0F));

		PartDefinition LClaw2 = partdefinition.addOrReplaceChild("LClaw2",
				CubeListBuilder.create().texOffs(19, 16).addBox(-0.5F, 15.0F, -5.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 8.0F, 1.0F, 0.0F, 0.260246F, 0.0F));

		PartDefinition LClaw3 = partdefinition.addOrReplaceChild("LClaw3",
				CubeListBuilder.create().texOffs(19, 16).addBox(0.5F, 15.0F, -5.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 8.0F, 1.0F, 0.0F, -0.260246F, 0.0F));

		PartDefinition Lfoot4 = partdefinition.addOrReplaceChild("Lfoot4",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 14.0F, -1.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 8.0F, 1.0F));

		PartDefinition LClaw4 = partdefinition.addOrReplaceChild("LClaw4",
				CubeListBuilder.create().texOffs(16, 10).addBox(0.0F, 14.0F, 2.0F, 0.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 8.0F, 1.0F));

		PartDefinition Rfoot1 = partdefinition.addOrReplaceChild("Rfoot1",
				CubeListBuilder.create().texOffs(29, 50).addBox(-2.0F, 14.0F, -5.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 8.0F, 1.0F));

		PartDefinition Rfoot2 = partdefinition.addOrReplaceChild("Rfoot2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, 14.0F, -1.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 8.0F, 1.0F));

		PartDefinition Rclaw1 = partdefinition.addOrReplaceChild("Rclaw1",
				CubeListBuilder.create().texOffs(16, 10).addBox(-1.0F, 14.0F, -7.0F, 0.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 8.0F, 1.0F));

		PartDefinition Rfoot3 = partdefinition.addOrReplaceChild("Rfoot3",
				CubeListBuilder.create().texOffs(0, 9).addBox(-2.0F, 15.0F, -4.0F, 2.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 8.0F, 1.0F, 0.0F, -0.260246F, 0.0F));

		PartDefinition Rclaw3 = partdefinition.addOrReplaceChild("Rclaw3",
				CubeListBuilder.create().texOffs(19, 16).addBox(-0.5F, 15.0F, -5.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 8.0F, 1.0F, 0.0F, -0.260246F, 0.0F));

		PartDefinition Rfoot4 = partdefinition.addOrReplaceChild("Rfoot4",
				CubeListBuilder.create().texOffs(0, 9).addBox(-2.0F, 15.0F, -4.0F, 2.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 8.0F, 1.0F, 0.0F, 0.2602503F, 0.0F));

		PartDefinition Rclaw2 = partdefinition.addOrReplaceChild("Rclaw2",
				CubeListBuilder.create().texOffs(19, 16).addBox(-1.5F, 15.0F, -5.0F, 0.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 8.0F, 1.0F, 0.0F, 0.260246F, 0.0F));

		PartDefinition Rclaw4 = partdefinition.addOrReplaceChild("Rclaw4",
				CubeListBuilder.create().texOffs(16, 10).addBox(-1.0F, 14.0F, 2.0F, 0.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 8.0F, 1.0F));

		PartDefinition Body3 = partdefinition.addOrReplaceChild("Body3",
				CubeListBuilder.create().texOffs(17, 96).addBox(-3.0F, 0.0F, 0.0F, 6.0F, 7.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 2.0F, 6.0F));

		PartDefinition Tail1 = partdefinition.addOrReplaceChild("Tail1",
				CubeListBuilder.create().texOffs(33, 81).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 0.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, 9.0F, -0.5948578F, 0.0F, 0.0F));

		PartDefinition Tail2 = partdefinition.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(36, 97).addBox(-1.0F, 0.0F, 0.0F, 3.0F, 0.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, 8.0F, -0.5948578F, 0.3346075F, 0.0F));

		PartDefinition Tail3 = partdefinition.addOrReplaceChild("Tail3",
				CubeListBuilder.create().texOffs(36, 97).addBox(-2.0F, 0.0F, 0.0F, 3.0F, 0.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, 8.0F, -0.5948578F, -0.3346145F, 0.0F));

		PartDefinition Body4 = partdefinition.addOrReplaceChild("Body4",
				CubeListBuilder.create().texOffs(17, 89).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, 7.0F, 1.003822F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(74, 48).addBox(-1.0F, -24.0F, -7.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, -7.0F));

		PartDefinition leftleg = partdefinition.addOrReplaceChild("leftleg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 8.0F, 1.0F, -0.2974289F, 0.0F, 0.0F));

		PartDefinition Neck1 = partdefinition.addOrReplaceChild("Neck1",
				CubeListBuilder.create().texOffs(79, 84).addBox(-1.5F, -21.0F, -2.0F, 3.0F, 21.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, -7.0F, 0.0F, -0.0349066F, 0.0F));

		PartDefinition Head1 = partdefinition.addOrReplaceChild("Head1",
				CubeListBuilder.create().texOffs(0, 70).addBox(-2.0F, -25.0F, -3.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, -7.0F));

		PartDefinition mouth1 = partdefinition.addOrReplaceChild("mouth1",
				CubeListBuilder.create().texOffs(74, 64).addBox(-1.0F, -22.0F, -6.0F, 2.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, -7.0F));

		PartDefinition neck2 = partdefinition.addOrReplaceChild("neck2",
				CubeListBuilder.create().texOffs(0, 99).addBox(-1.0F, -2.0F, -2.0F, 2.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, -6.9000001F));

		PartDefinition rightleg = partdefinition.addOrReplaceChild("rightleg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-3.0F, 0.0F, -2.0F, 4.0F, 6.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 8.0F, 1.0F, -0.2974216F, 0.0F, 0.0F));

		PartDefinition Lwing = partdefinition.addOrReplaceChild("Lwing",
				CubeListBuilder.create().texOffs(0, 107).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offset(4.0F, 1.0F, -5.0F));

		PartDefinition Rwing = partdefinition.addOrReplaceChild("Rwing",
				CubeListBuilder.create().texOffs(0, 107).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 1.0F, -5.0F));

		PartDefinition Hat1 = partdefinition.addOrReplaceChild("Hat1",
				CubeListBuilder.create().texOffs(40, 0).addBox(-2.5F, -26.0F, -4.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, -7.0F));

		PartDefinition Hat2 = partdefinition.addOrReplaceChild("Hat2",
				CubeListBuilder.create().texOffs(40, 0).addBox(-2.0F, -28.0F, -3.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, -7.0F));

		return LayerDefinition.create(meshdefinition, 256, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedOstrichModelAnimation.ConvertedOstrichModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("LLeg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("LLeg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("RLeg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail3").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LLeg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lfoot1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lfoot2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lfoot3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LClaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LClaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LClaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lfoot4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LClaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rfoot1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rfoot2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rclaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rfoot3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rclaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rfoot4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rclaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rclaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hat1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hat2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
