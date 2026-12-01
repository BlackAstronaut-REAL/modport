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

public class ConvertedEntityBloodhunterModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_bloodhunter_model"), "main");
	private final ModelPart bipedHead;
	private final ModelPart jaw_bottom;
	private final ModelPart bipedBody;
	private final ModelPart tail;
	private final ModelPart bipedRightLeg;
	private final ModelPart right_foot_bone;
	private final ModelPart bipedLeftLeg;
	private final ModelPart left_foot_bone;

	public ConvertedEntityBloodhunterModel(ModelPart root) {
		this.root = root;
		this.bipedHead = root.getChild("head");
		this.jaw_bottom = this.bipedHead.getChild("jaw_bottom");
		this.bipedBody = root.getChild("body");
		this.tail = this.bipedBody.getChild("tail");
		this.bipedRightLeg = root.getChild("right_leg");
		this.right_foot_bone = this.bipedRightLeg.getChild("right_foot_bone");
		this.bipedLeftLeg = root.getChild("left_leg");
		this.left_foot_bone = this.bipedLeftLeg.getChild("left_foot_bone");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition bipedHead = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.5F, -6.0F, -5.0F, 9.0F, 6.0F, 10.0F, new CubeDeformation(0.1F)).texOffs(40, 11).addBox(-2.5F, -5.0F, -5.5F, 5.0F, 3.0F, 1.0F, new CubeDeformation(0.1F)).texOffs(0, 0).addBox(-4.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(-3.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(3.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(2.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(0.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(-1.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(-2.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(1.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(0.0F, 8.0F, -2.0F));

		PartDefinition jaw_bottom = bipedHead.addOrReplaceChild("jaw_bottom",
				CubeListBuilder.create().texOffs(29, 3).addBox(-4.5F, -1.0F, -3.5F, 9.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(29, 3).addBox(3.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(2.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(1.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(-4.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(-3.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(-2.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(-1.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(0.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(-0.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(0.0F, 1.0F, -2.0F, 0.829F, 0.0F, 0.0F));

		PartDefinition bipedBody = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(18, 16).addBox(-4.0F, 8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition tail = bipedBody.addOrReplaceChild("tail",
				CubeListBuilder.create().texOffs(51, 22).addBox(-2.0F, -0.5F, -1.5F, 4.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(54, 16).addBox(1.0F, 8.5F, -1.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(54, 16).addBox(-2.0F, 8.5F, -1.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.5F, 4.5F, 0.3491F, 0.0F, 0.0F));

		PartDefinition bipedRightLeg = partdefinition.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(1, 17).addBox(-3.0999999F, 3.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition right_foot_bone = bipedRightLeg.addOrReplaceChild("right_foot_bone",
				CubeListBuilder.create().texOffs(14, 17).mirror().addBox(-1.5F, -4.0F, -4.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(1, 17).mirror().addBox(-1.5F, -3.0F, -4.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(1, 17).mirror().addBox(-3.5F, -2.0F, -4.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(14, 17).mirror().addBox(-3.5F, -3.0F, -4.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.9F, 12.0F, 0.0F));

		PartDefinition bipedLeftLeg = partdefinition.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(1, 17).addBox(-1.9F, 3.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(2.9000001F, 12.0F, 0.0F));

		PartDefinition left_foot_bone = bipedLeftLeg.addOrReplaceChild("left_foot_bone",
				CubeListBuilder.create().texOffs(14, 17).addBox(0.5F, -4.0F, -4.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(1, 17).addBox(0.5F, -3.0F, -4.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 17).addBox(2.5F, -2.0F, -4.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(14, 17).addBox(2.5F, -3.0F, -4.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityBloodhunterModelAnimation.ConvertedEntityBloodhunterModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityBloodhunterModelAnimation.ConvertedEntityBloodhunterModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.bipedHead.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedBody.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedRightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedLeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
