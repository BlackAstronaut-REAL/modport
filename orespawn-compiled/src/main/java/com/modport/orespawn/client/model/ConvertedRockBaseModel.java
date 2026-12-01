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
import org.joml.Vector3f;

public class ConvertedRockBaseModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_rock_base_model"), "main");
	private final ModelPart RockShape1;
	private final ModelPart RockShape2;
	private final ModelPart RockShape3;
	private final ModelPart RockSmallShape2;
	private final ModelPart RockSmallShape1;
	private final ModelPart RockTNTShape1;
	private final ModelPart RockTNTShape2;
	private final ModelPart RockTNTShape3;
	private final ModelPart RockTNTShape4;
	private final ModelPart RockSpikeyShape1;
	private final ModelPart RockSpikeyShape2;
	private final ModelPart RockSpikeyShape3;
	private final ModelPart CrystalShape1;
	private final ModelPart CrystalShape2;
	private final ModelPart CrystalShape3a;
	private final ModelPart CrystalShape3b;
	private final ModelPart CrystalShape3c;
	private final ModelPart CrystalShape3d;
	private final ModelPart CrystalShape4a;
	private final ModelPart CrystalShape4b;
	private final ModelPart CrystalShape4c;
	private final ModelPart CrystalShape4d;

	public ConvertedRockBaseModel(ModelPart root) {
		this.root = root;
		this.RockShape1 = root.getChild("RockShape1");
		this.RockShape2 = root.getChild("RockShape2");
		this.RockShape3 = root.getChild("RockShape3");
		this.RockSmallShape2 = root.getChild("RockSmallShape2");
		this.RockSmallShape1 = root.getChild("RockSmallShape1");
		this.RockTNTShape1 = root.getChild("RockTNTShape1");
		this.RockTNTShape2 = root.getChild("RockTNTShape2");
		this.RockTNTShape3 = root.getChild("RockTNTShape3");
		this.RockTNTShape4 = root.getChild("RockTNTShape4");
		this.RockSpikeyShape1 = root.getChild("RockSpikeyShape1");
		this.RockSpikeyShape2 = root.getChild("RockSpikeyShape2");
		this.RockSpikeyShape3 = root.getChild("RockSpikeyShape3");
		this.CrystalShape1 = root.getChild("CrystalShape1");
		this.CrystalShape2 = root.getChild("CrystalShape2");
		this.CrystalShape3a = root.getChild("CrystalShape3a");
		this.CrystalShape3b = root.getChild("CrystalShape3b");
		this.CrystalShape3c = root.getChild("CrystalShape3c");
		this.CrystalShape3d = root.getChild("CrystalShape3d");
		this.CrystalShape4a = root.getChild("CrystalShape4a");
		this.CrystalShape4b = root.getChild("CrystalShape4b");
		this.CrystalShape4c = root.getChild("CrystalShape4c");
		this.CrystalShape4d = root.getChild("CrystalShape4d");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition RockShape1 = partdefinition.addOrReplaceChild("RockShape1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, 0.0F, -1.0F, 6.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 0.0F));

		PartDefinition RockShape2 = partdefinition.addOrReplaceChild("RockShape2",
				CubeListBuilder.create().texOffs(0, 4).addBox(-3.0F, 0.0F, 1.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 0.0F));

		PartDefinition RockShape3 = partdefinition.addOrReplaceChild("RockShape3",
				CubeListBuilder.create().texOffs(0, 7).addBox(0.0F, 0.0F, -2.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 0.0F));

		PartDefinition RockSmallShape2 = partdefinition.addOrReplaceChild("RockSmallShape2",
				CubeListBuilder.create().texOffs(0, 4).addBox(-2.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 0.0F));

		PartDefinition RockSmallShape1 = partdefinition.addOrReplaceChild("RockSmallShape1",
				CubeListBuilder.create().texOffs(0, 7).addBox(0.0F, 0.0F, -1.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 0.0F));

		PartDefinition RockTNTShape1 = partdefinition.addOrReplaceChild("RockTNTShape1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, 0.0F, -1.0F, 6.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 0.0F));

		PartDefinition RockTNTShape2 = partdefinition.addOrReplaceChild("RockTNTShape2",
				CubeListBuilder.create().texOffs(0, 4).addBox(-3.0F, 0.0F, 1.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 0.0F));

		PartDefinition RockTNTShape3 = partdefinition.addOrReplaceChild("RockTNTShape3",
				CubeListBuilder.create().texOffs(0, 7).addBox(0.0F, 0.0F, -2.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 0.0F));

		PartDefinition RockTNTShape4 = partdefinition.addOrReplaceChild("RockTNTShape4",
				CubeListBuilder.create().texOffs(0, 10).addBox(-4.0F, 0.0F, -2.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 22.0F, 0.0F));

		PartDefinition RockSpikeyShape1 = partdefinition.addOrReplaceChild("RockSpikeyShape1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, 0.0F, -1.0F, 6.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 0.0F));

		PartDefinition RockSpikeyShape2 = partdefinition.addOrReplaceChild("RockSpikeyShape2",
				CubeListBuilder.create().texOffs(0, 4).addBox(-4.0F, 0.0F, -1.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 23.0F, 0.0F, 0.0F, 1.570796F, 0.0F));

		PartDefinition RockSpikeyShape3 = partdefinition.addOrReplaceChild("RockSpikeyShape3",
				CubeListBuilder.create().texOffs(0, 7).addBox(1.0F, 0.0F, 1.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 23.0F, 0.0F, 0.0F, 1.570796F, 0.0F));

		PartDefinition CrystalShape1 = partdefinition.addOrReplaceChild("CrystalShape1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -4.0F, -1.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 0.0F));

		PartDefinition CrystalShape2 = partdefinition.addOrReplaceChild("CrystalShape2",
				CubeListBuilder.create().texOffs(10, 0).addBox(-0.5F, -7.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 0.0F));

		PartDefinition CrystalShape3a = partdefinition.addOrReplaceChild("CrystalShape3a",
				CubeListBuilder.create().texOffs(0, 8).addBox(-1.0F, -5.0F, -1.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 23.0F, 0.0F, 0.5410521F, 0.0F, 0.0F));

		PartDefinition CrystalShape3b = partdefinition.addOrReplaceChild("CrystalShape3b",
				CubeListBuilder.create().texOffs(0, 8).addBox(0.0F, -5.0F, 0.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 23.0F, 0.0F, -0.5410521F, 0.0F, 0.0F));

		PartDefinition CrystalShape3c = partdefinition.addOrReplaceChild("CrystalShape3c",
				CubeListBuilder.create().texOffs(0, 8).addBox(0.0F, -5.0F, -1.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 23.0F, 0.0F, 0.0F, 0.0F, 0.5410521F));

		PartDefinition CrystalShape3d = partdefinition.addOrReplaceChild("CrystalShape3d",
				CubeListBuilder.create().texOffs(0, 8).addBox(-1.0F, -5.0F, 0.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 23.0F, 0.0F, 0.0F, 0.0F, -0.5410521F));

		PartDefinition CrystalShape4a = partdefinition.addOrReplaceChild("CrystalShape4a",
				CubeListBuilder.create().texOffs(0, 16).addBox(0.0F, -3.0F, -1.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 23.0F, 0.0F, 1.308997F, 0.0F, 0.0F));

		PartDefinition CrystalShape4b = partdefinition.addOrReplaceChild("CrystalShape4b",
				CubeListBuilder.create().texOffs(0, 16).addBox(-1.0F, -3.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 23.0F, 0.0F, -1.308997F, 0.0F, 0.0F));

		PartDefinition CrystalShape4c = partdefinition.addOrReplaceChild("CrystalShape4c",
				CubeListBuilder.create().texOffs(0, 16).addBox(0.0F, -3.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 23.0F, 0.0F, 0.0F, 0.0F, 1.308997F));

		PartDefinition CrystalShape4d = partdefinition.addOrReplaceChild("CrystalShape4d",
				CubeListBuilder.create().texOffs(0, 16).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 23.0F, 0.0F, 0.0F, 0.0F, -1.308997F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.RockShape1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RockShape2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RockShape3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RockSmallShape2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RockSmallShape1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RockTNTShape1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RockTNTShape2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RockTNTShape3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RockTNTShape4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RockSpikeyShape1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RockSpikeyShape2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RockSpikeyShape3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CrystalShape1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CrystalShape2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CrystalShape3a.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CrystalShape3b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CrystalShape3c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CrystalShape3d.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CrystalShape4a.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CrystalShape4b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CrystalShape4c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CrystalShape4d.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
