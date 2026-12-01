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

public class ConvertedRobot3Model<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_robot3_model"), "main");
	private final ModelPart rleg1;
	private final ModelPart lleg1;
	private final ModelPart rleg2;
	private final ModelPart lleg2;
	private final ModelPart hips;
	private final ModelPart waist1;
	private final ModelPart waist2;
	private final ModelPart body3;
	private final ModelPart lazer;
	private final ModelPart body2;
	private final ModelPart body1;
	private final ModelPart body4;
	private final ModelPart waist3;
	private final ModelPart larm3;
	private final ModelPart rarm3;
	private final ModelPart larm2;
	private final ModelPart rarm2;
	private final ModelPart larm1;
	private final ModelPart rarm1;

	public ConvertedRobot3Model(ModelPart root) {
		this.root = root;
		this.rleg1 = root.getChild("rleg1");
		this.lleg1 = root.getChild("lleg1");
		this.rleg2 = root.getChild("rleg2");
		this.lleg2 = root.getChild("lleg2");
		this.hips = root.getChild("hips");
		this.waist1 = root.getChild("waist1");
		this.waist2 = root.getChild("waist2");
		this.body3 = root.getChild("body3");
		this.lazer = root.getChild("lazer");
		this.body2 = root.getChild("body2");
		this.body1 = root.getChild("body1");
		this.body4 = root.getChild("body4");
		this.waist3 = root.getChild("waist3");
		this.larm3 = root.getChild("larm3");
		this.rarm3 = root.getChild("rarm3");
		this.larm2 = root.getChild("larm2");
		this.rarm2 = root.getChild("rarm2");
		this.larm1 = root.getChild("larm1");
		this.rarm1 = root.getChild("rarm1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition rleg1 = partdefinition.addOrReplaceChild("rleg1",
				CubeListBuilder.create().texOffs(20, 100).addBox(-23.0F, 26.0F, -8.0F, 16.0F, 29.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, -31.0F, 0.0F));

		PartDefinition lleg1 = partdefinition.addOrReplaceChild("lleg1",
				CubeListBuilder.create().texOffs(20, 159).addBox(7.0F, 25.0F, -8.0F, 16.0F, 29.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(9.0F, -30.0F, 0.0F));

		PartDefinition rleg2 = partdefinition.addOrReplaceChild("rleg2",
				CubeListBuilder.create().texOffs(20, 212).addBox(-14.0F, 0.0F, -7.0F, 14.0F, 29.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, -31.0F, 0.0F, 0.0F, 0.0F, 0.2792527F));

		PartDefinition lleg2 = partdefinition.addOrReplaceChild("lleg2",
				CubeListBuilder.create().texOffs(20, 265).addBox(0.0F, 0.0F, -7.0F, 13.0F, 29.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, -31.0F, 0.0F, 0.0F, 0.0F, -0.2792527F));

		PartDefinition hips = partdefinition.addOrReplaceChild("hips",
				CubeListBuilder.create().texOffs(20, 316).addBox(0.0F, 0.0F, 0.0F, 18.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, -43.0F, -8.0F));

		PartDefinition waist1 = partdefinition.addOrReplaceChild("waist1",
				CubeListBuilder.create().texOffs(20, 359).addBox(0.0F, 0.0F, 0.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, -55.0F, -4.0F, -0.1F, 0.0F, 0.0F));

		PartDefinition waist2 = partdefinition.addOrReplaceChild("waist2",
				CubeListBuilder.create().texOffs(20, 391).addBox(0.0F, 0.0F, 0.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, -67.0F, -4.0F));

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(20, 426).addBox(-23.0F, -25.0F, 10.0F, 47.0F, 47.0F, 25.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -88.0F, -10.0F, 0.2F, 0.0F, 0.0F));

		PartDefinition lazer = partdefinition.addOrReplaceChild("lazer",
				CubeListBuilder.create().texOffs(20, 50).addBox(-8.0F, -8.0F, -22.0F, 17.0F, 16.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -88.0F, -11.0F, 0.4F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(101, 103).addBox(9.0F, -24.0F, -12.0F, 15.0F, 47.0F, 47.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -88.0F, -11.0F, 0.2F, 0.0F, 0.0F));

		PartDefinition body1 = partdefinition.addOrReplaceChild("body1",
				CubeListBuilder.create().texOffs(101, 210).addBox(-23.0F, -24.0F, -12.0F, 15.0F, 47.0F, 47.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -88.0F, -11.0F, 0.2F, 0.0F, 0.0F));

		PartDefinition body4 = partdefinition.addOrReplaceChild("body4",
				CubeListBuilder.create().texOffs(101, 321).addBox(-8.0F, -24.0F, -12.0F, 18.0F, 16.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -88.0F, -11.0F, 0.2F, 0.0F, 0.0F));

		PartDefinition waist3 = partdefinition.addOrReplaceChild("waist3",
				CubeListBuilder.create().texOffs(99, 375).addBox(0.0F, 0.0F, -1.0F, 12.0F, 17.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, -83.0F, -6.0F, 0.2F, 0.0F, 0.0F));

		PartDefinition larm3 = partdefinition.addOrReplaceChild("larm3",
				CubeListBuilder.create().texOffs(121, 54).addBox(0.0F, -10.0F, -9.0F, 20.0F, 18.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(24.0F, -92.0F, 2.0F, 1.0F, 0.0F, 0.0F));

		PartDefinition rarm3 = partdefinition.addOrReplaceChild("rarm3",
				CubeListBuilder.create().texOffs(26, 8).addBox(-20.0F, -9.0F, -9.0F, 20.0F, 18.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-23.0F, -92.0F, 2.0F, 1.0F, 0.0F, 0.0F));

		PartDefinition larm2 = partdefinition.addOrReplaceChild("larm2",
				CubeListBuilder.create().texOffs(207, 47).addBox(3.0F, 8.0F, -7.0F, 14.0F, 29.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(24.0F, -92.0F, 2.0F, 1.0F, 0.0F, 0.0F));

		PartDefinition rarm2 = partdefinition.addOrReplaceChild("rarm2",
				CubeListBuilder.create().texOffs(161, 372).addBox(-17.0F, 9.0F, -7.0F, 14.0F, 29.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-23.0F, -92.0F, 2.0F, 1.0F, 0.0F, 0.0F));

		PartDefinition larm1 = partdefinition.addOrReplaceChild("larm1",
				CubeListBuilder.create().texOffs(185, 433).addBox(0.0F, -12.0F, 30.0F, 14.0F, 37.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(27.0F, -92.0F, 2.0F, -1.0F, 0.0F, 0.0F));

		PartDefinition rarm1 = partdefinition.addOrReplaceChild("rarm1",
				CubeListBuilder.create().texOffs(239, 105).addBox(-17.0F, -12.0F, 30.0F, 14.0F, 37.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-23.0F, -92.0F, 2.0F, -1.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 512, 512);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedRobot3ModelAnimation.ConvertedRobot3ModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedRobot3ModelAnimation.ConvertedRobot3ModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.rleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hips.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.waist1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.waist2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lazer.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.waist3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
