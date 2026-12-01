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

public class ConvertedThePrincessModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_the_princess_model"), "main");
	private final ModelPart body;
	private final ModelPart neck1;
	private final ModelPart neck;
	private final ModelPart neckbase;
	private final ModelPart head;
	private final ModelPart Rleg1;
	private final ModelPart Lleg1;
	private final ModelPart snout;
	private final ModelPart tail2;
	private final ModelPart tail3;
	private final ModelPart tail4;
	private final ModelPart Lwing;
	private final ModelPart Rwing;
	private final ModelPart Tail5;
	private final ModelPart Tail6;
	private final ModelPart Lneck1;
	private final ModelPart Lneck;
	private final ModelPart Lhead;
	private final ModelPart Lsnout;
	private final ModelPart Rneck1;
	private final ModelPart Rneck;
	private final ModelPart Rhead;
	private final ModelPart Rsnout;
	private final ModelPart headfin;
	private final ModelPart Lheadfin;
	private final ModelPart Rheadfin;
	private final ModelPart Backfin;
	private final ModelPart Rwing2;
	private final ModelPart Rwing3;
	private final ModelPart Lwing2;
	private final ModelPart Lwing3;
	private final ModelPart Ljaw;
	private final ModelPart jaw;
	private final ModelPart Rjaw;
	private final ModelPart Lpower;
	private final ModelPart Cpower;
	private final ModelPart Rpower;

	public ConvertedThePrincessModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.neck1 = root.getChild("neck1");
		this.neck = root.getChild("neck");
		this.neckbase = root.getChild("neckbase");
		this.head = root.getChild("head");
		this.Rleg1 = root.getChild("Rleg1");
		this.Lleg1 = root.getChild("Lleg1");
		this.snout = root.getChild("snout");
		this.tail2 = root.getChild("tail2");
		this.tail3 = root.getChild("tail3");
		this.tail4 = root.getChild("tail4");
		this.Lwing = root.getChild("Lwing");
		this.Rwing = root.getChild("Rwing");
		this.Tail5 = root.getChild("Tail5");
		this.Tail6 = root.getChild("Tail6");
		this.Lneck1 = root.getChild("Lneck1");
		this.Lneck = root.getChild("Lneck");
		this.Lhead = root.getChild("Lhead");
		this.Lsnout = root.getChild("Lsnout");
		this.Rneck1 = root.getChild("Rneck1");
		this.Rneck = root.getChild("Rneck");
		this.Rhead = root.getChild("Rhead");
		this.Rsnout = root.getChild("Rsnout");
		this.headfin = root.getChild("headfin");
		this.Lheadfin = root.getChild("Lheadfin");
		this.Rheadfin = root.getChild("Rheadfin");
		this.Backfin = root.getChild("Backfin");
		this.Rwing2 = root.getChild("Rwing2");
		this.Rwing3 = root.getChild("Rwing3");
		this.Lwing2 = root.getChild("Lwing2");
		this.Lwing3 = root.getChild("Lwing3");
		this.Ljaw = root.getChild("Ljaw");
		this.jaw = root.getChild("jaw");
		this.Rjaw = root.getChild("Rjaw");
		this.Lpower = root.getChild("Lpower");
		this.Cpower = root.getChild("Cpower");
		this.Rpower = root.getChild("Rpower");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(59, 34).addBox(-7.0F, -3.0F, -3.0F, 13.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 15.0F, 1.0F));

		PartDefinition neck1 = partdefinition.addOrReplaceChild("neck1",
				CubeListBuilder.create().texOffs(20, 45).addBox(-1.5F, -2.0F, -1.0F, 3.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -5.0F));

		PartDefinition neck = partdefinition.addOrReplaceChild("neck",
				CubeListBuilder.create().texOffs(20, 31).addBox(-1.5F, -8.0F, -1.0F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -6.0F));

		PartDefinition neckbase = partdefinition.addOrReplaceChild("neckbase",
				CubeListBuilder.create().texOffs(0, 76).addBox(-4.5F, -4.0F, 0.0F, 9.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 5.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(20, 20).addBox(-2.0F, -3.0F, -3.5F, 4.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -6.0F));

		PartDefinition Rleg1 = partdefinition.addOrReplaceChild("Rleg1",
				CubeListBuilder.create().texOffs(0, 58).addBox(-1.5F, 0.0F, -2.0F, 3.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 16.0F, 1.0F));

		PartDefinition Lleg1 = partdefinition.addOrReplaceChild("Lleg1",
				CubeListBuilder.create().texOffs(15, 58).addBox(-1.5F, 0.0F, -2.0F, 3.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, 16.0F, 1.0F));

		PartDefinition snout = partdefinition.addOrReplaceChild("snout",
				CubeListBuilder.create().texOffs(20, 11).addBox(-1.5F, -2.0F, -8.5F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -6.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(0, 86).addBox(-3.0F, -2.5F, 0.0F, 6.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 7.0F, -0.3839724F, 0.0F, 0.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(0, 98).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 18.2000008F, 13.0F, -0.2094395F, 0.0F, 0.0F));

		PartDefinition tail4 = partdefinition.addOrReplaceChild("tail4",
				CubeListBuilder.create().texOffs(0, 108).addBox(-1.5F, -1.5F, 0.0F, 3.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 19.5F, 18.0F, -0.0698132F, 0.0F, 0.0F));

		PartDefinition Lwing = partdefinition.addOrReplaceChild("Lwing",
				CubeListBuilder.create().texOffs(59, 0).addBox(-22.0F, 0.0F, -3.0F, 22.0F, 0.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 12.6000004F, 0.0F, 0.0F, 0.0F, 0.4014257F));

		PartDefinition Rwing = partdefinition.addOrReplaceChild("Rwing",
				CubeListBuilder.create().texOffs(59, 66).addBox(0.0F, 0.0F, -3.0F, 22.0F, 0.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 12.6000004F, 0.0F, 0.0F, 0.0F, -0.4014257F));

		PartDefinition Tail5 = partdefinition.addOrReplaceChild("Tail5",
				CubeListBuilder.create().texOffs(0, 116).addBox(-3.0F, 0.0F, 0.0F, 6.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 22.0F));

		PartDefinition Tail6 = partdefinition.addOrReplaceChild("Tail6",
				CubeListBuilder.create().texOffs(0, 123).addBox(-1.0F, 0.0F, 0.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 26.0F));

		PartDefinition Lneck1 = partdefinition.addOrReplaceChild("Lneck1",
				CubeListBuilder.create().texOffs(0, 45).addBox(-1.5F, -2.0F, -1.0F, 3.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 15.0F, -5.0F));

		PartDefinition Lneck = partdefinition.addOrReplaceChild("Lneck",
				CubeListBuilder.create().texOffs(0, 30).addBox(-1.5F, -8.0F, -1.0F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 14.0F, -6.0F));

		PartDefinition Lhead = partdefinition.addOrReplaceChild("Lhead",
				CubeListBuilder.create().texOffs(0, 20).addBox(-2.0F, -3.0F, -3.5F, 4.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.5F, 7.0F, -6.0F, -0.0174533F, 0.0F, 0.0F));

		PartDefinition Lsnout = partdefinition.addOrReplaceChild("Lsnout",
				CubeListBuilder.create().texOffs(0, 11).addBox(-1.5F, -2.0F, -8.5F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 7.0F, -6.0F));

		PartDefinition Rneck1 = partdefinition.addOrReplaceChild("Rneck1",
				CubeListBuilder.create().texOffs(40, 45).addBox(-1.5F, -2.0F, -1.0F, 3.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.5F, 15.0F, -5.0F));

		PartDefinition Rneck = partdefinition.addOrReplaceChild("Rneck",
				CubeListBuilder.create().texOffs(40, 31).addBox(-1.5F, -8.0F, -1.0F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.5F, 14.0F, -6.0F));

		PartDefinition Rhead = partdefinition.addOrReplaceChild("Rhead",
				CubeListBuilder.create().texOffs(40, 20).addBox(-2.0F, -3.0F, -3.5F, 4.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.5F, 7.0F, -6.0F));

		PartDefinition Rsnout = partdefinition.addOrReplaceChild("Rsnout",
				CubeListBuilder.create().texOffs(40, 11).addBox(-1.5F, -2.0F, -8.5F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.5F, 7.0F, -6.0F));

		PartDefinition headfin = partdefinition.addOrReplaceChild("headfin",
				CubeListBuilder.create().texOffs(20, 0).addBox(-0.5F, -3.0F, 1.0F, 1.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, -6.0F, -0.122173F, 0.0F, 0.0F));

		PartDefinition Lheadfin = partdefinition.addOrReplaceChild("Lheadfin",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, -3.0F, 1.0F, 1.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.5F, 7.0F, -6.0F, -0.122173F, 0.0F, 0.0F));

		PartDefinition Rheadfin = partdefinition.addOrReplaceChild("Rheadfin",
				CubeListBuilder.create().texOffs(40, 0).addBox(-0.5F, -3.0F, 1.0F, 1.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, 7.0F, -6.0F, -0.122173F, 0.0F, 0.0F));

		PartDefinition Backfin = partdefinition.addOrReplaceChild("Backfin",
				CubeListBuilder.create().texOffs(35, 57).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -1.0F, 0.5061455F, 0.0F, 0.0F));

		PartDefinition Rwing2 = partdefinition.addOrReplaceChild("Rwing2",
				CubeListBuilder.create().texOffs(59, 77).addBox(0.0F, 0.0F, -3.0F, 12.0F, 0.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 12.6000004F, 0.0F, 0.0F, 0.0F, -0.6981317F));

		PartDefinition Rwing3 = partdefinition.addOrReplaceChild("Rwing3",
				CubeListBuilder.create().texOffs(59, 88).addBox(0.0F, 0.0F, -3.0F, 10.0F, 0.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 12.6000004F, 0.0F, 0.0F, 0.0F, -0.0698132F));

		PartDefinition Lwing2 = partdefinition.addOrReplaceChild("Lwing2",
				CubeListBuilder.create().texOffs(59, 11).addBox(-12.0F, 0.0F, -3.0F, 12.0F, 0.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 12.6000004F, 0.0F, 0.0F, 0.0F, 0.6981317F));

		PartDefinition Lwing3 = partdefinition.addOrReplaceChild("Lwing3",
				CubeListBuilder.create().texOffs(59, 22).addBox(-10.0F, 0.0F, -3.0F, 10.0F, 0.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 12.6000004F, 0.0F, 0.0F, 0.0F, 0.0698132F));

		PartDefinition Ljaw = partdefinition.addOrReplaceChild("Ljaw",
				CubeListBuilder.create().texOffs(30, 70).addBox(-1.5F, 1.0F, -5.0F, 3.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.5F, 7.0F, -7.0F, 0.2443461F, 0.0F, 0.0F));

		PartDefinition jaw = partdefinition.addOrReplaceChild("jaw",
				CubeListBuilder.create().texOffs(30, 80).addBox(-1.5F, 1.0F, -5.0F, 3.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, -7.0F, 0.2443461F, 0.0F, 0.0F));

		PartDefinition Rjaw = partdefinition.addOrReplaceChild("Rjaw",
				CubeListBuilder.create().texOffs(30, 90).addBox(-1.5F, 1.0F, -5.0F, 3.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, 7.0F, -7.0F, 0.2443461F, 0.0F, 0.0F));

		PartDefinition Lpower = partdefinition.addOrReplaceChild("Lpower",
				CubeListBuilder.create().texOffs(30, 100).addBox(-2.0F, -2.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 17.0F, -5.0F));

		PartDefinition Cpower = partdefinition.addOrReplaceChild("Cpower",
				CubeListBuilder.create().texOffs(50, 100).addBox(-2.0F, -2.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, -5.0F));

		PartDefinition Rpower = partdefinition.addOrReplaceChild("Rpower",
				CubeListBuilder.create().texOffs(70, 100).addBox(-2.0F, -2.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.5F, 17.0F, -5.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedThePrincessModelAnimation.ConvertedThePrincessModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedThePrincessModelAnimation.ConvertedThePrincessModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neckbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.snout.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lneck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lneck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lhead.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lsnout.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rneck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rneck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rhead.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rsnout.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lheadfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rheadfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Backfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Ljaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rjaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lpower.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Cpower.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rpower.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
