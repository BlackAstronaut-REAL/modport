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

public class ConvertedBrutalflyModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_brutalfly_model"), "main");
	private final ModelPart body;
	private final ModelPart leftwing;
	private final ModelPart rightwing;
	private final ModelPart leftwing2;
	private final ModelPart rightwing2;
	private final ModelPart leftwing3;
	private final ModelPart rightwing3;
	private final ModelPart head;
	private final ModelPart leftwing4;
	private final ModelPart rightwing4;
	private final ModelPart leftwing5;
	private final ModelPart leftwing6;
	private final ModelPart rightwing5;
	private final ModelPart rightwing6;

	public ConvertedBrutalflyModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.leftwing = root.getChild("leftwing");
		this.rightwing = root.getChild("rightwing");
		this.leftwing2 = root.getChild("leftwing2");
		this.rightwing2 = root.getChild("rightwing2");
		this.leftwing3 = root.getChild("leftwing3");
		this.rightwing3 = root.getChild("rightwing3");
		this.head = root.getChild("head");
		this.leftwing4 = root.getChild("leftwing4");
		this.rightwing4 = root.getChild("rightwing4");
		this.leftwing5 = root.getChild("leftwing5");
		this.leftwing6 = root.getChild("leftwing6");
		this.rightwing5 = root.getChild("rightwing5");
		this.rightwing6 = root.getChild("rightwing6");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(21, 19).addBox(0.0F, 0.0F, -4.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition leftwing = partdefinition.addOrReplaceChild("leftwing",
				CubeListBuilder.create().texOffs(43, 24).addBox(0.0F, 0.0F, -4.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 17.0F, 0.0F));

		PartDefinition rightwing = partdefinition.addOrReplaceChild("rightwing",
				CubeListBuilder.create().texOffs(43, 17).addBox(-1.0F, 0.0F, -4.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition leftwing2 = partdefinition.addOrReplaceChild("leftwing2",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.0F, 0.0F, -6.0F, 6.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 17.0F, 0.0F));

		PartDefinition rightwing2 = partdefinition.addOrReplaceChild("rightwing2",
				CubeListBuilder.create().texOffs(29, 0).addBox(-7.0F, 0.0F, -6.0F, 6.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition leftwing3 = partdefinition.addOrReplaceChild("leftwing3",
				CubeListBuilder.create().texOffs(0, 9).addBox(0.0F, 0.0F, 1.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 17.0F, 0.0F));

		PartDefinition rightwing3 = partdefinition.addOrReplaceChild("rightwing3",
				CubeListBuilder.create().texOffs(27, 9).addBox(-5.0F, 0.0F, 1.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(21, 11).addBox(0.0F, 0.0F, -6.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 1.0F));

		PartDefinition leftwing4 = partdefinition.addOrReplaceChild("leftwing4",
				CubeListBuilder.create().texOffs(2, 24).addBox(0.0F, 0.0F, 6.0F, 2.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 17.0F, 0.0F));

		PartDefinition rightwing4 = partdefinition.addOrReplaceChild("rightwing4",
				CubeListBuilder.create().texOffs(2, 16).addBox(-2.0F, 0.0F, 6.0F, 2.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition leftwing5 = partdefinition.addOrReplaceChild("leftwing5",
				CubeListBuilder.create().texOffs(21, 16).addBox(1.0F, 0.0F, -7.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 17.0F, 0.0F));

		PartDefinition leftwing6 = partdefinition.addOrReplaceChild("leftwing6",
				CubeListBuilder.create().texOffs(50, 10).addBox(7.0F, 0.0F, -6.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 17.0F, 0.0F));

		PartDefinition rightwing5 = partdefinition.addOrReplaceChild("rightwing5",
				CubeListBuilder.create().texOffs(27, 16).addBox(-2.0F, 0.0F, -7.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition rightwing6 = partdefinition.addOrReplaceChild("rightwing6",
				CubeListBuilder.create().texOffs(50, 13).addBox(-9.0F, 0.0F, -6.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedBrutalflyModelAnimation.ConvertedBrutalflyModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftwing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftwing4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwing4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftwing5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftwing6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwing5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwing6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
