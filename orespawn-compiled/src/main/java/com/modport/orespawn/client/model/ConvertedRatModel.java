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

public class ConvertedRatModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_rat_model"), "main");
	private final ModelPart body;
	private final ModelPart tail1;
	private final ModelPart tail2;
	private final ModelPart lfleg;
	private final ModelPart rfleg;
	private final ModelPart lrleg;
	private final ModelPart rrleg;
	private final ModelPart body2;
	private final ModelPart head;
	private final ModelPart nose;
	private final ModelPart lear;
	private final ModelPart rear;

	public ConvertedRatModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.tail1 = root.getChild("tail1");
		this.tail2 = root.getChild("tail2");
		this.lfleg = root.getChild("lfleg");
		this.rfleg = root.getChild("rfleg");
		this.lrleg = root.getChild("lrleg");
		this.rrleg = root.getChild("rrleg");
		this.body2 = root.getChild("body2");
		this.head = root.getChild("head");
		this.nose = root.getChild("nose");
		this.lear = root.getChild("lear");
		this.rear = root.getChild("rear");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(27, 0).addBox(-2.0F, -1.0F, 0.0F, 5.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, -3.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(0, 30).addBox(-0.5F, -1.0F, 0.0F, 2.0F, 2.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 21.0F, 7.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(0, 43).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 21.0F, 16.0F));

		PartDefinition lfleg = partdefinition.addOrReplaceChild("lfleg",
				CubeListBuilder.create().texOffs(0, 14).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 22.0F, -2.0F));

		PartDefinition rfleg = partdefinition.addOrReplaceChild("rfleg",
				CubeListBuilder.create().texOffs(10, 14).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 22.0F, -2.0F));

		PartDefinition lrleg = partdefinition.addOrReplaceChild("lrleg",
				CubeListBuilder.create().texOffs(0, 18).addBox(0.0F, 0.0F, 0.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 20.0F, 4.0F));

		PartDefinition rrleg = partdefinition.addOrReplaceChild("rrleg",
				CubeListBuilder.create().texOffs(9, 18).addBox(0.0F, 0.0F, 0.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.0F, 4.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(27, 17).addBox(-1.0F, -2.0F, -3.0F, 3.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 22.0F, -4.0F));

		PartDefinition nose = partdefinition.addOrReplaceChild("nose",
				CubeListBuilder.create().texOffs(27, 25).addBox(0.0F, -1.0F, -5.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 22.0F, -4.0F));

		PartDefinition lear = partdefinition.addOrReplaceChild("lear",
				CubeListBuilder.create().texOffs(0, 9).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.5F, 19.5F, -4.0F));

		PartDefinition rear = partdefinition.addOrReplaceChild("rear",
				CubeListBuilder.create().texOffs(5, 9).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.5F, 19.5F, -4.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedRatModelAnimation.ConvertedRatModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedRatModelAnimation.ConvertedRatModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.nose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lear.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rear.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
