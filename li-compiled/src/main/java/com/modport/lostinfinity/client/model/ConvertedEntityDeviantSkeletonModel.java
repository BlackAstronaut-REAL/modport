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

public class ConvertedEntityDeviantSkeletonModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_skeleton_model"), "main");
	private final ModelPart rightarmt;
	private final ModelPart spine4;
	private final ModelPart rightleg;
	private final ModelPart head;
	private final ModelPart leftarmt;
	private final ModelPart body;
	private final ModelPart rightarmb;
	private final ModelPart staff2;
	private final ModelPart leftarmb;
	private final ModelPart leftarm;
	private final ModelPart spine;
	private final ModelPart spine3;
	private final ModelPart spinebase;
	private final ModelPart rightarm;
	private final ModelPart spine2;
	private final ModelPart staff1;
	private final ModelPart leftleg;

	public ConvertedEntityDeviantSkeletonModel(ModelPart root) {
		this.root = root;
		this.rightarmt = root.getChild("rightarmt");
		this.spine4 = root.getChild("spine4");
		this.rightleg = root.getChild("rightleg");
		this.head = root.getChild("head");
		this.leftarmt = root.getChild("leftarmt");
		this.body = root.getChild("body");
		this.rightarmb = root.getChild("rightarmb");
		this.staff2 = root.getChild("staff2");
		this.leftarmb = root.getChild("leftarmb");
		this.leftarm = root.getChild("leftarm");
		this.spine = root.getChild("spine");
		this.spine3 = root.getChild("spine3");
		this.spinebase = root.getChild("spinebase");
		this.rightarm = root.getChild("rightarm");
		this.spine2 = root.getChild("spine2");
		this.staff1 = root.getChild("staff1");
		this.leftleg = root.getChild("leftleg");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition rightarmt = partdefinition.addOrReplaceChild("rightarmt",
				CubeListBuilder.create().texOffs(40, 0).addBox(-4.0F, -2.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 2.0F, 0.0F, 0.0F, 0.0F, 0.1000074F));

		PartDefinition spine4 = partdefinition.addOrReplaceChild("spine4",
				CubeListBuilder.create().texOffs(26, 34).mirror().addBox(-1.5F, -14.0F, -2.0F, 1.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, 2.0F, 7.0F, 0.6108652F, 0.6108652F, 0.0F));

		PartDefinition rightleg = partdefinition.addOrReplaceChild("rightleg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 12.0F, 0.1F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition leftarmt = partdefinition.addOrReplaceChild("leftarmt",
				CubeListBuilder.create().texOffs(40, 0).mirror().addBox(-2.0F, -2.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(6.0F, 2.0F, 0.0F, 0.0F, 0.0F, -0.1000074F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rightarmb = partdefinition.addOrReplaceChild("rightarmb",
				CubeListBuilder.create().texOffs(50, 16).addBox(-3.0F, 4.0F, -1.0F, 1.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 2.0F, 0.0F, 0.0F, 0.0F, 0.1000074F));

		PartDefinition staff2 = partdefinition.addOrReplaceChild("staff2",
				CubeListBuilder.create().texOffs(35, 48).addBox(-3.0F, -9.0F, -12.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 2.0F, 0.0F, 0.6108652F, 0.0F, 0.1000074F));

		PartDefinition leftarmb = partdefinition.addOrReplaceChild("leftarmb",
				CubeListBuilder.create().texOffs(50, 16).mirror().addBox(2.0F, 4.0F, -1.0F, 1.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(6.0F, 2.0F, 0.0F, 0.0F, 0.0F, -0.1000074F));

		PartDefinition leftarm = partdefinition.addOrReplaceChild("leftarm",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, 4.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(6.0F, 2.0F, 0.0F, 0.0F, 0.0F, -0.1000074F));

		PartDefinition spine = partdefinition.addOrReplaceChild("spine",
				CubeListBuilder.create().texOffs(40, 34).addBox(-1.5F, -6.0F, -2.0F, 3.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 2.0F, 7.0F, 0.6108652F, -0.6108652F, 0.0F));

		PartDefinition spine3 = partdefinition.addOrReplaceChild("spine3",
				CubeListBuilder.create().texOffs(40, 34).addBox(-1.5F, -6.0F, -2.0F, 3.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 2.0F, 7.0F, 0.6108652F, 0.6108652F, 0.0F));

		PartDefinition spinebase = partdefinition.addOrReplaceChild("spinebase",
				CubeListBuilder.create().texOffs(0, 34).addBox(-3.0F, 0.0F, -2.0F, 6.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.5F, 5.0F));

		PartDefinition rightarm = partdefinition.addOrReplaceChild("rightarm",
				CubeListBuilder.create().texOffs(40, 16).addBox(-1.0F, 4.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 2.0F, 0.0F, 0.0F, 0.0F, 0.1000074F));

		PartDefinition spine2 = partdefinition.addOrReplaceChild("spine2",
				CubeListBuilder.create().texOffs(26, 34).addBox(0.5F, -14.0F, -2.0F, 1.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 2.0F, 7.0F, 0.6108652F, -0.6108652F, 0.0F));

		PartDefinition staff1 = partdefinition.addOrReplaceChild("staff1",
				CubeListBuilder.create().texOffs(58, 23).addBox(-0.5F, -3.0F, -9.0F, 1.0F, 18.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 2.0F, 0.0F, 0.6108652F, 0.0F, 0.1000074F));

		PartDefinition leftleg = partdefinition.addOrReplaceChild("leftleg",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.0F, 12.0F, 0.1F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantSkeletonModelAnimation.ConvertedEntityDeviantSkeletonModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.rightarmt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftarmt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightarmb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.staff2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftarmb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spinebase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.staff1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
