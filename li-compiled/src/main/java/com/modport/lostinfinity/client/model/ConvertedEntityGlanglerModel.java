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

public class ConvertedEntityGlanglerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_glangler_model"), "main");
	private final ModelPart head;
	private final ModelPart angler5_r1;
	private final ModelPart angler2_r1;
	private final ModelPart angler1_r1;
	private final ModelPart mouth;
	private final ModelPart tooth1_r1;
	private final ModelPart body;
	private final ModelPart backcrystal_r1;
	private final ModelPart leg_back_right;
	private final ModelPart leg_back_left;
	private final ModelPart leg_front_right;
	private final ModelPart leg_front_left;

	public ConvertedEntityGlanglerModel(ModelPart root) {
		this.root = root;
		this.head = root.getChild("head");
		this.angler5_r1 = this.head.getChild("angler5_r1");
		this.angler2_r1 = this.head.getChild("angler2_r1");
		this.angler1_r1 = this.head.getChild("angler1_r1");
		this.mouth = this.head.getChild("mouth");
		this.tooth1_r1 = this.mouth.getChild("tooth1_r1");
		this.body = root.getChild("body");
		this.backcrystal_r1 = this.body.getChild("backcrystal_r1");
		this.leg_back_right = root.getChild("leg_back_right");
		this.leg_back_left = root.getChild("leg_back_left");
		this.leg_front_right = root.getChild("leg_front_right");
		this.leg_front_left = root.getChild("leg_front_left");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(60, 7).addBox(-5.0F, -4.0F, -11.0F, 10.0F, 5.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(92, 15).addBox(-3.0F, -6.0F, -11.0F, 6.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(95, 53).addBox(-1.0F, -10.5F, -13.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(-0.2F)), PartPose.offset(0.0F, 6.0F, -7.0F));

		PartDefinition angler5_r1 = head.addOrReplaceChild("angler5_r1",
				CubeListBuilder.create().texOffs(107, 55).addBox(-2.0F, -6.0F, -12.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(-0.4F)).texOffs(89, 47).addBox(-1.0F, -5.0F, -9.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(-0.3F)), PartPose.offsetAndRotation(0.0F, -8.0F, -5.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition angler2_r1 = head.addOrReplaceChild("angler2_r1",
				CubeListBuilder.create().texOffs(82, 53).addBox(-1.0F, -0.5F, -6.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(0.0F, -8.0F, -5.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition angler1_r1 = head.addOrReplaceChild("angler1_r1",
				CubeListBuilder.create().texOffs(69, 52).addBox(-1.0F, 0.0F, -3.0F, 2.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -8.0F, -5.0F, -0.5236F, 0.0F, 0.0F));

		PartDefinition mouth = head.addOrReplaceChild("mouth",
				CubeListBuilder.create(), PartPose.offset(0.0F, 0.5F, -1.0F));

		PartDefinition tooth1_r1 = mouth.addOrReplaceChild("tooth1_r1",
				CubeListBuilder.create().texOffs(94, 11).addBox(2.8F, -2.5F, -10.1000004F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(74, 31).addBox(-4.0F, 0.5F, -10.0F, 8.0F, 3.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(94, 11).addBox(-3.8F, -2.5F, -10.1000004F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2182F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(1, 1).addBox(-8.0F, -6.0F, -4.0F, 16.0F, 14.0F, 26.0F, new CubeDeformation(0.02F)), PartPose.offset(0.0F, 5.0F, -3.0F));

		PartDefinition backcrystal_r1 = body.addOrReplaceChild("backcrystal_r1",
				CubeListBuilder.create().texOffs(1, 1).addBox(-1.0F, -1.0F, 12.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(-1.0F, -1.0F, 4.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(1, 1).addBox(-1.0F, -1.0F, -4.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -9.0F, 3.0F, 0.0F, 0.0F, 0.7854F));

		PartDefinition leg_back_right = partdefinition.addOrReplaceChild("leg_back_right",
				CubeListBuilder.create().texOffs(21, 45).addBox(-14.0F, -3.0F, -4.0F, 5.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 16.0F, 17.0F));

		PartDefinition leg_back_left = partdefinition.addOrReplaceChild("leg_back_left",
				CubeListBuilder.create().texOffs(21, 45).addBox(9.0F, -3.0F, -4.0F, 5.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, 16.0F, 17.0F));

		PartDefinition leg_front_right = partdefinition.addOrReplaceChild("leg_front_right",
				CubeListBuilder.create().texOffs(41, 42).addBox(-2.0F, -2.0F, -3.0F, 6.0F, 14.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, 12.0F, -3.0F));

		PartDefinition leg_front_left = partdefinition.addOrReplaceChild("leg_front_left",
				CubeListBuilder.create().texOffs(41, 42).addBox(-4.0F, -2.0F, -3.0F, 6.0F, 14.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 12.0F, -3.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityGlanglerModelAnimation.ConvertedEntityGlanglerModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityGlanglerModelAnimation.ConvertedEntityGlanglerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_back_right.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_back_left.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_front_right.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_front_left.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
