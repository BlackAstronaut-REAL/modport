package com.modport.orespawn.client.model;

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
import com.modport.orespawn.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedTerribleTerrorModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_terrible_terror_model"), "main");
	private final ModelPart Horn1;
	private final ModelPart Horn2;
	private final ModelPart Snout;
	private final ModelPart Head;
	private final ModelPart Jaw;
	private final ModelPart Neck;
	private final ModelPart Body;
	private final ModelPart Wing1;
	private final ModelPart Wing2;
	private final ModelPart Tail1;
	private final ModelPart Tail2;
	private final ModelPart Tail3;
	private final ModelPart Tail4;
	private final ModelPart FL11;
	private final ModelPart FL12;
	private final ModelPart FL21;
	private final ModelPart FL22;
	private final ModelPart BL21;
	private final ModelPart BL22;
	private final ModelPart BL11;
	private final ModelPart BL12;

	public ConvertedTerribleTerrorModel(ModelPart root) {
		this.root = root;
		this.Horn1 = root.getChild("Horn1");
		this.Horn2 = root.getChild("Horn2");
		this.Snout = root.getChild("Snout");
		this.Head = root.getChild("Head");
		this.Jaw = root.getChild("Jaw");
		this.Neck = root.getChild("Neck");
		this.Body = root.getChild("Body");
		this.Wing1 = root.getChild("Wing1");
		this.Wing2 = root.getChild("Wing2");
		this.Tail1 = root.getChild("Tail1");
		this.Tail2 = root.getChild("Tail2");
		this.Tail3 = root.getChild("Tail3");
		this.Tail4 = root.getChild("Tail4");
		this.FL11 = root.getChild("FL11");
		this.FL12 = root.getChild("FL12");
		this.FL21 = root.getChild("FL21");
		this.FL22 = root.getChild("FL22");
		this.BL21 = root.getChild("BL21");
		this.BL22 = root.getChild("BL22");
		this.BL11 = root.getChild("BL11");
		this.BL12 = root.getChild("BL12");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Horn1 = partdefinition.addOrReplaceChild("Horn1",
				CubeListBuilder.create().texOffs(90, 0).addBox(1.0F, -4.0F, 0.0F, 0.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, -6.0F));

		PartDefinition Horn2 = partdefinition.addOrReplaceChild("Horn2",
				CubeListBuilder.create().texOffs(102, 0).addBox(-1.0F, -4.0F, 0.0F, 0.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, -6.0F));

		PartDefinition Snout = partdefinition.addOrReplaceChild("Snout",
				CubeListBuilder.create().texOffs(64, 0).addBox(-2.0F, -1.0F, -4.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, -6.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(41, 0).addBox(-2.0F, -2.0F, -2.0F, 4.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, -6.0F));

		PartDefinition Jaw = partdefinition.addOrReplaceChild("Jaw",
				CubeListBuilder.create().texOffs(42, 5).addBox(-2.0F, 0.0F, -4.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, -6.0F));

		PartDefinition Neck = partdefinition.addOrReplaceChild("Neck",
				CubeListBuilder.create().texOffs(30, 0).addBox(0.0F, 0.0F, 0.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 18.0F, -2.0F, -2.0820019F, 0.0F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(38, 16).addBox(0.0F, 0.0F, 0.0F, 2.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 17.0F, -4.0F));

		PartDefinition Wing1 = partdefinition.addOrReplaceChild("Wing1",
				CubeListBuilder.create().texOffs(36, 37).addBox(0.0F, 0.0F, 0.0F, 0.0F, 11.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 18.0F, -1.0F, -0.3490659F, 0.0F, -2.356194F));

		PartDefinition Wing2 = partdefinition.addOrReplaceChild("Wing2",
				CubeListBuilder.create().texOffs(0, 37).addBox(0.0F, 0.0F, 0.0F, 0.0F, 11.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 18.0F, -1.0F, -0.3490659F, 0.0F, 2.356194F));

		PartDefinition Tail1 = partdefinition.addOrReplaceChild("Tail1",
				CubeListBuilder.create().texOffs(14, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, 17.0F, 6.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition Tail2 = partdefinition.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(14, 8).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.5F, 20.0F, 11.0F));

		PartDefinition Tail3 = partdefinition.addOrReplaceChild("Tail3",
				CubeListBuilder.create().texOffs(17, 16).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, 20.0F, 17.0F, 0.0F, -0.6320364F, 0.0F));

		PartDefinition Tail4 = partdefinition.addOrReplaceChild("Tail4",
				CubeListBuilder.create().texOffs(16, 23).addBox(-1.0F, 0.5F, 4.0F, 3.0F, 0.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, 20.0F, 17.0F, 0.0F, -0.6320364F, 0.0F));

		PartDefinition FL11 = partdefinition.addOrReplaceChild("FL11",
				CubeListBuilder.create().texOffs(0, 9).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 19.0F, -4.0F, 0.3490659F, 0.0F, 0.1745329F));

		PartDefinition FL12 = partdefinition.addOrReplaceChild("FL12",
				CubeListBuilder.create().texOffs(0, 13).addBox(-0.5F, 1.0F, 1.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 19.0F, -4.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition FL21 = partdefinition.addOrReplaceChild("FL21",
				CubeListBuilder.create().texOffs(5, 9).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 19.0F, -4.0F, 0.3490659F, 0.0F, -0.1745329F));

		PartDefinition FL22 = partdefinition.addOrReplaceChild("FL22",
				CubeListBuilder.create().texOffs(5, 13).addBox(0.5F, 1.0F, 1.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 19.0F, -4.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition BL21 = partdefinition.addOrReplaceChild("BL21",
				CubeListBuilder.create().texOffs(0, 18).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 18.0F, 4.0F, -0.3490659F, 0.0F, -0.1745329F));

		PartDefinition BL22 = partdefinition.addOrReplaceChild("BL22",
				CubeListBuilder.create().texOffs(0, 22).addBox(0.5F, 2.0F, -1.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 18.0F, 4.0F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition BL11 = partdefinition.addOrReplaceChild("BL11",
				CubeListBuilder.create().texOffs(5, 18).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 18.0F, 4.0F, -0.3490659F, 0.0F, 0.1745329F));

		PartDefinition BL12 = partdefinition.addOrReplaceChild("BL12",
				CubeListBuilder.create().texOffs(5, 22).addBox(-0.5F, 2.0F, -1.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 18.0F, 4.0F, 0.1745329F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 119, 72);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedTerribleTerrorModelAnimation.ConvertedTerribleTerrorModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("Tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail3").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail4").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Horn1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Horn2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Snout.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Wing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Wing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FL11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FL12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FL21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FL22.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BL21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BL22.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BL11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BL12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
