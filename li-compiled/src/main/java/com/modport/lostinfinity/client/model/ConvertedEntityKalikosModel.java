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

public class ConvertedEntityKalikosModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_kalikos_model"), "main");
	private final ModelPart HatLayer_r1;
	private final ModelPart HatLayer_r2;
	private final ModelPart bipedBody;
	private final ModelPart BodyLayer_r1;
	private final ModelPart MouthTentacle1;
	private final ModelPart MouthTentacle4;
	private final ModelPart MouthTentacle2;
	private final ModelPart MouthTentacle3;
	private final ModelPart bipedLeftArm;
	private final ModelPart lefttentacle1;
	private final ModelPart lefttentacle2;
	private final ModelPart bipedRightArm;
	private final ModelPart righttentacle1;
	private final ModelPart righttentacle2;
	private final ModelPart bipedLeftLeg;
	private final ModelPart bipedRightLeg;

	public ConvertedEntityKalikosModel(ModelPart root) {
		this.root = root;
		this.HatLayer_r1 = root.getChild("HatLayer_r1");
		this.HatLayer_r2 = root.getChild("HatLayer_r2");
		this.bipedBody = root.getChild("body");
		this.BodyLayer_r1 = this.bipedBody.getChild("BodyLayer_r1");
		this.MouthTentacle1 = this.bipedBody.getChild("MouthTentacle1");
		this.MouthTentacle4 = this.bipedBody.getChild("MouthTentacle4");
		this.MouthTentacle2 = this.bipedBody.getChild("MouthTentacle2");
		this.MouthTentacle3 = this.bipedBody.getChild("MouthTentacle3");
		this.bipedLeftArm = root.getChild("left_arm");
		this.lefttentacle1 = this.bipedLeftArm.getChild("lefttentacle1");
		this.lefttentacle2 = this.bipedLeftArm.getChild("lefttentacle2");
		this.bipedRightArm = root.getChild("right_arm");
		this.righttentacle1 = this.bipedRightArm.getChild("righttentacle1");
		this.righttentacle2 = this.bipedRightArm.getChild("righttentacle2");
		this.bipedLeftLeg = root.getChild("left_leg");
		this.bipedRightLeg = root.getChild("right_leg");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition HatLayer_r1 = partdefinition.addOrReplaceChild("HatLayer_r1",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(-3.0F, -4.0F, -14.0F, 4.0F, 8.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(15, 49).mirror().addBox(-11.0F, 2.0F, -14.0F, 8.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(12, 33).mirror().addBox(-8.0F, -2.0F, -14.0F, 5.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-1.0F, -7.0F, 3.0F, 0.0F, 0.2618F, 0.0F));

		PartDefinition HatLayer_r2 = partdefinition.addOrReplaceChild("HatLayer_r2",
				CubeListBuilder.create().texOffs(12, 33).addBox(3.0F, -2.0F, -14.0F, 5.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(15, 49).addBox(3.0F, 2.0F, -14.0F, 8.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(-1.0F, -4.0F, -14.0F, 4.0F, 8.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, -7.0F, 3.0F, 0.0F, -0.2618F, 0.0F));

		PartDefinition bipedBody = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(40, 15).addBox(-4.0F, 1.0F, -1.0F, 8.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(40, 0).addBox(-4.0F, -12.0F, 2.0F, 8.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition BodyLayer_r1 = bipedBody.addOrReplaceChild("BodyLayer_r1",
				CubeListBuilder.create().texOffs(30, 0).addBox(-5.0F, -3.0F, 0.0F, 2.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(46, 40).mirror().addBox(-5.0F, -3.0F, 2.0F, 1.0F, 14.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(46, 40).addBox(0.0F, -3.0F, 2.0F, 1.0F, 14.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(30, 0).addBox(-1.0F, -3.0F, 0.0F, 2.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 0.0F, 3.0F, -0.2182F, 0.0F, 0.0F));

		PartDefinition MouthTentacle1 = bipedBody.addOrReplaceChild("MouthTentacle1",
				CubeListBuilder.create().texOffs(22, 16).addBox(-1.0F, 0.0F, -11.0F, 2.0F, 2.0F, 14.0F, new CubeDeformation(-0.5F)), PartPose.offset(1.0F, -7.0F, 0.0F));

		PartDefinition MouthTentacle4 = bipedBody.addOrReplaceChild("MouthTentacle4",
				CubeListBuilder.create().texOffs(22, 16).addBox(-1.0F, 0.0F, -11.0F, 2.0F, 2.0F, 14.0F, new CubeDeformation(-0.5F)), PartPose.offset(1.0F, -11.0F, 0.0F));

		PartDefinition MouthTentacle2 = bipedBody.addOrReplaceChild("MouthTentacle2",
				CubeListBuilder.create().texOffs(22, 16).addBox(-1.0F, 0.0F, -11.0F, 2.0F, 2.0F, 14.0F, new CubeDeformation(-0.5F)), PartPose.offset(-1.0F, -5.0F, 0.0F));

		PartDefinition MouthTentacle3 = bipedBody.addOrReplaceChild("MouthTentacle3",
				CubeListBuilder.create().texOffs(22, 16).addBox(-1.0F, 0.0F, -11.0F, 2.0F, 2.0F, 14.0F, new CubeDeformation(-0.5F)), PartPose.offset(-1.0F, -9.0F, 0.0F));

		PartDefinition bipedLeftArm = partdefinition.addOrReplaceChild("left_arm",
				CubeListBuilder.create().texOffs(1, 32).mirror().addBox(0.0F, -4.0F, -3.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(4.0F, 3.0F, 0.0F));

		PartDefinition lefttentacle1 = bipedLeftArm.addOrReplaceChild("lefttentacle1",
				CubeListBuilder.create().texOffs(9, 49).mirror().addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(4.0F, 3.0F, -1.0F));

		PartDefinition lefttentacle2 = bipedLeftArm.addOrReplaceChild("lefttentacle2",
				CubeListBuilder.create().texOffs(9, 49).mirror().addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.0F, 3.0F, 1.0F));

		PartDefinition bipedRightArm = partdefinition.addOrReplaceChild("right_arm",
				CubeListBuilder.create().texOffs(1, 32).addBox(-6.0F, -4.0F, -3.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 3.0F, 0.0F));

		PartDefinition righttentacle1 = bipedRightArm.addOrReplaceChild("righttentacle1",
				CubeListBuilder.create().texOffs(9, 49).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 3.0F, -1.0F));

		PartDefinition righttentacle2 = bipedRightArm.addOrReplaceChild("righttentacle2",
				CubeListBuilder.create().texOffs(9, 49).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 3.0F, 1.0F));

		PartDefinition bipedLeftLeg = partdefinition.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(37, 34).mirror().addBox(-2.0F, 3.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 49).mirror().addBox(-1.0F, 0.0F, -1.0F, 2.0F, 13.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, 11.0F, 1.0F));

		PartDefinition bipedRightLeg = partdefinition.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(37, 34).addBox(-2.0F, 3.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 13.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 11.0F, 1.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityKalikosModelAnimation.ConvertedEntityKalikosModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityKalikosModelAnimation.ConvertedEntityKalikosModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.HatLayer_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HatLayer_r2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedBody.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedLeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedRightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedLeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bipedRightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
