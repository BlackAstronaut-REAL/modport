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

public class ConvertedEntityDeviantBatModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_bat_model"), "main");
	private final ModelPart head;
	private final ModelPart rightEar;
	private final ModelPart leftEar;
	private final ModelPart body;
	private final ModelPart rightWing;
	private final ModelPart rightWingTip;
	private final ModelPart leftWing;
	private final ModelPart leftWingTip;
	private final ModelPart leftWing2;
	private final ModelPart leftWingTip2;
	private final ModelPart leftWing3;
	private final ModelPart leftWingTip3;
	private final ModelPart rightWing3;
	private final ModelPart rightWingTip3;
	private final ModelPart rightWing2;
	private final ModelPart rightWingTip2;

	public ConvertedEntityDeviantBatModel(ModelPart root) {
		this.root = root;
		this.head = root.getChild("head");
		this.rightEar = this.head.getChild("rightEar");
		this.leftEar = this.head.getChild("leftEar");
		this.body = root.getChild("body");
		this.rightWing = this.body.getChild("rightWing");
		this.rightWingTip = this.rightWing.getChild("rightWingTip");
		this.leftWing = this.body.getChild("leftWing");
		this.leftWingTip = this.leftWing.getChild("leftWingTip");
		this.leftWing2 = this.body.getChild("leftWing2");
		this.leftWingTip2 = this.leftWing2.getChild("leftWingTip2");
		this.leftWing3 = this.body.getChild("leftWing3");
		this.leftWingTip3 = this.leftWing3.getChild("leftWingTip3");
		this.rightWing3 = this.body.getChild("rightWing3");
		this.rightWingTip3 = this.rightWing3.getChild("rightWingTip3");
		this.rightWing2 = this.body.getChild("rightWing2");
		this.rightWingTip2 = this.rightWing2.getChild("rightWingTip2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rightEar = head.addOrReplaceChild("rightEar",
				CubeListBuilder.create().texOffs(24, 0).addBox(-4.0F, -6.0F, -2.0F, 3.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition leftEar = head.addOrReplaceChild("leftEar",
				CubeListBuilder.create().texOffs(24, 0).mirror().addBox(1.0F, -6.0F, -2.0F, 3.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 16).addBox(-3.0F, 4.0F, -3.0F, 6.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(46, 22).addBox(1.0F, 14.0F, 3.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(46, 22).addBox(-3.0F, 14.0F, 3.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(46, 22).addBox(-3.0F, 6.0F, 3.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(46, 22).addBox(1.0F, 6.0F, 3.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(30, 33).addBox(-7.0F, -3.0F, 5.0999999F, 14.0F, 28.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 34).addBox(-5.0F, 16.0F, 0.0F, 10.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.5236F, 0.0F, 0.0F));

		PartDefinition rightWing = body.addOrReplaceChild("rightWing",
				CubeListBuilder.create().texOffs(42, 0).addBox(-12.0F, 1.0F, 1.5F, 10.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rightWingTip = rightWing.addOrReplaceChild("rightWingTip",
				CubeListBuilder.create().texOffs(24, 16).addBox(-8.0F, 1.0F, 0.0F, 8.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(32, 6).addBox(-12.0F, 9.0F, 0.0F, 4.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(28, 9).addBox(-14.0F, 5.0F, 0.0F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(24, 12).addBox(-16.0F, 1.0F, 0.0F, 8.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-12.0F, 1.0F, 1.5F));

		PartDefinition leftWing = body.addOrReplaceChild("leftWing",
				CubeListBuilder.create().texOffs(42, 0).mirror().addBox(2.0F, 1.0F, 1.5F, 10.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition leftWingTip = leftWing.addOrReplaceChild("leftWingTip",
				CubeListBuilder.create().texOffs(24, 16).mirror().addBox(0.0F, 1.0F, 0.0F, 8.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(24, 12).mirror().addBox(8.0F, 1.0F, 0.0F, 8.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(28, 9).mirror().addBox(8.0F, 5.0F, 0.0F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(32, 6).mirror().addBox(8.0F, 9.0F, 0.0F, 4.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(12.0F, 1.0F, 1.5F));

		PartDefinition leftWing2 = body.addOrReplaceChild("leftWing2",
				CubeListBuilder.create().texOffs(42, 0).mirror().addBox(2.0F, 1.0F, -0.5F, 10.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, -4.0F, 8.0F, 0.0F, 0.0F, -0.3491F));

		PartDefinition leftWingTip2 = leftWing2.addOrReplaceChild("leftWingTip2",
				CubeListBuilder.create().texOffs(24, 16).mirror().addBox(0.0F, 1.0F, 0.0F, 8.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(24, 12).mirror().addBox(8.0F, 1.0F, 0.0F, 8.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(28, 9).mirror().addBox(8.0F, 5.0F, 0.0F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(32, 6).mirror().addBox(8.0F, 9.0F, 0.0F, 4.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(12.0F, 1.0F, -0.5F));

		PartDefinition leftWing3 = body.addOrReplaceChild("leftWing3",
				CubeListBuilder.create().texOffs(42, 0).mirror().addBox(2.0F, 1.0F, -0.5F, 10.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(9.0F, 9.0F, 8.0F, 0.0F, 0.0F, 0.6109F));

		PartDefinition leftWingTip3 = leftWing3.addOrReplaceChild("leftWingTip3",
				CubeListBuilder.create().texOffs(24, 16).mirror().addBox(0.0F, 1.0F, 0.0F, 8.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(24, 12).mirror().addBox(8.0F, 1.0F, 0.0F, 8.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(28, 9).mirror().addBox(8.0F, 5.0F, 0.0F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(32, 6).mirror().addBox(8.0F, 9.0F, 0.0F, 4.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(12.0F, 1.0F, -0.5F));

		PartDefinition rightWing3 = body.addOrReplaceChild("rightWing3",
				CubeListBuilder.create().texOffs(42, 0).addBox(-12.0F, 1.0F, -0.5F, 10.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, 9.0F, 8.0F, 0.0F, 0.0F, -0.6109F));

		PartDefinition rightWingTip3 = rightWing3.addOrReplaceChild("rightWingTip3",
				CubeListBuilder.create().texOffs(24, 16).addBox(-8.0F, 1.0F, 0.0F, 8.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(24, 12).addBox(-16.0F, 1.0F, 0.0F, 8.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(28, 9).addBox(-14.0F, 5.0F, 0.0F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(32, 6).addBox(-12.0F, 9.0F, 0.0F, 4.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-12.0F, 1.0F, -0.5F));

		PartDefinition rightWing2 = body.addOrReplaceChild("rightWing2",
				CubeListBuilder.create().texOffs(42, 0).addBox(-12.0F, 1.0F, -0.5F, 10.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -4.0F, 8.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition rightWingTip2 = rightWing2.addOrReplaceChild("rightWingTip2",
				CubeListBuilder.create().texOffs(24, 16).addBox(-8.0F, 1.0F, 0.0F, 8.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(24, 12).addBox(-16.0F, 1.0F, 0.0F, 8.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(28, 9).addBox(-14.0F, 5.0F, 0.0F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(32, 6).addBox(-12.0F, 9.0F, 0.0F, 4.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-12.0F, 1.0F, -0.5F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDeviantBatModelAnimation.ConvertedEntityDeviantBatModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
