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

public class ConvertedEntityRavagerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_ravager_model"), "main");
	private final ModelPart LeftLeg;
	private final ModelPart RightLeg;
	private final ModelPart LeftArm;
	private final ModelPart RightArm;
	private final ModelPart Head;
	private final ModelPart SpikedTendril4;
	private final ModelPart SpikedTendril3;
	private final ModelPart SpikedTendril2;
	private final ModelPart SpikedTendril1;
	private final ModelPart HeadBR;
	private final ModelPart HeadTR;
	private final ModelPart HeadTL;
	private final ModelPart HeadBL;
	private final ModelPart Body;
	private final ModelPart Body_r1;

	public ConvertedEntityRavagerModel(ModelPart root) {
		this.root = root;
		this.LeftLeg = root.getChild("LeftLeg");
		this.RightLeg = root.getChild("RightLeg");
		this.LeftArm = root.getChild("LeftArm");
		this.RightArm = root.getChild("RightArm");
		this.Head = root.getChild("Head");
		this.SpikedTendril4 = this.Head.getChild("SpikedTendril4");
		this.SpikedTendril3 = this.Head.getChild("SpikedTendril3");
		this.SpikedTendril2 = this.Head.getChild("SpikedTendril2");
		this.SpikedTendril1 = this.Head.getChild("SpikedTendril1");
		this.HeadBR = this.Head.getChild("HeadBR");
		this.HeadTR = this.Head.getChild("HeadTR");
		this.HeadTL = this.Head.getChild("HeadTL");
		this.HeadBL = this.Head.getChild("HeadBL");
		this.Body = root.getChild("Body");
		this.Body_r1 = this.Body.getChild("Body_r1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition LeftLeg = partdefinition.addOrReplaceChild("LeftLeg",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, 12.0F, 4.0F));

		PartDefinition RightLeg = partdefinition.addOrReplaceChild("RightLeg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 4.0F));

		PartDefinition LeftArm = partdefinition.addOrReplaceChild("LeftArm",
				CubeListBuilder.create().texOffs(40, 16).addBox(-1.0F, 0.0F, -3.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 3.0F, 2.0F));

		PartDefinition RightArm = partdefinition.addOrReplaceChild("RightArm",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-3.0F, -1.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-5.0F, 4.0F, 1.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create(), PartPose.offset(0.0F, -1.0F, 0.0F));

		PartDefinition SpikedTendril4 = Head.addOrReplaceChild("SpikedTendril4",
				CubeListBuilder.create().texOffs(38, 37).addBox(-0.5F, -0.5F, -10.0F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(42, 43).addBox(-0.5F, -1.5F, -7.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -1.5F, -9.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -1.5F, -5.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -0.5F, -6.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -0.5F, -8.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-1.5F, -0.5F, -9.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-1.5F, -0.5F, -7.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-1.5F, -0.5F, -5.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-0.5F, -0.5F, -6.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-0.5F, -0.5F, -8.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -0.5F, -10.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-2.5F, -5.5F, 3.0F));

		PartDefinition SpikedTendril3 = Head.addOrReplaceChild("SpikedTendril3",
				CubeListBuilder.create().texOffs(38, 37).addBox(-0.5F, -0.5F, -10.0F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(42, 43).addBox(-0.5F, -1.5F, -7.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -1.5F, -9.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -1.5F, -5.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -0.5F, -6.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -0.5F, -8.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-1.5F, -0.5F, -9.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-1.5F, -0.5F, -7.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-1.5F, -0.5F, -5.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-0.5F, -0.5F, -6.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-0.5F, -0.5F, -8.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -0.5F, -10.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(2.5F, -5.5F, 3.0F));

		PartDefinition SpikedTendril2 = Head.addOrReplaceChild("SpikedTendril2",
				CubeListBuilder.create().texOffs(38, 37).addBox(-0.5F, -0.5F, -10.0F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(42, 43).addBox(-0.5F, -1.5F, -7.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -1.5F, -9.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -1.5F, -5.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -0.5F, -6.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -0.5F, -8.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-1.5F, -0.5F, -9.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-1.5F, -0.5F, -7.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-1.5F, -0.5F, -5.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-0.5F, -0.5F, -6.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-0.5F, -0.5F, -8.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -0.5F, -10.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(2.5F, -2.5F, 3.0F));

		PartDefinition SpikedTendril1 = Head.addOrReplaceChild("SpikedTendril1",
				CubeListBuilder.create().texOffs(38, 37).addBox(-0.5F, -0.5F, -10.0F, 1.0F, 1.0F, 11.0F, new CubeDeformation(0.0F)).texOffs(42, 43).addBox(-0.5F, -1.5F, -7.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -1.5F, -9.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -1.5F, -5.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -0.5F, -6.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -0.5F, -8.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-1.5F, -0.5F, -9.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-1.5F, -0.5F, -7.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-1.5F, -0.5F, -5.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-0.5F, -0.5F, -6.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 40).addBox(-0.5F, -0.5F, -8.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).texOffs(42, 43).addBox(-0.5F, -0.5F, -10.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-2.5F, -2.5F, 3.0F));

		PartDefinition HeadBR = Head.addOrReplaceChild("HeadBR",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, 0.0F, -12.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, 4.0F));

		PartDefinition HeadTR = Head.addOrReplaceChild("HeadTR",
				CubeListBuilder.create().texOffs(33, 0).addBox(-4.0F, -4.0F, -12.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, 4.0F));

		PartDefinition HeadTL = Head.addOrReplaceChild("HeadTL",
				CubeListBuilder.create().texOffs(33, 0).mirror().addBox(0.0F, -4.0F, -12.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, -4.0F, 4.0F));

		PartDefinition HeadBL = Head.addOrReplaceChild("HeadBL",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(0.0F, 0.0F, -12.0F, 4.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, -4.0F, 4.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(17, 33).addBox(-4.0F, -9.0F, 4.0F, 8.0F, 10.0F, 3.0F, new CubeDeformation(0.2F)).texOffs(16, 47).addBox(-4.0F, 0.0F, 2.0F, 8.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Body_r1 = Body.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, -5.0F, 0.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.2F)), PartPose.offsetAndRotation(0.0F, 7.0F, 0.0F, 0.3491F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityRavagerModelAnimation.ConvertedEntityRavagerModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityRavagerModelAnimation.ConvertedEntityRavagerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.LeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
