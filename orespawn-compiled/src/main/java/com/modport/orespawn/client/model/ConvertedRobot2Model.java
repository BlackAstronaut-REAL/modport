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

public class ConvertedRobot2Model<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_robot2_model"), "main");
	private final ModelPart rleg1;
	private final ModelPart rleg2;
	private final ModelPart Shape3;
	private final ModelPart lleg2;
	private final ModelPart lleg1;
	private final ModelPart Shape6;
	private final ModelPart Shape7;
	private final ModelPart Shape8;
	private final ModelPart rarm3;
	private final ModelPart rarm2;
	private final ModelPart rarm1;
	private final ModelPart larm3;
	private final ModelPart larm2;
	private final ModelPart larm1;
	private final ModelPart head;

	public ConvertedRobot2Model(ModelPart root) {
		this.root = root;
		this.rleg1 = root.getChild("rleg1");
		this.rleg2 = root.getChild("rleg2");
		this.Shape3 = root.getChild("Shape3");
		this.lleg2 = root.getChild("lleg2");
		this.lleg1 = root.getChild("lleg1");
		this.Shape6 = root.getChild("Shape6");
		this.Shape7 = root.getChild("Shape7");
		this.Shape8 = root.getChild("Shape8");
		this.rarm3 = root.getChild("rarm3");
		this.rarm2 = root.getChild("rarm2");
		this.rarm1 = root.getChild("rarm1");
		this.larm3 = root.getChild("larm3");
		this.larm2 = root.getChild("larm2");
		this.larm1 = root.getChild("larm1");
		this.head = root.getChild("head");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition rleg1 = partdefinition.addOrReplaceChild("rleg1",
				CubeListBuilder.create().texOffs(10, 250).addBox(-14.0F, 24.0F, -7.0F, 16.0F, 24.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(-10.0F, -24.0F, 0.0F));

		PartDefinition rleg2 = partdefinition.addOrReplaceChild("rleg2",
				CubeListBuilder.create().texOffs(10, 150).addBox(-12.0F, 0.0F, -6.0F, 12.0F, 24.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(-10.0F, -24.0F, 1.0F));

		PartDefinition Shape3 = partdefinition.addOrReplaceChild("Shape3",
				CubeListBuilder.create().texOffs(10, 50).addBox(-4.0F, 0.0F, -2.0F, 26.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, -32.0F, -3.0F));

		PartDefinition lleg2 = partdefinition.addOrReplaceChild("lleg2",
				CubeListBuilder.create().texOffs(10, 200).addBox(0.0F, 0.0F, -6.0F, 12.0F, 24.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(10.0F, -24.0F, 1.0F));

		PartDefinition lleg1 = partdefinition.addOrReplaceChild("lleg1",
				CubeListBuilder.create().texOffs(10, 300).addBox(-2.0F, 24.0F, -7.0F, 16.0F, 24.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(10.0F, -24.0F, 0.0F));

		PartDefinition Shape6 = partdefinition.addOrReplaceChild("Shape6",
				CubeListBuilder.create().texOffs(10, 100).addBox(-4.0F, -8.0F, -3.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -32.0F, 0.0F));

		PartDefinition Shape7 = partdefinition.addOrReplaceChild("Shape7",
				CubeListBuilder.create().texOffs(10, 350).addBox(0.0F, 0.0F, 0.0F, 26.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(-13.0F, -48.0F, -5.0F));

		PartDefinition Shape8 = partdefinition.addOrReplaceChild("Shape8",
				CubeListBuilder.create().texOffs(16, 400).addBox(0.0F, 0.0F, 0.0F, 44.0F, 18.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(-22.0F, -66.0F, -6.0F));

		PartDefinition rarm3 = partdefinition.addOrReplaceChild("rarm3",
				CubeListBuilder.create().texOffs(100, 100).addBox(-16.0F, -16.0F, -7.0F, 16.0F, 24.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offset(-22.0F, -58.0F, 0.0F));

		PartDefinition rarm2 = partdefinition.addOrReplaceChild("rarm2",
				CubeListBuilder.create().texOffs(100, 200).addBox(-14.0F, 8.0F, -5.0F, 12.0F, 24.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(-22.0F, -58.0F, 0.0F));

		PartDefinition rarm1 = partdefinition.addOrReplaceChild("rarm1",
				CubeListBuilder.create().texOffs(100, 300).addBox(-14.0F, 32.0F, -5.0F, 12.0F, 24.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(-22.0F, -58.0F, 0.0F));

		PartDefinition larm3 = partdefinition.addOrReplaceChild("larm3",
				CubeListBuilder.create().texOffs(100, 50).addBox(0.0F, -16.0F, -7.0F, 16.0F, 24.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offset(22.0F, -58.0F, 0.0F));

		PartDefinition larm2 = partdefinition.addOrReplaceChild("larm2",
				CubeListBuilder.create().texOffs(100, 150).addBox(2.0F, 8.0F, -5.0F, 12.0F, 24.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(21.0F, -58.0F, 0.0F));

		PartDefinition larm1 = partdefinition.addOrReplaceChild("larm1",
				CubeListBuilder.create().texOffs(100, 250).addBox(2.0F, 32.0F, -5.0F, 12.0F, 24.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(21.0F, -58.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(50, 10).addBox(-7.0F, -12.0F, -5.0F, 15.0F, 12.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -66.0F, 1.0F));

		return LayerDefinition.create(meshdefinition, 256, 512);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedRobot2ModelAnimation.ConvertedRobot2ModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.rleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
