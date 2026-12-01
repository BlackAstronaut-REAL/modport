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

public class ConvertedPointysaurusModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_pointysaurus_model"), "main");
	private final ModelPart lfleg;
	private final ModelPart rfleg;
	private final ModelPart lrleg;
	private final ModelPart rrleg;
	private final ModelPart body1;
	private final ModelPart head;
	private final ModelPart body2;
	private final ModelPart body3;
	private final ModelPart guard;
	private final ModelPart nose;
	private final ModelPart lhorn;
	private final ModelPart rhorn;
	private final ModelPart chorn;
	private final ModelPart tail;
	private final ModelPart bump1;
	private final ModelPart bump2;
	private final ModelPart bump3;
	private final ModelPart bump4;
	private final ModelPart bump5;
	private final ModelPart bump6;
	private final ModelPart bump7;
	private final ModelPart bump8;
	private final ModelPart bump9;
	private final ModelPart bump10;
	private final ModelPart bump11;
	private final ModelPart bump12;
	private final ModelPart bump13;
	private final ModelPart bump14;
	private final ModelPart bump15;
	private final ModelPart bump16;

	public ConvertedPointysaurusModel(ModelPart root) {
		this.root = root;
		this.lfleg = root.getChild("lfleg");
		this.rfleg = root.getChild("rfleg");
		this.lrleg = root.getChild("lrleg");
		this.rrleg = root.getChild("rrleg");
		this.body1 = root.getChild("body1");
		this.head = root.getChild("head");
		this.body2 = root.getChild("body2");
		this.body3 = root.getChild("body3");
		this.guard = root.getChild("guard");
		this.nose = root.getChild("nose");
		this.lhorn = root.getChild("lhorn");
		this.rhorn = root.getChild("rhorn");
		this.chorn = root.getChild("chorn");
		this.tail = root.getChild("tail");
		this.bump1 = root.getChild("bump1");
		this.bump2 = root.getChild("bump2");
		this.bump3 = root.getChild("bump3");
		this.bump4 = root.getChild("bump4");
		this.bump5 = root.getChild("bump5");
		this.bump6 = root.getChild("bump6");
		this.bump7 = root.getChild("bump7");
		this.bump8 = root.getChild("bump8");
		this.bump9 = root.getChild("bump9");
		this.bump10 = root.getChild("bump10");
		this.bump11 = root.getChild("bump11");
		this.bump12 = root.getChild("bump12");
		this.bump13 = root.getChild("bump13");
		this.bump14 = root.getChild("bump14");
		this.bump15 = root.getChild("bump15");
		this.bump16 = root.getChild("bump16");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition lfleg = partdefinition.addOrReplaceChild("lfleg",
				CubeListBuilder.create().texOffs(102, 66).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(9.0F, 16.0F, -8.0F));

		PartDefinition rfleg = partdefinition.addOrReplaceChild("rfleg",
				CubeListBuilder.create().texOffs(102, 66).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, 16.0F, -8.0F));

		PartDefinition lrleg = partdefinition.addOrReplaceChild("lrleg",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, 0.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(9.0F, 16.0F, 12.0F));

		PartDefinition rrleg = partdefinition.addOrReplaceChild("rrleg",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, 0.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, 16.0F, 12.0F));

		PartDefinition body1 = partdefinition.addOrReplaceChild("body1",
				CubeListBuilder.create().texOffs(0, 87).addBox(-4.0F, 0.0F, 0.0F, 22.0F, 9.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, 9.0F, -12.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(70, 0).addBox(-6.0F, -10.0F, -12.0F, 12.0F, 10.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.1919862F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(0, 63).addBox(-9.0F, 0.0F, 0.0F, 18.0F, 7.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 2.0F, -9.0F));

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(0, 44).addBox(-8.0F, 0.0F, 0.0F, 16.0F, 6.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.0F, 6.0F));

		PartDefinition guard = partdefinition.addOrReplaceChild("guard",
				CubeListBuilder.create().texOffs(60, 34).addBox(-14.0F, -20.0F, -8.0F, 28.0F, 23.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition nose = partdefinition.addOrReplaceChild("nose",
				CubeListBuilder.create().texOffs(39, 0).addBox(-5.0F, -9.0F, -15.0F, 10.0F, 6.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.0F, -7.0F));

		PartDefinition lhorn = partdefinition.addOrReplaceChild("lhorn",
				CubeListBuilder.create().texOffs(0, 18).addBox(8.0F, -16.0F, -29.0F, 2.0F, 2.0F, 23.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.1570796F, -0.1396263F, 0.0F));

		PartDefinition rhorn = partdefinition.addOrReplaceChild("rhorn",
				CubeListBuilder.create().texOffs(0, 18).addBox(-9.0F, -16.0F, -29.0F, 2.0F, 2.0F, 23.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.1570796F, 0.1396263F, 0.0F));

		PartDefinition chorn = partdefinition.addOrReplaceChild("chorn",
				CubeListBuilder.create().texOffs(52, 13).addBox(-1.5F, -9.0F, -20.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.0F, -7.0F));

		PartDefinition tail = partdefinition.addOrReplaceChild("tail",
				CubeListBuilder.create().texOffs(68, 70).addBox(-3.0F, -3.0F, 0.0F, 6.0F, 6.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 15.0F, 0.2792527F, 0.0F, 0.0F));

		PartDefinition bump1 = partdefinition.addOrReplaceChild("bump1",
				CubeListBuilder.create().texOffs(57, 17).addBox(14.0F, -20.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump2 = partdefinition.addOrReplaceChild("bump2",
				CubeListBuilder.create().texOffs(57, 17).addBox(14.0F, -15.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump3 = partdefinition.addOrReplaceChild("bump3",
				CubeListBuilder.create().texOffs(57, 17).addBox(14.0F, -10.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump4 = partdefinition.addOrReplaceChild("bump4",
				CubeListBuilder.create().texOffs(57, 17).addBox(14.0F, -5.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump5 = partdefinition.addOrReplaceChild("bump5",
				CubeListBuilder.create().texOffs(57, 17).addBox(14.0F, 0.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump6 = partdefinition.addOrReplaceChild("bump6",
				CubeListBuilder.create().texOffs(57, 17).addBox(-16.0F, -20.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump7 = partdefinition.addOrReplaceChild("bump7",
				CubeListBuilder.create().texOffs(57, 17).addBox(-16.0F, -15.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump8 = partdefinition.addOrReplaceChild("bump8",
				CubeListBuilder.create().texOffs(57, 17).addBox(-16.0F, -10.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump9 = partdefinition.addOrReplaceChild("bump9",
				CubeListBuilder.create().texOffs(57, 17).addBox(-16.0F, -5.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump10 = partdefinition.addOrReplaceChild("bump10",
				CubeListBuilder.create().texOffs(57, 17).addBox(-16.0F, 0.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump11 = partdefinition.addOrReplaceChild("bump11",
				CubeListBuilder.create().texOffs(57, 17).addBox(12.0F, -22.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump12 = partdefinition.addOrReplaceChild("bump12",
				CubeListBuilder.create().texOffs(57, 17).addBox(7.0F, -22.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump13 = partdefinition.addOrReplaceChild("bump13",
				CubeListBuilder.create().texOffs(57, 17).addBox(2.0F, -22.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump14 = partdefinition.addOrReplaceChild("bump14",
				CubeListBuilder.create().texOffs(57, 17).addBox(-4.0F, -22.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump15 = partdefinition.addOrReplaceChild("bump15",
				CubeListBuilder.create().texOffs(57, 17).addBox(-9.0F, -22.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition bump16 = partdefinition.addOrReplaceChild("bump16",
				CubeListBuilder.create().texOffs(57, 17).addBox(-14.0F, -22.0F, -8.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, -7.0F, -0.2617994F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedPointysaurusModelAnimation.ConvertedPointysaurusModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedPointysaurusModelAnimation.ConvertedPointysaurusModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.lfleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.guard.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lhorn.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rhorn.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.chorn.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bump16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
