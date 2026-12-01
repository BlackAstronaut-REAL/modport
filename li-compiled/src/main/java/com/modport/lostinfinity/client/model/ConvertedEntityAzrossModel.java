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

public class ConvertedEntityAzrossModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_azross_model"), "main");
	private final ModelPart bipedHead;
	private final ModelPart bipedBody;
	private final ModelPart BodyLayer_r1;
	private final ModelPart BodyLayer_r2;
	private final ModelPart BodyLayer_r3;
	private final ModelPart BodyLayer_r4;
	private final ModelPart BodyLayer_r5;
	private final ModelPart BodyLayer_r6;
	private final ModelPart bipedRightArm;
	private final ModelPart right_arm_bone;
	private final ModelPart bipedLeftArm;
	private final ModelPart left_arm_bone;
	private final ModelPart bipedRightLeg;
	private final ModelPart right_leg_bone;
	private final ModelPart bipedLeftLeg;
	private final ModelPart left_leg_bone;

	public ConvertedEntityAzrossModel(ModelPart root) {
		this.root = root;
		this.bipedHead = root.getChild("head");
		this.bipedBody = root.getChild("body");
		this.BodyLayer_r1 = this.bipedBody.getChild("BodyLayer_r1");
		this.BodyLayer_r2 = this.bipedBody.getChild("BodyLayer_r2");
		this.BodyLayer_r3 = this.bipedBody.getChild("BodyLayer_r3");
		this.BodyLayer_r4 = this.bipedBody.getChild("BodyLayer_r4");
		this.BodyLayer_r5 = this.bipedBody.getChild("BodyLayer_r5");
		this.BodyLayer_r6 = this.bipedBody.getChild("BodyLayer_r6");
		this.bipedRightArm = root.getChild("right_arm");
		this.right_arm_bone = this.bipedRightArm.getChild("right_arm_bone");
		this.bipedLeftArm = root.getChild("left_arm");
		this.left_arm_bone = this.bipedLeftArm.getChild("left_arm_bone");
		this.bipedRightLeg = root.getChild("right_leg");
		this.right_leg_bone = this.bipedRightLeg.getChild("right_leg_bone");
		this.bipedLeftLeg = root.getChild("left_leg");
		this.left_leg_bone = this.bipedLeftLeg.getChild("left_leg_bone");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition bipedHead = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -3.0F, 8.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(28, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 8).addBox(-5.0F, -7.5F, -4.5F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(29, 8).addBox(4.0F, -7.5F, -4.5F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(29, 7).addBox(-4.0F, -7.5F, -4.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 10).addBox(-3.5F, -6.3000002F, -4.25F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 10).mirror().addBox(1.5F, -6.3000002F, -4.25F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(29, 10).mirror().addBox(1.0F, -4.6999998F, -4.25F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(29, 10).addBox(-3.0F, -4.6999998F, -4.25F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 7).addBox(2.0F, -7.5F, -4.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 7).addBox(2.0F, -3.5F, -4.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 8).addBox(4.0F, -3.5F, -4.5F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(29, 7).addBox(-4.0F, -3.5F, -4.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 8).addBox(-5.0F, -3.5F, -4.5F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition bipedBody = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(17, 21).addBox(-4.0F, 1.0F, -1.0F, 8.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 34).addBox(-3.0F, 1.0F, 2.0F, 6.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(15, 43).addBox(-4.0F, 11.0F, -2.0F, 8.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(15, 36).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition BodyLayer_r1 = bipedBody.addOrReplaceChild("BodyLayer_r1",
				CubeListBuilder.create().texOffs(4, 46).addBox(-1.5F, -0.5F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 6.5F, -1.5F, 0.0F, 0.0F, 0.1745F));

		PartDefinition BodyLayer_r2 = bipedBody.addOrReplaceChild("BodyLayer_r2",
				CubeListBuilder.create().texOffs(4, 46).mirror().addBox(-1.5F, -0.5F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(2.5F, 6.5F, -1.5F, 0.0F, 0.0F, -0.1745F));

		PartDefinition BodyLayer_r3 = bipedBody.addOrReplaceChild("BodyLayer_r3",
				CubeListBuilder.create().texOffs(4, 46).addBox(-1.5F, -0.5F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 4.5F, -1.5F, 0.0F, 0.0F, 0.1745F));

		PartDefinition BodyLayer_r4 = bipedBody.addOrReplaceChild("BodyLayer_r4",
				CubeListBuilder.create().texOffs(4, 46).mirror().addBox(-1.5F, -0.5F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(2.5F, 4.5F, -1.5F, 0.0F, 0.0F, -0.1745F));

		PartDefinition BodyLayer_r5 = bipedBody.addOrReplaceChild("BodyLayer_r5",
				CubeListBuilder.create().texOffs(4, 46).mirror().addBox(-1.5F, -0.5F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(2.5F, 2.5F, -1.5F, 0.0F, 0.0F, -0.1745F));

		PartDefinition BodyLayer_r6 = bipedBody.addOrReplaceChild("BodyLayer_r6",
				CubeListBuilder.create().texOffs(4, 46).addBox(-1.5F, -0.5F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 2.5F, -1.5F, 0.0F, 0.0F, 0.1745F));

		PartDefinition bipedRightArm = partdefinition.addOrReplaceChild("right_arm",
				CubeListBuilder.create().texOffs(40, 20).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition right_arm_bone = bipedRightArm.addOrReplaceChild("right_arm_bone",
				CubeListBuilder.create().texOffs(40, 33).addBox(-8.0F, -16.0F, -2.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(53, 34).mirror().addBox(-5.5F, -16.0F, -1.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(53, 42).addBox(-9.5F, -11.0F, -1.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(53, 42).addBox(-9.5F, -11.0F, 0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(40, 43).addBox(-8.5F, -11.0F, -1.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(40, 43).addBox(-8.5F, -11.0F, 0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(53, 34).mirror().addBox(-5.5F, -16.0F, 0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, 22.0F, 0.0F));

		PartDefinition bipedLeftArm = partdefinition.addOrReplaceChild("left_arm",
				CubeListBuilder.create().texOffs(40, 20).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition left_arm_bone = bipedLeftArm.addOrReplaceChild("left_arm_bone",
				CubeListBuilder.create().texOffs(40, 33).mirror().addBox(6.0F, -16.0F, -2.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(53, 34).mirror().addBox(4.5F, -16.0F, -1.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(53, 42).mirror().addBox(8.5F, -11.0F, -1.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(53, 42).mirror().addBox(8.5F, -11.0F, 0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 43).mirror().addBox(5.5F, -11.0F, -1.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 43).mirror().addBox(5.5F, -11.0F, 0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(53, 34).mirror().addBox(4.5F, -16.0F, 0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-5.0F, 22.0F, 0.0F));

		PartDefinition bipedRightLeg = partdefinition.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(0, 20).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition right_leg_bone = bipedRightLeg.addOrReplaceChild("right_leg_bone",
				CubeListBuilder.create().texOffs(13, 18).addBox(-3.9000001F, -4.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 18).addBox(-3.9000001F, -4.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 18).addBox(-0.9F, -4.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 18).addBox(-0.9F, -4.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition bipedLeftLeg = partdefinition.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(0, 20).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition left_leg_bone = bipedLeftLeg.addOrReplaceChild("left_leg_bone",
				CubeListBuilder.create().texOffs(13, 18).mirror().addBox(2.9000001F, -4.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 18).mirror().addBox(2.9000001F, -4.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 18).mirror().addBox(-0.1F, -4.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 18).mirror().addBox(-0.1F, -4.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-1.9F, 12.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityAzrossModelAnimation.ConvertedEntityAzrossModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.bipedHead.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedBody.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedRightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedLeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedRightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedLeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
