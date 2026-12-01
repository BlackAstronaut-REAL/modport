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

public class ConvertedEntityKalikosModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_kalikos_model"), "main");
	private final ModelPart field_78116_c;
	private final ModelPart field_178720_f;
	private final ModelPart field_78115_e;
	private final ModelPart field_178723_h;
	private final ModelPart field_178724_i;
	private final ModelPart field_178721_j;
	private final ModelPart field_178722_k;
	private final ModelPart HatLayer_r1;
	private final ModelPart HatLayer_r2;
	private final ModelPart BodyLayer_r1;
	private final ModelPart MouthTentacle1;
	private final ModelPart MouthTentacle4;
	private final ModelPart MouthTentacle2;
	private final ModelPart MouthTentacle3;
	private final ModelPart lefttentacle1;
	private final ModelPart lefttentacle2;
	private final ModelPart righttentacle1;
	private final ModelPart righttentacle2;

	public ConvertedEntityKalikosModel(ModelPart root) {
		this.root = root;
		this.field_78116_c = root.getChild("head");
		this.field_178720_f = root.getChild("hat");
		this.field_78115_e = root.getChild("body");
		this.field_178723_h = root.getChild("right_arm");
		this.field_178724_i = root.getChild("left_arm");
		this.field_178721_j = root.getChild("right_leg");
		this.field_178722_k = root.getChild("left_leg");
		this.HatLayer_r1 = this.field_78116_c.getChild("HatLayer_r1");
		this.HatLayer_r2 = this.field_78116_c.getChild("HatLayer_r2");
		this.BodyLayer_r1 = this.field_78115_e.getChild("BodyLayer_r1");
		this.MouthTentacle1 = this.field_78115_e.getChild("MouthTentacle1");
		this.MouthTentacle4 = this.field_78115_e.getChild("MouthTentacle4");
		this.MouthTentacle2 = this.field_78115_e.getChild("MouthTentacle2");
		this.MouthTentacle3 = this.field_78115_e.getChild("MouthTentacle3");
		this.lefttentacle1 = this.field_178724_i.getChild("lefttentacle1");
		this.lefttentacle2 = this.field_178724_i.getChild("lefttentacle2");
		this.righttentacle1 = this.field_178723_h.getChild("righttentacle1");
		this.righttentacle2 = this.field_178723_h.getChild("righttentacle2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition field_78116_c = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create(), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178720_f = partdefinition.addOrReplaceChild("hat",
				CubeListBuilder.create().texOffs(32, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_78115_e = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(40, 15).addBox(-4.0F, 1.0F, -1.0F, 8.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(40, 0).addBox(-4.0F, -12.0F, 2.0F, 8.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition field_178723_h = partdefinition.addOrReplaceChild("right_arm",
				CubeListBuilder.create().texOffs(1, 32).addBox(-6.0F, -4.0F, -3.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 3.0F, 0.0F));

		PartDefinition field_178724_i = partdefinition.addOrReplaceChild("left_arm",
				CubeListBuilder.create().texOffs(1, 32).mirror().addBox(0.0F, -4.0F, -3.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(4.0F, 3.0F, 0.0F));

		PartDefinition field_178721_j = partdefinition.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(37, 34).addBox(-2.0F, 3.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 49).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 13.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 11.0F, 1.0F));

		PartDefinition field_178722_k = partdefinition.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(37, 34).mirror().addBox(-2.0F, 3.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 49).mirror().addBox(-1.0F, 0.0F, -1.0F, 2.0F, 13.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, 11.0F, 1.0F));

		PartDefinition HatLayer_r1 = field_78116_c.addOrReplaceChild("HatLayer_r1",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(-3.0F, -4.0F, -14.0F, 4.0F, 8.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(15, 49).mirror().addBox(-11.0F, 2.0F, -14.0F, 8.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(12, 33).mirror().addBox(-8.0F, -2.0F, -14.0F, 5.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-1.0F, -7.0F, 3.0F, 0.0F, 0.2618F, 0.0F));

		PartDefinition HatLayer_r2 = field_78116_c.addOrReplaceChild("HatLayer_r2",
				CubeListBuilder.create().texOffs(12, 33).addBox(3.0F, -2.0F, -14.0F, 5.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(15, 49).addBox(3.0F, 2.0F, -14.0F, 8.0F, 1.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(-1.0F, -4.0F, -14.0F, 4.0F, 8.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, -7.0F, 3.0F, 0.0F, -0.2618F, 0.0F));

		PartDefinition BodyLayer_r1 = field_78115_e.addOrReplaceChild("BodyLayer_r1",
				CubeListBuilder.create().texOffs(30, 0).addBox(-5.0F, -3.0F, 0.0F, 2.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(46, 40).mirror().addBox(-5.0F, -3.0F, 2.0F, 1.0F, 14.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(46, 40).addBox(0.0F, -3.0F, 2.0F, 1.0F, 14.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(30, 0).addBox(-1.0F, -3.0F, 0.0F, 2.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 0.0F, 3.0F, -0.2182F, 0.0F, 0.0F));

		PartDefinition MouthTentacle1 = field_78115_e.addOrReplaceChild("MouthTentacle1",
				CubeListBuilder.create().texOffs(22, 16).addBox(-1.0F, 0.0F, -11.0F, 2.0F, 2.0F, 14.0F, new CubeDeformation(-0.5F)), PartPose.offset(1.0F, -7.0F, 0.0F));

		PartDefinition MouthTentacle4 = field_78115_e.addOrReplaceChild("MouthTentacle4",
				CubeListBuilder.create().texOffs(22, 16).addBox(-1.0F, 0.0F, -11.0F, 2.0F, 2.0F, 14.0F, new CubeDeformation(-0.5F)), PartPose.offset(1.0F, -11.0F, 0.0F));

		PartDefinition MouthTentacle2 = field_78115_e.addOrReplaceChild("MouthTentacle2",
				CubeListBuilder.create().texOffs(22, 16).addBox(-1.0F, 0.0F, -11.0F, 2.0F, 2.0F, 14.0F, new CubeDeformation(-0.5F)), PartPose.offset(-1.0F, -5.0F, 0.0F));

		PartDefinition MouthTentacle3 = field_78115_e.addOrReplaceChild("MouthTentacle3",
				CubeListBuilder.create().texOffs(22, 16).addBox(-1.0F, 0.0F, -11.0F, 2.0F, 2.0F, 14.0F, new CubeDeformation(-0.5F)), PartPose.offset(-1.0F, -9.0F, 0.0F));

		PartDefinition lefttentacle1 = field_178724_i.addOrReplaceChild("lefttentacle1",
				CubeListBuilder.create().texOffs(9, 49).mirror().addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(4.0F, 3.0F, -1.0F));

		PartDefinition lefttentacle2 = field_178724_i.addOrReplaceChild("lefttentacle2",
				CubeListBuilder.create().texOffs(9, 49).mirror().addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.0F, 3.0F, 1.0F));

		PartDefinition righttentacle1 = field_178723_h.addOrReplaceChild("righttentacle1",
				CubeListBuilder.create().texOffs(9, 49).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 3.0F, -1.0F));

		PartDefinition righttentacle2 = field_178723_h.addOrReplaceChild("righttentacle2",
				CubeListBuilder.create().texOffs(9, 49).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 3.0F, 1.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityKalikosModelAnimation.ConvertedEntityKalikosModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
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
