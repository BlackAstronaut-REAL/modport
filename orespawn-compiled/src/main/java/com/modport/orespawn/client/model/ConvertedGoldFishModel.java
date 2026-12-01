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

public class ConvertedGoldFishModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_gold_fish_model"), "main");
	private final ModelPart Body;
	private final ModelPart Head;
	private final ModelPart Dorsalfin;
	private final ModelPart Mouth;
	private final ModelPart Jaw;
	private final ModelPart Pectoralfin1;
	private final ModelPart Pectoralfin2;
	private final ModelPart Pectoralfin3;
	private final ModelPart Pectoralfin4;
	private final ModelPart Bottomfin;
	private final ModelPart Tail1;
	private final ModelPart Tail2;
	private final ModelPart Caudalfin1;
	private final ModelPart Caudalfin2;
	private final ModelPart Bottomfin1;
	private final ModelPart Bottomfin2;

	public ConvertedGoldFishModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Head = root.getChild("Head");
		this.Dorsalfin = root.getChild("Dorsalfin");
		this.Mouth = root.getChild("Mouth");
		this.Jaw = root.getChild("Jaw");
		this.Pectoralfin1 = root.getChild("Pectoralfin1");
		this.Pectoralfin2 = root.getChild("Pectoralfin2");
		this.Pectoralfin3 = root.getChild("Pectoralfin3");
		this.Pectoralfin4 = root.getChild("Pectoralfin4");
		this.Bottomfin = root.getChild("Bottomfin");
		this.Tail1 = root.getChild("Tail1");
		this.Tail2 = root.getChild("Tail2");
		this.Caudalfin1 = root.getChild("Caudalfin1");
		this.Caudalfin2 = root.getChild("Caudalfin2");
		this.Bottomfin1 = root.getChild("Bottomfin1");
		this.Bottomfin2 = root.getChild("Bottomfin2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 15).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -5.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 30).addBox(-1.5F, -2.0F, -3.0F, 3.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -5.0F));

		PartDefinition Dorsalfin = partdefinition.addOrReplaceChild("Dorsalfin",
				CubeListBuilder.create().texOffs(29, 0).addBox(0.0F, -6.0F, 0.0F, 0.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -5.0F));

		PartDefinition Mouth = partdefinition.addOrReplaceChild("Mouth",
				CubeListBuilder.create().texOffs(0, 38).addBox(-1.5F, 0.6F, -3.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, -5.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition Jaw = partdefinition.addOrReplaceChild("Jaw",
				CubeListBuilder.create().texOffs(13, 30).addBox(-1.0F, 0.0F, -3.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-0.5F, 15.6000004F, -7.4000001F, -0.2284419F, 0.0F, 0.0F));

		PartDefinition Pectoralfin1 = partdefinition.addOrReplaceChild("Pectoralfin1",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, 0.0F, 0.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 14.0F, -3.0F, -0.2974289F, -0.3346075F, 0.0F));

		PartDefinition Pectoralfin2 = partdefinition.addOrReplaceChild("Pectoralfin2",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, 0.0F, 0.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 14.0F, -3.0F, -0.2974216F, 0.3346145F, 0.0F));

		PartDefinition Pectoralfin3 = partdefinition.addOrReplaceChild("Pectoralfin3",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, 0.0F, 0.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 14.0F, 1.0F, -0.2974289F, -0.3346075F, 0.0F));

		PartDefinition Pectoralfin4 = partdefinition.addOrReplaceChild("Pectoralfin4",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, 0.0F, 0.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 14.0F, 1.0F, -0.2974289F, 0.3346145F, 0.0F));

		PartDefinition Bottomfin = partdefinition.addOrReplaceChild("Bottomfin",
				CubeListBuilder.create().texOffs(20, 8).addBox(0.0F, 2.0F, 6.0F, 0.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -5.0F));

		PartDefinition Tail1 = partdefinition.addOrReplaceChild("Tail1",
				CubeListBuilder.create().texOffs(29, 15).addBox(-1.5F, -2.0F, 0.0F, 3.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, 5.0F));

		PartDefinition Tail2 = partdefinition.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(0, 8).addBox(-1.0F, -1.5F, 6.0F, 2.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, 5.0F));

		PartDefinition Caudalfin1 = partdefinition.addOrReplaceChild("Caudalfin1",
				CubeListBuilder.create().texOffs(13, 35).addBox(-0.5F, 5.5F, 6.0F, 1.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, 5.0F, 0.8179294F, 0.0F, 0.0F));

		PartDefinition Caudalfin2 = partdefinition.addOrReplaceChild("Caudalfin2",
				CubeListBuilder.create().texOffs(15, 35).addBox(-0.5F, 5.5F, 6.0F, 1.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, 5.0F, 0.8179294F, 0.0F, 0.0F));

		PartDefinition Bottomfin1 = partdefinition.addOrReplaceChild("Bottomfin1",
				CubeListBuilder.create().texOffs(20, 0).addBox(-1.0F, 2.0F, 1.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, -5.0F, 0.2974289F, 0.0F, 0.3346145F));

		PartDefinition Bottomfin2 = partdefinition.addOrReplaceChild("Bottomfin2",
				CubeListBuilder.create().texOffs(20, 0).addBox(1.0F, 2.0F, 1.0F, 0.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, -5.0F, 0.2974289F, 0.0F, -0.3346075F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedGoldFishModelAnimation.ConvertedGoldFishModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("Tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Dorsalfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Mouth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Pectoralfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Pectoralfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Pectoralfin3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Pectoralfin4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Bottomfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Caudalfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Caudalfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Bottomfin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Bottomfin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
