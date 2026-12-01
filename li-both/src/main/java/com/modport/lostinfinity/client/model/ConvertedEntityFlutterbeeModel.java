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

public class ConvertedEntityFlutterbeeModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_flutterbee_model"), "main");
	private final ModelPart WingR;
	private final ModelPart WingL;
	private final ModelPart Body;
	private final ModelPart Head;
	private final ModelPart cube_r1;
	private final ModelPart WingL2;
	private final ModelPart WingR2;
	private final ModelPart Leg1;
	private final ModelPart Leg2;
	private final ModelPart Leg3;
	private final ModelPart Leg4;
	private final ModelPart Leg5;
	private final ModelPart Leg6;

	public ConvertedEntityFlutterbeeModel(ModelPart root) {
		this.root = root;
		this.WingR = root.getChild("WingR");
		this.WingL = root.getChild("WingL");
		this.Body = root.getChild("Body");
		this.Head = root.getChild("Head");
		this.cube_r1 = this.Head.getChild("cube_r1");
		this.WingL2 = root.getChild("WingL2");
		this.WingR2 = root.getChild("WingR2");
		this.Leg1 = root.getChild("Leg1");
		this.Leg2 = root.getChild("Leg2");
		this.Leg3 = root.getChild("Leg3");
		this.Leg4 = root.getChild("Leg4");
		this.Leg5 = root.getChild("Leg5");
		this.Leg6 = root.getChild("Leg6");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition WingR = partdefinition.addOrReplaceChild("WingR",
				CubeListBuilder.create().texOffs(56, 27).mirror().addBox(-20.0F, -0.5F, -8.0F, 20.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-8.0F, 13.5F, 13.0F));

		PartDefinition WingL = partdefinition.addOrReplaceChild("WingL",
				CubeListBuilder.create().texOffs(56, 27).addBox(0.0F, -0.5F, -8.0F, 20.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, 13.5F, 13.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 11).addBox(-6.0F, 7.0F, -3.0F, 12.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(42, 11).addBox(-7.0F, 4.0F, 21.0F, 14.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(0, 30).addBox(-8.0F, 3.0F, 5.0F, 16.0F, 14.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-7.0F, -9.0F, -5.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(1.0F, -9.0F, -5.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -3.0F));

		PartDefinition cube_r1 = Head.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(38, 5).addBox(1.0F, 2.0F, 3.0F, 2.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(38, 5).addBox(5.0F, 2.0F, 3.0F, 2.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(32, 0).addBox(-1.0F, 0.0F, 3.0F, 10.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(21, 0).addBox(7.0F, 0.0F, -3.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(21, 0).addBox(-1.0F, 0.0F, -3.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -6.0F, 1.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition WingL2 = partdefinition.addOrReplaceChild("WingL2",
				CubeListBuilder.create().texOffs(56, 27).addBox(0.0F, -0.5F, -8.0F, 20.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, 19.5F, 13.0F));

		PartDefinition WingR2 = partdefinition.addOrReplaceChild("WingR2",
				CubeListBuilder.create().texOffs(56, 27).mirror().addBox(-20.0F, -0.5F, -8.0F, 20.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-8.0F, 19.5F, 13.0F));

		PartDefinition Leg1 = partdefinition.addOrReplaceChild("Leg1",
				CubeListBuilder.create().texOffs(63, 0).addBox(-1.0F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 24.0F, 10.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition Leg2 = partdefinition.addOrReplaceChild("Leg2",
				CubeListBuilder.create().texOffs(63, 0).addBox(-1.0F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 24.0F, 10.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition Leg3 = partdefinition.addOrReplaceChild("Leg3",
				CubeListBuilder.create().texOffs(63, 0).addBox(-1.0F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 24.0F, 15.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition Leg4 = partdefinition.addOrReplaceChild("Leg4",
				CubeListBuilder.create().texOffs(63, 0).addBox(-1.0F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 24.0F, 15.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition Leg5 = partdefinition.addOrReplaceChild("Leg5",
				CubeListBuilder.create().texOffs(63, 0).addBox(-1.0F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 24.0F, 20.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition Leg6 = partdefinition.addOrReplaceChild("Leg6",
				CubeListBuilder.create().texOffs(63, 0).addBox(-1.0F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 24.0F, 20.0F, 0.3491F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityFlutterbeeModelAnimation.ConvertedEntityFlutterbeeModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("Leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg5").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg6").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.WingR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingL2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingR2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
