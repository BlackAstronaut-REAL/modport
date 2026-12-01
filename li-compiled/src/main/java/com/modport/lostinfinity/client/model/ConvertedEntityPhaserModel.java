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

public class ConvertedEntityPhaserModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_phaser_model"), "main");
	private final ModelPart legr;
	private final ModelPart legl2;
	private final ModelPart headL2;
	private final ModelPart bodyL2;
	private final ModelPart headR2;
	private final ModelPart bodyL;
	private final ModelPart bodyR;
	private final ModelPart legl;
	private final ModelPart headR;
	private final ModelPart bodyR2;
	private final ModelPart legr2;
	private final ModelPart headL;
	private final ModelPart headL3;
	private final ModelPart headR3;

	public ConvertedEntityPhaserModel(ModelPart root) {
		this.root = root;
		this.legr = root.getChild("legr");
		this.legl2 = root.getChild("legl2");
		this.headL2 = root.getChild("headL2");
		this.bodyL2 = root.getChild("bodyL2");
		this.headR2 = root.getChild("headR2");
		this.bodyL = root.getChild("bodyL");
		this.bodyR = root.getChild("bodyR");
		this.legl = root.getChild("legl");
		this.headR = root.getChild("headR");
		this.bodyR2 = root.getChild("bodyR2");
		this.legr2 = root.getChild("legr2");
		this.headL = root.getChild("headL");
		this.headL3 = this.headL.getChild("headL3");
		this.headR3 = this.headR.getChild("headR3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition legr = partdefinition.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 13.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.9F, 12.0F, 0.1F, 0.0F, 0.0F, 0.5235988F));

		PartDefinition legl2 = partdefinition.addOrReplaceChild("legl2",
				CubeListBuilder.create().texOffs(24, 55).addBox(-2.0F, 11.0F, -6.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.9F, 12.0F, 0.1F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition headL2 = partdefinition.addOrReplaceChild("headL2",
				CubeListBuilder.create().texOffs(25, 0).addBox(-1.5F, -3.0F, -3.5F, 3.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(10.0F, 3.0F, 0.0F));

		PartDefinition bodyL2 = partdefinition.addOrReplaceChild("bodyL2",
				CubeListBuilder.create().texOffs(16, 45).addBox(2.0F, -1.5F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 2.5F, 0.0F));

		PartDefinition headR2 = partdefinition.addOrReplaceChild("headR2",
				CubeListBuilder.create().texOffs(31, 16).addBox(-1.5F, -3.0F, -3.5F, 3.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-10.0F, 3.0F, 0.0F));

		PartDefinition bodyL = partdefinition.addOrReplaceChild("bodyL",
				CubeListBuilder.create().texOffs(37, 16).addBox(0.0F, 0.0F, -3.0F, 4.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.5F, 0.0F));

		PartDefinition bodyR = partdefinition.addOrReplaceChild("bodyR",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -3.0F, 4.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.5F, 0.0F));

		PartDefinition legl = partdefinition.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(0, 35).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 13.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.9F, 12.0F, 0.1F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition headR = partdefinition.addOrReplaceChild("headR",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, 0.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-10.0F, 3.0F, 0.0F));

		PartDefinition bodyR2 = partdefinition.addOrReplaceChild("bodyR2",
				CubeListBuilder.create().texOffs(16, 35).addBox(-10.0F, -1.5F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 2.5F, 0.0F));

		PartDefinition legr2 = partdefinition.addOrReplaceChild("legr2",
				CubeListBuilder.create().texOffs(0, 55).addBox(-2.0F, 11.0F, -6.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.9F, 12.0F, 0.1F, 0.0F, 0.0F, 0.5235988F));

		PartDefinition headL = partdefinition.addOrReplaceChild("headL",
				CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, 0.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(10.0F, 3.0F, 0.0F));

		PartDefinition headL3 = headL.addOrReplaceChild("headL3",
				CubeListBuilder.create().texOffs(45, 52).addBox(-3.0F, -3.0F, 0.0F, 6.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, -3.5F));

		PartDefinition headR3 = headR.addOrReplaceChild("headR3",
				CubeListBuilder.create().texOffs(45, 37).addBox(-3.0F, -3.0F, 0.0F, 6.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.0F, -3.5F, 0.0F, 0.1570796F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityPhaserModelAnimation.ConvertedEntityPhaserModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityPhaserModelAnimation.ConvertedEntityPhaserModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("headL2").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.legr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headL2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodyL2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headR2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodyL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodyR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodyR2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
