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

public class ConvertedBeeModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_bee_model"), "main");
	private final ModelPart Sting;
	private final ModelPart Abdomnem1;
	private final ModelPart Abdomnem2;
	private final ModelPart Abdomnem3;
	private final ModelPart Abdomnem4;
	private final ModelPart Abdomnem5;
	private final ModelPart MainBody;
	private final ModelPart Neck;
	private final ModelPart Head;
	private final ModelPart WingRight;
	private final ModelPart WingLeft;
	private final ModelPart RA1;
	private final ModelPart LA1;
	private final ModelPart LA2;
	private final ModelPart RA2;
	private final ModelPart RA3;
	private final ModelPart LA3;
	private final ModelPart LeftPom;
	private final ModelPart RightPom;
	private final ModelPart LeftPincerExtra;
	private final ModelPart LeftPincerMain;
	private final ModelPart RightPincerMain;
	private final ModelPart RightPincerExtra;

	public ConvertedBeeModel(ModelPart root) {
		this.root = root;
		this.Sting = root.getChild("Sting");
		this.Abdomnem1 = root.getChild("Abdomnem1");
		this.Abdomnem2 = root.getChild("Abdomnem2");
		this.Abdomnem3 = root.getChild("Abdomnem3");
		this.Abdomnem4 = root.getChild("Abdomnem4");
		this.Abdomnem5 = root.getChild("Abdomnem5");
		this.MainBody = root.getChild("MainBody");
		this.Neck = root.getChild("Neck");
		this.Head = root.getChild("Head");
		this.WingRight = root.getChild("WingRight");
		this.WingLeft = root.getChild("WingLeft");
		this.RA1 = root.getChild("RA1");
		this.LA1 = root.getChild("LA1");
		this.LA2 = root.getChild("LA2");
		this.RA2 = root.getChild("RA2");
		this.RA3 = root.getChild("RA3");
		this.LA3 = root.getChild("LA3");
		this.LeftPom = root.getChild("LeftPom");
		this.RightPom = root.getChild("RightPom");
		this.LeftPincerExtra = root.getChild("LeftPincerExtra");
		this.LeftPincerMain = root.getChild("LeftPincerMain");
		this.RightPincerMain = root.getChild("RightPincerMain");
		this.RightPincerExtra = root.getChild("RightPincerExtra");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Sting = partdefinition.addOrReplaceChild("Sting",
				CubeListBuilder.create().texOffs(68, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 1.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition Abdomnem1 = partdefinition.addOrReplaceChild("Abdomnem1",
				CubeListBuilder.create().texOffs(64, 12).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.0F, 2.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition Abdomnem2 = partdefinition.addOrReplaceChild("Abdomnem2",
				CubeListBuilder.create().texOffs(60, 24).addBox(-3.0F, 0.0F, 0.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, 0.0F));

		PartDefinition Abdomnem3 = partdefinition.addOrReplaceChild("Abdomnem3",
				CubeListBuilder.create().texOffs(56, 36).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 7.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.0F, -2.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition Abdomnem4 = partdefinition.addOrReplaceChild("Abdomnem4",
				CubeListBuilder.create().texOffs(53, 51).addBox(-5.0F, 0.0F, 0.0F, 10.0F, 12.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -8.0F, 0.5934119F, 0.0F, 0.0F));

		PartDefinition Abdomnem5 = partdefinition.addOrReplaceChild("Abdomnem5",
				CubeListBuilder.create().texOffs(48, 73).addBox(-6.0F, 0.0F, 0.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -15.0F, 1.099557F, 0.0F, 0.0F));

		PartDefinition MainBody = partdefinition.addOrReplaceChild("MainBody",
				CubeListBuilder.create().texOffs(48, 97).addBox(-6.0F, 0.0F, -6.0F, 12.0F, 14.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -12.0F, -24.0F, 1.48353F, 0.0F, 0.0F));

		PartDefinition Neck = partdefinition.addOrReplaceChild("Neck",
				CubeListBuilder.create().texOffs(55, 123).addBox(-4.0F, -4.0F, -8.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -12.0F, -23.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(51, 139).addBox(-5.0F, -5.0F, -10.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -13.0F, -28.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition WingRight = partdefinition.addOrReplaceChild("WingRight",
				CubeListBuilder.create().texOffs(0, 91).addBox(0.0F, 0.0F, 0.0F, 0.0F, 8.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -14.0F, -15.0F, -0.7853982F, -0.5235988F, 2.6179941F));

		PartDefinition WingLeft = partdefinition.addOrReplaceChild("WingLeft",
				CubeListBuilder.create().texOffs(96, 91).addBox(0.0F, 0.0F, 0.0F, 0.0F, 8.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -14.0F, -15.0F, -0.7853982F, 0.5235988F, -2.6179941F));

		PartDefinition RA1 = partdefinition.addOrReplaceChild("RA1",
				CubeListBuilder.create().texOffs(47, 152).addBox(0.0F, -6.0F, -1.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -17.0F, -31.0F, 0.2617994F, 0.5235988F, 0.0F));

		PartDefinition LA1 = partdefinition.addOrReplaceChild("LA1",
				CubeListBuilder.create().texOffs(91, 152).addBox(0.0F, -6.0F, -1.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -17.0F, -32.0F, 0.2617994F, -0.5235988F, 0.0F));

		PartDefinition LA2 = partdefinition.addOrReplaceChild("LA2",
				CubeListBuilder.create().texOffs(91, 145).addBox(0.0F, -11.0F, 0.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -17.0F, -32.0F, 0.4363323F, -0.6108652F, 0.0F));

		PartDefinition RA2 = partdefinition.addOrReplaceChild("RA2",
				CubeListBuilder.create().texOffs(47, 145).addBox(0.0F, -11.0F, 0.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -17.0F, -31.0F, 0.4363323F, 0.6108652F, 0.0F));

		PartDefinition RA3 = partdefinition.addOrReplaceChild("RA3",
				CubeListBuilder.create().texOffs(47, 138).addBox(0.0F, -16.0F, 2.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, -17.0F, -31.0F, 0.6108652F, 0.6981317F, 0.0F));

		PartDefinition LA3 = partdefinition.addOrReplaceChild("LA3",
				CubeListBuilder.create().texOffs(91, 138).addBox(0.0F, -16.0F, 2.0F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -17.0F, -32.0F, 0.6108652F, -0.6981317F, 0.0F));

		PartDefinition LeftPom = partdefinition.addOrReplaceChild("LeftPom",
				CubeListBuilder.create().texOffs(89, 134).addBox(4.0F, -16.0F, -6.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, -17.0F, -32.0F));

		PartDefinition RightPom = partdefinition.addOrReplaceChild("RightPom",
				CubeListBuilder.create().texOffs(45, 134).addBox(-5.0F, -16.0F, -7.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, -17.0F, -31.0F));

		PartDefinition LeftPincerExtra = partdefinition.addOrReplaceChild("LeftPincerExtra",
				CubeListBuilder.create().texOffs(71, 166).addBox(-2.0F, 0.0F, -6.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -8.0F, -36.0F, 0.1745329F, -0.1745329F, 0.0F));

		PartDefinition LeftPincerMain = partdefinition.addOrReplaceChild("LeftPincerMain",
				CubeListBuilder.create().texOffs(71, 159).addBox(0.0F, 0.0F, -6.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -8.0F, -36.0F, 0.1745329F, -0.1745329F, 0.0F));

		PartDefinition RightPincerMain = partdefinition.addOrReplaceChild("RightPincerMain",
				CubeListBuilder.create().texOffs(55, 159).addBox(0.0F, 0.0F, -6.0F, 2.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -8.0F, -36.0F, 0.1745329F, 0.1745329F, 0.0F));

		PartDefinition RightPincerExtra = partdefinition.addOrReplaceChild("RightPincerExtra",
				CubeListBuilder.create().texOffs(63, 166).addBox(2.0F, 0.0F, -6.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -8.0F, -36.0F, 0.1745329F, 0.1745329F, 0.0F));

		return LayerDefinition.create(meshdefinition, 256, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedBeeModelAnimation.ConvertedBeeModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Sting.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Abdomnem1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Abdomnem2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Abdomnem3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Abdomnem4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Abdomnem5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.MainBody.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingRight.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingLeft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RA1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LA1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LA2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RA2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RA3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LA3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftPom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightPom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftPincerExtra.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftPincerMain.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightPincerMain.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightPincerExtra.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
