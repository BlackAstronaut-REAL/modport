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

public class ConvertedScorpionModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_scorpion_model"), "main");
	private final ModelPart body;
	private final ModelPart tail1;
	private final ModelPart tail2;
	private final ModelPart tail3;
	private final ModelPart tail4;
	private final ModelPart tail5;
	private final ModelPart tail6;
	private final ModelPart lleg1;
	private final ModelPart rleg1;
	private final ModelPart rleg2;
	private final ModelPart lleg3;
	private final ModelPart rleg4;
	private final ModelPart rleg3;
	private final ModelPart lleg4;
	private final ModelPart lleg2;
	private final ModelPart head;
	private final ModelPart larm2;
	private final ModelPart rarm2;
	private final ModelPart larm1;
	private final ModelPart rarm1;
	private final ModelPart lclaw;
	private final ModelPart rclaw;

	public ConvertedScorpionModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.tail1 = root.getChild("tail1");
		this.tail2 = root.getChild("tail2");
		this.tail3 = root.getChild("tail3");
		this.tail4 = root.getChild("tail4");
		this.tail5 = root.getChild("tail5");
		this.tail6 = root.getChild("tail6");
		this.lleg1 = root.getChild("lleg1");
		this.rleg1 = root.getChild("rleg1");
		this.rleg2 = root.getChild("rleg2");
		this.lleg3 = root.getChild("lleg3");
		this.rleg4 = root.getChild("rleg4");
		this.rleg3 = root.getChild("rleg3");
		this.lleg4 = root.getChild("lleg4");
		this.lleg2 = root.getChild("lleg2");
		this.head = root.getChild("head");
		this.larm2 = root.getChild("larm2");
		this.rarm2 = root.getChild("rarm2");
		this.larm1 = root.getChild("larm1");
		this.rarm1 = root.getChild("rarm1");
		this.lclaw = root.getChild("lclaw");
		this.rclaw = root.getChild("rclaw");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 4.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 17.0F, -4.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(28, 0).addBox(0.0F, 0.0F, 0.0F, 4.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 17.0F, 3.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(46, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, 16.7999992F, 6.0F, 1.029744F, 0.0F, 0.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(62, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, 14.5F, 8.0F, 1.7278759F, 0.0F, 0.0F));

		PartDefinition tail4 = partdefinition.addOrReplaceChild("tail4",
				CubeListBuilder.create().texOffs(0, 17).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 12.0F, 9.0F, 2.513274F, 0.0F, 0.0F));

		PartDefinition tail5 = partdefinition.addOrReplaceChild("tail5",
				CubeListBuilder.create().texOffs(70, 7).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 9.0F, 6.0F, 3.141593F, 0.0F, 0.0F));

		PartDefinition tail6 = partdefinition.addOrReplaceChild("tail6",
				CubeListBuilder.create().texOffs(62, 7).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, 8.0F, 2.0F, 3.141593F, 0.0F, 0.0F));

		PartDefinition lleg1 = partdefinition.addOrReplaceChild("lleg1",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.0F, 0.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 18.0F, -3.0F, 0.0F, 0.4886922F, 0.3665191F));

		PartDefinition rleg1 = partdefinition.addOrReplaceChild("rleg1",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.0F, 0.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 18.0F, -1.0F, 0.0F, 2.6529F, -0.3665191F));

		PartDefinition rleg2 = partdefinition.addOrReplaceChild("rleg2",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.0F, 0.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 18.0F, 1.0F, 0.0F, 2.8972471F, -0.3665191F));

		PartDefinition lleg3 = partdefinition.addOrReplaceChild("lleg3",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.0F, 0.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 18.0F, 1.0F, 0.0F, -0.2443461F, 0.3665191F));

		PartDefinition rleg4 = partdefinition.addOrReplaceChild("rleg4",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.0F, 0.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 18.0F, 5.0F, 0.0F, -2.6529F, -0.3665191F));

		PartDefinition rleg3 = partdefinition.addOrReplaceChild("rleg3",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.0F, 0.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 18.0F, 3.0F, 0.0F, -2.8972471F, -0.3665191F));

		PartDefinition lleg4 = partdefinition.addOrReplaceChild("lleg4",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.0F, 0.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 18.0F, 3.0F, 0.0F, -0.4886922F, 0.3665191F));

		PartDefinition lleg2 = partdefinition.addOrReplaceChild("lleg2",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.0F, 0.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 18.0F, -1.0F, 0.0F, 0.2443461F, 0.3665191F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(28, 9).addBox(0.0F, 0.0F, 0.0F, 5.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.5F, 17.5F, -8.0F));

		PartDefinition larm2 = partdefinition.addOrReplaceChild("larm2",
				CubeListBuilder.create().texOffs(46, 8).addBox(0.0F, 0.0F, 0.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 18.0F, -6.0F, 0.0F, 0.5235988F, 0.1745329F));

		PartDefinition rarm2 = partdefinition.addOrReplaceChild("rarm2",
				CubeListBuilder.create().texOffs(46, 8).addBox(0.0F, 0.0F, -2.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 18.0F, -6.0F, 0.0F, 2.6179941F, -0.1745329F));

		PartDefinition larm1 = partdefinition.addOrReplaceChild("larm1",
				CubeListBuilder.create().texOffs(70, 13).addBox(-2.0F, 0.0F, -3.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 19.0F, -7.1999998F, 0.1745329F, 0.1745329F, 0.0F));

		PartDefinition rarm1 = partdefinition.addOrReplaceChild("rarm1",
				CubeListBuilder.create().texOffs(70, 13).addBox(0.0F, 0.0F, -3.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 19.0F, -7.1999998F, 0.1745329F, -0.1745329F, 0.0F));

		PartDefinition lclaw = partdefinition.addOrReplaceChild("lclaw",
				CubeListBuilder.create().texOffs(46, 12).addBox(-3.0F, 0.0F, -4.0F, 3.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 19.0F, -10.0F, 0.0174533F, 0.3839724F, 0.1396263F));

		PartDefinition rclaw = partdefinition.addOrReplaceChild("rclaw",
				CubeListBuilder.create().texOffs(46, 12).addBox(0.0F, 0.0F, -4.0F, 3.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 19.0F, -10.0F, 0.0174533F, -0.3839724F, 0.1396263F));

		return LayerDefinition.create(meshdefinition, 88, 24);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedScorpionModelAnimation.ConvertedScorpionModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedScorpionModelAnimation.ConvertedScorpionModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
