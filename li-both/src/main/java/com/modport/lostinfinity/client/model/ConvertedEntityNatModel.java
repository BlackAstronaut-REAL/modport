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

public class ConvertedEntityNatModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_nat_model"), "main");
	private final ModelPart Body;
	private final ModelPart WingL;
	private final ModelPart WingL2;
	private final ModelPart WingR;
	private final ModelPart WingR2;
	private final ModelPart Leg1;
	private final ModelPart Leg2;

	public ConvertedEntityNatModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.WingL = this.Body.getChild("WingL");
		this.WingL2 = this.Body.getChild("WingL2");
		this.WingR = this.Body.getChild("WingR");
		this.WingR2 = this.Body.getChild("WingR2");
		this.Leg1 = this.Body.getChild("Leg1");
		this.Leg2 = this.Body.getChild("Leg2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 36).addBox(-7.0F, -15.0F, -7.0F, 14.0F, 14.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(38, 10).addBox(7.0F, -14.0F, -6.0F, 1.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(38, 10).mirror().addBox(-8.0F, -14.0F, -6.0F, 1.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(1, 23).addBox(-6.0F, -16.0F, -6.0F, 12.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(9, 10).addBox(-6.0F, -14.0F, -8.0F, 12.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(9, 10).addBox(-6.0F, -14.0F, 7.0F, 12.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 0.0F));

		PartDefinition WingL = Body.addOrReplaceChild("WingL",
				CubeListBuilder.create().texOffs(8, 0).addBox(-1.0F, -0.5F, -4.0F, 20.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -12.5F, 4.0F, 0.0F, -0.7854F, 0.0F));

		PartDefinition WingL2 = Body.addOrReplaceChild("WingL2",
				CubeListBuilder.create().texOffs(8, 0).addBox(-1.0F, -0.5F, -4.0F, 20.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -3.5F, 4.0F, 0.0F, -0.7854F, 0.0F));

		PartDefinition WingR = Body.addOrReplaceChild("WingR",
				CubeListBuilder.create().texOffs(8, 0).mirror().addBox(-19.0F, -0.5F, -4.0F, 20.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-6.0F, -12.5F, 4.0F, 0.0F, 0.7854F, 0.0F));

		PartDefinition WingR2 = Body.addOrReplaceChild("WingR2",
				CubeListBuilder.create().texOffs(8, 0).mirror().addBox(-19.0F, -0.5F, -4.0F, 20.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-6.0F, -3.5F, 4.0F, 0.0F, 0.7854F, 0.0F));

		PartDefinition Leg1 = Body.addOrReplaceChild("Leg1",
				CubeListBuilder.create().texOffs(0, 8).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 24.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -2.0F, 0.0F));

		PartDefinition Leg2 = Body.addOrReplaceChild("Leg2",
				CubeListBuilder.create().texOffs(0, 8).mirror().addBox(-1.0F, 0.0F, -1.0F, 2.0F, 24.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-5.0F, -2.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityNatModelAnimation.ConvertedEntityNatModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
