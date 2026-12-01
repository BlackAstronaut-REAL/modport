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

public class ConvertedEntityNebulaGruntModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_nebula_grunt_model"), "main");
	private final ModelPart GlowOrb;
	private final ModelPart Body;
	private final ModelPart Tendril1;
	private final ModelPart Tendril2;
	private final ModelPart Tendril3;
	private final ModelPart Tendril4;
	private final ModelPart Leg1;
	private final ModelPart Leg1P2;
	private final ModelPart Leg1P3;
	private final ModelPart Leg3;
	private final ModelPart Leg3P2;
	private final ModelPart Leg3P3;
	private final ModelPart Leg2;
	private final ModelPart Leg2P2;
	private final ModelPart Leg2P3;
	private final ModelPart Leg4;
	private final ModelPart Leg4P2;
	private final ModelPart Leg4P3;

	public ConvertedEntityNebulaGruntModel(ModelPart root) {
		this.root = root;
		this.GlowOrb = root.getChild("GlowOrb");
		this.Body = root.getChild("Body");
		this.Tendril1 = this.Body.getChild("Tendril1");
		this.Tendril2 = this.Body.getChild("Tendril2");
		this.Tendril3 = this.Body.getChild("Tendril3");
		this.Tendril4 = this.Body.getChild("Tendril4");
		this.Leg1 = this.Body.getChild("Leg1");
		this.Leg1P2 = this.Leg1.getChild("Leg1P2");
		this.Leg1P3 = this.Leg1P2.getChild("Leg1P3");
		this.Leg3 = this.Body.getChild("Leg3");
		this.Leg3P2 = this.Leg3.getChild("Leg3P2");
		this.Leg3P3 = this.Leg3P2.getChild("Leg3P3");
		this.Leg2 = this.Body.getChild("Leg2");
		this.Leg2P2 = this.Leg2.getChild("Leg2P2");
		this.Leg2P3 = this.Leg2P2.getChild("Leg2P3");
		this.Leg4 = this.Body.getChild("Leg4");
		this.Leg4P2 = this.Leg4.getChild("Leg4P2");
		this.Leg4P3 = this.Leg4P2.getChild("Leg4P3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition GlowOrb = partdefinition.addOrReplaceChild("GlowOrb",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -8.0F, -8.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -19.0F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(80, 49).addBox(-6.0F, -28.0F, -6.0F, 12.0F, 3.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(-8.0F, -25.0F, -8.0F, 16.0F, 8.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition Tendril1 = Body.addOrReplaceChild("Tendril1",
				CubeListBuilder.create().texOffs(70, 14).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(68, 4).addBox(-1.5F, 16.0F, -1.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -18.0F, -6.0F));

		PartDefinition Tendril2 = Body.addOrReplaceChild("Tendril2",
				CubeListBuilder.create().texOffs(70, 14).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(68, 4).addBox(-1.5F, 16.0F, -1.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, -18.0F, 0.0F));

		PartDefinition Tendril3 = Body.addOrReplaceChild("Tendril3",
				CubeListBuilder.create().texOffs(70, 14).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(68, 4).addBox(-1.5F, 16.0F, -1.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -18.0F, 6.0F));

		PartDefinition Tendril4 = Body.addOrReplaceChild("Tendril4",
				CubeListBuilder.create().texOffs(70, 14).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(68, 4).addBox(-1.5F, 16.0F, -1.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, -18.0F, 0.0F));

		PartDefinition Leg1 = Body.addOrReplaceChild("Leg1",
				CubeListBuilder.create().texOffs(88, 2).addBox(0.0F, -2.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, -20.0F, 0.0F));

		PartDefinition Leg1P2 = Leg1.addOrReplaceChild("Leg1P2",
				CubeListBuilder.create().texOffs(88, 18).addBox(-1.0F, -2.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(10.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg1P3 = Leg1P2.addOrReplaceChild("Leg1P3",
				CubeListBuilder.create().texOffs(88, 34).addBox(-1.0F, -2.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(9.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg3 = Body.addOrReplaceChild("Leg3",
				CubeListBuilder.create().texOffs(88, 2).addBox(0.0F, -2.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -20.0F, 0.0F, 0.0F, 3.1415999F, 0.0F));

		PartDefinition Leg3P2 = Leg3.addOrReplaceChild("Leg3P2",
				CubeListBuilder.create().texOffs(88, 18).addBox(-1.0F, -2.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(10.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg3P3 = Leg3P2.addOrReplaceChild("Leg3P3",
				CubeListBuilder.create().texOffs(88, 34).addBox(-1.0F, -2.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(9.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg2 = Body.addOrReplaceChild("Leg2",
				CubeListBuilder.create().texOffs(88, 2).addBox(0.0F, -2.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -20.0F, 8.0F, 0.0F, -1.5707999F, 0.0F));

		PartDefinition Leg2P2 = Leg2.addOrReplaceChild("Leg2P2",
				CubeListBuilder.create().texOffs(88, 18).addBox(-1.0F, -2.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(10.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg2P3 = Leg2P2.addOrReplaceChild("Leg2P3",
				CubeListBuilder.create().texOffs(88, 34).addBox(-1.0F, -2.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(9.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg4 = Body.addOrReplaceChild("Leg4",
				CubeListBuilder.create().texOffs(88, 2).addBox(0.0F, -2.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -20.0F, -8.0F, 0.0F, 1.5707999F, 0.0F));

		PartDefinition Leg4P2 = Leg4.addOrReplaceChild("Leg4P2",
				CubeListBuilder.create().texOffs(88, 18).addBox(-1.0F, -2.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(10.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg4P3 = Leg4P2.addOrReplaceChild("Leg4P3",
				CubeListBuilder.create().texOffs(88, 34).addBox(-1.0F, -2.0F, -5.0F, 10.0F, 4.0F, 10.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(9.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityNebulaGruntModelAnimation.ConvertedEntityNebulaGruntModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.GlowOrb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
