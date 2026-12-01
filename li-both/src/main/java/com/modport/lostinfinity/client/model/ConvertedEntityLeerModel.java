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
import com.modport.lostinfinity.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedEntityLeerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_leer_model"), "main");
	private final ModelPart Body;
	private final ModelPart cube_r1;
	private final ModelPart ArmLeft1;
	private final ModelPart cube_r2;
	private final ModelPart ArmLeft2;
	private final ModelPart cube_r3;
	private final ModelPart ArmRight1;
	private final ModelPart cube_r4;
	private final ModelPart ArmRight2;
	private final ModelPart cube_r5;
	private final ModelPart Tendril1;
	private final ModelPart Tendril2;
	private final ModelPart Tendril3;
	private final ModelPart Tendril4;

	public ConvertedEntityLeerModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.cube_r1 = this.Body.getChild("cube_r1");
		this.ArmLeft1 = root.getChild("ArmLeft1");
		this.cube_r2 = this.ArmLeft1.getChild("cube_r2");
		this.ArmLeft2 = root.getChild("ArmLeft2");
		this.cube_r3 = this.ArmLeft2.getChild("cube_r3");
		this.ArmRight1 = root.getChild("ArmRight1");
		this.cube_r4 = this.ArmRight1.getChild("cube_r4");
		this.ArmRight2 = root.getChild("ArmRight2");
		this.cube_r5 = this.ArmRight2.getChild("cube_r5");
		this.Tendril1 = root.getChild("Tendril1");
		this.Tendril2 = root.getChild("Tendril2");
		this.Tendril3 = root.getChild("Tendril3");
		this.Tendril4 = root.getChild("Tendril4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, -8.0F, 0.0F, 10.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(28, 17).addBox(-3.0F, -8.0F, 4.0F, 6.0F, 14.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(44, 12).addBox(3.0F, 4.0F, 2.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(44, 12).addBox(3.0F, 0.0F, 2.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(44, 12).addBox(3.0F, -4.0F, 2.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(44, 12).mirror().addBox(-6.0F, -4.0F, 2.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(44, 12).mirror().addBox(-6.0F, 0.0F, 2.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(44, 12).mirror().addBox(-6.0F, 4.0F, 2.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(38, 0).addBox(-4.0F, -9.0F, -4.0F, 2.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(38, 0).addBox(2.0F, -9.0F, -4.0F, 2.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(29, 0).addBox(1.0F, -10.0F, -6.0F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(29, 0).mirror().addBox(-5.0F, -10.0F, -6.0F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition cube_r1 = Body.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(42, 17).addBox(-5.0F, -7.0F, -0.5F, 10.0F, 14.0F, 1.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(0.0F, 11.0F, 0.5F, -0.3491F, 0.0F, 0.0F));

		PartDefinition ArmLeft1 = partdefinition.addOrReplaceChild("ArmLeft1",
				CubeListBuilder.create().texOffs(0, 19).addBox(-1.0F, -1.5F, -1.5F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 9.5F, 2.0F, 0.0F, 0.6109F, 0.0F));

		PartDefinition cube_r2 = ArmLeft1.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(30, 12).addBox(0.5F, -2.5F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(30, 12).addBox(0.5F, 0.5F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 28).addBox(-2.5F, -1.5F, -1.0F, 5.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.5F, 0.5F, -0.5F, 0.0F, 0.3491F, 0.0F));

		PartDefinition ArmLeft2 = partdefinition.addOrReplaceChild("ArmLeft2",
				CubeListBuilder.create().texOffs(0, 19).addBox(-1.0F, -1.5F, -1.5F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 5.5F, 2.0F));

		PartDefinition cube_r3 = ArmLeft2.addOrReplaceChild("cube_r3",
				CubeListBuilder.create().texOffs(30, 12).addBox(0.5F, -2.5F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(30, 12).addBox(0.5F, 0.5F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 28).addBox(-2.5F, -1.5F, -1.0F, 5.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.5F, 0.5F, -0.5F, 0.0F, 0.3491F, 0.0F));

		PartDefinition ArmRight1 = partdefinition.addOrReplaceChild("ArmRight1",
				CubeListBuilder.create().texOffs(0, 19).mirror().addBox(-7.0F, -1.5F, -1.5F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-5.0F, 9.5F, 2.0F, 0.0F, -0.6109F, 0.0F));

		PartDefinition cube_r4 = ArmRight1.addOrReplaceChild("cube_r4",
				CubeListBuilder.create().texOffs(30, 12).mirror().addBox(-5.5F, -2.5F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(30, 12).mirror().addBox(-5.5F, 0.5F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 28).mirror().addBox(-2.5F, -1.5F, -1.0F, 5.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-8.5F, 0.5F, -0.5F, 0.0F, -0.3491F, 0.0F));

		PartDefinition ArmRight2 = partdefinition.addOrReplaceChild("ArmRight2",
				CubeListBuilder.create().texOffs(0, 19).mirror().addBox(-7.0F, -1.5F, -1.5F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-5.0F, 5.5F, 2.0F));

		PartDefinition cube_r5 = ArmRight2.addOrReplaceChild("cube_r5",
				CubeListBuilder.create().texOffs(30, 12).mirror().addBox(-5.5F, -2.5F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(30, 12).mirror().addBox(-5.5F, 0.5F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 28).mirror().addBox(-2.5F, -1.5F, -1.0F, 5.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-8.5F, 0.5F, -0.5F, 0.0F, -0.3491F, 0.0F));

		PartDefinition Tendril1 = partdefinition.addOrReplaceChild("Tendril1",
				CubeListBuilder.create().texOffs(59, 2).mirror().addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-4.5F, 1.0F, -4.5F));

		PartDefinition Tendril2 = partdefinition.addOrReplaceChild("Tendril2",
				CubeListBuilder.create().texOffs(59, 2).mirror().addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-1.5F, 1.0F, -4.5F));

		PartDefinition Tendril3 = partdefinition.addOrReplaceChild("Tendril3",
				CubeListBuilder.create().texOffs(59, 2).mirror().addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.5F, 1.0F, -4.5F));

		PartDefinition Tendril4 = partdefinition.addOrReplaceChild("Tendril4",
				CubeListBuilder.create().texOffs(59, 2).mirror().addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(4.5F, 1.0F, -4.5F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityLeerModelAnimation.ConvertedEntityLeerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("ArmLeft1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("ArmLeft2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("ArmRight1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("ArmRight2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ArmLeft1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ArmLeft2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ArmRight1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ArmRight2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
