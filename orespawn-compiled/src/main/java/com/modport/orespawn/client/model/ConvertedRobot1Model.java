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

public class ConvertedRobot1Model<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_robot1_model"), "main");
	private final ModelPart Shape1;
	private final ModelPart Shape2;
	private final ModelPart Shape2a;
	private final ModelPart Shape3;
	private final ModelPart Shape4;
	private final ModelPart Shape5;
	private final ModelPart Shape6;
	private final ModelPart Shape7;
	private final ModelPart Shape8;
	private final ModelPart Shape9;
	private final ModelPart Shape10;
	private final ModelPart Shape11;
	private final ModelPart Shape12;
	private final ModelPart Shape13;
	private final ModelPart Shape14;
	private final ModelPart Shape15;
	private final ModelPart Shape15a;
	private final ModelPart Shape16;
	private final ModelPart Shape17;
	private final ModelPart Shape18;
	private final ModelPart rfoot;
	private final ModelPart lfoot;
	private final ModelPart key2;
	private final ModelPart key1;
	private final ModelPart key3;
	private final ModelPart key4;
	private final ModelPart key5;

	public ConvertedRobot1Model(ModelPart root) {
		this.root = root;
		this.Shape1 = root.getChild("Shape1");
		this.Shape2 = root.getChild("Shape2");
		this.Shape2a = root.getChild("Shape2a");
		this.Shape3 = root.getChild("Shape3");
		this.Shape4 = root.getChild("Shape4");
		this.Shape5 = root.getChild("Shape5");
		this.Shape6 = root.getChild("Shape6");
		this.Shape7 = root.getChild("Shape7");
		this.Shape8 = root.getChild("Shape8");
		this.Shape9 = root.getChild("Shape9");
		this.Shape10 = root.getChild("Shape10");
		this.Shape11 = root.getChild("Shape11");
		this.Shape12 = root.getChild("Shape12");
		this.Shape13 = root.getChild("Shape13");
		this.Shape14 = root.getChild("Shape14");
		this.Shape15 = root.getChild("Shape15");
		this.Shape15a = root.getChild("Shape15a");
		this.Shape16 = root.getChild("Shape16");
		this.Shape17 = root.getChild("Shape17");
		this.Shape18 = root.getChild("Shape18");
		this.rfoot = root.getChild("rfoot");
		this.lfoot = root.getChild("lfoot");
		this.key2 = root.getChild("key2");
		this.key1 = root.getChild("key1");
		this.key3 = root.getChild("key3");
		this.key4 = root.getChild("key4");
		this.key5 = root.getChild("key5");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Shape1 = partdefinition.addOrReplaceChild("Shape1",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 9.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 13.0F, -1.0F));

		PartDefinition Shape2 = partdefinition.addOrReplaceChild("Shape2",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 9.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, -2.0F));

		PartDefinition Shape2a = partdefinition.addOrReplaceChild("Shape2a",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 5.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 13.0F, 0.0F));

		PartDefinition Shape3 = partdefinition.addOrReplaceChild("Shape3",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 7.0F, 7.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 14.0F, -1.0F));

		PartDefinition Shape4 = partdefinition.addOrReplaceChild("Shape4",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 7.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 14.0F, -3.0F));

		PartDefinition Shape5 = partdefinition.addOrReplaceChild("Shape5",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 5.0F, 7.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 14.0F, -2.0F));

		PartDefinition Shape6 = partdefinition.addOrReplaceChild("Shape6",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 5.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 15.0F, -3.0F));

		PartDefinition Shape7 = partdefinition.addOrReplaceChild("Shape7",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 4.0F));

		PartDefinition Shape8 = partdefinition.addOrReplaceChild("Shape8",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 7.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 15.0F, -2.0F));

		PartDefinition Shape9 = partdefinition.addOrReplaceChild("Shape9",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 9.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 15.0F, 0.0F));

		PartDefinition Shape10 = partdefinition.addOrReplaceChild("Shape10",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 1.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 16.0F, -4.0F));

		PartDefinition Shape11 = partdefinition.addOrReplaceChild("Shape11",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 9.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 16.0F, -1.0F));

		PartDefinition Shape12 = partdefinition.addOrReplaceChild("Shape12",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 7.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 16.0F, -3.0F));

		PartDefinition Shape13 = partdefinition.addOrReplaceChild("Shape13",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 9.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 17.0F, -2.0F));

		PartDefinition Shape14 = partdefinition.addOrReplaceChild("Shape14",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 17.0F, 4.0F));

		PartDefinition Shape15 = partdefinition.addOrReplaceChild("Shape15",
				CubeListBuilder.create().texOffs(32, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 15.0F, -4.0F));

		PartDefinition Shape15a = partdefinition.addOrReplaceChild("Shape15a",
				CubeListBuilder.create().texOffs(32, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 15.0F, -4.0F));

		PartDefinition Shape16 = partdefinition.addOrReplaceChild("Shape16",
				CubeListBuilder.create().texOffs(45, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 12.0F, -1.0F));

		PartDefinition Shape17 = partdefinition.addOrReplaceChild("Shape17",
				CubeListBuilder.create().texOffs(33, 7).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 10.0F, 0.0F));

		PartDefinition Shape18 = partdefinition.addOrReplaceChild("Shape18",
				CubeListBuilder.create().texOffs(33, 7).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.7F, 8.7333336F, 0.0F, 0.0F, 0.0F, 0.9667472F));

		PartDefinition rfoot = partdefinition.addOrReplaceChild("rfoot",
				CubeListBuilder.create().texOffs(46, 8).addBox(0.0F, 3.0F, -2.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 19.0F, 0.0F));

		PartDefinition lfoot = partdefinition.addOrReplaceChild("lfoot",
				CubeListBuilder.create().texOffs(46, 8).addBox(0.0F, 3.0F, -2.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 19.0F, 0.0F));

		PartDefinition key2 = partdefinition.addOrReplaceChild("key2",
				CubeListBuilder.create().texOffs(46, 8).addBox(-0.5F, -1.5F, 1.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 17.5F, 5.0F));

		PartDefinition key1 = partdefinition.addOrReplaceChild("key1",
				CubeListBuilder.create().texOffs(46, 8).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 17.5F, 5.0F));

		PartDefinition key3 = partdefinition.addOrReplaceChild("key3",
				CubeListBuilder.create().texOffs(46, 8).addBox(-0.5F, -2.5F, 1.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 17.5F, 5.0F));

		PartDefinition key4 = partdefinition.addOrReplaceChild("key4",
				CubeListBuilder.create().texOffs(46, 8).addBox(-0.5F, 1.5F, 1.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 17.5F, 5.0F));

		PartDefinition key5 = partdefinition.addOrReplaceChild("key5",
				CubeListBuilder.create().texOffs(46, 8).addBox(-0.5F, -1.5F, 3.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 17.5F, 5.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedRobot1ModelAnimation.ConvertedRobot1ModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Shape1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape2a.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape15a.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape18.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.key2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.key1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.key3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.key4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.key5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
