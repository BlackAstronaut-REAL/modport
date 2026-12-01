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

public class ConvertedEntityThundyronModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_thundyron_model"), "main");
	private final ModelPart Orb;
	private final ModelPart Eye;
	private final ModelPart ThunderOrb1;
	private final ModelPart ThunderOrb2;
	private final ModelPart ThunderOrb3;
	private final ModelPart Tendril1;
	private final ModelPart Tendril2;
	private final ModelPart Tendril3;
	private final ModelPart Tendril4;
	private final ModelPart Tendril5;
	private final ModelPart Tendril6;
	private final ModelPart Tendril7;
	private final ModelPart Tendril8;
	private final ModelPart Tendril9;
	private final ModelPart Tendril10;
	private final ModelPart Tendril11;
	private final ModelPart Tendril12;

	public ConvertedEntityThundyronModel(ModelPart root) {
		this.root = root;
		this.Orb = root.getChild("Orb");
		this.Eye = root.getChild("Eye");
		this.ThunderOrb1 = root.getChild("ThunderOrb1");
		this.ThunderOrb2 = root.getChild("ThunderOrb2");
		this.ThunderOrb3 = root.getChild("ThunderOrb3");
		this.Tendril1 = root.getChild("Tendril1");
		this.Tendril2 = root.getChild("Tendril2");
		this.Tendril3 = root.getChild("Tendril3");
		this.Tendril4 = root.getChild("Tendril4");
		this.Tendril5 = root.getChild("Tendril5");
		this.Tendril6 = root.getChild("Tendril6");
		this.Tendril7 = root.getChild("Tendril7");
		this.Tendril8 = root.getChild("Tendril8");
		this.Tendril9 = root.getChild("Tendril9");
		this.Tendril10 = root.getChild("Tendril10");
		this.Tendril11 = root.getChild("Tendril11");
		this.Tendril12 = root.getChild("Tendril12");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Orb = partdefinition.addOrReplaceChild("Orb",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition Eye = partdefinition.addOrReplaceChild("Eye",
				CubeListBuilder.create().texOffs(0, 25).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(-2.0F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition ThunderOrb1 = partdefinition.addOrReplaceChild("ThunderOrb1",
				CubeListBuilder.create().texOffs(59, 0).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.35F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition ThunderOrb2 = partdefinition.addOrReplaceChild("ThunderOrb2",
				CubeListBuilder.create().texOffs(59, 0).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(1.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, -0.7854F, -0.7854F, 0.0F));

		PartDefinition ThunderOrb3 = partdefinition.addOrReplaceChild("ThunderOrb3",
				CubeListBuilder.create().texOffs(59, 0).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(1.5F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, -0.7854F, -2.3562F, 0.0F));

		PartDefinition Tendril1 = partdefinition.addOrReplaceChild("Tendril1",
				CubeListBuilder.create().texOffs(50, 39).addBox(-4.0F, -16.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, -0.7854F, -0.7854F, 0.0F));

		PartDefinition Tendril2 = partdefinition.addOrReplaceChild("Tendril2",
				CubeListBuilder.create().texOffs(50, 39).addBox(-4.0F, -16.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, -0.7854F, 0.7854F, 0.0F));

		PartDefinition Tendril3 = partdefinition.addOrReplaceChild("Tendril3",
				CubeListBuilder.create().texOffs(50, 39).addBox(-4.0F, -16.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, -0.7854F, 2.3562F, 0.0F));

		PartDefinition Tendril4 = partdefinition.addOrReplaceChild("Tendril4",
				CubeListBuilder.create().texOffs(50, 39).addBox(-4.0F, -16.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, -0.7854F, -2.3562F, 0.0F));

		PartDefinition Tendril5 = partdefinition.addOrReplaceChild("Tendril5",
				CubeListBuilder.create().texOffs(50, 39).addBox(-4.0F, -16.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, -2.3562F, -0.7854F, 0.0F));

		PartDefinition Tendril6 = partdefinition.addOrReplaceChild("Tendril6",
				CubeListBuilder.create().texOffs(50, 39).addBox(-4.0F, -16.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, -2.3562F, -2.3562F, 0.0F));

		PartDefinition Tendril7 = partdefinition.addOrReplaceChild("Tendril7",
				CubeListBuilder.create().texOffs(50, 39).addBox(-4.0F, -16.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, -2.3562F, 2.3562F, 0.0F));

		PartDefinition Tendril8 = partdefinition.addOrReplaceChild("Tendril8",
				CubeListBuilder.create().texOffs(50, 39).addBox(-4.0F, -16.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, -2.3562F, 0.7854F, 0.0F));

		PartDefinition Tendril9 = partdefinition.addOrReplaceChild("Tendril9",
				CubeListBuilder.create().texOffs(50, 39).addBox(-4.0F, -16.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, -1.5707999F, 0.0F, 0.0F));

		PartDefinition Tendril10 = partdefinition.addOrReplaceChild("Tendril10",
				CubeListBuilder.create().texOffs(50, 39).addBox(-4.0F, -16.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition Tendril11 = partdefinition.addOrReplaceChild("Tendril11",
				CubeListBuilder.create().texOffs(50, 39).addBox(-4.0F, -16.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, 3.1415999F, 0.0F, 0.0F));

		PartDefinition Tendril12 = partdefinition.addOrReplaceChild("Tendril12",
				CubeListBuilder.create().texOffs(50, 39).addBox(-4.0F, -16.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(54, 26).addBox(-3.0F, -22.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, 1.5707999F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityThundyronModelAnimation.ConvertedEntityThundyronModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Orb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Eye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ThunderOrb1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ThunderOrb2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ThunderOrb3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tendril12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
