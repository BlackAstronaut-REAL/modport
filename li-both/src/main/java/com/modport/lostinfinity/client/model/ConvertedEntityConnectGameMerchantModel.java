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
import org.joml.Vector3f;

public class ConvertedEntityConnectGameMerchantModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_connect_game_merchant_model"), "main");
	private final ModelPart body;
	private final ModelPart head;
	private final ModelPart goggleBR;
	private final ModelPart nose;
	private final ModelPart goggleBandbot;
	private final ModelPart rightleg;
	private final ModelPart leftarm;
	private final ModelPart goggleBL;
	private final ModelPart rightarm;
	private final ModelPart goggleTR;
	private final ModelPart goggleBandtop;
	private final ModelPart armsconnect;
	private final ModelPart goggleBandTR;
	private final ModelPart jacket;
	private final ModelPart goggleBandBL;
	private final ModelPart goggleBandTL;
	private final ModelPart leftleg;
	private final ModelPart goggleTL;
	private final ModelPart goggleBandBR;

	public ConvertedEntityConnectGameMerchantModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.head = root.getChild("head");
		this.goggleBR = this.head.getChild("goggleBR");
		this.nose = this.head.getChild("nose");
		this.goggleBandbot = this.head.getChild("goggleBandbot");
		this.rightleg = root.getChild("rightleg");
		this.leftarm = root.getChild("leftarm");
		this.goggleBL = this.head.getChild("goggleBL");
		this.rightarm = root.getChild("rightarm");
		this.goggleTR = this.head.getChild("goggleTR");
		this.goggleBandtop = this.head.getChild("goggleBandtop");
		this.armsconnect = root.getChild("armsconnect");
		this.goggleBandTR = this.head.getChild("goggleBandTR");
		this.jacket = root.getChild("jacket");
		this.goggleBandBL = this.head.getChild("goggleBandBL");
		this.goggleBandTL = this.head.getChild("goggleBandTL");
		this.leftleg = root.getChild("leftleg");
		this.goggleTL = this.head.getChild("goggleTL");
		this.goggleBandBR = this.head.getChild("goggleBandBR");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 20).addBox(-4.0F, 0.0F, -3.0F, 8.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -10.0F, -4.0F, 8.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition goggleBR = head.addOrReplaceChild("goggleBR",
				CubeListBuilder.create().texOffs(36, 3).addBox(-4.0F, -5.0F, -5.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition nose = head.addOrReplaceChild("nose",
				CubeListBuilder.create().texOffs(24, 0).addBox(-1.0F, -1.0F, -6.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, 0.0F));

		PartDefinition goggleBandbot = head.addOrReplaceChild("goggleBandbot",
				CubeListBuilder.create().texOffs(46, 3).addBox(-1.0F, -4.5F, -5.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rightleg = partdefinition.addOrReplaceChild("rightleg",
				CubeListBuilder.create().texOffs(0, 22).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 12.0F, 0.0F));

		PartDefinition leftarm = partdefinition.addOrReplaceChild("leftarm",
				CubeListBuilder.create().texOffs(44, 22).addBox(4.0F, -2.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, -1.0F, -0.749968F, 0.0F, 0.0F));

		PartDefinition goggleBL = head.addOrReplaceChild("goggleBL",
				CubeListBuilder.create().texOffs(36, 3).addBox(1.0F, -5.0F, -5.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rightarm = partdefinition.addOrReplaceChild("rightarm",
				CubeListBuilder.create().texOffs(44, 22).addBox(-8.0F, -2.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, -1.0F, -0.749968F, 0.0F, 0.0F));

		PartDefinition goggleTR = head.addOrReplaceChild("goggleTR",
				CubeListBuilder.create().texOffs(36, 3).addBox(-4.0F, -8.5F, -5.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition goggleBandtop = head.addOrReplaceChild("goggleBandtop",
				CubeListBuilder.create().texOffs(46, 3).addBox(-1.0F, -8.0F, -5.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition armsconnect = partdefinition.addOrReplaceChild("armsconnect",
				CubeListBuilder.create().texOffs(40, 38).addBox(-4.0F, 2.0F, -2.0F, 8.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, -1.0F, -0.749968F, 0.0F, 0.0F));

		PartDefinition goggleBandTR = head.addOrReplaceChild("goggleBandTR",
				CubeListBuilder.create().texOffs(36, 11).addBox(-5.0F, -8.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition jacket = partdefinition.addOrReplaceChild("jacket",
				CubeListBuilder.create().texOffs(0, 38).addBox(-4.0F, 0.0F, -3.0F, 8.0F, 18.0F, 6.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition goggleBandBL = head.addOrReplaceChild("goggleBandBL",
				CubeListBuilder.create().texOffs(36, 11).addBox(4.0F, -4.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition goggleBandTL = head.addOrReplaceChild("goggleBandTL",
				CubeListBuilder.create().texOffs(36, 11).addBox(4.0F, -8.0F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition leftleg = partdefinition.addOrReplaceChild("leftleg",
				CubeListBuilder.create().texOffs(0, 22).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.0F, 12.0F, 0.0F));

		PartDefinition goggleTL = head.addOrReplaceChild("goggleTL",
				CubeListBuilder.create().texOffs(36, 3).addBox(1.0F, -8.5F, -5.0F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition goggleBandBR = head.addOrReplaceChild("goggleBandBR",
				CubeListBuilder.create().texOffs(36, 11).addBox(-5.0F, -4.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armsconnect.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jacket.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
