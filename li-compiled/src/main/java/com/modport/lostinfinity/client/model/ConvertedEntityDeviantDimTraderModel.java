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

public class ConvertedEntityDeviantDimTraderModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_dim_trader_model"), "main");
	private final ModelPart head;
	private final ModelPart goggleBL;
	private final ModelPart nose;
	private final ModelPart goggleBandBL;
	private final ModelPart rightarm;
	private final ModelPart jacket;
	private final ModelPart goggleTL;
	private final ModelPart leftarm;
	private final ModelPart leftleg;
	private final ModelPart globe;
	private final ModelPart headfin2;
	private final ModelPart goggleBR;
	private final ModelPart goggleBandTL;
	private final ModelPart goggleBandTR;
	private final ModelPart leftfin2;
	private final ModelPart headfin3;
	private final ModelPart goggleBandtop;
	private final ModelPart goggleBandBR;
	private final ModelPart body;
	private final ModelPart headfin4;
	private final ModelPart leftfin1;
	private final ModelPart rightleg;
	private final ModelPart rightfin1;
	private final ModelPart headfin1;
	private final ModelPart goggleBandbot;
	private final ModelPart headfin5;
	private final ModelPart goggleTR;
	private final ModelPart rightfin2;

	public ConvertedEntityDeviantDimTraderModel(ModelPart root) {
		this.root = root;
		this.head = root.getChild("head");
		this.goggleBL = this.head.getChild("goggleBL");
		this.nose = this.head.getChild("nose");
		this.goggleBandBL = this.head.getChild("goggleBandBL");
		this.rightarm = root.getChild("rightarm");
		this.jacket = root.getChild("jacket");
		this.goggleTL = this.head.getChild("goggleTL");
		this.leftarm = root.getChild("leftarm");
		this.leftleg = root.getChild("leftleg");
		this.globe = root.getChild("globe");
		this.headfin2 = this.head.getChild("headfin2");
		this.goggleBR = this.head.getChild("goggleBR");
		this.goggleBandTL = this.head.getChild("goggleBandTL");
		this.goggleBandTR = this.head.getChild("goggleBandTR");
		this.leftfin2 = this.leftarm.getChild("leftfin2");
		this.headfin3 = this.head.getChild("headfin3");
		this.goggleBandtop = this.head.getChild("goggleBandtop");
		this.goggleBandBR = this.head.getChild("goggleBandBR");
		this.body = root.getChild("body");
		this.headfin4 = this.head.getChild("headfin4");
		this.leftfin1 = this.leftarm.getChild("leftfin1");
		this.rightleg = root.getChild("rightleg");
		this.rightfin1 = this.rightarm.getChild("rightfin1");
		this.headfin1 = this.head.getChild("headfin1");
		this.goggleBandbot = this.head.getChild("goggleBandbot");
		this.headfin5 = this.head.getChild("headfin5");
		this.goggleTR = this.head.getChild("goggleTR");
		this.rightfin2 = this.rightarm.getChild("rightfin2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -10.0F, -4.0F, 8.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition goggleBL = head.addOrReplaceChild("goggleBL",
				CubeListBuilder.create().texOffs(36, 3).addBox(1.0F, -5.0F, -5.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition nose = head.addOrReplaceChild("nose",
				CubeListBuilder.create().texOffs(24, 0).addBox(-1.0F, -1.0F, -6.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, 0.0F));

		PartDefinition goggleBandBL = head.addOrReplaceChild("goggleBandBL",
				CubeListBuilder.create().texOffs(36, 11).addBox(4.0F, -4.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rightarm = partdefinition.addOrReplaceChild("rightarm",
				CubeListBuilder.create().texOffs(44, 22).addBox(-8.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, -1.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition jacket = partdefinition.addOrReplaceChild("jacket",
				CubeListBuilder.create().texOffs(0, 38).addBox(-4.0F, 0.0F, -3.0F, 8.0F, 18.0F, 6.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition goggleTL = head.addOrReplaceChild("goggleTL",
				CubeListBuilder.create().texOffs(36, 3).addBox(1.0F, -8.5F, -5.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition leftarm = partdefinition.addOrReplaceChild("leftarm",
				CubeListBuilder.create().texOffs(44, 22).addBox(4.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, -1.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition leftleg = partdefinition.addOrReplaceChild("leftleg",
				CubeListBuilder.create().texOffs(0, 22).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.0F, 12.0F, 0.0F));

		PartDefinition globe = partdefinition.addOrReplaceChild("globe",
				CubeListBuilder.create().texOffs(28, 47).mirror().addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 4.0F, -10.0F));

		PartDefinition headfin2 = head.addOrReplaceChild("headfin2",
				CubeListBuilder.create().texOffs(45, 0).mirror().addBox(-0.5F, 0.0F, 0.0F, 1.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-4.0F, -13.0F, -3.0F, 0.0F, 0.0F, -0.4363323F));

		PartDefinition goggleBR = head.addOrReplaceChild("goggleBR",
				CubeListBuilder.create().texOffs(36, 3).addBox(-4.0F, -5.0F, -5.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition goggleBandTL = head.addOrReplaceChild("goggleBandTL",
				CubeListBuilder.create().texOffs(36, 11).addBox(4.0F, -8.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition goggleBandTR = head.addOrReplaceChild("goggleBandTR",
				CubeListBuilder.create().texOffs(36, 11).addBox(-5.0F, -8.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition leftfin2 = leftarm.addOrReplaceChild("leftfin2",
				CubeListBuilder.create().texOffs(53, 39).addBox(5.5F, 0.0F, 0.0F, 4.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, 0.0F));

		PartDefinition headfin3 = head.addOrReplaceChild("headfin3",
				CubeListBuilder.create().texOffs(45, 0).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -15.0F, -3.0F));

		PartDefinition goggleBandtop = head.addOrReplaceChild("goggleBandtop",
				CubeListBuilder.create().texOffs(46, 3).addBox(-1.0F, -8.0F, -5.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition goggleBandBR = head.addOrReplaceChild("goggleBandBR",
				CubeListBuilder.create().texOffs(36, 11).addBox(-5.0F, -4.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 20).addBox(-4.0F, 0.0F, -3.0F, 8.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition headfin4 = head.addOrReplaceChild("headfin4",
				CubeListBuilder.create().texOffs(45, 0).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -7.5F, -3.0F, 0.0F, 0.0F, 0.9599311F));

		PartDefinition leftfin1 = leftarm.addOrReplaceChild("leftfin1",
				CubeListBuilder.create().texOffs(53, 39).addBox(5.5F, 0.0F, 0.0F, 4.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, -1.5F));

		PartDefinition rightleg = partdefinition.addOrReplaceChild("rightleg",
				CubeListBuilder.create().texOffs(0, 22).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 12.0F, 0.0F));

		PartDefinition rightfin1 = rightarm.addOrReplaceChild("rightfin1",
				CubeListBuilder.create().texOffs(53, 39).mirror().addBox(-9.5F, 0.0F, 0.0F, 4.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, -4.0F, -1.5F));

		PartDefinition headfin1 = head.addOrReplaceChild("headfin1",
				CubeListBuilder.create().texOffs(45, 0).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, -13.0F, -3.0F, 0.0F, 0.0F, 0.4363323F));

		PartDefinition goggleBandbot = head.addOrReplaceChild("goggleBandbot",
				CubeListBuilder.create().texOffs(46, 3).addBox(-1.0F, -4.5F, -5.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition headfin5 = head.addOrReplaceChild("headfin5",
				CubeListBuilder.create().texOffs(45, 0).mirror().addBox(-0.5F, 0.0F, 0.0F, 1.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-7.0F, -7.5F, -3.0F, 0.0F, 0.0F, -0.9599311F));

		PartDefinition goggleTR = head.addOrReplaceChild("goggleTR",
				CubeListBuilder.create().texOffs(36, 3).addBox(-4.0F, -8.5F, -5.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rightfin2 = rightarm.addOrReplaceChild("rightfin2",
				CubeListBuilder.create().texOffs(53, 39).mirror().addBox(-9.5F, 0.0F, 0.0F, 4.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, -4.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantDimTraderModelAnimation.ConvertedEntityDeviantDimTraderModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDeviantDimTraderModelAnimation.ConvertedEntityDeviantDimTraderModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jacket.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.globe.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
