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

public class ConvertedEntityCaveTerrorModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_cave_terror_model"), "main");
	private final ModelPart Body_r1;
	private final ModelPart RightArm;
	private final ModelPart LeftArm;
	private final ModelPart spine1;
	private final ModelPart Body_r2;
	private final ModelPart spine2;
	private final ModelPart Body_r3;
	private final ModelPart spine3;
	private final ModelPart Body_r4;
	private final ModelPart spine4;
	private final ModelPart Body_r5;
	private final ModelPart spine5;
	private final ModelPart Body_r6;
	private final ModelPart spine6;
	private final ModelPart Body_r7;
	private final ModelPart Head;
	private final ModelPart LeftLeg;
	private final ModelPart LeftLeg_r1;
	private final ModelPart RightLeg;
	private final ModelPart LeftLeg_r2;

	public ConvertedEntityCaveTerrorModel(ModelPart root) {
		this.root = root;
		this.Body_r1 = root.getChild("Body_r1");
		this.RightArm = root.getChild("RightArm");
		this.LeftArm = root.getChild("LeftArm");
		this.spine1 = root.getChild("spine1");
		this.Body_r2 = this.spine1.getChild("Body_r2");
		this.spine2 = root.getChild("spine2");
		this.Body_r3 = this.spine2.getChild("Body_r3");
		this.spine3 = root.getChild("spine3");
		this.Body_r4 = this.spine3.getChild("Body_r4");
		this.spine4 = root.getChild("spine4");
		this.Body_r5 = this.spine4.getChild("Body_r5");
		this.spine5 = root.getChild("spine5");
		this.Body_r6 = this.spine5.getChild("Body_r6");
		this.spine6 = root.getChild("spine6");
		this.Body_r7 = this.spine6.getChild("Body_r7");
		this.Head = root.getChild("Head");
		this.LeftLeg = root.getChild("LeftLeg");
		this.LeftLeg_r1 = this.LeftLeg.getChild("LeftLeg_r1");
		this.RightLeg = root.getChild("RightLeg");
		this.LeftLeg_r2 = this.RightLeg.getChild("LeftLeg_r2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body_r1 = partdefinition.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(0, 16).addBox(-4.0F, -4.5F, -4.0F, 8.0F, 11.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition RightArm = partdefinition.addOrReplaceChild("RightArm",
				CubeListBuilder.create().texOffs(52, 13).mirror().addBox(-2.0F, -2.0F, -1.5F, 3.0F, 14.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(25, 3).addBox(1.0F, 11.0F, -1.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(25, 3).addBox(1.0F, 11.0F, 0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, -6.5F, -4.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition LeftArm = partdefinition.addOrReplaceChild("LeftArm",
				CubeListBuilder.create().texOffs(52, 13).addBox(-1.0F, -2.0F, -1.5F, 3.0F, 14.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(25, 3).mirror().addBox(-4.0F, 11.0F, -1.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(25, 3).mirror().addBox(-4.0F, 11.0F, 0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(5.0F, -6.5F, -4.0F, 0.0F, 0.0F, -0.1745F));

		PartDefinition spine1 = partdefinition.addOrReplaceChild("spine1",
				CubeListBuilder.create(), PartPose.offset(2.5F, -0.83F, 1.2546F));

		PartDefinition Body_r2 = spine1.addOrReplaceChild("Body_r2",
				CubeListBuilder.create().texOffs(34, 17).addBox(-0.5F, -0.5F, -1.0F, 1.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition spine2 = partdefinition.addOrReplaceChild("spine2",
				CubeListBuilder.create(), PartPose.offset(-2.5F, -0.83F, 1.2546F));

		PartDefinition Body_r3 = spine2.addOrReplaceChild("Body_r3",
				CubeListBuilder.create().texOffs(34, 17).addBox(-0.5F, -0.5F, -1.0F, 1.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition spine3 = partdefinition.addOrReplaceChild("spine3",
				CubeListBuilder.create(), PartPose.offset(-1.5F, -2.8299999F, 0.2546F));

		PartDefinition Body_r4 = spine3.addOrReplaceChild("Body_r4",
				CubeListBuilder.create().texOffs(34, 17).addBox(-0.5F, -0.5F, -1.0F, 1.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition spine4 = partdefinition.addOrReplaceChild("spine4",
				CubeListBuilder.create(), PartPose.offset(1.5F, -2.8299999F, 0.2546F));

		PartDefinition Body_r5 = spine4.addOrReplaceChild("Body_r5",
				CubeListBuilder.create().texOffs(34, 17).addBox(-0.5F, -0.5F, -1.0F, 1.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition spine5 = partdefinition.addOrReplaceChild("spine5",
				CubeListBuilder.create(), PartPose.offset(2.5F, -4.8299999F, -0.7454F));

		PartDefinition Body_r6 = spine5.addOrReplaceChild("Body_r6",
				CubeListBuilder.create().texOffs(34, 17).addBox(-0.5F, -0.5F, -1.0F, 1.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition spine6 = partdefinition.addOrReplaceChild("spine6",
				CubeListBuilder.create(), PartPose.offset(-2.5F, -4.8299999F, -0.7454F));

		PartDefinition Body_r7 = spine6.addOrReplaceChild("Body_r7",
				CubeListBuilder.create().texOffs(34, 17).addBox(-0.5F, -0.5F, -1.0F, 1.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(-0.1F)).texOffs(33, 0).addBox(-4.0F, -8.0F, -4.3000002F, 8.0F, 8.0F, 1.0F, new CubeDeformation(-0.2F)), PartPose.offset(0.0F, -7.5F, -4.0F));

		PartDefinition LeftLeg = partdefinition.addOrReplaceChild("LeftLeg",
				CubeListBuilder.create().texOffs(35, 9).mirror().addBox(-1.0F, 0.0F, -1.5F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, 7.0F, 0.0F));

		PartDefinition LeftLeg_r1 = LeftLeg.addOrReplaceChild("LeftLeg_r1",
				CubeListBuilder.create().texOffs(52, 1).mirror().addBox(-1.5F, 1.5F, 4.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(24, 19).mirror().addBox(-1.5F, -1.5F, -1.5F, 3.0F, 3.0F, 9.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.5F, 7.5F, 0.0F, 0.0F, 0.6109F, 0.0F));

		PartDefinition RightLeg = partdefinition.addOrReplaceChild("RightLeg",
				CubeListBuilder.create().texOffs(35, 9).addBox(-2.0F, 0.0F, -1.5F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 7.0F, 0.0F));

		PartDefinition LeftLeg_r2 = RightLeg.addOrReplaceChild("LeftLeg_r2",
				CubeListBuilder.create().texOffs(52, 1).addBox(-1.5F, 1.5F, 4.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(24, 19).addBox(-1.5F, -1.5F, -1.5F, 3.0F, 3.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, 7.5F, 0.0F, 0.0F, -0.6109F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityCaveTerrorModelAnimation.ConvertedEntityCaveTerrorModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityCaveTerrorModelAnimation.ConvertedEntityCaveTerrorModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
