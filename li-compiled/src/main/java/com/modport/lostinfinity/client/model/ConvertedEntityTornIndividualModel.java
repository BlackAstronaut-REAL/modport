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

public class ConvertedEntityTornIndividualModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_torn_individual_model"), "main");
	private final ModelPart LeftLeg;
	private final ModelPart RightLeg;
	private final ModelPart LeftArm;
	private final ModelPart RightArm;
	private final ModelPart Head;
	private final ModelPart Body;
	private final ModelPart LeftLeg2;
	private final ModelPart RightLeg2;
	private final ModelPart LeftArm2;
	private final ModelPart RightArm2;
	private final ModelPart Head2;
	private final ModelPart Body2;
	private final ModelPart LeftLeg3;
	private final ModelPart RightLeg3;
	private final ModelPart LeftArm3;
	private final ModelPart RightArm3;
	private final ModelPart Head3;
	private final ModelPart Body3;
	private final ModelPart LeftLeg4;
	private final ModelPart RightLeg4;
	private final ModelPart LeftArm4;
	private final ModelPart RightArm4;
	private final ModelPart Head4;
	private final ModelPart Body4;

	public ConvertedEntityTornIndividualModel(ModelPart root) {
		this.root = root;
		this.LeftLeg = root.getChild("LeftLeg");
		this.RightLeg = root.getChild("RightLeg");
		this.LeftArm = root.getChild("LeftArm");
		this.RightArm = root.getChild("RightArm");
		this.Head = root.getChild("Head");
		this.Body = root.getChild("Body");
		this.LeftLeg2 = root.getChild("LeftLeg2");
		this.RightLeg2 = root.getChild("RightLeg2");
		this.LeftArm2 = root.getChild("LeftArm2");
		this.RightArm2 = root.getChild("RightArm2");
		this.Head2 = root.getChild("Head2");
		this.Body2 = root.getChild("Body2");
		this.LeftLeg3 = root.getChild("LeftLeg3");
		this.RightLeg3 = root.getChild("RightLeg3");
		this.LeftArm3 = root.getChild("LeftArm3");
		this.RightArm3 = root.getChild("RightArm3");
		this.Head3 = root.getChild("Head3");
		this.Body3 = root.getChild("Body3");
		this.LeftLeg4 = root.getChild("LeftLeg4");
		this.RightLeg4 = root.getChild("RightLeg4");
		this.LeftArm4 = root.getChild("LeftArm4");
		this.RightArm4 = root.getChild("RightArm4");
		this.Head4 = root.getChild("Head4");
		this.Body4 = root.getChild("Body4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition LeftLeg = partdefinition.addOrReplaceChild("LeftLeg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition RightLeg = partdefinition.addOrReplaceChild("RightLeg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition LeftArm = partdefinition.addOrReplaceChild("LeftArm",
				CubeListBuilder.create().texOffs(40, 16).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition RightArm = partdefinition.addOrReplaceChild("RightArm",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition LeftLeg2 = partdefinition.addOrReplaceChild("LeftLeg2",
				CubeListBuilder.create().texOffs(0, 48).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.05F)), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition RightLeg2 = partdefinition.addOrReplaceChild("RightLeg2",
				CubeListBuilder.create().texOffs(0, 48).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.05F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition LeftArm2 = partdefinition.addOrReplaceChild("LeftArm2",
				CubeListBuilder.create().texOffs(40, 48).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.05F)), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition RightArm2 = partdefinition.addOrReplaceChild("RightArm2",
				CubeListBuilder.create().texOffs(40, 48).mirror().addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.05F)).mirror(false), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition Head2 = partdefinition.addOrReplaceChild("Head2",
				CubeListBuilder.create().texOffs(0, 32).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.05F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Body2 = partdefinition.addOrReplaceChild("Body2",
				CubeListBuilder.create().texOffs(16, 48).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.05F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition LeftLeg3 = partdefinition.addOrReplaceChild("LeftLeg3",
				CubeListBuilder.create().texOffs(60, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.1F)), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition RightLeg3 = partdefinition.addOrReplaceChild("RightLeg3",
				CubeListBuilder.create().texOffs(60, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.1F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition LeftArm3 = partdefinition.addOrReplaceChild("LeftArm3",
				CubeListBuilder.create().texOffs(100, 16).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.1F)), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition RightArm3 = partdefinition.addOrReplaceChild("RightArm3",
				CubeListBuilder.create().texOffs(100, 16).mirror().addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.1F)).mirror(false), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition Head3 = partdefinition.addOrReplaceChild("Head3",
				CubeListBuilder.create().texOffs(60, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.1F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Body3 = partdefinition.addOrReplaceChild("Body3",
				CubeListBuilder.create().texOffs(76, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.1F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition LeftLeg4 = partdefinition.addOrReplaceChild("LeftLeg4",
				CubeListBuilder.create().texOffs(60, 48).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.15F)), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition RightLeg4 = partdefinition.addOrReplaceChild("RightLeg4",
				CubeListBuilder.create().texOffs(60, 48).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.15F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition LeftArm4 = partdefinition.addOrReplaceChild("LeftArm4",
				CubeListBuilder.create().texOffs(100, 48).addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.15F)), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition RightArm4 = partdefinition.addOrReplaceChild("RightArm4",
				CubeListBuilder.create().texOffs(100, 48).mirror().addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.15F)).mirror(false), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition Head4 = partdefinition.addOrReplaceChild("Head4",
				CubeListBuilder.create().texOffs(60, 32).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.15F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Body4 = partdefinition.addOrReplaceChild("Body4",
				CubeListBuilder.create().texOffs(76, 48).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.15F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityTornIndividualModelAnimation.ConvertedEntityTornIndividualModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityTornIndividualModelAnimation.ConvertedEntityTornIndividualModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.LeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftLeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftLeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
