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

public class ConvertedEasterBunnyModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_easter_bunny_model"), "main");
	private final ModelPart body;
	private final ModelPart tail;
	private final ModelPart lfoot;
	private final ModelPart lleg;
	private final ModelPart upperbody;
	private final ModelPart head;
	private final ModelPart nose;
	private final ModelPart lear;
	private final ModelPart lpaw;
	private final ModelPart rleg;
	private final ModelPart rfoot;
	private final ModelPart rear;
	private final ModelPart rpaw;

	public ConvertedEasterBunnyModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.tail = root.getChild("tail");
		this.lfoot = root.getChild("lfoot");
		this.lleg = root.getChild("lleg");
		this.upperbody = root.getChild("upperbody");
		this.head = root.getChild("head");
		this.nose = root.getChild("nose");
		this.lear = root.getChild("lear");
		this.lpaw = root.getChild("lpaw");
		this.rleg = root.getChild("rleg");
		this.rfoot = root.getChild("rfoot");
		this.rear = root.getChild("rear");
		this.rpaw = root.getChild("rpaw");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 44).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 6.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition tail = partdefinition.addOrReplaceChild("tail",
				CubeListBuilder.create().texOffs(0, 58).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, 6.0F));

		PartDefinition lfoot = partdefinition.addOrReplaceChild("lfoot",
				CubeListBuilder.create().texOffs(0, 30).addBox(-1.0F, 2.0F, -5.0F, 3.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 21.0F, 1.0F));

		PartDefinition lleg = partdefinition.addOrReplaceChild("lleg",
				CubeListBuilder.create().texOffs(0, 20).addBox(0.0F, -2.0F, -2.0F, 1.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 21.0F, 1.0F));

		PartDefinition upperbody = partdefinition.addOrReplaceChild("upperbody",
				CubeListBuilder.create().texOffs(42, 27).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, -1.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(40, 17).addBox(-2.5F, 0.0F, -2.0F, 5.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -2.0F));

		PartDefinition nose = partdefinition.addOrReplaceChild("nose",
				CubeListBuilder.create().texOffs(44, 9).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -5.0F));

		PartDefinition lear = partdefinition.addOrReplaceChild("lear",
				CubeListBuilder.create().texOffs(54, 0).addBox(0.0F, -10.0F, -1.0F, 1.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 13.0F, -1.0F, -0.2268928F, 0.0F, 0.0F));

		PartDefinition lpaw = partdefinition.addOrReplaceChild("lpaw",
				CubeListBuilder.create().texOffs(6, 7).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 19.0F, -4.0F));

		PartDefinition rleg = partdefinition.addOrReplaceChild("rleg",
				CubeListBuilder.create().texOffs(21, 20).addBox(0.0F, -2.0F, -2.0F, 1.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 21.0F, 1.0F));

		PartDefinition rfoot = partdefinition.addOrReplaceChild("rfoot",
				CubeListBuilder.create().texOffs(21, 30).addBox(-1.0F, 2.0F, -5.0F, 3.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 21.0F, 1.0F));

		PartDefinition rear = partdefinition.addOrReplaceChild("rear",
				CubeListBuilder.create().texOffs(32, 0).addBox(0.0F, -10.0F, -1.0F, 1.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 13.0F, -1.0F, -0.418879F, 0.0F, 0.0F));

		PartDefinition rpaw = partdefinition.addOrReplaceChild("rpaw",
				CubeListBuilder.create().texOffs(0, 7).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.5F, 19.0F, -4.0F));

		return LayerDefinition.create(meshdefinition, 64, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEasterBunnyModelAnimation.ConvertedEasterBunnyModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEasterBunnyModelAnimation.ConvertedEasterBunnyModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperbody.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lear.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lpaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rear.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rpaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
