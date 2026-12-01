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

public class ConvertedBeaverModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_beaver_model"), "main");
	private final ModelPart head;
	private final ModelPart nose;
	private final ModelPart teeth;
	private final ModelPart body;
	private final ModelPart tail;
	private final ModelPart rff;
	private final ModelPart lff;
	private final ModelPart rrf;
	private final ModelPart lrf;

	public ConvertedBeaverModel(ModelPart root) {
		this.root = root;
		this.head = root.getChild("head");
		this.nose = root.getChild("nose");
		this.teeth = root.getChild("teeth");
		this.body = root.getChild("body");
		this.tail = root.getChild("tail");
		this.rff = root.getChild("rff");
		this.lff = root.getChild("lff");
		this.rrf = root.getChild("rrf");
		this.lrf = root.getChild("lrf");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 3).addBox(0.0F, 0.0F, 0.0F, 6.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -8.0F));

		PartDefinition nose = partdefinition.addOrReplaceChild("nose",
				CubeListBuilder.create().texOffs(6, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 18.0F, -8.5F));

		PartDefinition teeth = partdefinition.addOrReplaceChild("teeth",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 19.0F, -8.1999998F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 13).addBox(0.0F, 0.0F, 0.0F, 8.0F, 8.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 14.0F, -3.0F));

		PartDefinition tail = partdefinition.addOrReplaceChild("tail",
				CubeListBuilder.create().texOffs(22, 0).addBox(0.0F, -1.0F, 0.0F, 5.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 21.0F, 7.0F));

		PartDefinition rff = partdefinition.addOrReplaceChild("rff",
				CubeListBuilder.create().texOffs(22, 9).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.5F, 22.0F, -2.5F));

		PartDefinition lff = partdefinition.addOrReplaceChild("lff",
				CubeListBuilder.create().texOffs(22, 9).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 22.0F, -2.5F));

		PartDefinition rrf = partdefinition.addOrReplaceChild("rrf",
				CubeListBuilder.create().texOffs(22, 9).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.5F, 22.0F, 4.5F));

		PartDefinition lrf = partdefinition.addOrReplaceChild("lrf",
				CubeListBuilder.create().texOffs(22, 9).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 22.0F, 4.5F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedBeaverModelAnimation.ConvertedBeaverModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedBeaverModelAnimation.ConvertedBeaverModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.teeth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rff.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lff.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrf.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrf.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
