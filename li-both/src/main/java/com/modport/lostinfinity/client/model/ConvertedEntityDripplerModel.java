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

public class ConvertedEntityDripplerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_drippler_model"), "main");
	private final ModelPart Sac;
	private final ModelPart Body;
	private final ModelPart eyeL;
	private final ModelPart eyeR;
	private final ModelPart WingR;
	private final ModelPart cube_r1;
	private final ModelPart WingL;
	private final ModelPart cube_r2;

	public ConvertedEntityDripplerModel(ModelPart root) {
		this.root = root;
		this.Sac = root.getChild("Sac");
		this.Body = root.getChild("Body");
		this.eyeL = root.getChild("eyeL");
		this.eyeR = root.getChild("eyeR");
		this.WingR = root.getChild("WingR");
		this.cube_r1 = this.WingR.getChild("cube_r1");
		this.WingL = root.getChild("WingL");
		this.cube_r2 = this.WingL.getChild("cube_r2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Sac = partdefinition.addOrReplaceChild("Sac",
				CubeListBuilder.create().texOffs(0, 49).addBox(-4.0F, -6.0F, -2.0F, 8.0F, 3.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 5.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 14).addBox(-6.0F, 7.0F, -3.0F, 12.0F, 6.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 37).addBox(-8.0F, 3.0F, -2.0F, 16.0F, 6.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(33, 0).mirror().addBox(-12.5F, 5.5F, -4.0F, 7.0F, 7.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(38, 39).mirror().addBox(-8.5F, 8.5F, 1.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(38, 39).addBox(5.5F, 8.5F, 1.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(33, 0).addBox(5.5F, 5.5F, -4.0F, 7.0F, 7.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(-5.0F, 2.0F, -8.0F, 10.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(41, 15).addBox(4.0F, 2.0F, -2.0F, 1.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(41, 15).mirror().addBox(-5.0F, 2.0F, -2.0F, 1.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(37, 54).addBox(-3.0F, 5.0F, 4.0F, 6.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition eyeL = partdefinition.addOrReplaceChild("eyeL",
				CubeListBuilder.create().texOffs(0, 15).addBox(-3.0F, -3.0F, -1.0F, 6.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(9.0F, 16.0F, -4.0F));

		PartDefinition eyeR = partdefinition.addOrReplaceChild("eyeR",
				CubeListBuilder.create().texOffs(0, 15).mirror().addBox(-3.0F, -3.0F, -1.0F, 6.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-9.0F, 16.0F, -4.0F));

		PartDefinition WingR = partdefinition.addOrReplaceChild("WingR",
				CubeListBuilder.create().texOffs(53, 6).mirror().addBox(-18.5F, 0.0F, -5.0F, 19.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(58, 6).mirror().addBox(-18.5F, 1.0F, -5.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(58, 6).mirror().addBox(-18.5F, 1.0F, 4.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(58, 6).mirror().addBox(-18.5F, 1.0F, 2.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(58, 6).mirror().addBox(-18.5F, 1.0F, -3.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(64, 2).mirror().addBox(-17.5F, -0.5F, -4.0F, 18.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(64, 2).mirror().addBox(-17.5F, -0.5F, 1.0F, 18.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(64, 2).mirror().addBox(-17.5F, -0.5F, -2.0F, 18.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(64, 2).mirror().addBox(-17.5F, -0.5F, 3.0F, 18.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-5.5F, 15.0F, 7.0F));

		PartDefinition cube_r1 = WingR.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(66, 19).mirror().addBox(1.5F, 15.5F, -1.0F, 5.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(59, 19).mirror().addBox(0.5F, 0.5F, -1.0F, 1.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-18.0F, 1.5F, 0.0F, 0.0F, 0.0F, -1.1345F));

		PartDefinition WingL = partdefinition.addOrReplaceChild("WingL",
				CubeListBuilder.create().texOffs(53, 6).addBox(-0.5F, 0.0F, -5.0F, 19.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(58, 6).addBox(17.5F, 1.0F, -5.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(58, 6).addBox(17.5F, 1.0F, 4.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(58, 6).addBox(17.5F, 1.0F, 2.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(58, 6).addBox(17.5F, 1.0F, -3.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(64, 2).addBox(-0.5F, -0.5F, -4.0F, 18.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(64, 2).addBox(-0.5F, -0.5F, 1.0F, 18.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(64, 2).addBox(-0.5F, -0.5F, -2.0F, 18.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(64, 2).addBox(-0.5F, -0.5F, 3.0F, 18.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.5F, 15.0F, 7.0F));

		PartDefinition cube_r2 = WingL.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(66, 19).addBox(-6.5F, 15.5F, -1.0F, 5.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(59, 19).addBox(-1.5F, 0.5F, -1.0F, 1.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(18.0F, 1.5F, 0.0F, 0.0F, 0.0F, 1.1345F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDripplerModelAnimation.ConvertedEntityDripplerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Sac.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eyeL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eyeR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
