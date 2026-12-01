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

public class ConvertedEntityBloodhunterModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_bloodhunter_model"), "main");
	private final ModelPart field_78116_c;
	private final ModelPart field_178720_f;
	private final ModelPart field_78115_e;
	private final ModelPart field_178723_h;
	private final ModelPart field_178724_i;
	private final ModelPart field_178721_j;
	private final ModelPart field_178722_k;
	private final ModelPart jaw_bottom;
	private final ModelPart tail;
	private final ModelPart right_foot_bone;
	private final ModelPart left_foot_bone;

	public ConvertedEntityBloodhunterModel(ModelPart root) {
		this.root = root;
		this.field_78116_c = root.getChild("head");
		this.field_178720_f = root.getChild("hat");
		this.field_78115_e = root.getChild("body");
		this.field_178723_h = root.getChild("right_arm");
		this.field_178724_i = root.getChild("left_arm");
		this.field_178721_j = root.getChild("right_leg");
		this.field_178722_k = root.getChild("left_leg");
		this.jaw_bottom = this.field_78116_c.getChild("jaw_bottom");
		this.tail = this.field_78115_e.getChild("tail");
		this.right_foot_bone = this.field_178721_j.getChild("right_foot_bone");
		this.left_foot_bone = this.field_178722_k.getChild("left_foot_bone");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition field_78116_c = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.5F, -6.0F, -5.0F, 9.0F, 6.0F, 10.0F, new CubeDeformation(0.1F)).texOffs(40, 11).addBox(-2.5F, -5.0F, -5.5F, 5.0F, 3.0F, 1.0F, new CubeDeformation(0.1F)).texOffs(0, 0).addBox(-4.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(-3.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(3.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(2.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(0.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(-1.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(-2.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(0, 0).addBox(1.0F, -0.5F, -5.25F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(0.0F, 8.0F, -2.0F));

		PartDefinition field_178720_f = partdefinition.addOrReplaceChild("hat",
				CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_78115_e = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(18, 16).addBox(-4.0F, 8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178723_h = partdefinition.addOrReplaceChild("right_arm",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition field_178724_i = partdefinition.addOrReplaceChild("left_arm",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition field_178721_j = partdefinition.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(1, 17).addBox(-3.1F, 3.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition field_178722_k = partdefinition.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(1, 17).addBox(-1.9F, 3.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(2.9F, 12.0F, 0.0F));

		PartDefinition jaw_bottom = field_78116_c.addOrReplaceChild("jaw_bottom",
				CubeListBuilder.create().texOffs(29, 3).addBox(-4.5F, -1.0F, -3.5F, 9.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(29, 3).addBox(3.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(2.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(1.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(-4.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(-3.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(-2.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(-1.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(0.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(29, 3).addBox(-0.5F, -2.5F, -3.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(0.0F, 1.0F, -2.0F, 0.829F, 0.0F, 0.0F));

		PartDefinition tail = field_78115_e.addOrReplaceChild("tail",
				CubeListBuilder.create().texOffs(51, 22).addBox(-2.0F, -0.5F, -1.5F, 4.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(54, 16).addBox(1.0F, 8.5F, -1.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(54, 16).addBox(-2.0F, 8.5F, -1.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.5F, 4.5F, 0.3491F, 0.0F, 0.0F));

		PartDefinition right_foot_bone = field_178721_j.addOrReplaceChild("right_foot_bone",
				CubeListBuilder.create().texOffs(14, 17).mirror().addBox(-1.5F, -4.0F, -4.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(1, 17).mirror().addBox(-1.5F, -3.0F, -4.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(1, 17).mirror().addBox(-3.5F, -2.0F, -4.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(14, 17).mirror().addBox(-3.5F, -3.0F, -4.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.9F, 12.0F, 0.0F));

		PartDefinition left_foot_bone = field_178722_k.addOrReplaceChild("left_foot_bone",
				CubeListBuilder.create().texOffs(14, 17).addBox(0.5F, -4.0F, -4.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(1, 17).addBox(0.5F, -3.0F, -4.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(1, 17).addBox(2.5F, -2.0F, -4.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(14, 17).addBox(2.5F, -3.0F, -4.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityBloodhunterModelAnimation.ConvertedEntityBloodhunterModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("right_arm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("left_arm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("right_leg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("left_leg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("tail").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.field_78116_c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178720_f.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_78115_e.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178723_h.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178724_i.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178721_j.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.field_178722_k.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
