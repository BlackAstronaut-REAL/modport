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

public class ConvertedEnderKnightModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_ender_knight_model"), "main");
	private final ModelPart rleg1;
	private final ModelPart rleg3;
	private final ModelPart pelvis;
	private final ModelPart spine1;
	private final ModelPart spine2;
	private final ModelPart spine3;
	private final ModelPart neck;
	private final ModelPart rleg2;
	private final ModelPart rhip;
	private final ModelPart rib4;
	private final ModelPart rib3;
	private final ModelPart rib2;
	private final ModelPart rib1;
	private final ModelPart rfoot1;
	private final ModelPart rfoot3;
	private final ModelPart rcollar;
	private final ModelPart lcollar;
	private final ModelPart lleg3;
	private final ModelPart lleg2;
	private final ModelPart lhip;
	private final ModelPart lleg1;
	private final ModelPart rfoot4;
	private final ModelPart rfoot2;
	private final ModelPart cape2;
	private final ModelPart cape1;
	private final ModelPart lfoot1;
	private final ModelPart lfoot3;
	private final ModelPart lfoot2;
	private final ModelPart lfoot4;
	private final ModelPart head;
	private final ModelPart lshoulder;
	private final ModelPart rshoulder;
	private final ModelPart rarm3;
	private final ModelPart rarm2;
	private final ModelPart rarm1;
	private final ModelPart larm3;
	private final ModelPart larm2;
	private final ModelPart larm1;
	private final ModelPart blade;
	private final ModelPart handle;

	public ConvertedEnderKnightModel(ModelPart root) {
		this.root = root;
		this.rleg1 = root.getChild("rleg1");
		this.rleg3 = root.getChild("rleg3");
		this.pelvis = root.getChild("pelvis");
		this.spine1 = root.getChild("spine1");
		this.spine2 = root.getChild("spine2");
		this.spine3 = root.getChild("spine3");
		this.neck = root.getChild("neck");
		this.rleg2 = root.getChild("rleg2");
		this.rhip = root.getChild("rhip");
		this.rib4 = root.getChild("rib4");
		this.rib3 = root.getChild("rib3");
		this.rib2 = root.getChild("rib2");
		this.rib1 = root.getChild("rib1");
		this.rfoot1 = root.getChild("rfoot1");
		this.rfoot3 = root.getChild("rfoot3");
		this.rcollar = root.getChild("rcollar");
		this.lcollar = root.getChild("lcollar");
		this.lleg3 = root.getChild("lleg3");
		this.lleg2 = root.getChild("lleg2");
		this.lhip = root.getChild("lhip");
		this.lleg1 = root.getChild("lleg1");
		this.rfoot4 = root.getChild("rfoot4");
		this.rfoot2 = root.getChild("rfoot2");
		this.cape2 = root.getChild("cape2");
		this.cape1 = root.getChild("cape1");
		this.lfoot1 = root.getChild("lfoot1");
		this.lfoot3 = root.getChild("lfoot3");
		this.lfoot2 = root.getChild("lfoot2");
		this.lfoot4 = root.getChild("lfoot4");
		this.head = root.getChild("head");
		this.lshoulder = root.getChild("lshoulder");
		this.rshoulder = root.getChild("rshoulder");
		this.rarm3 = root.getChild("rarm3");
		this.rarm2 = root.getChild("rarm2");
		this.rarm1 = root.getChild("rarm1");
		this.larm3 = root.getChild("larm3");
		this.larm2 = root.getChild("larm2");
		this.larm1 = root.getChild("larm1");
		this.blade = root.getChild("blade");
		this.handle = root.getChild("handle");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition rleg1 = partdefinition.addOrReplaceChild("rleg1",
				CubeListBuilder.create().texOffs(20, 50).addBox(0.0F, 12.0F, -1.0F, 1.0F, 15.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, -5.0F, -2.0F));

		PartDefinition rleg3 = partdefinition.addOrReplaceChild("rleg3",
				CubeListBuilder.create().texOffs(20, 100).addBox(0.0F, 0.0F, 0.0F, 1.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, -5.0F, -2.0F, -0.1F, 0.0F, 0.0F));

		PartDefinition pelvis = partdefinition.addOrReplaceChild("pelvis",
				CubeListBuilder.create().texOffs(20, 150).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, -6.0F, -2.0F));

		PartDefinition spine1 = partdefinition.addOrReplaceChild("spine1",
				CubeListBuilder.create().texOffs(20, 200).addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -9.0F, 1.0F, -0.3F, 0.0F, 0.0F));

		PartDefinition spine2 = partdefinition.addOrReplaceChild("spine2",
				CubeListBuilder.create().texOffs(20, 250).addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -13.0F, 1.0F));

		PartDefinition spine3 = partdefinition.addOrReplaceChild("spine3",
				CubeListBuilder.create().texOffs(20, 300).addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -17.0F, 0.0F, 0.2F, 0.0F, 0.0F));

		PartDefinition neck = partdefinition.addOrReplaceChild("neck",
				CubeListBuilder.create().texOffs(20, 11).addBox(0.0F, 0.0F, 0.0F, 5.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, -20.0F, 0.0F));

		PartDefinition rleg2 = partdefinition.addOrReplaceChild("rleg2",
				CubeListBuilder.create().texOffs(20, 400).addBox(0.0F, 0.0F, 0.0F, 1.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -5.0F, -2.0F, -0.1F, 0.0F, 0.0F));

		PartDefinition rhip = partdefinition.addOrReplaceChild("rhip",
				CubeListBuilder.create().texOffs(20, 450).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, -4.0F, -2.0F));

		PartDefinition rib4 = partdefinition.addOrReplaceChild("rib4",
				CubeListBuilder.create().texOffs(20, 79).addBox(0.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, -9.0F, 1.0F));

		PartDefinition rib3 = partdefinition.addOrReplaceChild("rib3",
				CubeListBuilder.create().texOffs(20, 86).addBox(0.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, -11.0F, 1.0F));

		PartDefinition rib2 = partdefinition.addOrReplaceChild("rib2",
				CubeListBuilder.create().texOffs(20, 94).addBox(0.0F, 0.0F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, -13.0F, 1.0F));

		PartDefinition rib1 = partdefinition.addOrReplaceChild("rib1",
				CubeListBuilder.create().texOffs(20, 122).addBox(0.0F, 0.0F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, -16.0F, 0.0F));

		PartDefinition rfoot1 = partdefinition.addOrReplaceChild("rfoot1",
				CubeListBuilder.create().texOffs(20, 131).addBox(0.0F, 21.0F, -2.0F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, -5.0F, -2.0F));

		PartDefinition rfoot3 = partdefinition.addOrReplaceChild("rfoot3",
				CubeListBuilder.create().texOffs(20, 162).addBox(0.0F, 27.0F, -5.0F, 3.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, -5.0F, -2.0F));

		PartDefinition rcollar = partdefinition.addOrReplaceChild("rcollar",
				CubeListBuilder.create().texOffs(20, 243).addBox(0.0F, 0.0F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-11.0F, -19.0F, 1.0F));

		PartDefinition lcollar = partdefinition.addOrReplaceChild("lcollar",
				CubeListBuilder.create().texOffs(20, 286).addBox(0.0F, 0.0F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -19.0F, 1.0F));

		PartDefinition lleg3 = partdefinition.addOrReplaceChild("lleg3",
				CubeListBuilder.create().texOffs(48, 159).addBox(0.0F, 0.0F, 0.0F, 1.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, -5.0F, -2.0F, -0.1F, 0.0F, 0.0F));

		PartDefinition lleg2 = partdefinition.addOrReplaceChild("lleg2",
				CubeListBuilder.create().texOffs(28, 187).addBox(0.0F, 0.0F, 0.0F, 1.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -5.0F, -2.0F, -0.1F, 0.0F, 0.0F));

		PartDefinition lhip = partdefinition.addOrReplaceChild("lhip",
				CubeListBuilder.create().texOffs(32, 219).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -4.0F, -2.0F));

		PartDefinition lleg1 = partdefinition.addOrReplaceChild("lleg1",
				CubeListBuilder.create().texOffs(36, 224).addBox(0.0F, 12.0F, -1.0F, 1.0F, 15.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -5.0F, -2.0F));

		PartDefinition rfoot4 = partdefinition.addOrReplaceChild("rfoot4",
				CubeListBuilder.create().texOffs(33, 254).addBox(0.0F, 26.0F, -3.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, -5.0F, -2.0F));

		PartDefinition rfoot2 = partdefinition.addOrReplaceChild("rfoot2",
				CubeListBuilder.create().texOffs(32, 36).addBox(0.0F, 19.5F, -19.0F, 3.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -5.0F, -2.0F, 0.6F, 0.0F, 0.0F));

		PartDefinition cape2 = partdefinition.addOrReplaceChild("cape2",
				CubeListBuilder.create().texOffs(51, 276).addBox(-4.0F, 0.0F, 0.0F, 9.0F, 24.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, -20.0F, 4.0F));

		PartDefinition cape1 = partdefinition.addOrReplaceChild("cape1",
				CubeListBuilder.create().texOffs(51, 264).addBox(0.0F, 0.0F, 0.0F, 9.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, -20.0F, 3.0F));

		PartDefinition lfoot1 = partdefinition.addOrReplaceChild("lfoot1",
				CubeListBuilder.create().texOffs(44, 182).addBox(0.0F, 21.0F, -2.0F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, -5.0F, -2.0F));

		PartDefinition lfoot3 = partdefinition.addOrReplaceChild("lfoot3",
				CubeListBuilder.create().texOffs(52, 200).addBox(0.0F, 27.0F, -5.0F, 3.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, -5.0F, -2.0F));

		PartDefinition lfoot2 = partdefinition.addOrReplaceChild("lfoot2",
				CubeListBuilder.create().texOffs(52, 218).addBox(0.0F, 19.5F, -19.0F, 3.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, -5.0F, -2.0F, 0.6F, 0.0F, 0.0F));

		PartDefinition lfoot4 = partdefinition.addOrReplaceChild("lfoot4",
				CubeListBuilder.create().texOffs(48, 235).addBox(0.0F, 26.0F, -3.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, -5.0F, -2.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(34, 106).addBox(-4.0F, -8.0F, -4.0F, 7.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, -18.0F, 3.0F));

		PartDefinition lshoulder = partdefinition.addOrReplaceChild("lshoulder",
				CubeListBuilder.create().texOffs(48, 16).addBox(0.0F, 0.0F, 0.0F, 5.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, -21.0F, 0.0F));

		PartDefinition rshoulder = partdefinition.addOrReplaceChild("rshoulder",
				CubeListBuilder.create().texOffs(48, 16).addBox(0.0F, 0.0F, 0.0F, 5.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-14.0F, -21.0F, 0.0F));

		PartDefinition rarm3 = partdefinition.addOrReplaceChild("rarm3",
				CubeListBuilder.create().texOffs(39, 64).addBox(0.0F, 0.0F, 0.0F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, -18.0F, 1.0F, -0.5F, 0.0F, 0.0F));

		PartDefinition rarm2 = partdefinition.addOrReplaceChild("rarm2",
				CubeListBuilder.create().texOffs(57, 62).addBox(0.0F, 0.0F, 0.0F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -18.0F, 1.0F, -0.5F, 0.0F, 0.0F));

		PartDefinition rarm1 = partdefinition.addOrReplaceChild("rarm1",
				CubeListBuilder.create().texOffs(49, 81).addBox(0.0F, 0.0F, 0.0F, 1.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, -18.0F, 2.0F, -1.0F, -1.0F, 0.0F));

		PartDefinition larm3 = partdefinition.addOrReplaceChild("larm3",
				CubeListBuilder.create().texOffs(49, 129).addBox(0.0F, 0.0F, 0.0F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -18.0F, 1.0F, -0.5F, 0.0F, 0.0F));

		PartDefinition larm2 = partdefinition.addOrReplaceChild("larm2",
				CubeListBuilder.create().texOffs(64, 133).addBox(0.0F, 0.0F, 0.0F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -18.0F, 1.0F, -0.5F, 0.0F, 0.0F));

		PartDefinition larm1 = partdefinition.addOrReplaceChild("larm1",
				CubeListBuilder.create().texOffs(22, 316).addBox(0.0F, 0.0F, 0.0F, 1.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, -18.0F, 1.0F, -1.0F, 1.0F, 0.0F));

		PartDefinition blade = partdefinition.addOrReplaceChild("blade",
				CubeListBuilder.create().texOffs(36, 304).addBox(0.0F, -34.0F, -2.0F, 1.0F, 32.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -2.0F, -8.0F, 0.35F, 0.0F, 0.0F));

		PartDefinition handle = partdefinition.addOrReplaceChild("handle",
				CubeListBuilder.create().texOffs(18, 26).addBox(0.0F, -2.0F, 0.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -2.0F, -8.0F, 0.35F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 512, 512);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEnderKnightModelAnimation.ConvertedEnderKnightModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEnderKnightModelAnimation.ConvertedEnderKnightModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.rleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.pelvis.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rhip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rib4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rib3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rib2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rib1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfoot1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfoot3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rcollar.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lcollar.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lhip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfoot4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfoot2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.cape2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.cape1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfoot1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfoot3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfoot2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfoot4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lshoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rshoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.blade.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.handle.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
