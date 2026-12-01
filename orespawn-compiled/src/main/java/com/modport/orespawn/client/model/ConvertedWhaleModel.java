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

public class ConvertedWhaleModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_whale_model"), "main");
	private final ModelPart belly;
	private final ModelPart body;
	private final ModelPart back;
	private final ModelPart tail1;
	private final ModelPart tail2;
	private final ModelPart tailfin1;
	private final ModelPart tailfin2;
	private final ModelPart backfin;
	private final ModelPart head;
	private final ModelPart jaw;
	private final ModelPart lfin1;
	private final ModelPart lfin2;
	private final ModelPart rfin1;
	private final ModelPart rfin2;

	public ConvertedWhaleModel(ModelPart root) {
		this.root = root;
		this.belly = root.getChild("belly");
		this.body = root.getChild("body");
		this.back = root.getChild("back");
		this.tail1 = root.getChild("tail1");
		this.tail2 = root.getChild("tail2");
		this.tailfin1 = root.getChild("tailfin1");
		this.tailfin2 = root.getChild("tailfin2");
		this.backfin = root.getChild("backfin");
		this.head = root.getChild("head");
		this.jaw = root.getChild("jaw");
		this.lfin1 = root.getChild("lfin1");
		this.lfin2 = root.getChild("lfin2");
		this.rfin1 = root.getChild("rfin1");
		this.rfin2 = root.getChild("rfin2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition belly = partdefinition.addOrReplaceChild("belly",
				CubeListBuilder.create().texOffs(0, 92).addBox(-6.0F, 0.0F, 0.0F, 12.0F, 2.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 22.0F, 6.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 188).addBox(-10.0F, 0.0F, 0.0F, 20.0F, 12.0F, 52.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 10.0F, 0.0F));

		PartDefinition back = partdefinition.addOrReplaceChild("back",
				CubeListBuilder.create().texOffs(0, 45).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 2.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 8.0F, 3.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(186, 0).addBox(-6.0F, 0.0F, 0.0F, 12.0F, 7.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.0F, 52.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(186, 24).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 5.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, 66.0F));

		PartDefinition tailfin1 = partdefinition.addOrReplaceChild("tailfin1",
				CubeListBuilder.create().texOffs(186, 43).addBox(0.0F, 0.0F, 0.0F, 17.0F, 2.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 13.0F, 74.0F, 0.0872665F, -0.0872665F, 0.0F));

		PartDefinition tailfin2 = partdefinition.addOrReplaceChild("tailfin2",
				CubeListBuilder.create().texOffs(186, 59).addBox(-17.0F, 0.0F, 0.0F, 17.0F, 2.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 13.0F, 74.0F, 0.0872665F, 0.0872665F, 0.0F));

		PartDefinition backfin = partdefinition.addOrReplaceChild("backfin",
				CubeListBuilder.create().texOffs(0, 15).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 4.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 11.0F, 0.3665191F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 155).addBox(-8.0F, 0.0F, -16.0F, 16.0F, 8.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.0F, -6.0F));

		PartDefinition jaw = partdefinition.addOrReplaceChild("jaw",
				CubeListBuilder.create().texOffs(0, 130).addBox(-7.0F, -1.0F, -20.0F, 14.0F, 2.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 20.0F, 0.0F, 0.0698132F, 0.0F, 0.0F));

		PartDefinition lfin1 = partdefinition.addOrReplaceChild("lfin1",
				CubeListBuilder.create().texOffs(96, 0).addBox(0.0F, -1.0F, -3.0F, 4.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 18.0F, 8.0F, 0.0F, -0.0872665F, 0.0F));

		PartDefinition lfin2 = partdefinition.addOrReplaceChild("lfin2",
				CubeListBuilder.create().texOffs(120, 0).addBox(2.0F, -0.5F, -3.0F, 22.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 18.0F, 8.0F, 0.0F, -0.0872665F, 0.0F));

		PartDefinition rfin1 = partdefinition.addOrReplaceChild("rfin1",
				CubeListBuilder.create().texOffs(96, 12).addBox(-4.0F, -1.0F, -3.0F, 4.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 18.0F, 8.0F, 0.0F, 0.0872665F, 0.0F));

		PartDefinition rfin2 = partdefinition.addOrReplaceChild("rfin2",
				CubeListBuilder.create().texOffs(120, 13).addBox(-24.0F, -0.5F, -3.0F, 22.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 18.0F, 8.0F, 0.0F, 0.0872665F, 0.0F));

		return LayerDefinition.create(meshdefinition, 256, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedWhaleModelAnimation.ConvertedWhaleModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.belly.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.back.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.backfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
