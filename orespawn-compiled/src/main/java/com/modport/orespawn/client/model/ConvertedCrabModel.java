package com.modport.orespawn.client.model;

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
import com.modport.orespawn.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedCrabModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_crab_model"), "main");
	private final ModelPart body1;
	private final ModelPart body2;
	private final ModelPart leg1;
	private final ModelPart body3;
	private final ModelPart body4;
	private final ModelPart leg2;
	private final ModelPart leg3;
	private final ModelPart body5;
	private final ModelPart body6;
	private final ModelPart Leye1;
	private final ModelPart Reye1;
	private final ModelPart Leye2;
	private final ModelPart Reye2;
	private final ModelPart Lclaw1;
	private final ModelPart Lclaw2;
	private final ModelPart Lclaw3;
	private final ModelPart Lclaw4;
	private final ModelPart Lclaw5;
	private final ModelPart Rclaw1;
	private final ModelPart Rclaw2;
	private final ModelPart Rclaw3;
	private final ModelPart Rclaw4;
	private final ModelPart Rclaw5;
	private final ModelPart Rmouth;
	private final ModelPart Lmouth;

	public ConvertedCrabModel(ModelPart root) {
		this.root = root;
		this.body1 = root.getChild("body1");
		this.body2 = root.getChild("body2");
		this.leg1 = root.getChild("leg1");
		this.body3 = root.getChild("body3");
		this.body4 = root.getChild("body4");
		this.leg2 = root.getChild("leg2");
		this.leg3 = root.getChild("leg3");
		this.body5 = root.getChild("body5");
		this.body6 = root.getChild("body6");
		this.Leye1 = root.getChild("Leye1");
		this.Reye1 = root.getChild("Reye1");
		this.Leye2 = root.getChild("Leye2");
		this.Reye2 = root.getChild("Reye2");
		this.Lclaw1 = root.getChild("Lclaw1");
		this.Lclaw2 = root.getChild("Lclaw2");
		this.Lclaw3 = root.getChild("Lclaw3");
		this.Lclaw4 = root.getChild("Lclaw4");
		this.Lclaw5 = root.getChild("Lclaw5");
		this.Rclaw1 = root.getChild("Rclaw1");
		this.Rclaw2 = root.getChild("Rclaw2");
		this.Rclaw3 = root.getChild("Rclaw3");
		this.Rclaw4 = root.getChild("Rclaw4");
		this.Rclaw5 = root.getChild("Rclaw5");
		this.Rmouth = root.getChild("Rmouth");
		this.Lmouth = root.getChild("Lmouth");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body1 = partdefinition.addOrReplaceChild("body1",
				CubeListBuilder.create().texOffs(0, 450).addBox(-38.0F, -5.0F, -8.0F, 76.0F, 10.0F, 48.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(0, 406).addBox(-32.0F, -10.0F, -10.0F, 64.0F, 5.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition leg1 = partdefinition.addOrReplaceChild("leg1",
				CubeListBuilder.create().texOffs(128, 0).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(36.0F, 3.0F, 0.0F, -1.343904F, -1.500983F, 0.0F));

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(0, 357).addBox(0.0F, 0.0F, 0.0F, 8.0F, 4.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offset(38.0F, -5.0F, -6.0F));

		PartDefinition body4 = partdefinition.addOrReplaceChild("body4",
				CubeListBuilder.create().texOffs(100, 357).addBox(0.0F, 0.0F, 0.0F, 8.0F, 4.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offset(-46.0F, -5.0F, -6.0F));

		PartDefinition leg2 = partdefinition.addOrReplaceChild("leg2",
				CubeListBuilder.create().texOffs(128, 20).addBox(-1.0F, 10.0F, -6.0F, 3.0F, 16.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(36.0F, 3.0F, 0.0F, -0.9599311F, -1.500983F, 0.0F));

		PartDefinition leg3 = partdefinition.addOrReplaceChild("leg3",
				CubeListBuilder.create().texOffs(128, 43).addBox(0.0F, 21.0F, -15.0F, 2.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(36.0F, 3.0F, 0.0F, -0.5759587F, -1.500983F, 0.0F));

		PartDefinition body5 = partdefinition.addOrReplaceChild("body5",
				CubeListBuilder.create().texOffs(0, 339).addBox(-25.0F, 0.0F, 0.0F, 50.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, 40.0F));

		PartDefinition body6 = partdefinition.addOrReplaceChild("body6",
				CubeListBuilder.create().texOffs(124, 342).addBox(-14.0F, 0.0F, 0.0F, 28.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -10.0F, -14.0F));

		PartDefinition Leye1 = partdefinition.addOrReplaceChild("Leye1",
				CubeListBuilder.create().texOffs(62, 0).addBox(-0.5F, -12.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, -9.0F, -11.0F, 0.0F, 0.0F, 0.4886922F));

		PartDefinition Reye1 = partdefinition.addOrReplaceChild("Reye1",
				CubeListBuilder.create().texOffs(40, 0).addBox(-0.5F, -12.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, -9.0F, -11.0F, 0.0F, 0.0F, -0.4886922F));

		PartDefinition Leye2 = partdefinition.addOrReplaceChild("Leye2",
				CubeListBuilder.create().texOffs(50, 0).addBox(-1.0F, -14.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, -9.0F, -11.0F, 0.0F, 0.0F, 0.4886922F));

		PartDefinition Reye2 = partdefinition.addOrReplaceChild("Reye2",
				CubeListBuilder.create().texOffs(26, 0).addBox(-1.0F, -14.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, -9.0F, -11.0F, 0.0F, 0.0F, -0.4886922F));

		PartDefinition Lclaw1 = partdefinition.addOrReplaceChild("Lclaw1",
				CubeListBuilder.create().texOffs(0, 80).addBox(-4.0F, 0.0F, -14.0F, 8.0F, 4.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(31.0F, -2.0F, -8.0F, 0.0F, -0.4886922F, 0.0F));

		PartDefinition Lclaw2 = partdefinition.addOrReplaceChild("Lclaw2",
				CubeListBuilder.create().texOffs(0, 105).addBox(-7.0F, -3.0F, -12.0F, 17.0F, 6.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(37.0F, 0.0F, -20.0F, 0.0F, -0.1745329F, 0.0F));

		PartDefinition Lclaw3 = partdefinition.addOrReplaceChild("Lclaw3",
				CubeListBuilder.create().texOffs(0, 131).addBox(0.0F, -5.0F, -25.0F, 17.0F, 10.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(37.0F, 0.0F, -31.0F, 0.0F, -0.4537856F, 0.0F));

		PartDefinition Lclaw4 = partdefinition.addOrReplaceChild("Lclaw4",
				CubeListBuilder.create().texOffs(0, 175).addBox(2.0F, -3.0F, -32.0F, 11.0F, 5.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(37.0F, 0.0F, -31.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition Lclaw5 = partdefinition.addOrReplaceChild("Lclaw5",
				CubeListBuilder.create().texOffs(0, 197).addBox(-4.0F, -3.0F, -27.0F, 7.0F, 5.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(36.0F, 0.0F, -31.0F, 0.0F, 0.3839724F, 0.0F));

		PartDefinition Rclaw1 = partdefinition.addOrReplaceChild("Rclaw1",
				CubeListBuilder.create().texOffs(102, 78).addBox(-4.0F, 0.0F, -14.0F, 8.0F, 4.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-31.0F, -2.0F, -8.0F, 0.0F, 0.4886922F, 0.0F));

		PartDefinition Rclaw2 = partdefinition.addOrReplaceChild("Rclaw2",
				CubeListBuilder.create().texOffs(103, 106).addBox(-10.0F, -3.0F, -12.0F, 17.0F, 6.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-37.0F, 0.0F, -20.0F, 0.0F, 0.1745329F, 0.0F));

		PartDefinition Rclaw3 = partdefinition.addOrReplaceChild("Rclaw3",
				CubeListBuilder.create().texOffs(100, 131).addBox(-17.0F, -5.0F, -25.0F, 17.0F, 10.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-37.0F, 0.0F, -31.0F, 0.0F, 0.4537856F, 0.0F));

		PartDefinition Rclaw4 = partdefinition.addOrReplaceChild("Rclaw4",
				CubeListBuilder.create().texOffs(101, 175).addBox(-13.0F, -3.0F, -32.0F, 11.0F, 5.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-37.0F, 0.0F, -31.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition Rclaw5 = partdefinition.addOrReplaceChild("Rclaw5",
				CubeListBuilder.create().texOffs(100, 197).addBox(-4.0F, -3.0F, -27.0F, 7.0F, 5.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, 0.0F, -31.0F, 0.0F, -0.3839724F, 0.0F));

		PartDefinition Rmouth = partdefinition.addOrReplaceChild("Rmouth",
				CubeListBuilder.create().texOffs(0, 28).addBox(0.0F, 0.0F, -0.5F, 6.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 0.0F, -7.5F, 0.0F, 0.3665191F, 0.0F));

		PartDefinition Lmouth = partdefinition.addOrReplaceChild("Lmouth",
				CubeListBuilder.create().texOffs(0, 19).addBox(-6.0F, 0.0F, -0.5F, 6.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 0.0F, -7.5F, 0.0F, -0.3665191F, 0.0F));

		return LayerDefinition.create(meshdefinition, 256, 512);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedCrabModelAnimation.ConvertedCrabModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedCrabModelAnimation.ConvertedCrabModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leye1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Reye1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leye2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Reye2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lclaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lclaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lclaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lclaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lclaw5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rclaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rclaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rclaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rclaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rclaw5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rmouth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lmouth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
