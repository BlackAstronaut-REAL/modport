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

public class ConvertedEntityDuskerQueenModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_dusker_queen_model"), "main");
	private final ModelPart body0;
	private final ModelPart leg0;
	private final ModelPart leg1;
	private final ModelPart leg2;
	private final ModelPart leg3;
	private final ModelPart leg4;
	private final ModelPart leg5;
	private final ModelPart leg6;
	private final ModelPart leg7;
	private final ModelPart eye1;
	private final ModelPart eye2;
	private final ModelPart eye3;
	private final ModelPart eye4;
	private final ModelPart eye5;
	private final ModelPart Mouth;

	public ConvertedEntityDuskerQueenModel(ModelPart root) {
		this.root = root;
		this.body0 = root.getChild("body0");
		this.leg0 = root.getChild("leg0");
		this.leg1 = root.getChild("leg1");
		this.leg2 = root.getChild("leg2");
		this.leg3 = root.getChild("leg3");
		this.leg4 = root.getChild("leg4");
		this.leg5 = root.getChild("leg5");
		this.leg6 = root.getChild("leg6");
		this.leg7 = root.getChild("leg7");
		this.eye1 = root.getChild("eye1");
		this.eye2 = root.getChild("eye2");
		this.eye3 = root.getChild("eye3");
		this.eye4 = root.getChild("eye4");
		this.eye5 = root.getChild("eye5");
		this.Mouth = root.getChild("Mouth");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body0 = partdefinition.addOrReplaceChild("body0",
				CubeListBuilder.create().texOffs(0, 6).addBox(-8.0F, -4.0F, -6.0F, 16.0F, 5.0F, 20.0F, new CubeDeformation(0.0F)).texOffs(74, 0).addBox(-8.0F, -10.0F, 0.0F, 16.0F, 6.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(65, 0).addBox(2.0F, -14.0F, 2.0F, 6.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(53, 13).addBox(1.0F, -18.0F, 5.0F, 6.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(53, 13).mirror().addBox(-7.0F, -18.0F, 5.0F, 6.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(65, 0).mirror().addBox(-8.0F, -14.0F, 2.0F, 6.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(52, 5).mirror().addBox(-2.0F, -13.0F, 0.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 20.0F, 0.0F));

		PartDefinition leg0 = partdefinition.addOrReplaceChild("leg0",
				CubeListBuilder.create().texOffs(20, 0).mirror().addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-8.0F, 19.0F, 11.0F, 0.0F, 0.7854F, -0.4363F));

		PartDefinition leg1 = partdefinition.addOrReplaceChild("leg1",
				CubeListBuilder.create().texOffs(20, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 19.0F, 11.0F, 0.0F, -0.7854F, 0.4363F));

		PartDefinition leg2 = partdefinition.addOrReplaceChild("leg2",
				CubeListBuilder.create().texOffs(20, 0).mirror().addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-8.0F, 19.0F, 6.0F, 0.0F, 0.2618F, -0.4363F));

		PartDefinition leg3 = partdefinition.addOrReplaceChild("leg3",
				CubeListBuilder.create().texOffs(20, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 19.0F, 6.0F, 0.0F, -0.2618F, 0.4363F));

		PartDefinition leg4 = partdefinition.addOrReplaceChild("leg4",
				CubeListBuilder.create().texOffs(20, 0).mirror().addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-8.0F, 19.0F, 2.0F, 0.0F, -0.2618F, -0.4363F));

		PartDefinition leg5 = partdefinition.addOrReplaceChild("leg5",
				CubeListBuilder.create().texOffs(20, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 19.0F, 2.0F, 0.0F, 0.2618F, 0.4363F));

		PartDefinition leg6 = partdefinition.addOrReplaceChild("leg6",
				CubeListBuilder.create().texOffs(20, 0).mirror().addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-8.0F, 19.0F, -1.0F, 0.0F, -0.7854F, -0.4363F));

		PartDefinition leg7 = partdefinition.addOrReplaceChild("leg7",
				CubeListBuilder.create().texOffs(20, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 19.0F, -1.0F, 0.0F, 0.7854F, 0.4363F));

		PartDefinition eye1 = partdefinition.addOrReplaceChild("eye1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -2.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 10).addBox(-2.5F, -2.5F, -2.5F, 5.0F, 5.0F, 3.0F, new CubeDeformation(-1.0F)), PartPose.offset(0.0F, 10.0F, -1.0F));

		PartDefinition eye2 = partdefinition.addOrReplaceChild("eye2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -2.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 10).addBox(-2.5F, -2.5F, -2.5F, 5.0F, 5.0F, 3.0F, new CubeDeformation(-1.0F)), PartPose.offset(-5.0F, 8.0F, 1.0F));

		PartDefinition eye3 = partdefinition.addOrReplaceChild("eye3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -2.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 10).addBox(-2.5F, -2.5F, -2.5F, 5.0F, 5.0F, 3.0F, new CubeDeformation(-1.0F)), PartPose.offset(5.0F, 8.0F, 1.0F));

		PartDefinition eye4 = partdefinition.addOrReplaceChild("eye4",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -2.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 10).addBox(-2.5F, -2.5F, -2.5F, 5.0F, 5.0F, 3.0F, new CubeDeformation(-1.0F)), PartPose.offset(3.0F, 4.0F, 4.0F));

		PartDefinition eye5 = partdefinition.addOrReplaceChild("eye5",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -2.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 10).addBox(-2.5F, -2.5F, -2.5F, 5.0F, 5.0F, 3.0F, new CubeDeformation(-1.0F)), PartPose.offset(-3.0F, 4.0F, 4.0F));

		PartDefinition Mouth = partdefinition.addOrReplaceChild("Mouth",
				CubeListBuilder.create().texOffs(80, 18).addBox(-8.0F, -2.0F, -6.0F, 16.0F, 2.0F, 6.0F, new CubeDeformation(0.1F)).texOffs(80, 18).addBox(6.0F, 0.0F, -5.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.1F)).texOffs(80, 18).addBox(3.0F, 0.0F, -5.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.1F)).texOffs(80, 18).addBox(-7.0F, 0.0F, -5.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.1F)).texOffs(80, 18).addBox(-4.0F, 0.0F, -5.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.1F)), PartPose.offsetAndRotation(0.0F, 16.0F, 0.0F, -0.6109F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDuskerQueenModelAnimation.ConvertedEntityDuskerQueenModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("leg0").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg5").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg6").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg7").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body0.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg0.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
