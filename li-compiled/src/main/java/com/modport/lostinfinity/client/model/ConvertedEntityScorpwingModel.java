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

public class ConvertedEntityScorpwingModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_scorpwing_model"), "main");
	private final ModelPart head;
	private final ModelPart FaceTendril1;
	private final ModelPart FaceTendril3;
	private final ModelPart FaceTendril4;
	private final ModelPart FaceTendril2;
	private final ModelPart body;
	private final ModelPart body_r1;
	private final ModelPart body_r2;
	private final ModelPart LeftLegs;
	private final ModelPart Leg1;
	private final ModelPart body_r3;
	private final ModelPart Leg2;
	private final ModelPart body_r4;
	private final ModelPart Leg3;
	private final ModelPart Leg4;
	private final ModelPart Leg5;
	private final ModelPart body_r5;
	private final ModelPart Leg6;
	private final ModelPart body_r6;
	private final ModelPart RightLegs;
	private final ModelPart Leg7;
	private final ModelPart body_r7;
	private final ModelPart Leg8;
	private final ModelPart body_r8;
	private final ModelPart Leg9;
	private final ModelPart Leg10;
	private final ModelPart Leg11;
	private final ModelPart body_r9;
	private final ModelPart Leg12;
	private final ModelPart body_r10;
	private final ModelPart leftWing;
	private final ModelPart leftWingMid;
	private final ModelPart leftWingTip;
	private final ModelPart rightWing;
	private final ModelPart rightWingMid;
	private final ModelPart rightWingTip;

	public ConvertedEntityScorpwingModel(ModelPart root) {
		this.root = root;
		this.head = root.getChild("head");
		this.FaceTendril1 = this.head.getChild("FaceTendril1");
		this.FaceTendril3 = this.head.getChild("FaceTendril3");
		this.FaceTendril4 = this.head.getChild("FaceTendril4");
		this.FaceTendril2 = this.head.getChild("FaceTendril2");
		this.body = root.getChild("body");
		this.body_r1 = this.body.getChild("body_r1");
		this.body_r2 = this.body.getChild("body_r2");
		this.LeftLegs = this.body.getChild("LeftLegs");
		this.Leg1 = this.LeftLegs.getChild("Leg1");
		this.body_r3 = this.Leg1.getChild("body_r3");
		this.Leg2 = this.LeftLegs.getChild("Leg2");
		this.body_r4 = this.Leg2.getChild("body_r4");
		this.Leg3 = this.LeftLegs.getChild("Leg3");
		this.Leg4 = this.LeftLegs.getChild("Leg4");
		this.Leg5 = this.LeftLegs.getChild("Leg5");
		this.body_r5 = this.Leg5.getChild("body_r5");
		this.Leg6 = this.LeftLegs.getChild("Leg6");
		this.body_r6 = this.Leg6.getChild("body_r6");
		this.RightLegs = this.body.getChild("RightLegs");
		this.Leg7 = this.RightLegs.getChild("Leg7");
		this.body_r7 = this.Leg7.getChild("body_r7");
		this.Leg8 = this.RightLegs.getChild("Leg8");
		this.body_r8 = this.Leg8.getChild("body_r8");
		this.Leg9 = this.RightLegs.getChild("Leg9");
		this.Leg10 = this.RightLegs.getChild("Leg10");
		this.Leg11 = this.RightLegs.getChild("Leg11");
		this.body_r9 = this.Leg11.getChild("body_r9");
		this.Leg12 = this.RightLegs.getChild("Leg12");
		this.body_r10 = this.Leg12.getChild("body_r10");
		this.leftWing = this.body.getChild("leftWing");
		this.leftWingMid = this.leftWing.getChild("leftWingMid");
		this.leftWingTip = this.leftWingMid.getChild("leftWingTip");
		this.rightWing = this.body.getChild("rightWing");
		this.rightWingMid = this.rightWing.getChild("rightWingMid");
		this.rightWingTip = this.rightWingMid.getChild("rightWingTip");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -5.0F, -3.0F, 8.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, 1.0F));

		PartDefinition FaceTendril1 = head.addOrReplaceChild("FaceTendril1",
				CubeListBuilder.create().texOffs(32, 56).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(2.5F, 4.0F, -1.5F));

		PartDefinition FaceTendril3 = head.addOrReplaceChild("FaceTendril3",
				CubeListBuilder.create().texOffs(32, 56).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.5F, 4.0F, 0.5F));

		PartDefinition FaceTendril4 = head.addOrReplaceChild("FaceTendril4",
				CubeListBuilder.create().texOffs(32, 56).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.5F, 4.0F, 0.5F));

		PartDefinition FaceTendril2 = head.addOrReplaceChild("FaceTendril2",
				CubeListBuilder.create().texOffs(32, 56).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.5F, 4.0F, -1.5F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 17).addBox(-3.0F, 2.0F, -3.0F, 6.0F, 18.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, 0.0F, 0.5236F, 0.0F, 0.0F));

		PartDefinition body_r1 = body.addOrReplaceChild("body_r1",
				CubeListBuilder.create().texOffs(26, 14).addBox(-2.0F, 19.0F, 5.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(-1.0F)).texOffs(0, 42).addBox(-3.0F, 13.0F, 4.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 10.0F, 0.0F, -0.6109F, 0.0F, 0.0F));

		PartDefinition body_r2 = body.addOrReplaceChild("body_r2",
				CubeListBuilder.create().texOffs(40, 49).addBox(-3.0F, 8.0F, -1.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(0.0F, 10.0F, 0.0F, -0.2618F, 0.0F, 0.0F));

		PartDefinition LeftLegs = body.addOrReplaceChild("LeftLegs",
				CubeListBuilder.create(), PartPose.offset(3.0F, 23.0F, -1.5F));

		PartDefinition Leg1 = LeftLegs.addOrReplaceChild("Leg1",
				CubeListBuilder.create(), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition body_r3 = Leg1.addOrReplaceChild("body_r3",
				CubeListBuilder.create().texOffs(20, 43).addBox(2.0F, 12.0F, 1.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(-3.0F, -13.0F, 1.5F, -0.2618F, 0.0F, 0.0F));

		PartDefinition Leg2 = LeftLegs.addOrReplaceChild("Leg2",
				CubeListBuilder.create(), PartPose.offset(0.0F, -3.0F, 1.0F));

		PartDefinition body_r4 = Leg2.addOrReplaceChild("body_r4",
				CubeListBuilder.create().texOffs(20, 43).addBox(2.0F, 12.0F, 1.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(-3.0F, -13.0F, 1.5F, -0.2618F, 0.0F, 0.0F));

		PartDefinition Leg3 = LeftLegs.addOrReplaceChild("Leg3",
				CubeListBuilder.create().texOffs(20, 43).addBox(-1.0F, -1.0F, -0.5F, 6.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, -6.0F, 1.0F));

		PartDefinition Leg4 = LeftLegs.addOrReplaceChild("Leg4",
				CubeListBuilder.create().texOffs(20, 43).addBox(-1.0F, -1.0F, -0.5F, 6.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, -9.0F, 1.0F));

		PartDefinition Leg5 = LeftLegs.addOrReplaceChild("Leg5",
				CubeListBuilder.create(), PartPose.offset(-1.0F, 3.0F, -1.0F));

		PartDefinition body_r5 = Leg5.addOrReplaceChild("body_r5",
				CubeListBuilder.create().texOffs(20, 43).addBox(2.0F, 9.0F, 6.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(-3.0F, -12.0F, 1.5F, -0.6981F, 0.0F, 0.0F));

		PartDefinition Leg6 = LeftLegs.addOrReplaceChild("Leg6",
				CubeListBuilder.create(), PartPose.offset(-1.0F, 6.0F, -3.0F));

		PartDefinition body_r6 = Leg6.addOrReplaceChild("body_r6",
				CubeListBuilder.create().texOffs(20, 43).addBox(2.0F, 9.0F, 6.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(-3.0F, -12.0F, 1.5F, -0.6981F, 0.0F, 0.0F));

		PartDefinition RightLegs = body.addOrReplaceChild("RightLegs",
				CubeListBuilder.create(), PartPose.offset(-3.0F, 23.0F, -1.5F));

		PartDefinition Leg7 = RightLegs.addOrReplaceChild("Leg7",
				CubeListBuilder.create(), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition body_r7 = Leg7.addOrReplaceChild("body_r7",
				CubeListBuilder.create().texOffs(20, 43).mirror().addBox(-8.0F, 12.0F, 1.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(3.0F, -13.0F, 1.5F, -0.2618F, 0.0F, 0.0F));

		PartDefinition Leg8 = RightLegs.addOrReplaceChild("Leg8",
				CubeListBuilder.create(), PartPose.offset(0.0F, -3.0F, 1.0F));

		PartDefinition body_r8 = Leg8.addOrReplaceChild("body_r8",
				CubeListBuilder.create().texOffs(20, 43).mirror().addBox(-8.0F, 12.0F, 1.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(3.0F, -13.0F, 1.5F, -0.2618F, 0.0F, 0.0F));

		PartDefinition Leg9 = RightLegs.addOrReplaceChild("Leg9",
				CubeListBuilder.create().texOffs(20, 43).mirror().addBox(-5.0F, -1.0F, -0.5F, 6.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offset(0.0F, -6.0F, 1.0F));

		PartDefinition Leg10 = RightLegs.addOrReplaceChild("Leg10",
				CubeListBuilder.create().texOffs(20, 43).mirror().addBox(-5.0F, -1.0F, -0.5F, 6.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offset(0.0F, -9.0F, 1.0F));

		PartDefinition Leg11 = RightLegs.addOrReplaceChild("Leg11",
				CubeListBuilder.create(), PartPose.offset(1.0F, 3.0F, -1.0F));

		PartDefinition body_r9 = Leg11.addOrReplaceChild("body_r9",
				CubeListBuilder.create().texOffs(20, 43).mirror().addBox(-8.0F, 9.0F, 6.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(3.0F, -12.0F, 1.5F, -0.6981F, 0.0F, 0.0F));

		PartDefinition Leg12 = RightLegs.addOrReplaceChild("Leg12",
				CubeListBuilder.create(), PartPose.offset(1.0F, 6.0F, -3.0F));

		PartDefinition body_r10 = Leg12.addOrReplaceChild("body_r10",
				CubeListBuilder.create().texOffs(20, 43).mirror().addBox(-8.0F, 9.0F, 6.0F, 6.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(3.0F, -12.0F, 1.5F, -0.6981F, 0.0F, 0.0F));

		PartDefinition leftWing = body.addOrReplaceChild("leftWing",
				CubeListBuilder.create().texOffs(42, 0).mirror().addBox(-1.0F, -8.0F, 1.5F, 10.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.0F, 11.0F, 1.0F));

		PartDefinition leftWingMid = leftWing.addOrReplaceChild("leftWingMid",
				CubeListBuilder.create().texOffs(46, 18).mirror().addBox(0.0F, -6.0F, -0.5F, 8.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(8.0F, -1.0F, 2.0F));

		PartDefinition leftWingTip = leftWingMid.addOrReplaceChild("leftWingTip",
				CubeListBuilder.create().texOffs(38, 32).mirror().addBox(0.0F, -5.0F, -0.5F, 12.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(7.0F, 0.0F, 0.0F));

		PartDefinition rightWing = body.addOrReplaceChild("rightWing",
				CubeListBuilder.create().texOffs(42, 0).addBox(-9.0F, -8.0F, 1.5F, 10.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 11.0F, 1.0F));

		PartDefinition rightWingMid = rightWing.addOrReplaceChild("rightWingMid",
				CubeListBuilder.create().texOffs(46, 18).addBox(-8.0F, -6.0F, -0.5F, 8.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, -1.0F, 2.0F));

		PartDefinition rightWingTip = rightWingMid.addOrReplaceChild("rightWingTip",
				CubeListBuilder.create().texOffs(38, 32).addBox(-12.0F, -5.0F, -0.5F, 12.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityScorpwingModelAnimation.ConvertedEntityScorpwingModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("Leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg5").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg6").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg7").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg8").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg9").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg10").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg11").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg12").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
