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

public class ConvertedEntitySpectreModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_spectre_model"), "main");
	private final ModelPart Head;
	private final ModelPart Body;
	private final ModelPart BodyBlock_r1;
	private final ModelPart RightArm;
	private final ModelPart RArm3_r1;
	private final ModelPart RArm2_r1;
	private final ModelPart LeftArm;
	private final ModelPart LArm3_r1;
	private final ModelPart LArm2_r1;
	private final ModelPart WingR;
	private final ModelPart wingr3_r1;
	private final ModelPart wingr2_r1;
	private final ModelPart WingL;
	private final ModelPart wingl3_r1;
	private final ModelPart wingl2_r1;

	public ConvertedEntitySpectreModel(ModelPart root) {
		this.root = root;
		this.Head = root.getChild("Head");
		this.Body = root.getChild("Body");
		this.BodyBlock_r1 = this.Body.getChild("BodyBlock_r1");
		this.RightArm = root.getChild("RightArm");
		this.RArm3_r1 = this.RightArm.getChild("RArm3_r1");
		this.RArm2_r1 = this.RightArm.getChild("RArm2_r1");
		this.LeftArm = root.getChild("LeftArm");
		this.LArm3_r1 = this.LeftArm.getChild("LArm3_r1");
		this.LArm2_r1 = this.LeftArm.getChild("LArm2_r1");
		this.WingR = root.getChild("WingR");
		this.wingr3_r1 = this.WingR.getChild("wingr3_r1");
		this.wingr2_r1 = this.WingR.getChild("wingr2_r1");
		this.WingL = root.getChild("WingL");
		this.wingl3_r1 = this.WingL.getChild("wingl3_r1");
		this.wingl2_r1 = this.WingL.getChild("wingl2_r1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(32, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.4F)), PartPose.offset(0.0F, 5.0F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create(), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition BodyBlock_r1 = Body.addOrReplaceChild("BodyBlock_r1",
				CubeListBuilder.create().texOffs(33, 18).addBox(-5.0F, -11.0F, 0.0F, 10.0F, 18.0F, 6.0F, new CubeDeformation(0.4F)).texOffs(69, 0).addBox(-2.5F, -7.5F, 7.0F, 4.0F, 12.0F, 2.0F, new CubeDeformation(0.4F)).texOffs(33, 18).addBox(-5.0F, -11.0F, 0.0F, 10.0F, 18.0F, 6.0F, new CubeDeformation(0.4F)).texOffs(0, 18).addBox(-5.0F, -11.0F, 0.0F, 10.0F, 18.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition RightArm = partdefinition.addOrReplaceChild("RightArm",
				CubeListBuilder.create().texOffs(0, 51).addBox(-2.0F, -2.0F, -6.5F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, 7.0F, 1.5F));

		PartDefinition RArm3_r1 = RightArm.addOrReplaceChild("RArm3_r1",
				CubeListBuilder.create().texOffs(42, 51).addBox(-2.0F, -1.3873F, -2.5F, 4.0F, 4.0F, 5.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.8873F, -11.9091F, 0.3491F, 0.0F, 0.0F));

		PartDefinition RArm2_r1 = RightArm.addOrReplaceChild("RArm2_r1",
				CubeListBuilder.create().texOffs(23, 51).addBox(-2.0F, -1.5F, -1.5F, 4.0F, 4.0F, 5.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(0.0F, 0.0F, -9.0F, 0.1309F, 0.0F, 0.0F));

		PartDefinition LeftArm = partdefinition.addOrReplaceChild("LeftArm",
				CubeListBuilder.create().texOffs(0, 51).addBox(-2.0F, -2.0F, -6.5F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, 7.0F, 1.5F));

		PartDefinition LArm3_r1 = LeftArm.addOrReplaceChild("LArm3_r1",
				CubeListBuilder.create().texOffs(42, 51).addBox(-2.0F, -1.3873F, -2.5F, 4.0F, 4.0F, 5.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.8873F, -11.9091F, 0.3491F, 0.0F, 0.0F));

		PartDefinition LArm2_r1 = LeftArm.addOrReplaceChild("LArm2_r1",
				CubeListBuilder.create().texOffs(23, 51).addBox(-2.0F, -1.5F, -1.5F, 4.0F, 4.0F, 5.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(0.0F, 0.0F, -9.0F, 0.1309F, 0.0F, 0.0F));

		PartDefinition WingR = partdefinition.addOrReplaceChild("WingR",
				CubeListBuilder.create().texOffs(96, 49).addBox(-0.5F, -0.5F, -1.0F, 1.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(68, 39).addBox(0.0F, 0.5F, -1.0F, 1.0F, 11.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, 6.5F, 7.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition wingr3_r1 = WingR.addOrReplaceChild("wingr3_r1",
				CubeListBuilder.create().texOffs(98, 51).addBox(1.5F, 5.5F, -1.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 0.0F, 2.0F, -0.5236F, 0.0F, 0.0F));

		PartDefinition wingr2_r1 = WingR.addOrReplaceChild("wingr2_r1",
				CubeListBuilder.create().texOffs(96, 49).addBox(1.5F, 2.5F, -3.0F, 1.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 0.0F, 2.0F, -0.2618F, 0.0F, 0.0F));

		PartDefinition WingL = partdefinition.addOrReplaceChild("WingL",
				CubeListBuilder.create().texOffs(96, 49).mirror().addBox(-0.5F, -0.5F, -1.0F, 1.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(68, 39).mirror().addBox(-1.0F, 0.5F, -1.0F, 1.0F, 11.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.5F, 6.5F, 7.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition wingl3_r1 = WingL.addOrReplaceChild("wingl3_r1",
				CubeListBuilder.create().texOffs(98, 51).mirror().addBox(-3.5F, 5.5F, -1.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(3.0F, 0.0F, 2.0F, -0.5236F, 0.0F, 0.0F));

		PartDefinition wingl2_r1 = WingL.addOrReplaceChild("wingl2_r1",
				CubeListBuilder.create().texOffs(96, 49).mirror().addBox(-3.5F, 2.5F, -3.0F, 1.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(3.0F, 0.0F, 2.0F, -0.2618F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntitySpectreModelAnimation.ConvertedEntitySpectreModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("RightArm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("LeftArm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.WingL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
