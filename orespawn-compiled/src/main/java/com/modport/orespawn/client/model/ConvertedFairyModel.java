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

public class ConvertedFairyModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_fairy_model"), "main");
	private final ModelPart head;
	private final ModelPart chest;
	private final ModelPart waist;
	private final ModelPart hips;
	private final ModelPart lleg1;
	private final ModelPart lleg2;
	private final ModelPart rleg;
	private final ModelPart b1;
	private final ModelPart b2;
	private final ModelPart larm;
	private final ModelPart rarm;
	private final ModelPart lwing2;
	private final ModelPart lwing1;
	private final ModelPart rwing2;
	private final ModelPart rwing1;

	public ConvertedFairyModel(ModelPart root) {
		this.root = root;
		this.head = root.getChild("head");
		this.chest = root.getChild("chest");
		this.waist = root.getChild("waist");
		this.hips = root.getChild("hips");
		this.lleg1 = root.getChild("lleg1");
		this.lleg2 = root.getChild("lleg2");
		this.rleg = root.getChild("rleg");
		this.b1 = root.getChild("b1");
		this.b2 = root.getChild("b2");
		this.larm = root.getChild("larm");
		this.rarm = root.getChild("rarm");
		this.lwing2 = root.getChild("lwing2");
		this.lwing1 = root.getChild("lwing1");
		this.rwing2 = root.getChild("rwing2");
		this.rwing1 = root.getChild("rwing1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.5F, -5.0F, -2.5F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition chest = partdefinition.addOrReplaceChild("chest",
				CubeListBuilder.create().texOffs(31, 5).addBox(-3.5F, 0.0F, -1.0F, 7.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition waist = partdefinition.addOrReplaceChild("waist",
				CubeListBuilder.create().texOffs(33, 13).addBox(-2.5F, 4.0F, -1.0F, 5.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition hips = partdefinition.addOrReplaceChild("hips",
				CubeListBuilder.create().texOffs(31, 20).addBox(-3.0F, 7.0F, -1.0F, 6.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition lleg1 = partdefinition.addOrReplaceChild("lleg1",
				CubeListBuilder.create().texOffs(53, 8).addBox(0.0F, 0.0F, 0.0F, 2.0F, 7.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 10.0F, 0.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition lleg2 = partdefinition.addOrReplaceChild("lleg2",
				CubeListBuilder.create().texOffs(53, 18).addBox(0.0F, 0.0F, 0.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 15.0F, -5.0F, 0.7679449F, 0.0F, 0.0F));

		PartDefinition rleg = partdefinition.addOrReplaceChild("rleg",
				CubeListBuilder.create().texOffs(51, 30).addBox(-3.0F, 0.0F, 0.0F, 2.0F, 13.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.0F, 0.0F));

		PartDefinition b1 = partdefinition.addOrReplaceChild("b1",
				CubeListBuilder.create().texOffs(42, 1).addBox(1.0F, 1.0F, -2.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 0.0F));

		PartDefinition b2 = partdefinition.addOrReplaceChild("b2",
				CubeListBuilder.create().texOffs(32, 1).addBox(-3.0F, 2.0F, -2.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition larm = partdefinition.addOrReplaceChild("larm",
				CubeListBuilder.create().texOffs(7, 14).addBox(0.0F, 0.0F, 0.0F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 0.0F, 0.0F, -0.0174533F, 0.0F, -0.122173F));

		PartDefinition rarm = partdefinition.addOrReplaceChild("rarm",
				CubeListBuilder.create().texOffs(2, 14).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 0.0F, 0.0F, -0.0174533F, 0.0F, 0.122173F));

		PartDefinition lwing2 = partdefinition.addOrReplaceChild("lwing2",
				CubeListBuilder.create().texOffs(0, 47).addBox(0.0F, -9.0F, 0.0F, 26.0F, 16.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 0.0F, 2.0F, 0.0F, -0.5934119F, 0.0F));

		PartDefinition lwing1 = partdefinition.addOrReplaceChild("lwing1",
				CubeListBuilder.create().texOffs(0, 30).addBox(0.0F, -7.0F, 0.0F, 24.0F, 16.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 3.0F, 2.0F, 0.0F, -0.8203047F, 0.0F));

		PartDefinition rwing2 = partdefinition.addOrReplaceChild("rwing2",
				CubeListBuilder.create().texOffs(0, 30).addBox(0.0F, -7.0F, 0.0F, 24.0F, 16.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 3.0F, 2.0F, 0.0F, -2.356194F, 0.0F));

		PartDefinition rwing1 = partdefinition.addOrReplaceChild("rwing1",
				CubeListBuilder.create().texOffs(0, 47).addBox(0.0F, -9.0F, 0.0F, 26.0F, 16.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 0.0F, 2.0F, 0.0F, -2.5481811F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedFairyModelAnimation.ConvertedFairyModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.chest.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.waist.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hips.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.b2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lwing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
