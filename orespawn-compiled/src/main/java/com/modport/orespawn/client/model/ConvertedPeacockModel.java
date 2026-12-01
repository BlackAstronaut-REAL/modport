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

public class ConvertedPeacockModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_peacock_model"), "main");
	private final ModelPart lleg;
	private final ModelPart rleg;
	private final ModelPart body;
	private final ModelPart neck;
	private final ModelPart head1;
	private final ModelPart head2;
	private final ModelPart hf1;
	private final ModelPart hf2;
	private final ModelPart hf3;
	private final ModelPart tailf1;
	private final ModelPart tailf2;
	private final ModelPart tailf3;
	private final ModelPart tailf4;
	private final ModelPart tailf5;
	private final ModelPart tailf6;
	private final ModelPart tailf7;

	public ConvertedPeacockModel(ModelPart root) {
		this.root = root;
		this.lleg = root.getChild("lleg");
		this.rleg = root.getChild("rleg");
		this.body = root.getChild("body");
		this.neck = root.getChild("neck");
		this.head1 = root.getChild("head1");
		this.head2 = root.getChild("head2");
		this.hf1 = root.getChild("hf1");
		this.hf2 = root.getChild("hf2");
		this.hf3 = root.getChild("hf3");
		this.tailf1 = root.getChild("tailf1");
		this.tailf2 = root.getChild("tailf2");
		this.tailf3 = root.getChild("tailf3");
		this.tailf4 = root.getChild("tailf4");
		this.tailf5 = root.getChild("tailf5");
		this.tailf6 = root.getChild("tailf6");
		this.tailf7 = root.getChild("tailf7");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition lleg = partdefinition.addOrReplaceChild("lleg",
				CubeListBuilder.create().texOffs(0, 20).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 17.0F, 0.0F));

		PartDefinition rleg = partdefinition.addOrReplaceChild("rleg",
				CubeListBuilder.create().texOffs(5, 20).addBox(0.0F, 0.0F, 0.0F, 1.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 17.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(88, 0).addBox(-2.0F, -2.0F, -5.0F, 5.0F, 4.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 15.0F, 1.0F, -0.1396263F, 0.0F, 0.0F));

		PartDefinition neck = partdefinition.addOrReplaceChild("neck",
				CubeListBuilder.create().texOffs(70, 0).addBox(-0.5F, -1.0F, -6.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, -3.0F, -0.5585054F, 0.0F, 0.0F));

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(56, 0).addBox(-0.5F, -2.0F, -2.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -8.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(48, 0).addBox(0.0F, -1.0F, -4.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -8.0F));

		PartDefinition hf1 = partdefinition.addOrReplaceChild("hf1",
				CubeListBuilder.create().texOffs(8, 0).addBox(0.5F, -9.0F, -1.5F, 0.0F, 7.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, 0.4014257F, 0.0F, 0.0F));

		PartDefinition hf2 = partdefinition.addOrReplaceChild("hf2",
				CubeListBuilder.create().texOffs(8, 0).addBox(0.5F, -9.0F, -1.5F, 0.0F, 7.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, -0.1745329F, 0.0F, 0.0F));

		PartDefinition hf3 = partdefinition.addOrReplaceChild("hf3",
				CubeListBuilder.create().texOffs(8, 0).addBox(0.5F, -9.0F, -1.5F, 0.0F, 7.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -8.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition tailf1 = partdefinition.addOrReplaceChild("tailf1",
				CubeListBuilder.create().texOffs(0, 50).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 0.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 14.0F, 7.0F));

		PartDefinition tailf2 = partdefinition.addOrReplaceChild("tailf2",
				CubeListBuilder.create().texOffs(0, 50).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 0.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 14.0F, 7.0F));

		PartDefinition tailf3 = partdefinition.addOrReplaceChild("tailf3",
				CubeListBuilder.create().texOffs(0, 50).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 0.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 14.0F, 7.0F));

		PartDefinition tailf4 = partdefinition.addOrReplaceChild("tailf4",
				CubeListBuilder.create().texOffs(0, 50).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 0.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 14.0F, 7.0F));

		PartDefinition tailf5 = partdefinition.addOrReplaceChild("tailf5",
				CubeListBuilder.create().texOffs(0, 50).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 0.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 14.0F, 7.0F));

		PartDefinition tailf6 = partdefinition.addOrReplaceChild("tailf6",
				CubeListBuilder.create().texOffs(0, 50).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 0.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offset(0.5F, 14.0F, 7.0F));

		PartDefinition tailf7 = partdefinition.addOrReplaceChild("tailf7",
				CubeListBuilder.create().texOffs(0, 50).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 0.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offset(0.514F, 14.0F, 7.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedPeacockModelAnimation.ConvertedPeacockModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head1").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.lleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hf1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hf2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hf3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailf1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailf2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailf3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailf4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailf5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailf6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailf7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
