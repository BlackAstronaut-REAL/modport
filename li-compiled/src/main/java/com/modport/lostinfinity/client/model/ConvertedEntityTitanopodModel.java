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

public class ConvertedEntityTitanopodModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_titanopod_model"), "main");
	private final ModelPart GlowCube;
	private final ModelPart Body;
	private final ModelPart Eye;
	private final ModelPart Leg1;
	private final ModelPart Leg2;
	private final ModelPart Leg3;
	private final ModelPart Leg4;
	private final ModelPart Leg5;
	private final ModelPart Leg6;
	private final ModelPart Leg7;
	private final ModelPart Leg8;
	private final ModelPart Leg9;
	private final ModelPart Leg10;

	public ConvertedEntityTitanopodModel(ModelPart root) {
		this.root = root;
		this.GlowCube = root.getChild("GlowCube");
		this.Body = root.getChild("Body");
		this.Eye = this.Body.getChild("Eye");
		this.Leg1 = root.getChild("Leg1");
		this.Leg2 = root.getChild("Leg2");
		this.Leg3 = root.getChild("Leg3");
		this.Leg4 = root.getChild("Leg4");
		this.Leg5 = root.getChild("Leg5");
		this.Leg6 = root.getChild("Leg6");
		this.Leg7 = root.getChild("Leg7");
		this.Leg8 = root.getChild("Leg8");
		this.Leg9 = root.getChild("Leg9");
		this.Leg10 = root.getChild("Leg10");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition GlowCube = partdefinition.addOrReplaceChild("GlowCube",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -24.0F, -8.0F, 16.0F, 14.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(-8.0F, -52.0F, -8.0F, 16.0F, 14.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(57, 44).addBox(-5.0F, -64.0F, -5.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 30).addBox(-8.0F, -19.0F, -8.0F, 16.0F, 2.0F, 16.0F, new CubeDeformation(0.25F)).texOffs(0, 30).addBox(-8.0F, -47.0F, -8.0F, 16.0F, 2.0F, 16.0F, new CubeDeformation(0.25F)).texOffs(0, 50).addBox(-6.0F, -63.0F, -6.0F, 12.0F, 2.0F, 12.0F, new CubeDeformation(0.25F)).texOffs(64, 0).addBox(-8.0F, -37.0F, -8.0F, 16.0F, 4.0F, 16.0F, new CubeDeformation(0.25F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition Eye = Body.addOrReplaceChild("Eye",
				CubeListBuilder.create().texOffs(48, 0).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -41.0F, 0.0F));

		PartDefinition Leg1 = partdefinition.addOrReplaceChild("Leg1",
				CubeListBuilder.create().texOffs(109, 28).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 34.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, -10.0F, 0.0F));

		PartDefinition Leg2 = partdefinition.addOrReplaceChild("Leg2",
				CubeListBuilder.create().texOffs(109, 28).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 34.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -10.0F, -5.0F));

		PartDefinition Leg3 = partdefinition.addOrReplaceChild("Leg3",
				CubeListBuilder.create().texOffs(120, 28).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 34.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, -10.0F, -6.0F));

		PartDefinition Leg4 = partdefinition.addOrReplaceChild("Leg4",
				CubeListBuilder.create().texOffs(120, 28).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 34.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, -10.0F, -4.0F));

		PartDefinition Leg5 = partdefinition.addOrReplaceChild("Leg5",
				CubeListBuilder.create().texOffs(109, 28).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 34.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, -10.0F, -6.0F));

		PartDefinition Leg6 = partdefinition.addOrReplaceChild("Leg6",
				CubeListBuilder.create().texOffs(109, 28).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 34.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -10.0F, 0.0F));

		PartDefinition Leg7 = partdefinition.addOrReplaceChild("Leg7",
				CubeListBuilder.create().texOffs(120, 28).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 34.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -10.0F, 2.0F));

		PartDefinition Leg8 = partdefinition.addOrReplaceChild("Leg8",
				CubeListBuilder.create().texOffs(120, 28).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 34.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(4.0F, -10.0F, 6.0F));

		PartDefinition Leg9 = partdefinition.addOrReplaceChild("Leg9",
				CubeListBuilder.create().texOffs(109, 28).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 34.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, -10.0F, 5.0F));

		PartDefinition Leg10 = partdefinition.addOrReplaceChild("Leg10",
				CubeListBuilder.create().texOffs(120, 28).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 34.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, -10.0F, 6.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg5").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg6").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg7").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg8").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg9").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg10").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.GlowCube.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
