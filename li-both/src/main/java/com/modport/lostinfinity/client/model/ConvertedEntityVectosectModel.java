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

public class ConvertedEntityVectosectModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_vectosect_model"), "main");
	private final ModelPart Body;
	private final ModelPart leg1;
	private final ModelPart cube_r1;
	private final ModelPart leg2;
	private final ModelPart cube_r2;
	private final ModelPart leg3;
	private final ModelPart cube_r3;
	private final ModelPart leg4;
	private final ModelPart cube_r4;
	private final ModelPart bubble;

	public ConvertedEntityVectosectModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.leg1 = this.Body.getChild("leg1");
		this.cube_r1 = this.leg1.getChild("cube_r1");
		this.leg2 = this.Body.getChild("leg2");
		this.cube_r2 = this.leg2.getChild("cube_r2");
		this.leg3 = this.Body.getChild("leg3");
		this.cube_r3 = this.leg3.getChild("cube_r3");
		this.leg4 = this.Body.getChild("leg4");
		this.cube_r4 = this.leg4.getChild("cube_r4");
		this.bubble = root.getChild("bubble");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, 5.0F, -8.0F, 16.0F, 2.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 19).addBox(-8.0F, 3.0F, -8.0F, 16.0F, 3.0F, 16.0F, new CubeDeformation(-0.2F)).texOffs(0, 19).addBox(-8.0F, 1.0F, -8.0F, 16.0F, 3.0F, 16.0F, new CubeDeformation(-0.6F)), PartPose.offset(0.0F, 7.0F, 0.0F));

		PartDefinition leg1 = Body.addOrReplaceChild("leg1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, -6.0F));

		PartDefinition cube_r1 = leg1.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(7, 7).addBox(-1.0F, 4.0F, -2.5F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition leg2 = Body.addOrReplaceChild("leg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 7.0F, 6.0F));

		PartDefinition cube_r2 = leg2.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(7, 7).addBox(-1.0F, 4.0F, 0.5F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition leg3 = Body.addOrReplaceChild("leg3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 7.0F, 0.0F));

		PartDefinition cube_r3 = leg3.addOrReplaceChild("cube_r3",
				CubeListBuilder.create().texOffs(7, 7).addBox(0.5F, 4.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition leg4 = Body.addOrReplaceChild("leg4",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, 7.0F, 0.0F));

		PartDefinition cube_r4 = leg4.addOrReplaceChild("cube_r4",
				CubeListBuilder.create().texOffs(7, 7).addBox(-2.5F, 4.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.3491F));

		PartDefinition bubble = partdefinition.addOrReplaceChild("bubble",
				CubeListBuilder.create().texOffs(0, 39).addBox(-5.0F, 7.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityVectosectModelAnimation.ConvertedEntityVectosectModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bubble.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
