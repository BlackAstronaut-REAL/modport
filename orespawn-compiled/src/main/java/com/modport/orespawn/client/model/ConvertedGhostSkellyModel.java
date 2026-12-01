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

public class ConvertedGhostSkellyModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_ghost_skelly_model"), "main");
	private final ModelPart body;
	private final ModelPart shirt;
	private final ModelPart head;
	private final ModelPart stem;
	private final ModelPart rarm;
	private final ModelPart larm;
	private final ModelPart rsleeve;
	private final ModelPart lsleeve;
	private final ModelPart lchains;
	private final ModelPart rchains;

	public ConvertedGhostSkellyModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.shirt = root.getChild("shirt");
		this.head = root.getChild("head");
		this.stem = root.getChild("stem");
		this.rarm = root.getChild("rarm");
		this.larm = root.getChild("larm");
		this.rsleeve = root.getChild("rsleeve");
		this.lsleeve = root.getChild("lsleeve");
		this.lchains = root.getChild("lchains");
		this.rchains = root.getChild("rchains");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 21.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -1.0F, 0.0F));

		PartDefinition shirt = partdefinition.addOrReplaceChild("shirt",
				CubeListBuilder.create().texOffs(42, 43).addBox(-2.0F, 0.0F, -2.0F, 5.0F, 12.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(40, 29).addBox(-3.0F, 0.0F, -3.0F, 7.0F, 5.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -6.0F, 0.0F));

		PartDefinition stem = partdefinition.addOrReplaceChild("stem",
				CubeListBuilder.create().texOffs(49, 23).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -8.0F, 0.0F, 0.1745329F, 0.0F, 0.1745329F));

		PartDefinition rarm = partdefinition.addOrReplaceChild("rarm",
				CubeListBuilder.create().texOffs(26, 0).addBox(-14.0F, 0.0F, 0.0F, 15.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition larm = partdefinition.addOrReplaceChild("larm",
				CubeListBuilder.create().texOffs(63, 0).addBox(0.0F, 0.0F, 0.0F, 15.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rsleeve = partdefinition.addOrReplaceChild("rsleeve",
				CubeListBuilder.create().texOffs(31, 7).addBox(-11.0F, 0.0F, -1.0F, 9.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition lsleeve = partdefinition.addOrReplaceChild("lsleeve",
				CubeListBuilder.create().texOffs(71, 7).addBox(3.0F, 0.0F, -1.0F, 9.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition lchains = partdefinition.addOrReplaceChild("lchains",
				CubeListBuilder.create().texOffs(98, 0).addBox(11.0F, -1.0F, 0.0F, 3.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rchains = partdefinition.addOrReplaceChild("rchains",
				CubeListBuilder.create().texOffs(12, 0).addBox(-13.0F, -1.0F, 0.0F, 3.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedGhostSkellyModelAnimation.ConvertedGhostSkellyModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.shirt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.stem.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rsleeve.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lsleeve.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lchains.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rchains.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
