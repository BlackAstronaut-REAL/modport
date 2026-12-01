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

public class ConvertedEntityLurcherModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_lurcher_model"), "main");
	private final ModelPart Eye;
	private final ModelPart Body;
	private final ModelPart Tail1;
	private final ModelPart T1P2;
	private final ModelPart T1P3;
	private final ModelPart Tail2;
	private final ModelPart T2P2;
	private final ModelPart T2P3;
	private final ModelPart Tail3;
	private final ModelPart T3P2;
	private final ModelPart T3P3;
	private final ModelPart Tail4;
	private final ModelPart T4P2;
	private final ModelPart T4P3;

	public ConvertedEntityLurcherModel(ModelPart root) {
		this.root = root;
		this.Eye = root.getChild("Eye");
		this.Body = root.getChild("Body");
		this.Tail1 = root.getChild("Tail1");
		this.T1P2 = this.Tail1.getChild("T1P2");
		this.T1P3 = this.T1P2.getChild("T1P3");
		this.Tail2 = root.getChild("Tail2");
		this.T2P2 = this.Tail2.getChild("T2P2");
		this.T2P3 = this.T2P2.getChild("T2P3");
		this.Tail3 = root.getChild("Tail3");
		this.T3P2 = this.Tail3.getChild("T3P2");
		this.T3P3 = this.T3P2.getChild("T3P3");
		this.Tail4 = root.getChild("Tail4");
		this.T4P2 = this.Tail4.getChild("T4P2");
		this.T4P3 = this.T4P2.getChild("T4P3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Eye = partdefinition.addOrReplaceChild("Eye",
				CubeListBuilder.create().texOffs(35, 28).addBox(-4.0F, -4.0F, -1.0F, 8.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.5F, -6.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -6.0F, -5.0F, 12.0F, 12.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.5F, -1.0F));

		PartDefinition Tail1 = partdefinition.addOrReplaceChild("Tail1",
				CubeListBuilder.create().texOffs(0, 23).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 14.5F, 4.0F));

		PartDefinition T1P2 = Tail1.addOrReplaceChild("T1P2",
				CubeListBuilder.create().texOffs(0, 23).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(-0.2F)), PartPose.offset(0.0F, 0.0F, 11.0F));

		PartDefinition T1P3 = T1P2.addOrReplaceChild("T1P3",
				CubeListBuilder.create().texOffs(0, 40).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 10.0F, new CubeDeformation(-0.4F)), PartPose.offset(0.0F, 0.0F, 11.0F));

		PartDefinition Tail2 = partdefinition.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(0, 23).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 14.5F, 4.0F));

		PartDefinition T2P2 = Tail2.addOrReplaceChild("T2P2",
				CubeListBuilder.create().texOffs(0, 23).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(-0.2F)), PartPose.offset(0.0F, 0.0F, 11.0F));

		PartDefinition T2P3 = T2P2.addOrReplaceChild("T2P3",
				CubeListBuilder.create().texOffs(0, 40).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 10.0F, new CubeDeformation(-0.4F)), PartPose.offset(0.0F, 0.0F, 11.0F));

		PartDefinition Tail3 = partdefinition.addOrReplaceChild("Tail3",
				CubeListBuilder.create().texOffs(0, 23).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 20.5F, 4.0F));

		PartDefinition T3P2 = Tail3.addOrReplaceChild("T3P2",
				CubeListBuilder.create().texOffs(0, 23).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(-0.2F)), PartPose.offset(0.0F, 0.0F, 11.0F));

		PartDefinition T3P3 = T3P2.addOrReplaceChild("T3P3",
				CubeListBuilder.create().texOffs(0, 40).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 10.0F, new CubeDeformation(-0.4F)), PartPose.offset(0.0F, 0.0F, 11.0F));

		PartDefinition Tail4 = partdefinition.addOrReplaceChild("Tail4",
				CubeListBuilder.create().texOffs(0, 23).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 20.5F, 4.0F));

		PartDefinition T4P2 = Tail4.addOrReplaceChild("T4P2",
				CubeListBuilder.create().texOffs(0, 23).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(-0.2F)), PartPose.offset(0.0F, 0.0F, 11.0F));

		PartDefinition T4P3 = T4P2.addOrReplaceChild("T4P3",
				CubeListBuilder.create().texOffs(0, 40).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 10.0F, new CubeDeformation(-0.4F)), PartPose.offset(0.0F, 0.0F, 11.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityLurcherModelAnimation.ConvertedEntityLurcherModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail3").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail4").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Eye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
