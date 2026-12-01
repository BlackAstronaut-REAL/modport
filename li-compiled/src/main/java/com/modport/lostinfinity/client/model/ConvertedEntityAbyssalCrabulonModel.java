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

public class ConvertedEntityAbyssalCrabulonModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_abyssal_crabulon_model"), "main");
	private final ModelPart GlowOrb;
	private final ModelPart Body;
	private final ModelPart Leg1;
	private final ModelPart Leg1Sub;
	private final ModelPart Leg1Sub2;
	private final ModelPart Leg3;
	private final ModelPart Leg1Sub5;
	private final ModelPart Leg1Sub6;
	private final ModelPart Leg8;
	private final ModelPart Leg1Sub15;
	private final ModelPart Leg1Sub16;
	private final ModelPart Leg7;
	private final ModelPart Leg1Sub13;
	private final ModelPart Leg1Sub14;
	private final ModelPart Leg2;
	private final ModelPart Leg1Sub3;
	private final ModelPart Leg1Sub4;
	private final ModelPart Leg4;
	private final ModelPart Leg1Sub7;
	private final ModelPart Leg1Sub8;
	private final ModelPart Leg5;
	private final ModelPart Leg1Sub9;
	private final ModelPart Leg1Sub10;
	private final ModelPart Leg6;
	private final ModelPart Leg1Sub11;
	private final ModelPart Leg1Sub12;

	public ConvertedEntityAbyssalCrabulonModel(ModelPart root) {
		this.root = root;
		this.GlowOrb = root.getChild("GlowOrb");
		this.Body = root.getChild("Body");
		this.Leg1 = this.Body.getChild("Leg1");
		this.Leg1Sub = this.Leg1.getChild("Leg1Sub");
		this.Leg1Sub2 = this.Leg1Sub.getChild("Leg1Sub2");
		this.Leg3 = this.Body.getChild("Leg3");
		this.Leg1Sub5 = this.Leg3.getChild("Leg1Sub5");
		this.Leg1Sub6 = this.Leg1Sub5.getChild("Leg1Sub6");
		this.Leg8 = this.Body.getChild("Leg8");
		this.Leg1Sub15 = this.Leg8.getChild("Leg1Sub15");
		this.Leg1Sub16 = this.Leg1Sub15.getChild("Leg1Sub16");
		this.Leg7 = this.Body.getChild("Leg7");
		this.Leg1Sub13 = this.Leg7.getChild("Leg1Sub13");
		this.Leg1Sub14 = this.Leg1Sub13.getChild("Leg1Sub14");
		this.Leg2 = this.Body.getChild("Leg2");
		this.Leg1Sub3 = this.Leg2.getChild("Leg1Sub3");
		this.Leg1Sub4 = this.Leg1Sub3.getChild("Leg1Sub4");
		this.Leg4 = this.Body.getChild("Leg4");
		this.Leg1Sub7 = this.Leg4.getChild("Leg1Sub7");
		this.Leg1Sub8 = this.Leg1Sub7.getChild("Leg1Sub8");
		this.Leg5 = this.Body.getChild("Leg5");
		this.Leg1Sub9 = this.Leg5.getChild("Leg1Sub9");
		this.Leg1Sub10 = this.Leg1Sub9.getChild("Leg1Sub10");
		this.Leg6 = this.Body.getChild("Leg6");
		this.Leg1Sub11 = this.Leg6.getChild("Leg1Sub11");
		this.Leg1Sub12 = this.Leg1Sub11.getChild("Leg1Sub12");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition GlowOrb = partdefinition.addOrReplaceChild("GlowOrb",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, 9.0F, -8.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -19.0F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(80, 49).addBox(-6.0F, -11.0F, -6.0F, 12.0F, 3.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(71, 49).addBox(1.0F, -26.0F, -2.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(71, 49).addBox(-6.0F, -21.0F, -2.0F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(50, 47).addBox(-5.0F, -16.0F, -1.0F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(2, 42).addBox(2.0F, -21.0F, -1.0F, 3.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(-8.0F, -8.0F, -8.0F, 16.0F, 8.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition Leg1 = Body.addOrReplaceChild("Leg1",
				CubeListBuilder.create().texOffs(92, 6).addBox(-4.0F, -2.0F, -10.0F, 8.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, -7.0F));

		PartDefinition Leg1Sub = Leg1.addOrReplaceChild("Leg1Sub",
				CubeListBuilder.create().texOffs(71, 21).addBox(-1.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)).texOffs(71, 21).addBox(-6.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(2.5F, 0.5F, -10.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Leg1Sub2 = Leg1Sub.addOrReplaceChild("Leg1Sub2",
				CubeListBuilder.create().texOffs(102, 23).addBox(-1.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)).texOffs(102, 23).addBox(-6.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.5F, -9.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition Leg3 = Body.addOrReplaceChild("Leg3",
				CubeListBuilder.create().texOffs(92, 6).addBox(-4.0F, -2.0F, -10.0F, 8.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -3.0F, 1.0F, 0.0F, -1.5707999F, 0.0F));

		PartDefinition Leg1Sub5 = Leg3.addOrReplaceChild("Leg1Sub5",
				CubeListBuilder.create().texOffs(71, 21).addBox(-1.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)).texOffs(71, 21).addBox(-6.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(2.5F, 0.5F, -10.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Leg1Sub6 = Leg1Sub5.addOrReplaceChild("Leg1Sub6",
				CubeListBuilder.create().texOffs(102, 23).addBox(-1.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)).texOffs(102, 23).addBox(-6.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.5F, -9.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition Leg8 = Body.addOrReplaceChild("Leg8",
				CubeListBuilder.create().texOffs(92, 6).addBox(-4.0F, -2.0F, -10.0F, 8.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -3.0F, 1.0F, 0.0F, 1.5707999F, 0.0F));

		PartDefinition Leg1Sub15 = Leg8.addOrReplaceChild("Leg1Sub15",
				CubeListBuilder.create().texOffs(71, 21).addBox(-1.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)).texOffs(71, 21).addBox(-6.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(2.5F, 0.5F, -10.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Leg1Sub16 = Leg1Sub15.addOrReplaceChild("Leg1Sub16",
				CubeListBuilder.create().texOffs(102, 23).addBox(-1.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)).texOffs(102, 23).addBox(-6.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.5F, -9.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition Leg7 = Body.addOrReplaceChild("Leg7",
				CubeListBuilder.create().texOffs(92, 6).addBox(-4.0F, -2.0F, -10.0F, 8.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -3.0F, 7.0F, 0.0F, 3.1415999F, 0.0F));

		PartDefinition Leg1Sub13 = Leg7.addOrReplaceChild("Leg1Sub13",
				CubeListBuilder.create().texOffs(71, 21).addBox(-1.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)).texOffs(71, 21).addBox(-6.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(2.5F, 0.5F, -10.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Leg1Sub14 = Leg1Sub13.addOrReplaceChild("Leg1Sub14",
				CubeListBuilder.create().texOffs(102, 23).addBox(-1.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)).texOffs(102, 23).addBox(-6.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.5F, -9.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition Leg2 = Body.addOrReplaceChild("Leg2",
				CubeListBuilder.create().texOffs(92, 6).addBox(-4.0F, -2.0F, -10.0F, 8.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -4.0F, -5.0F, 0.0F, -0.7854F, 0.0F));

		PartDefinition Leg1Sub3 = Leg2.addOrReplaceChild("Leg1Sub3",
				CubeListBuilder.create().texOffs(71, 21).addBox(-1.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)).texOffs(71, 21).addBox(-6.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(2.5F, 0.5F, -10.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Leg1Sub4 = Leg1Sub3.addOrReplaceChild("Leg1Sub4",
				CubeListBuilder.create().texOffs(102, 23).addBox(-1.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)).texOffs(102, 23).addBox(-6.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.5F, -9.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition Leg4 = Body.addOrReplaceChild("Leg4",
				CubeListBuilder.create().texOffs(92, 6).addBox(-4.0F, -2.0F, -10.0F, 8.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -4.0F, 5.0F, 0.0F, -2.3562F, 0.0F));

		PartDefinition Leg1Sub7 = Leg4.addOrReplaceChild("Leg1Sub7",
				CubeListBuilder.create().texOffs(71, 21).addBox(-1.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)).texOffs(71, 21).addBox(-6.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(2.5F, 0.5F, -10.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Leg1Sub8 = Leg1Sub7.addOrReplaceChild("Leg1Sub8",
				CubeListBuilder.create().texOffs(102, 23).addBox(-1.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)).texOffs(102, 23).addBox(-6.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.5F, -9.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition Leg5 = Body.addOrReplaceChild("Leg5",
				CubeListBuilder.create().texOffs(92, 6).addBox(-4.0F, -2.0F, -10.0F, 8.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, -4.0F, 5.0F, 0.0F, 2.3562F, 0.0F));

		PartDefinition Leg1Sub9 = Leg5.addOrReplaceChild("Leg1Sub9",
				CubeListBuilder.create().texOffs(71, 21).addBox(-1.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)).texOffs(71, 21).addBox(-6.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(2.5F, 0.5F, -10.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Leg1Sub10 = Leg1Sub9.addOrReplaceChild("Leg1Sub10",
				CubeListBuilder.create().texOffs(102, 23).addBox(-1.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)).texOffs(102, 23).addBox(-6.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.5F, -9.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition Leg6 = Body.addOrReplaceChild("Leg6",
				CubeListBuilder.create().texOffs(92, 6).addBox(-4.0F, -2.0F, -10.0F, 8.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, -4.0F, -5.0F, 0.0F, 0.7854F, 0.0F));

		PartDefinition Leg1Sub11 = Leg6.addOrReplaceChild("Leg1Sub11",
				CubeListBuilder.create().texOffs(71, 21).addBox(-1.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)).texOffs(71, 21).addBox(-6.5F, -1.5F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(2.5F, 0.5F, -10.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Leg1Sub12 = Leg1Sub11.addOrReplaceChild("Leg1Sub12",
				CubeListBuilder.create().texOffs(102, 23).addBox(-1.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)).texOffs(102, 23).addBox(-6.5F, -2.0F, -9.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.5F, -9.0F, 0.4363F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityAbyssalCrabulonModelAnimation.ConvertedEntityAbyssalCrabulonModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg8").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg7").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg5").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg6").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.GlowOrb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
