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

public class ConvertedDragonflyModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_dragonfly_model"), "main");
	private final ModelPart Shape1;
	private final ModelPart lfwing;
	private final ModelPart Shape3;
	private final ModelPart Shape4;
	private final ModelPart Shape5;
	private final ModelPart rjaw;
	private final ModelPart ljaw;
	private final ModelPart tail1;
	private final ModelPart tail2;
	private final ModelPart Shape10;
	private final ModelPart Shape11;
	private final ModelPart Shape12;
	private final ModelPart Shape13;
	private final ModelPart Shape14;
	private final ModelPart Shape15;
	private final ModelPart Shape16;
	private final ModelPart Shape17;
	private final ModelPart Shape18;
	private final ModelPart Shape19;
	private final ModelPart Shape20;
	private final ModelPart Shape21;
	private final ModelPart Shape22;
	private final ModelPart Shape23;
	private final ModelPart lrwing;
	private final ModelPart rfwing;
	private final ModelPart rrwing;

	public ConvertedDragonflyModel(ModelPart root) {
		this.root = root;
		this.Shape1 = root.getChild("Shape1");
		this.lfwing = root.getChild("lfwing");
		this.Shape3 = root.getChild("Shape3");
		this.Shape4 = root.getChild("Shape4");
		this.Shape5 = root.getChild("Shape5");
		this.rjaw = root.getChild("rjaw");
		this.ljaw = root.getChild("ljaw");
		this.tail1 = root.getChild("tail1");
		this.tail2 = root.getChild("tail2");
		this.Shape10 = root.getChild("Shape10");
		this.Shape11 = root.getChild("Shape11");
		this.Shape12 = root.getChild("Shape12");
		this.Shape13 = root.getChild("Shape13");
		this.Shape14 = root.getChild("Shape14");
		this.Shape15 = root.getChild("Shape15");
		this.Shape16 = root.getChild("Shape16");
		this.Shape17 = root.getChild("Shape17");
		this.Shape18 = root.getChild("Shape18");
		this.Shape19 = root.getChild("Shape19");
		this.Shape20 = root.getChild("Shape20");
		this.Shape21 = root.getChild("Shape21");
		this.Shape22 = root.getChild("Shape22");
		this.Shape23 = root.getChild("Shape23");
		this.lrwing = root.getChild("lrwing");
		this.rfwing = root.getChild("rfwing");
		this.rrwing = root.getChild("rrwing");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Shape1 = partdefinition.addOrReplaceChild("Shape1",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 5.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition lfwing = partdefinition.addOrReplaceChild("lfwing",
				CubeListBuilder.create().texOffs(0, 33).addBox(0.0F, 0.0F, 0.0F, 10.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 16.0F, 1.0F, 0.0F, 0.4886922F, 0.0F));

		PartDefinition Shape3 = partdefinition.addOrReplaceChild("Shape3",
				CubeListBuilder.create().texOffs(0, 13).addBox(-2.0F, 0.0F, -4.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.5F, 16.0F, -1.0F, 0.4886922F, 0.0F, 0.0F));

		PartDefinition Shape4 = partdefinition.addOrReplaceChild("Shape4",
				CubeListBuilder.create().texOffs(9, 21).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 18.0F, -6.0F, 0.4886922F, 0.1745329F, 0.0F));

		PartDefinition Shape5 = partdefinition.addOrReplaceChild("Shape5",
				CubeListBuilder.create().texOffs(0, 21).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 18.0F, -6.0F, 0.4886922F, -0.1745329F, 0.0F));

		PartDefinition rjaw = partdefinition.addOrReplaceChild("rjaw",
				CubeListBuilder.create().texOffs(0, 27).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 19.0F, -5.0F, 0.4363323F, 0.1745329F, 0.0F));

		PartDefinition ljaw = partdefinition.addOrReplaceChild("ljaw",
				CubeListBuilder.create().texOffs(5, 27).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 19.0F, -5.0F, 0.4363323F, -0.1745329F, 0.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(25, 0).addBox(-1.0F, 0.0F, 0.0F, 3.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 16.0F, 7.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(25, 11).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 16.0F, 14.0F));

		PartDefinition Shape10 = partdefinition.addOrReplaceChild("Shape10",
				CubeListBuilder.create().texOffs(23, 0).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 18.0F, 0.0F, -0.2792527F, 0.0F, 0.3490659F));

		PartDefinition Shape11 = partdefinition.addOrReplaceChild("Shape11",
				CubeListBuilder.create().texOffs(40, 0).addBox(0.0F, 0.0F, -4.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 21.0F, 0.0F));

		PartDefinition Shape12 = partdefinition.addOrReplaceChild("Shape12",
				CubeListBuilder.create().texOffs(18, 12).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 21.0F, -4.0F, 0.0F, 0.0F, -0.1919862F));

		PartDefinition Shape13 = partdefinition.addOrReplaceChild("Shape13",
				CubeListBuilder.create().texOffs(18, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 18.0F, 0.0F, -0.2792527F, 0.0F, -0.3490659F));

		PartDefinition Shape14 = partdefinition.addOrReplaceChild("Shape14",
				CubeListBuilder.create().texOffs(51, 0).addBox(0.0F, 0.0F, -4.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 21.0F, 0.0F));

		PartDefinition Shape15 = partdefinition.addOrReplaceChild("Shape15",
				CubeListBuilder.create().texOffs(13, 12).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 21.0F, -4.0F, 0.0F, 0.0F, 0.1919862F));

		PartDefinition Shape16 = partdefinition.addOrReplaceChild("Shape16",
				CubeListBuilder.create().texOffs(9, 53).addBox(0.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 19.5F, 3.0F, 0.0F, 0.0F, 0.6457718F));

		PartDefinition Shape17 = partdefinition.addOrReplaceChild("Shape17",
				CubeListBuilder.create().texOffs(0, 56).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 21.0F, 3.0F));

		PartDefinition Shape18 = partdefinition.addOrReplaceChild("Shape18",
				CubeListBuilder.create().texOffs(0, 53).addBox(-3.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 19.5F, 3.0F, 0.0F, 0.0F, -0.6457718F));

		PartDefinition Shape19 = partdefinition.addOrReplaceChild("Shape19",
				CubeListBuilder.create().texOffs(5, 56).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 21.0F, 3.0F));

		PartDefinition Shape20 = partdefinition.addOrReplaceChild("Shape20",
				CubeListBuilder.create().texOffs(9, 61).addBox(0.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 19.5F, 6.0F, 0.0F, -0.6457718F, 0.5061455F));

		PartDefinition Shape21 = partdefinition.addOrReplaceChild("Shape21",
				CubeListBuilder.create().texOffs(0, 61).addBox(0.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.5F, 19.5F, 7.0F, 0.0F, -2.3911009F, 0.5061455F));

		PartDefinition Shape22 = partdefinition.addOrReplaceChild("Shape22",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 21.0F, 7.5F));

		PartDefinition Shape23 = partdefinition.addOrReplaceChild("Shape23",
				CubeListBuilder.create().texOffs(0, 13).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 21.0F, 7.5F));

		PartDefinition lrwing = partdefinition.addOrReplaceChild("lrwing",
				CubeListBuilder.create().texOffs(0, 38).addBox(0.0F, 0.0F, -3.0F, 10.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 16.0F, 6.0F, 0.0F, -0.3839724F, 0.0F));

		PartDefinition rfwing = partdefinition.addOrReplaceChild("rfwing",
				CubeListBuilder.create().texOffs(0, 48).addBox(-10.0F, 0.0F, 0.0F, 10.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 1.0F, 0.0F, -0.4886922F, 0.0F));

		PartDefinition rrwing = partdefinition.addOrReplaceChild("rrwing",
				CubeListBuilder.create().texOffs(0, 43).addBox(-10.0F, 0.0F, -3.0F, 10.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 6.0F, 0.0F, 0.3839724F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedDragonflyModelAnimation.ConvertedDragonflyModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Shape1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rjaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ljaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape18.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape19.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape20.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape22.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape23.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
