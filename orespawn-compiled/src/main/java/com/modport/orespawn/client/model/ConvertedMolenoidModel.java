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

public class ConvertedMolenoidModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_molenoid_model"), "main");
	private final ModelPart body;
	private final ModelPart shoulders;
	private final ModelPart head1;
	private final ModelPart head2;
	private final ModelPart head3;
	private final ModelPart nosestar1;
	private final ModelPart nosestar2;
	private final ModelPart nosestar3;
	private final ModelPart larm;
	private final ModelPart lhand;
	private final ModelPart lclaw1;
	private final ModelPart lclaw2;
	private final ModelPart lclaw3;
	private final ModelPart lclaw4;
	private final ModelPart nosestar4;
	private final ModelPart nosestar5;
	private final ModelPart nosestar6;
	private final ModelPart butt;
	private final ModelPart tail;
	private final ModelPart lleg;
	private final ModelPart lfoot;
	private final ModelPart ltoe1;
	private final ModelPart ltoe2;
	private final ModelPart ltoe3;
	private final ModelPart ltoe4;
	private final ModelPart rarm;
	private final ModelPart rhand;
	private final ModelPart rclaw1;
	private final ModelPart rclaw2;
	private final ModelPart rclaw3;
	private final ModelPart rclaw4;
	private final ModelPart rleg;
	private final ModelPart rfoot;
	private final ModelPart rtoe1;
	private final ModelPart rtoe2;
	private final ModelPart rtoe3;
	private final ModelPart rtoe4;

	public ConvertedMolenoidModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.shoulders = root.getChild("shoulders");
		this.head1 = root.getChild("head1");
		this.head2 = root.getChild("head2");
		this.head3 = root.getChild("head3");
		this.nosestar1 = root.getChild("nosestar1");
		this.nosestar2 = root.getChild("nosestar2");
		this.nosestar3 = root.getChild("nosestar3");
		this.larm = root.getChild("larm");
		this.lhand = root.getChild("lhand");
		this.lclaw1 = root.getChild("lclaw1");
		this.lclaw2 = root.getChild("lclaw2");
		this.lclaw3 = root.getChild("lclaw3");
		this.lclaw4 = root.getChild("lclaw4");
		this.nosestar4 = root.getChild("nosestar4");
		this.nosestar5 = root.getChild("nosestar5");
		this.nosestar6 = root.getChild("nosestar6");
		this.butt = root.getChild("butt");
		this.tail = root.getChild("tail");
		this.lleg = root.getChild("lleg");
		this.lfoot = root.getChild("lfoot");
		this.ltoe1 = root.getChild("ltoe1");
		this.ltoe2 = root.getChild("ltoe2");
		this.ltoe3 = root.getChild("ltoe3");
		this.ltoe4 = root.getChild("ltoe4");
		this.rarm = root.getChild("rarm");
		this.rhand = root.getChild("rhand");
		this.rclaw1 = root.getChild("rclaw1");
		this.rclaw2 = root.getChild("rclaw2");
		this.rclaw3 = root.getChild("rclaw3");
		this.rclaw4 = root.getChild("rclaw4");
		this.rleg = root.getChild("rleg");
		this.rfoot = root.getChild("rfoot");
		this.rtoe1 = root.getChild("rtoe1");
		this.rtoe2 = root.getChild("rtoe2");
		this.rtoe3 = root.getChild("rtoe3");
		this.rtoe4 = root.getChild("rtoe4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 176).addBox(-16.0F, 0.0F, 0.0F, 32.0F, 20.0F, 56.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 6.0F));

		PartDefinition shoulders = partdefinition.addOrReplaceChild("shoulders",
				CubeListBuilder.create().texOffs(0, 143).addBox(-17.0F, 0.0F, 0.0F, 34.0F, 17.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.0F, -4.0F));

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(0, 114).addBox(-14.0F, 0.0F, 0.0F, 28.0F, 14.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, -14.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(0, 89).addBox(-11.0F, 0.0F, 0.0F, 22.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, -24.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(0, 67).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -34.0F));

		PartDefinition nosestar1 = partdefinition.addOrReplaceChild("nosestar1",
				CubeListBuilder.create().texOffs(0, 32).addBox(-0.5F, -8.0F, 0.0F, 1.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.0F, -35.0F));

		PartDefinition nosestar2 = partdefinition.addOrReplaceChild("nosestar2",
				CubeListBuilder.create().texOffs(20, 32).addBox(-0.5F, -8.0F, 0.0F, 1.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -35.0F, 0.0F, 0.0F, 1.0471981F));

		PartDefinition nosestar3 = partdefinition.addOrReplaceChild("nosestar3",
				CubeListBuilder.create().texOffs(40, 32).addBox(-0.5F, -8.0F, 0.0F, 1.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -35.0F, 0.0F, 0.0F, -1.0471981F));

		PartDefinition larm = partdefinition.addOrReplaceChild("larm",
				CubeListBuilder.create().texOffs(80, 0).addBox(0.0F, 0.0F, -2.0F, 17.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, 8.0F, 0.0F, 0.0F, 0.6283185F, 0.0F));

		PartDefinition lhand = partdefinition.addOrReplaceChild("lhand",
				CubeListBuilder.create().texOffs(80, 20).addBox(0.0F, 0.0F, -2.0F, 12.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(25.0F, 7.0F, -9.0F));

		PartDefinition lclaw1 = partdefinition.addOrReplaceChild("lclaw1",
				CubeListBuilder.create().texOffs(80, 42).addBox(0.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(35.0F, 20.0F, -9.0F, 0.0F, -0.1745329F, 0.0F));

		PartDefinition lclaw2 = partdefinition.addOrReplaceChild("lclaw2",
				CubeListBuilder.create().texOffs(80, 52).addBox(0.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(35.0F, 15.0F, -9.0F, 0.0F, -0.1745329F, 0.0F));

		PartDefinition lclaw3 = partdefinition.addOrReplaceChild("lclaw3",
				CubeListBuilder.create().texOffs(80, 62).addBox(0.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(35.0F, 10.0F, -9.0F, 0.0F, -0.1745329F, 0.0F));

		PartDefinition lclaw4 = partdefinition.addOrReplaceChild("lclaw4",
				CubeListBuilder.create().texOffs(80, 72).addBox(0.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(35.0F, 5.0F, -9.0F, 0.0F, -0.1745329F, 0.0F));

		PartDefinition nosestar4 = partdefinition.addOrReplaceChild("nosestar4",
				CubeListBuilder.create().texOffs(10, 32).addBox(-0.5F, -8.0F, 0.0F, 1.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -35.0F, 0.0F, 0.0F, 0.5235988F));

		PartDefinition nosestar5 = partdefinition.addOrReplaceChild("nosestar5",
				CubeListBuilder.create().texOffs(30, 32).addBox(-0.5F, -8.0F, 0.0F, 1.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -35.0F, 0.0F, 0.0F, 1.570796F));

		PartDefinition nosestar6 = partdefinition.addOrReplaceChild("nosestar6",
				CubeListBuilder.create().texOffs(50, 32).addBox(-0.5F, -8.0F, 0.0F, 1.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -35.0F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition butt = partdefinition.addOrReplaceChild("butt",
				CubeListBuilder.create().texOffs(196, 215).addBox(-11.0F, 0.0F, 0.0F, 22.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, 62.0F));

		PartDefinition tail = partdefinition.addOrReplaceChild("tail",
				CubeListBuilder.create().texOffs(196, 200).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 67.0F));

		PartDefinition lleg = partdefinition.addOrReplaceChild("lleg",
				CubeListBuilder.create().texOffs(90, 80).addBox(0.0F, 0.0F, -2.0F, 17.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, 9.0F, 58.0F, 0.0F, 0.6283185F, 0.0F));

		PartDefinition lfoot = partdefinition.addOrReplaceChild("lfoot",
				CubeListBuilder.create().texOffs(90, 100).addBox(0.0F, 0.0F, -2.0F, 12.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(26.0F, 8.0F, 49.0F));

		PartDefinition ltoe1 = partdefinition.addOrReplaceChild("ltoe1",
				CubeListBuilder.create().texOffs(90, 120).addBox(0.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(36.0F, 21.0F, 48.0F, 0.0F, -0.2617994F, 0.0F));

		PartDefinition ltoe2 = partdefinition.addOrReplaceChild("ltoe2",
				CubeListBuilder.create().texOffs(90, 130).addBox(0.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(36.0F, 16.0F, 48.0F, 0.0F, -0.2617994F, 0.0F));

		PartDefinition ltoe3 = partdefinition.addOrReplaceChild("ltoe3",
				CubeListBuilder.create().texOffs(90, 140).addBox(0.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(36.0F, 11.0F, 48.0F, 0.0F, -0.2617994F, 0.0F));

		PartDefinition ltoe4 = partdefinition.addOrReplaceChild("ltoe4",
				CubeListBuilder.create().texOffs(90, 150).addBox(0.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(36.0F, 6.0F, 48.0F, 0.0F, -0.2617994F, 0.0F));

		PartDefinition rarm = partdefinition.addOrReplaceChild("rarm",
				CubeListBuilder.create().texOffs(130, 0).addBox(-17.0F, 0.0F, -2.0F, 17.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, 8.0F, 0.0F, 0.0F, -0.6283185F, 0.0F));

		PartDefinition rhand = partdefinition.addOrReplaceChild("rhand",
				CubeListBuilder.create().texOffs(130, 20).addBox(-12.0F, 0.0F, -2.0F, 12.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-26.0F, 7.0F, -9.0F));

		PartDefinition rclaw1 = partdefinition.addOrReplaceChild("rclaw1",
				CubeListBuilder.create().texOffs(130, 42).addBox(-13.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, 20.0F, -9.0F, 0.0F, 0.1745329F, 0.0F));

		PartDefinition rclaw2 = partdefinition.addOrReplaceChild("rclaw2",
				CubeListBuilder.create().texOffs(130, 52).addBox(-13.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, 15.0F, -9.0F, 0.0F, 0.1745329F, 0.0F));

		PartDefinition rclaw3 = partdefinition.addOrReplaceChild("rclaw3",
				CubeListBuilder.create().texOffs(130, 62).addBox(-13.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, 10.0F, -9.0F, 0.0F, 0.1745329F, 0.0F));

		PartDefinition rclaw4 = partdefinition.addOrReplaceChild("rclaw4",
				CubeListBuilder.create().texOffs(130, 72).addBox(-13.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, 5.0F, -9.0F, 0.0F, 0.1745329F, 0.0F));

		PartDefinition rleg = partdefinition.addOrReplaceChild("rleg",
				CubeListBuilder.create().texOffs(150, 80).addBox(-17.0F, 0.0F, -2.0F, 17.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, 9.0F, 58.0F, 0.0F, -0.6283185F, 0.0F));

		PartDefinition rfoot = partdefinition.addOrReplaceChild("rfoot",
				CubeListBuilder.create().texOffs(150, 100).addBox(-12.0F, 0.0F, -2.0F, 12.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-26.0F, 8.0F, 49.0F));

		PartDefinition rtoe1 = partdefinition.addOrReplaceChild("rtoe1",
				CubeListBuilder.create().texOffs(150, 120).addBox(-13.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, 21.0F, 48.0F, 0.0F, 0.2617994F, 0.0F));

		PartDefinition rtoe2 = partdefinition.addOrReplaceChild("rtoe2",
				CubeListBuilder.create().texOffs(150, 130).addBox(-13.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, 16.0F, 48.0F, 0.0F, 0.2617994F, 0.0F));

		PartDefinition rtoe3 = partdefinition.addOrReplaceChild("rtoe3",
				CubeListBuilder.create().texOffs(150, 140).addBox(-13.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, 11.0F, 48.0F, 0.0F, 0.2617994F, 0.0F));

		PartDefinition rtoe4 = partdefinition.addOrReplaceChild("rtoe4",
				CubeListBuilder.create().texOffs(150, 150).addBox(-13.0F, 0.0F, -1.0F, 13.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, 6.0F, 48.0F, 0.0F, 0.2617994F, 0.0F));

		return LayerDefinition.create(meshdefinition, 256, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedMolenoidModelAnimation.ConvertedMolenoidModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedMolenoidModelAnimation.ConvertedMolenoidModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head1").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.shoulders.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nosestar1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nosestar2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nosestar3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lhand.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lclaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nosestar4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nosestar5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nosestar6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.butt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ltoe1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ltoe2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ltoe3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ltoe4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rhand.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rclaw4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtoe1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtoe2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtoe3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rtoe4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
