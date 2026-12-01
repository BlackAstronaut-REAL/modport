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

public class ConvertedEntityClingerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_clinger_model"), "main");
	private final ModelPart arm_r3;
	private final ModelPart arm_r4;
	private final ModelPart eye4;
	private final ModelPart arm_r1;
	private final ModelPart arm_l1;
	private final ModelPart arm_l2;
	private final ModelPart arm_l3;
	private final ModelPart eye3;
	private final ModelPart arm_r2;
	private final ModelPart arm_t1;
	private final ModelPart arm_l4;
	private final ModelPart eye1;
	private final ModelPart arm_t2;
	private final ModelPart head;
	private final ModelPart eye2;

	public ConvertedEntityClingerModel(ModelPart root) {
		this.root = root;
		this.arm_r3 = root.getChild("arm_r3");
		this.arm_r4 = this.arm_r3.getChild("arm_r4");
		this.eye4 = root.getChild("eye4");
		this.arm_r1 = root.getChild("arm_r1");
		this.arm_l1 = root.getChild("arm_l1");
		this.arm_l2 = this.arm_l1.getChild("arm_l2");
		this.arm_l3 = root.getChild("arm_l3");
		this.eye3 = root.getChild("eye3");
		this.arm_r2 = this.arm_r1.getChild("arm_r2");
		this.arm_t1 = root.getChild("arm_t1");
		this.arm_l4 = this.arm_l3.getChild("arm_l4");
		this.eye1 = root.getChild("eye1");
		this.arm_t2 = this.arm_t1.getChild("arm_t2");
		this.head = root.getChild("head");
		this.eye2 = root.getChild("eye2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition arm_r3 = partdefinition.addOrReplaceChild("arm_r3",
				CubeListBuilder.create().texOffs(0, 17).addBox(-1.5F, -6.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 15.5F, -1.0F, 0.5235988F, 0.0F, 2.0943952F));

		PartDefinition arm_r4 = arm_r3.addOrReplaceChild("arm_r4",
				CubeListBuilder.create().texOffs(15, 17).addBox(-1.0F, -8.5F, 2.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition eye4 = partdefinition.addOrReplaceChild("eye4",
				CubeListBuilder.create().texOffs(32, 0).addBox(1.0F, -1.5F, -4.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(-0.4F)), PartPose.offset(0.0F, 14.0F, 0.0F));

		PartDefinition arm_r1 = partdefinition.addOrReplaceChild("arm_r1",
				CubeListBuilder.create().texOffs(0, 17).addBox(-1.5F, -6.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 11.0F, -1.0F, 0.5235988F, 0.0F, 1.0471976F));

		PartDefinition arm_l1 = partdefinition.addOrReplaceChild("arm_l1",
				CubeListBuilder.create().texOffs(0, 17).addBox(-1.5F, -6.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 11.0F, -1.0F, 0.5235988F, 0.0F, -1.0471976F));

		PartDefinition arm_l2 = arm_l1.addOrReplaceChild("arm_l2",
				CubeListBuilder.create().texOffs(15, 17).addBox(-1.0F, -8.5F, 2.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition arm_l3 = partdefinition.addOrReplaceChild("arm_l3",
				CubeListBuilder.create().texOffs(0, 17).addBox(-1.5F, -6.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 15.5F, -1.0F, 0.5235988F, 0.0F, -2.0943952F));

		PartDefinition eye3 = partdefinition.addOrReplaceChild("eye3",
				CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, -1.5F, -4.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(-0.4F)), PartPose.offset(0.0F, 14.0F, 0.0F));

		PartDefinition arm_r2 = arm_r1.addOrReplaceChild("arm_r2",
				CubeListBuilder.create().texOffs(15, 17).addBox(-1.0F, -8.5F, 2.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition arm_t1 = partdefinition.addOrReplaceChild("arm_t1",
				CubeListBuilder.create().texOffs(0, 17).addBox(-1.5F, -6.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 9.5F, -1.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition arm_l4 = arm_l3.addOrReplaceChild("arm_l4",
				CubeListBuilder.create().texOffs(15, 17).addBox(-1.0F, -8.5F, 2.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition eye1 = partdefinition.addOrReplaceChild("eye1",
				CubeListBuilder.create().texOffs(32, 0).addBox(-1.5F, -4.0F, -4.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(-0.4F)), PartPose.offset(0.0F, 14.0F, 0.0F));

		PartDefinition arm_t2 = arm_t1.addOrReplaceChild("arm_t2",
				CubeListBuilder.create().texOffs(15, 17).addBox(-1.0F, -8.5F, 2.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, 0.0F));

		PartDefinition eye2 = partdefinition.addOrReplaceChild("eye2",
				CubeListBuilder.create().texOffs(32, 0).addBox(-1.5F, 1.0F, -4.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(-0.4F)), PartPose.offset(0.0F, 14.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityClingerModelAnimation.ConvertedEntityClingerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("arm_r1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("arm_l1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("arm_l3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("arm_t1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("arm_r3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.arm_r3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm_l1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm_l3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm_t1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
