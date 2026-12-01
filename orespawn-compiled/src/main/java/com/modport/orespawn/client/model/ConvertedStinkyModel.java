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

public class ConvertedStinkyModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_stinky_model"), "main");
	private final ModelPart body;
	private final ModelPart neck1;
	private final ModelPart neck;
	private final ModelPart neckbase;
	private final ModelPart head;
	private final ModelPart Rleg1;
	private final ModelPart Lleg1;
	private final ModelPart Lhorn1;
	private final ModelPart Rhorn1;
	private final ModelPart snout;
	private final ModelPart Lhorn2;
	private final ModelPart Rhorn2;
	private final ModelPart tail1;
	private final ModelPart Rleg2;
	private final ModelPart Lleg2;
	private final ModelPart tail2;
	private final ModelPart tail3;
	private final ModelPart tail4;
	private final ModelPart Lwing;
	private final ModelPart Rwing;

	public ConvertedStinkyModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.neck1 = root.getChild("neck1");
		this.neck = root.getChild("neck");
		this.neckbase = root.getChild("neckbase");
		this.head = root.getChild("head");
		this.Rleg1 = root.getChild("Rleg1");
		this.Lleg1 = root.getChild("Lleg1");
		this.Lhorn1 = root.getChild("Lhorn1");
		this.Rhorn1 = root.getChild("Rhorn1");
		this.snout = root.getChild("snout");
		this.Lhorn2 = root.getChild("Lhorn2");
		this.Rhorn2 = root.getChild("Rhorn2");
		this.tail1 = root.getChild("tail1");
		this.Rleg2 = root.getChild("Rleg2");
		this.Lleg2 = root.getChild("Lleg2");
		this.tail2 = root.getChild("tail2");
		this.tail3 = root.getChild("tail3");
		this.tail4 = root.getChild("tail4");
		this.Lwing = root.getChild("Lwing");
		this.Rwing = root.getChild("Rwing");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 12).addBox(-4.5F, -3.0F, -5.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 15.0F, 1.0F));

		PartDefinition neck1 = partdefinition.addOrReplaceChild("neck1",
				CubeListBuilder.create().texOffs(0, 31).addBox(-2.0F, -3.0F, -2.0F, 4.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, -5.0F, 0.715585F, 0.0F, 0.0F));

		PartDefinition neck = partdefinition.addOrReplaceChild("neck",
				CubeListBuilder.create().texOffs(0, 42).addBox(-2.0F, -8.0F, -3.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -5.5F));

		PartDefinition neckbase = partdefinition.addOrReplaceChild("neckbase",
				CubeListBuilder.create().texOffs(0, 55).addBox(-3.0F, -4.0F, 0.0F, 6.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 5.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.5F, -10.0F, -3.5F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -5.5F));

		PartDefinition Rleg1 = partdefinition.addOrReplaceChild("Rleg1",
				CubeListBuilder.create().texOffs(19, 53).addBox(-1.5F, 0.0F, -1.0F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 16.0F, 5.5F));

		PartDefinition Lleg1 = partdefinition.addOrReplaceChild("Lleg1",
				CubeListBuilder.create().texOffs(19, 53).addBox(-1.5F, 0.0F, -0.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 16.0F, 5.0F));

		PartDefinition Lhorn1 = partdefinition.addOrReplaceChild("Lhorn1",
				CubeListBuilder.create().texOffs(19, 47).addBox(-3.0F, -10.5F, -1.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -5.5F));

		PartDefinition Rhorn1 = partdefinition.addOrReplaceChild("Rhorn1",
				CubeListBuilder.create().texOffs(19, 47).addBox(1.0F, -10.5F, -1.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -5.5F));

		PartDefinition snout = partdefinition.addOrReplaceChild("snout",
				CubeListBuilder.create().texOffs(32, 57).addBox(-1.5F, -8.0F, -6.5F, 3.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -5.5F));

		PartDefinition Lhorn2 = partdefinition.addOrReplaceChild("Lhorn2",
				CubeListBuilder.create().texOffs(19, 42).addBox(-2.5F, -10.0F, 1.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -5.5F));

		PartDefinition Rhorn2 = partdefinition.addOrReplaceChild("Rhorn2",
				CubeListBuilder.create().texOffs(19, 42).addBox(1.5F, -10.0F, 1.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -5.5F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(47, 55).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.5F, -2.0F));

		PartDefinition Rleg2 = partdefinition.addOrReplaceChild("Rleg2",
				CubeListBuilder.create().texOffs(19, 53).addBox(-1.5F, 0.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 16.0F, -3.0F));

		PartDefinition Lleg2 = partdefinition.addOrReplaceChild("Lleg2",
				CubeListBuilder.create().texOffs(19, 53).addBox(-1.5F, 0.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 16.0F, -3.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(19, 31).addBox(-2.5F, -2.5F, 0.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 7.0F, -0.3839724F, 0.0F, 0.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(32, 46).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.2000008F, 11.0F, -0.2094395F, 0.0F, 0.0F));

		PartDefinition tail4 = partdefinition.addOrReplaceChild("tail4",
				CubeListBuilder.create().texOffs(37, 13).addBox(-1.5F, -1.5F, 0.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.5F, 14.0F, -0.0698132F, 0.0F, 0.0F));

		PartDefinition Lwing = partdefinition.addOrReplaceChild("Lwing",
				CubeListBuilder.create().texOffs(59, 0).addBox(-18.0F, 0.0F, -5.0F, 18.0F, 0.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 12.6000004F, 0.0F, 0.0F, 0.0F, 0.4014257F));

		PartDefinition Rwing = partdefinition.addOrReplaceChild("Rwing",
				CubeListBuilder.create().texOffs(59, 11).addBox(0.0F, 0.0F, -5.0F, 18.0F, 0.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 12.6000004F, 0.0F, 0.0F, 0.0F, -0.4014257F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedStinkyModelAnimation.ConvertedStinkyModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedStinkyModelAnimation.ConvertedStinkyModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neckbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lhorn1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rhorn1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.snout.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lhorn2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rhorn2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
