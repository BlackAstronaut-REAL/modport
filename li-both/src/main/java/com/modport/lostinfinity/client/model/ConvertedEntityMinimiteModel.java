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

public class ConvertedEntityMinimiteModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_minimite_model"), "main");
	private final ModelPart head;
	private final ModelPart pincerL;
	private final ModelPart pincerR;
	private final ModelPart body0;
	private final ModelPart leg0;
	private final ModelPart leg1;
	private final ModelPart leg2;
	private final ModelPart leg3;
	private final ModelPart leg4;
	private final ModelPart leg5;
	private final ModelPart leg6;
	private final ModelPart leg7;
	private final ModelPart shieldL;
	private final ModelPart body3_r1;
	private final ModelPart shieldR;
	private final ModelPart body4_r1;

	public ConvertedEntityMinimiteModel(ModelPart root) {
		this.root = root;
		this.head = root.getChild("head");
		this.pincerL = this.head.getChild("pincerL");
		this.pincerR = this.head.getChild("pincerR");
		this.body0 = root.getChild("body0");
		this.leg0 = root.getChild("leg0");
		this.leg1 = root.getChild("leg1");
		this.leg2 = root.getChild("leg2");
		this.leg3 = root.getChild("leg3");
		this.leg4 = root.getChild("leg4");
		this.leg5 = root.getChild("leg5");
		this.leg6 = root.getChild("leg6");
		this.leg7 = root.getChild("leg7");
		this.shieldL = root.getChild("shieldL");
		this.body3_r1 = this.shieldL.getChild("body3_r1");
		this.shieldR = root.getChild("shieldR");
		this.body4_r1 = this.shieldR.getChild("body4_r1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(32, 4).addBox(-4.0F, -4.0F, -6.0F, 8.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -3.0F));

		PartDefinition pincerL = head.addOrReplaceChild("pincerL",
				CubeListBuilder.create().texOffs(42, 22).addBox(-2.0F, -1.0F, -5.5F, 4.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 2.0F, -3.5F));

		PartDefinition pincerR = head.addOrReplaceChild("pincerR",
				CubeListBuilder.create().texOffs(42, 22).mirror().addBox(-2.0F, -1.0F, -5.5F, 4.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-3.0F, 2.0F, -3.5F));

		PartDefinition body0 = partdefinition.addOrReplaceChild("body0",
				CubeListBuilder.create().texOffs(0, 4).addBox(-4.0F, -3.0F, -3.0F, 8.0F, 6.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition leg0 = partdefinition.addOrReplaceChild("leg0",
				CubeListBuilder.create().texOffs(18, 0).mirror().addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-4.0F, 15.0F, 11.0F, 0.0F, 0.7854F, -0.7854F));

		PartDefinition leg1 = partdefinition.addOrReplaceChild("leg1",
				CubeListBuilder.create().texOffs(18, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 15.0F, 11.0F, 0.0F, -0.7854F, 0.7854F));

		PartDefinition leg2 = partdefinition.addOrReplaceChild("leg2",
				CubeListBuilder.create().texOffs(18, 0).mirror().addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-4.0F, 15.0F, 6.0F, 0.0F, 0.2618F, -0.6109F));

		PartDefinition leg3 = partdefinition.addOrReplaceChild("leg3",
				CubeListBuilder.create().texOffs(18, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 15.0F, 6.0F, 0.0F, -0.2618F, 0.6109F));

		PartDefinition leg4 = partdefinition.addOrReplaceChild("leg4",
				CubeListBuilder.create().texOffs(18, 0).mirror().addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-4.0F, 15.0F, 2.0F, 0.0F, -0.2618F, -0.6109F));

		PartDefinition leg5 = partdefinition.addOrReplaceChild("leg5",
				CubeListBuilder.create().texOffs(18, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 15.0F, 2.0F, 0.0F, 0.2618F, 0.6109F));

		PartDefinition leg6 = partdefinition.addOrReplaceChild("leg6",
				CubeListBuilder.create().texOffs(18, 0).mirror().addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-4.0F, 15.0F, -1.0F, 0.0F, -0.7854F, -0.7854F));

		PartDefinition leg7 = partdefinition.addOrReplaceChild("leg7",
				CubeListBuilder.create().texOffs(18, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 15.0F, -1.0F, 0.0F, 0.7854F, 0.7854F));

		PartDefinition shieldL = partdefinition.addOrReplaceChild("shieldL",
				CubeListBuilder.create(), PartPose.offset(5.0F, 9.0F, 5.0F));

		PartDefinition body3_r1 = shieldL.addOrReplaceChild("body3_r1",
				CubeListBuilder.create().texOffs(0, 27).addBox(-2.0F, 1.0F, -7.0F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 27).addBox(-2.0F, 1.0F, 3.0F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(8, 36).addBox(4.0F, -5.0F, -1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 36).addBox(4.0F, -6.0F, 2.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 35).addBox(4.0F, -7.0F, 5.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 27).addBox(-2.0F, -7.0F, 5.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 36).addBox(-2.0F, -6.0F, 2.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(8, 36).addBox(-2.0F, -5.0F, -1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(3, 37).addBox(-2.0F, -4.0F, -4.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(3, 37).addBox(-2.0F, -4.0F, -7.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(3, 37).addBox(4.0F, -4.0F, -4.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(3, 37).addBox(4.0F, -4.0F, -7.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(3, 28).addBox(-3.0F, -1.0F, -8.0F, 9.0F, 2.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.4363F));

		PartDefinition shieldR = partdefinition.addOrReplaceChild("shieldR",
				CubeListBuilder.create(), PartPose.offset(-5.0F, 9.0F, 5.0F));

		PartDefinition body4_r1 = shieldR.addOrReplaceChild("body4_r1",
				CubeListBuilder.create().texOffs(0, 27).mirror().addBox(-1.0F, 1.0F, -7.0F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 27).mirror().addBox(-1.0F, 1.0F, 3.0F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(8, 36).mirror().addBox(-5.0F, -5.0F, -1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 36).mirror().addBox(-5.0F, -6.0F, 2.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 35).mirror().addBox(-5.0F, -7.0F, 5.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 27).mirror().addBox(1.0F, -7.0F, 5.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 36).mirror().addBox(1.0F, -6.0F, 2.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(8, 36).mirror().addBox(1.0F, -5.0F, -1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(3, 37).mirror().addBox(1.0F, -4.0F, -4.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(3, 37).mirror().addBox(1.0F, -4.0F, -7.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(3, 37).mirror().addBox(-5.0F, -4.0F, -4.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(3, 37).mirror().addBox(-5.0F, -4.0F, -7.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(3, 28).mirror().addBox(-6.0F, -1.0F, -8.0F, 9.0F, 2.0F, 15.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.4363F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityMinimiteModelAnimation.ConvertedEntityMinimiteModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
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
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body0.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg0.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.shieldL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.shieldR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
