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
import org.joml.Vector3f;

public class ConvertedEntityAzrossModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_azross_model"), "main");
	private final ModelPart field_78116_c;
	private final ModelPart field_178720_f;
	private final ModelPart field_78115_e;
	private final ModelPart field_178723_h;
	private final ModelPart field_178724_i;
	private final ModelPart field_178721_j;
	private final ModelPart field_178722_k;
	private final ModelPart BodyLayer_r1;
	private final ModelPart BodyLayer_r2;
	private final ModelPart BodyLayer_r3;
	private final ModelPart BodyLayer_r4;
	private final ModelPart BodyLayer_r5;
	private final ModelPart BodyLayer_r6;
	private final ModelPart right_arm_bone;
	private final ModelPart left_arm_bone;
	private final ModelPart right_leg_bone;
	private final ModelPart left_leg_bone;

	public ConvertedEntityAzrossModel(ModelPart root) {
		this.root = root;
		this.field_78116_c = root.getChild("head");
		this.field_178720_f = root.getChild("hat");
		this.field_78115_e = root.getChild("body");
		this.field_178723_h = root.getChild("right_arm");
		this.field_178724_i = root.getChild("left_arm");
		this.field_178721_j = root.getChild("right_leg");
		this.field_178722_k = root.getChild("left_leg");
		this.BodyLayer_r1 = this.field_78115_e.getChild("BodyLayer_r1");
		this.BodyLayer_r2 = this.field_78115_e.getChild("BodyLayer_r2");
		this.BodyLayer_r3 = this.field_78115_e.getChild("BodyLayer_r3");
		this.BodyLayer_r4 = this.field_78115_e.getChild("BodyLayer_r4");
		this.BodyLayer_r5 = this.field_78115_e.getChild("BodyLayer_r5");
		this.BodyLayer_r6 = this.field_78115_e.getChild("BodyLayer_r6");
		this.right_arm_bone = this.field_178723_h.getChild("right_arm_bone");
		this.left_arm_bone = this.field_178724_i.getChild("left_arm_bone");
		this.right_leg_bone = this.field_178721_j.getChild("right_leg_bone");
		this.left_leg_bone = this.field_178722_k.getChild("left_leg_bone");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition field_78116_c = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -3.0F, 8.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(28, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 8).addBox(-5.0F, -7.5F, -4.5F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(29, 8).addBox(4.0F, -7.5F, -4.5F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(29, 7).addBox(-4.0F, -7.5F, -4.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 10).addBox(-3.5F, -6.3F, -4.25F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 10).mirror().addBox(1.5F, -6.3F, -4.25F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(29, 10).mirror().addBox(1.0F, -4.7F, -4.25F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(29, 10).addBox(-3.0F, -4.7F, -4.25F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 7).addBox(2.0F, -7.5F, -4.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 7).addBox(2.0F, -3.5F, -4.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 8).addBox(4.0F, -3.5F, -4.5F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(29, 7).addBox(-4.0F, -3.5F, -4.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(29, 8).addBox(-5.0F, -3.5F, -4.5F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178720_f = partdefinition.addOrReplaceChild("hat",
				CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_78115_e = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(17, 21).addBox(-4.0F, 1.0F, -1.0F, 8.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 34).addBox(-3.0F, 1.0F, 2.0F, 6.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(15, 43).addBox(-4.0F, 11.0F, -2.0F, 8.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(15, 36).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178723_h = partdefinition.addOrReplaceChild("right_arm",
				CubeListBuilder.create().texOffs(40, 20).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition field_178724_i = partdefinition.addOrReplaceChild("left_arm",
				CubeListBuilder.create().texOffs(40, 20).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition field_178721_j = partdefinition.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(0, 20).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition field_178722_k = partdefinition.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(0, 20).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition BodyLayer_r1 = field_78115_e.addOrReplaceChild("BodyLayer_r1",
				CubeListBuilder.create().texOffs(4, 46).addBox(-1.5F, -0.5F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 6.5F, -1.5F, 0.0F, 0.0F, 0.1745F));

		PartDefinition BodyLayer_r2 = field_78115_e.addOrReplaceChild("BodyLayer_r2",
				CubeListBuilder.create().texOffs(4, 46).mirror().addBox(-1.5F, -0.5F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(2.5F, 6.5F, -1.5F, 0.0F, 0.0F, -0.1745F));

		PartDefinition BodyLayer_r3 = field_78115_e.addOrReplaceChild("BodyLayer_r3",
				CubeListBuilder.create().texOffs(4, 46).addBox(-1.5F, -0.5F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 4.5F, -1.5F, 0.0F, 0.0F, 0.1745F));

		PartDefinition BodyLayer_r4 = field_78115_e.addOrReplaceChild("BodyLayer_r4",
				CubeListBuilder.create().texOffs(4, 46).mirror().addBox(-1.5F, -0.5F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(2.5F, 4.5F, -1.5F, 0.0F, 0.0F, -0.1745F));

		PartDefinition BodyLayer_r5 = field_78115_e.addOrReplaceChild("BodyLayer_r5",
				CubeListBuilder.create().texOffs(4, 46).mirror().addBox(-1.5F, -0.5F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(2.5F, 2.5F, -1.5F, 0.0F, 0.0F, -0.1745F));

		PartDefinition BodyLayer_r6 = field_78115_e.addOrReplaceChild("BodyLayer_r6",
				CubeListBuilder.create().texOffs(4, 46).addBox(-1.5F, -0.5F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 2.5F, -1.5F, 0.0F, 0.0F, 0.1745F));

		PartDefinition right_arm_bone = field_178723_h.addOrReplaceChild("right_arm_bone",
				CubeListBuilder.create().texOffs(40, 33).addBox(-8.0F, -16.0F, -2.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(53, 34).mirror().addBox(-5.5F, -16.0F, -1.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(53, 42).addBox(-9.5F, -11.0F, -1.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(53, 42).addBox(-9.5F, -11.0F, 0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(40, 43).addBox(-8.5F, -11.0F, -1.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(40, 43).addBox(-8.5F, -11.0F, 0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(53, 34).mirror().addBox(-5.5F, -16.0F, 0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, 22.0F, 0.0F));

		PartDefinition left_arm_bone = field_178724_i.addOrReplaceChild("left_arm_bone",
				CubeListBuilder.create().texOffs(40, 33).mirror().addBox(6.0F, -16.0F, -2.0F, 2.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(53, 34).mirror().addBox(4.5F, -16.0F, -1.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(53, 42).mirror().addBox(8.5F, -11.0F, -1.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(53, 42).mirror().addBox(8.5F, -11.0F, 0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 43).mirror().addBox(5.5F, -11.0F, -1.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(40, 43).mirror().addBox(5.5F, -11.0F, 0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(53, 34).mirror().addBox(4.5F, -16.0F, 0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-5.0F, 22.0F, 0.0F));

		PartDefinition right_leg_bone = field_178721_j.addOrReplaceChild("right_leg_bone",
				CubeListBuilder.create().texOffs(13, 18).addBox(-3.9F, -4.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 18).addBox(-3.9F, -4.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 18).addBox(-0.9F, -4.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(13, 18).addBox(-0.9F, -4.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition left_leg_bone = field_178722_k.addOrReplaceChild("left_leg_bone",
				CubeListBuilder.create().texOffs(13, 18).mirror().addBox(2.9F, -4.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 18).mirror().addBox(2.9F, -4.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 18).mirror().addBox(-0.1F, -4.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(13, 18).mirror().addBox(-0.1F, -4.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-1.9F, 12.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("right_arm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("left_arm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("right_leg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("left_leg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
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
