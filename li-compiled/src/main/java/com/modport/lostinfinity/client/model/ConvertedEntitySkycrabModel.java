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

public class ConvertedEntitySkycrabModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_skycrab_model"), "main");
	private final ModelPart RotGroup1;
	private final ModelPart smallteeth;
	private final ModelPart Leg5;
	private final ModelPart cube_r1;
	private final ModelPart Leg6;
	private final ModelPart cube_r2;
	private final ModelPart Leg7;
	private final ModelPart cube_r3;
	private final ModelPart Leg8;
	private final ModelPart cube_r4;
	private final ModelPart Leg1;
	private final ModelPart cube_r5;
	private final ModelPart Leg3;
	private final ModelPart cube_r6;
	private final ModelPart Leg4;
	private final ModelPart cube_r7;
	private final ModelPart Leg2;
	private final ModelPart cube_r8;
	private final ModelPart RotGroup2;

	public ConvertedEntitySkycrabModel(ModelPart root) {
		this.root = root;
		this.RotGroup1 = root.getChild("RotGroup1");
		this.smallteeth = this.RotGroup1.getChild("smallteeth");
		this.Leg5 = this.RotGroup1.getChild("Leg5");
		this.cube_r1 = this.Leg5.getChild("cube_r1");
		this.Leg6 = this.RotGroup1.getChild("Leg6");
		this.cube_r2 = this.Leg6.getChild("cube_r2");
		this.Leg7 = this.RotGroup1.getChild("Leg7");
		this.cube_r3 = this.Leg7.getChild("cube_r3");
		this.Leg8 = this.RotGroup1.getChild("Leg8");
		this.cube_r4 = this.Leg8.getChild("cube_r4");
		this.Leg1 = this.RotGroup1.getChild("Leg1");
		this.cube_r5 = this.Leg1.getChild("cube_r5");
		this.Leg3 = this.RotGroup1.getChild("Leg3");
		this.cube_r6 = this.Leg3.getChild("cube_r6");
		this.Leg4 = this.RotGroup1.getChild("Leg4");
		this.cube_r7 = this.Leg4.getChild("cube_r7");
		this.Leg2 = this.RotGroup1.getChild("Leg2");
		this.cube_r8 = this.Leg2.getChild("cube_r8");
		this.RotGroup2 = root.getChild("RotGroup2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition RotGroup1 = partdefinition.addOrReplaceChild("RotGroup1",
				CubeListBuilder.create().texOffs(0, 38).addBox(-16.0F, -7.0F, -16.0F, 32.0F, 6.0F, 32.0F, new CubeDeformation(0.0F)).texOffs(48, 88).addBox(9.0F, -1.0F, -16.0F, 7.0F, 2.0F, 32.0F, new CubeDeformation(0.0F)).texOffs(96, 90).addBox(-9.0F, -1.0F, -16.0F, 18.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(96, 79).addBox(-9.0F, -1.0F, 9.0F, 18.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(0, 92).addBox(-16.0F, -1.0F, -16.0F, 7.0F, 2.0F, 32.0F, new CubeDeformation(0.0F)).texOffs(34, 78).addBox(-5.0F, -1.0F, -5.0F, 10.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(0, 78).addBox(-4.0F, 1.0F, -4.0F, 8.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(0, 0).addBox(-16.0F, -14.0F, -16.0F, 32.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition smallteeth = RotGroup1.addOrReplaceChild("smallteeth",
				CubeListBuilder.create().texOffs(0, 78).addBox(3.0F, -3.0F, -6.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 78).addBox(3.0F, -3.0F, -8.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 78).addBox(3.0F, -3.0F, -11.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 78).addBox(5.0F, -3.0F, -13.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 78).addBox(7.5F, -3.0F, -13.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 78).addBox(10.0F, -3.0F, -13.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 78).addBox(12.0F, -3.0F, -11.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 78).addBox(12.0F, -3.0F, -8.5F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 78).addBox(12.0F, -3.0F, -6.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 78).addBox(10.0F, -3.0F, -4.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 78).addBox(7.5F, -3.0F, -4.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 78).addBox(5.0F, -3.0F, -4.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 4.0F, 8.0F));

		PartDefinition Leg5 = RotGroup1.addOrReplaceChild("Leg5",
				CubeListBuilder.create().texOffs(0, 50).addBox(-3.0F, -1.0F, -3.0F, 6.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(98, 13).addBox(-9.0F, -2.0F, -1.0F, 8.0F, 17.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 1.0F, -12.0F, -1.5707999F, 1.5707999F, -1.5707999F));

		PartDefinition cube_r1 = Leg5.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(98, 51).addBox(-6.5F, -6.5F, -2.5F, 5.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.5F, 15.5F, 0.0F, 0.0F, 0.0F, 0.6109F));

		PartDefinition Leg6 = RotGroup1.addOrReplaceChild("Leg6",
				CubeListBuilder.create().texOffs(0, 50).addBox(-3.0F, -1.0F, -3.0F, 6.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(98, 13).addBox(-9.0F, -2.0F, -1.0F, 8.0F, 17.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 1.0F, -12.0F, -1.5707999F, 1.5707999F, -1.5707999F));

		PartDefinition cube_r2 = Leg6.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(98, 51).addBox(-6.5F, -6.5F, -2.5F, 5.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.5F, 15.5F, 0.0F, 0.0F, 0.0F, 0.6109F));

		PartDefinition Leg7 = RotGroup1.addOrReplaceChild("Leg7",
				CubeListBuilder.create().texOffs(0, 50).addBox(-3.0F, -1.0F, -3.0F, 6.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(98, 13).addBox(-9.0F, -2.0F, 0.0F, 8.0F, 17.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 1.0F, 12.0F, 1.5707999F, -1.5707999F, -1.5707999F));

		PartDefinition cube_r3 = Leg7.addOrReplaceChild("cube_r3",
				CubeListBuilder.create().texOffs(98, 51).addBox(-6.5F, -6.5F, -2.5F, 5.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.5F, 15.5F, 0.0F, 0.0F, 0.0F, 0.6109F));

		PartDefinition Leg8 = RotGroup1.addOrReplaceChild("Leg8",
				CubeListBuilder.create().texOffs(0, 50).addBox(-3.0F, -1.0F, -3.0F, 6.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(98, 13).addBox(-9.0F, -2.0F, 0.0F, 8.0F, 17.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 1.0F, 12.0F, 1.5707999F, -1.5707999F, -1.5707999F));

		PartDefinition cube_r4 = Leg8.addOrReplaceChild("cube_r4",
				CubeListBuilder.create().texOffs(98, 51).addBox(-6.5F, -6.5F, -2.5F, 5.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.5F, 15.5F, 0.0F, 0.0F, 0.0F, 0.6109F));

		PartDefinition Leg1 = RotGroup1.addOrReplaceChild("Leg1",
				CubeListBuilder.create().texOffs(0, 50).addBox(-3.0F, -1.0F, -3.0F, 6.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(98, 13).addBox(-9.0F, -2.0F, -1.0F, 8.0F, 17.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(12.0F, 1.0F, -4.0F));

		PartDefinition cube_r5 = Leg1.addOrReplaceChild("cube_r5",
				CubeListBuilder.create().texOffs(98, 51).addBox(-6.5F, -6.5F, -2.5F, 5.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.5F, 15.5F, 0.0F, 0.0F, 0.0F, 0.6109F));

		PartDefinition Leg3 = RotGroup1.addOrReplaceChild("Leg3",
				CubeListBuilder.create().texOffs(0, 50).mirror().addBox(-3.0F, -1.0F, -3.0F, 6.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(98, 13).mirror().addBox(1.0F, -2.0F, -1.0F, 8.0F, 17.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-12.0F, 1.0F, -4.0F));

		PartDefinition cube_r6 = Leg3.addOrReplaceChild("cube_r6",
				CubeListBuilder.create().texOffs(98, 51).mirror().addBox(1.5F, -6.5F, -2.5F, 5.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-0.5F, 15.5F, 0.0F, 0.0F, 0.0F, -0.6109F));

		PartDefinition Leg4 = RotGroup1.addOrReplaceChild("Leg4",
				CubeListBuilder.create().texOffs(0, 50).mirror().addBox(-3.0F, -1.0F, -3.0F, 6.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(98, 13).mirror().addBox(1.0F, -2.0F, -1.0F, 8.0F, 17.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-12.0F, 1.0F, 4.0F));

		PartDefinition cube_r7 = Leg4.addOrReplaceChild("cube_r7",
				CubeListBuilder.create().texOffs(98, 51).mirror().addBox(1.5F, -6.5F, -2.5F, 5.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-0.5F, 15.5F, 0.0F, 0.0F, 0.0F, -0.6109F));

		PartDefinition Leg2 = RotGroup1.addOrReplaceChild("Leg2",
				CubeListBuilder.create().texOffs(0, 50).addBox(-3.0F, -1.0F, -3.0F, 6.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(98, 13).addBox(-9.0F, -2.0F, -1.0F, 8.0F, 17.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(12.0F, 1.0F, 4.0F));

		PartDefinition cube_r8 = Leg2.addOrReplaceChild("cube_r8",
				CubeListBuilder.create().texOffs(98, 51).addBox(-6.5F, -6.5F, -2.5F, 5.0F, 11.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.5F, 15.5F, 0.0F, 0.0F, 0.0F, 0.6109F));

		PartDefinition RotGroup2 = partdefinition.addOrReplaceChild("RotGroup2",
				CubeListBuilder.create().texOffs(144, 5).addBox(-14.0F, -17.0F, -14.0F, 28.0F, 3.0F, 28.0F, new CubeDeformation(0.0F)).texOffs(144, 38).addBox(-14.0F, -25.0F, -14.0F, 28.0F, 4.0F, 28.0F, new CubeDeformation(0.0F)).texOffs(160, 72).addBox(-12.0F, -29.0F, -12.0F, 24.0F, 4.0F, 24.0F, new CubeDeformation(0.0F)).texOffs(129, 82).addBox(-1.0F, -43.0F, -12.0F, 1.0F, 14.0F, 24.0F, new CubeDeformation(0.0F)).texOffs(182, 105).addBox(-12.0F, -43.0F, -1.0F, 24.0F, 14.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 256, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntitySkycrabModelAnimation.ConvertedEntitySkycrabModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Leg5").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg6").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg7").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg8").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.RotGroup1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RotGroup2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
