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

public class ConvertedHerculesBeetleModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_hercules_beetle_model"), "main");
	private final ModelPart body1;
	private final ModelPart body2;
	private final ModelPart head1;
	private final ModelPart head2;
	private final ModelPart head3;
	private final ModelPart head4;
	private final ModelPart head5;
	private final ModelPart head6;
	private final ModelPart head8;
	private final ModelPart jaw1;
	private final ModelPart jaw2;
	private final ModelPart jaw3;
	private final ModelPart jaw4;
	private final ModelPart head7;
	private final ModelPart lfleg1;
	private final ModelPart lfleg2;
	private final ModelPart lfleg3;
	private final ModelPart lmleg1;
	private final ModelPart lmleg2;
	private final ModelPart lmleg3;
	private final ModelPart lrleg1;
	private final ModelPart lrleg2;
	private final ModelPart lrleg3;
	private final ModelPart jaw5;
	private final ModelPart jaw6;
	private final ModelPart jaw7;
	private final ModelPart jaw8;
	private final ModelPart rfleg1;
	private final ModelPart rfleg2;
	private final ModelPart rfleg3;
	private final ModelPart rmleg1;
	private final ModelPart rmleg2;
	private final ModelPart rmleg3;
	private final ModelPart rrleg1;
	private final ModelPart rrleg2;
	private final ModelPart rrleg3;
	private final ModelPart jaw9;

	public ConvertedHerculesBeetleModel(ModelPart root) {
		this.root = root;
		this.body1 = root.getChild("body1");
		this.body2 = root.getChild("body2");
		this.head1 = root.getChild("head1");
		this.head2 = root.getChild("head2");
		this.head3 = root.getChild("head3");
		this.head4 = root.getChild("head4");
		this.head5 = root.getChild("head5");
		this.head6 = root.getChild("head6");
		this.head8 = root.getChild("head8");
		this.jaw1 = root.getChild("jaw1");
		this.jaw2 = root.getChild("jaw2");
		this.jaw3 = root.getChild("jaw3");
		this.jaw4 = root.getChild("jaw4");
		this.head7 = root.getChild("head7");
		this.lfleg1 = root.getChild("lfleg1");
		this.lfleg2 = root.getChild("lfleg2");
		this.lfleg3 = root.getChild("lfleg3");
		this.lmleg1 = root.getChild("lmleg1");
		this.lmleg2 = root.getChild("lmleg2");
		this.lmleg3 = root.getChild("lmleg3");
		this.lrleg1 = root.getChild("lrleg1");
		this.lrleg2 = root.getChild("lrleg2");
		this.lrleg3 = root.getChild("lrleg3");
		this.jaw5 = root.getChild("jaw5");
		this.jaw6 = root.getChild("jaw6");
		this.jaw7 = root.getChild("jaw7");
		this.jaw8 = root.getChild("jaw8");
		this.rfleg1 = root.getChild("rfleg1");
		this.rfleg2 = root.getChild("rfleg2");
		this.rfleg3 = root.getChild("rfleg3");
		this.rmleg1 = root.getChild("rmleg1");
		this.rmleg2 = root.getChild("rmleg2");
		this.rmleg3 = root.getChild("rmleg3");
		this.rrleg1 = root.getChild("rrleg1");
		this.rrleg2 = root.getChild("rrleg2");
		this.rrleg3 = root.getChild("rrleg3");
		this.jaw9 = root.getChild("jaw9");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body1 = partdefinition.addOrReplaceChild("body1",
				CubeListBuilder.create().texOffs(0, 30).addBox(-8.0F, 0.0F, 0.0F, 16.0F, 16.0F, 23.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(80, 41).addBox(-6.0F, 0.0F, 0.0F, 12.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.0F, 23.0F));

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(0, 71).addBox(-9.0F, 0.0F, 0.0F, 18.0F, 16.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -1.0F, -10.0F, -0.122173F, 0.0F, 0.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(0, 100).addBox(-7.0F, 0.0F, 0.0F, 14.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, -16.0F, -0.122173F, 0.0F, 0.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(0, 117).addBox(-5.0F, 0.0F, 0.0F, 10.0F, 6.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -3.0F, -25.0F, -0.122173F, 0.0F, 0.0F));

		PartDefinition head4 = partdefinition.addOrReplaceChild("head4",
				CubeListBuilder.create().texOffs(0, 133).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -4.0F, -37.0F, -0.122173F, 0.0F, 0.0F));

		PartDefinition head5 = partdefinition.addOrReplaceChild("head5",
				CubeListBuilder.create().texOffs(0, 150).addBox(-3.0F, 0.0F, 0.0F, 6.0F, 3.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, -58.0F));

		PartDefinition head6 = partdefinition.addOrReplaceChild("head6",
				CubeListBuilder.create().texOffs(0, 175).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 2.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, -72.0F, 0.122173F, 0.0F, 0.0F));

		PartDefinition head8 = partdefinition.addOrReplaceChild("head8",
				CubeListBuilder.create().texOffs(6, 193).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, -46.0F, -0.2094395F, 0.0F, 0.0F));

		PartDefinition jaw1 = partdefinition.addOrReplaceChild("jaw1",
				CubeListBuilder.create().texOffs(114, 0).addBox(-3.0F, -3.0F, -4.0F, 6.0F, 7.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -12.0F, 0.122173F, 0.0F, 0.0F));

		PartDefinition jaw2 = partdefinition.addOrReplaceChild("jaw2",
				CubeListBuilder.create().texOffs(115, 14).addBox(-2.5F, -3.0F, -27.0F, 5.0F, 5.0F, 23.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -12.0F, 0.122173F, 0.0F, 0.0F));

		PartDefinition jaw3 = partdefinition.addOrReplaceChild("jaw3",
				CubeListBuilder.create().texOffs(115, 43).addBox(-1.5F, 0.0F, -44.0F, 3.0F, 5.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -12.0F));

		PartDefinition jaw4 = partdefinition.addOrReplaceChild("jaw4",
				CubeListBuilder.create().texOffs(115, 70).addBox(-0.5F, -2.0F, -45.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -12.0F));

		PartDefinition head7 = partdefinition.addOrReplaceChild("head7",
				CubeListBuilder.create().texOffs(0, 193).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, -73.0F, 0.122173F, 0.0F, 0.0F));

		PartDefinition lfleg1 = partdefinition.addOrReplaceChild("lfleg1",
				CubeListBuilder.create().texOffs(60, 0).addBox(0.0F, 0.0F, -0.5F, 10.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 15.0F, -5.0F, 0.0F, 0.3490659F, 0.0872665F));

		PartDefinition lfleg2 = partdefinition.addOrReplaceChild("lfleg2",
				CubeListBuilder.create().texOffs(60, 8).addBox(10.0F, -1.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 15.0F, -5.0F, 0.0F, 0.3490659F, 0.2617994F));

		PartDefinition lfleg3 = partdefinition.addOrReplaceChild("lfleg3",
				CubeListBuilder.create().texOffs(60, 14).addBox(21.0F, -2.0F, 0.5F, 10.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 15.0F, -5.0F, 0.0F, 0.3490659F, 0.3490659F));

		PartDefinition lmleg1 = partdefinition.addOrReplaceChild("lmleg1",
				CubeListBuilder.create().texOffs(60, 0).addBox(0.0F, 0.0F, -0.5F, 10.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 15.0F, 0.0F, 0.0F, 0.0F, 0.0872665F));

		PartDefinition lmleg2 = partdefinition.addOrReplaceChild("lmleg2",
				CubeListBuilder.create().texOffs(60, 8).addBox(10.0F, -1.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 15.0F, 0.0F, 0.0F, 0.0F, 0.2617994F));

		PartDefinition lmleg3 = partdefinition.addOrReplaceChild("lmleg3",
				CubeListBuilder.create().texOffs(60, 14).addBox(21.0F, -2.0F, 0.5F, 10.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 15.0F, 0.0F, 0.0F, 0.0F, 0.3490659F));

		PartDefinition lrleg1 = partdefinition.addOrReplaceChild("lrleg1",
				CubeListBuilder.create().texOffs(60, 0).addBox(0.0F, 0.0F, -0.5F, 10.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 15.0F, 5.0F, 0.0F, -0.3490659F, 0.0872665F));

		PartDefinition lrleg2 = partdefinition.addOrReplaceChild("lrleg2",
				CubeListBuilder.create().texOffs(60, 8).addBox(10.0F, -1.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 15.0F, 5.0F, 0.0F, -0.3490659F, 0.2617994F));

		PartDefinition lrleg3 = partdefinition.addOrReplaceChild("lrleg3",
				CubeListBuilder.create().texOffs(60, 14).addBox(21.0F, -2.0F, 0.5F, 10.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 15.0F, 5.0F, 0.0F, -0.3490659F, 0.3490659F));

		PartDefinition jaw5 = partdefinition.addOrReplaceChild("jaw5",
				CubeListBuilder.create().texOffs(115, 78).addBox(2.0F, -2.0F, -9.0F, 2.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -12.0F, 0.122173F, 0.0F, 0.0F));

		PartDefinition jaw6 = partdefinition.addOrReplaceChild("jaw6",
				CubeListBuilder.create().texOffs(127, 78).addBox(-4.0F, -2.0F, -9.0F, 2.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -12.0F, 0.122173F, 0.0F, 0.0F));

		PartDefinition jaw7 = partdefinition.addOrReplaceChild("jaw7",
				CubeListBuilder.create().texOffs(115, 86).addBox(5.0F, 1.0F, -6.0F, 9.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -12.0F, 0.0F, 0.5585054F, 0.2268928F));

		PartDefinition jaw8 = partdefinition.addOrReplaceChild("jaw8",
				CubeListBuilder.create().texOffs(115, 89).addBox(-14.0F, 1.0F, -6.0F, 9.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -12.0F, 0.0F, -0.5585054F, -0.2268928F));

		PartDefinition rfleg1 = partdefinition.addOrReplaceChild("rfleg1",
				CubeListBuilder.create().texOffs(30, 0).addBox(-10.0F, 0.0F, -0.5F, 10.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 15.0F, -5.0F, 0.0F, -0.3490659F, -0.0872665F));

		PartDefinition rfleg2 = partdefinition.addOrReplaceChild("rfleg2",
				CubeListBuilder.create().texOffs(30, 8).addBox(-21.0F, -1.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 15.0F, -5.0F, 0.0F, -0.3490659F, -0.2617994F));

		PartDefinition rfleg3 = partdefinition.addOrReplaceChild("rfleg3",
				CubeListBuilder.create().texOffs(30, 14).addBox(-31.0F, -2.0F, 0.5F, 10.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 15.0F, -5.0F, 0.0F, -0.3490659F, -0.3490659F));

		PartDefinition rmleg1 = partdefinition.addOrReplaceChild("rmleg1",
				CubeListBuilder.create().texOffs(30, 0).addBox(-10.0F, 0.0F, -0.5F, 10.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.0872665F));

		PartDefinition rmleg2 = partdefinition.addOrReplaceChild("rmleg2",
				CubeListBuilder.create().texOffs(30, 8).addBox(-21.0F, -1.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.2617994F));

		PartDefinition rmleg3 = partdefinition.addOrReplaceChild("rmleg3",
				CubeListBuilder.create().texOffs(30, 14).addBox(-31.0F, -2.0F, 0.5F, 10.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 15.0F, 0.0F, 0.0F, 0.0F, -0.3490659F));

		PartDefinition rrleg1 = partdefinition.addOrReplaceChild("rrleg1",
				CubeListBuilder.create().texOffs(30, 0).addBox(-10.0F, 0.0F, -0.5F, 10.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 15.0F, 5.0F, 0.0F, 0.3490659F, -0.0872665F));

		PartDefinition rrleg2 = partdefinition.addOrReplaceChild("rrleg2",
				CubeListBuilder.create().texOffs(30, 8).addBox(-21.0F, -1.0F, 0.0F, 11.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 15.0F, 5.0F, 0.0F, 0.3490659F, -0.2617994F));

		PartDefinition rrleg3 = partdefinition.addOrReplaceChild("rrleg3",
				CubeListBuilder.create().texOffs(30, 14).addBox(-31.0F, -2.0F, 0.5F, 10.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 15.0F, 5.0F, 0.0F, 0.3490659F, -0.3490659F));

		PartDefinition jaw9 = partdefinition.addOrReplaceChild("jaw9",
				CubeListBuilder.create().texOffs(121, 70).addBox(-0.5F, -12.0F, -25.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -12.0F, 0.3141593F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 256, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedHerculesBeetleModelAnimation.ConvertedHerculesBeetleModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedHerculesBeetleModelAnimation.ConvertedHerculesBeetleModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head1").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lmleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lmleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lmleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rmleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rmleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rmleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
