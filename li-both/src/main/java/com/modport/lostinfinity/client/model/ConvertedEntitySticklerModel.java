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

public class ConvertedEntitySticklerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_stickler_model"), "main");
	private final ModelPart Body;
	private final ModelPart leg16;
	private final ModelPart leg15;
	private final ModelPart leg14;
	private final ModelPart leg13;
	private final ModelPart leg12;
	private final ModelPart leg11;
	private final ModelPart leg10;
	private final ModelPart leg9;
	private final ModelPart leg8;
	private final ModelPart leg7;
	private final ModelPart leg6;
	private final ModelPart leg5;
	private final ModelPart leg4;
	private final ModelPart leg3;
	private final ModelPart leg2;
	private final ModelPart leg1;
	private final ModelPart pustule;

	public ConvertedEntitySticklerModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.leg16 = this.Body.getChild("leg16");
		this.leg15 = this.Body.getChild("leg15");
		this.leg14 = this.Body.getChild("leg14");
		this.leg13 = this.Body.getChild("leg13");
		this.leg12 = this.Body.getChild("leg12");
		this.leg11 = this.Body.getChild("leg11");
		this.leg10 = this.Body.getChild("leg10");
		this.leg9 = this.Body.getChild("leg9");
		this.leg8 = this.Body.getChild("leg8");
		this.leg7 = this.Body.getChild("leg7");
		this.leg6 = this.Body.getChild("leg6");
		this.leg5 = this.Body.getChild("leg5");
		this.leg4 = this.Body.getChild("leg4");
		this.leg3 = this.Body.getChild("leg3");
		this.leg2 = this.Body.getChild("leg2");
		this.leg1 = this.Body.getChild("leg1");
		this.pustule = this.Body.getChild("pustule");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 11).addBox(-4.0F, 2.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(25, 11).addBox(3.5F, 3.0F, -1.0F, 1.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(25, 11).addBox(-4.5F, 3.0F, -1.0F, 1.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(32, 12).addBox(-3.5F, 7.0F, -1.0F, 7.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(33, 2).addBox(-3.0F, -2.0F, -3.0F, 6.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(25, 3).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition leg16 = Body.addOrReplaceChild("leg16",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(2.5F, -2.0F, -1.5F));

		PartDefinition leg15 = Body.addOrReplaceChild("leg15",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(2.5F, -2.0F, -0.5F));

		PartDefinition leg14 = Body.addOrReplaceChild("leg14",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(2.5F, -2.0F, 0.5F));

		PartDefinition leg13 = Body.addOrReplaceChild("leg13",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(2.5F, -2.0F, 1.5F));

		PartDefinition leg12 = Body.addOrReplaceChild("leg12",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(-1.5F, -2.0F, 2.5F));

		PartDefinition leg11 = Body.addOrReplaceChild("leg11",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(-0.5F, -2.0F, 2.5F));

		PartDefinition leg10 = Body.addOrReplaceChild("leg10",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(0.5F, -2.0F, 2.5F));

		PartDefinition leg9 = Body.addOrReplaceChild("leg9",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(1.5F, -2.0F, 2.5F));

		PartDefinition leg8 = Body.addOrReplaceChild("leg8",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(-2.5F, -2.0F, 1.5F));

		PartDefinition leg7 = Body.addOrReplaceChild("leg7",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(-2.5F, -2.0F, 0.5F));

		PartDefinition leg6 = Body.addOrReplaceChild("leg6",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(-2.5F, -2.0F, -0.5F));

		PartDefinition leg5 = Body.addOrReplaceChild("leg5",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(-2.5F, -2.0F, -1.5F));

		PartDefinition leg4 = Body.addOrReplaceChild("leg4",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(-1.5F, -2.0F, -2.5F));

		PartDefinition leg3 = Body.addOrReplaceChild("leg3",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(-0.5F, -2.0F, -2.5F));

		PartDefinition leg2 = Body.addOrReplaceChild("leg2",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(0.5F, -2.0F, -2.5F));

		PartDefinition leg1 = Body.addOrReplaceChild("leg1",
				CubeListBuilder.create().texOffs(33, 2).addBox(-0.5F, -3.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(1.5F, -2.0F, -2.5F));

		PartDefinition pustule = Body.addOrReplaceChild("pustule",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.5F, 1.0F, -3.5F, 7.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("leg16").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg15").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg14").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg13").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg12").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg11").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg10").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg9").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg8").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg7").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg6").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg5").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
