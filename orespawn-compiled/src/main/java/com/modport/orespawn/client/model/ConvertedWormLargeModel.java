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

public class ConvertedWormLargeModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_worm_large_model"), "main");
	private final ModelPart head1;
	private final ModelPart head2;
	private final ModelPart head3;
	private final ModelPart head4;
	private final ModelPart head5;
	private final ModelPart neck1;
	private final ModelPart neck4;
	private final ModelPart neck5;
	private final ModelPart neck2;
	private final ModelPart neck3;
	private final ModelPart tail1;
	private final ModelPart tailtip;
	private final ModelPart tail2;
	private final ModelPart tail3;
	private final ModelPart tail4;
	private final ModelPart tooth1;
	private final ModelPart tooth2;
	private final ModelPart tooth3;
	private final ModelPart tooth4;
	private final ModelPart tooth5;
	private final ModelPart tooth6;
	private final ModelPart tooth7;
	private final ModelPart tooth8;

	public ConvertedWormLargeModel(ModelPart root) {
		this.root = root;
		this.head1 = root.getChild("head1");
		this.head2 = root.getChild("head2");
		this.head3 = root.getChild("head3");
		this.head4 = root.getChild("head4");
		this.head5 = root.getChild("head5");
		this.neck1 = root.getChild("neck1");
		this.neck4 = root.getChild("neck4");
		this.neck5 = root.getChild("neck5");
		this.neck2 = root.getChild("neck2");
		this.neck3 = root.getChild("neck3");
		this.tail1 = root.getChild("tail1");
		this.tailtip = root.getChild("tailtip");
		this.tail2 = root.getChild("tail2");
		this.tail3 = root.getChild("tail3");
		this.tail4 = root.getChild("tail4");
		this.tooth1 = root.getChild("tooth1");
		this.tooth2 = root.getChild("tooth2");
		this.tooth3 = root.getChild("tooth3");
		this.tooth4 = root.getChild("tooth4");
		this.tooth5 = root.getChild("tooth5");
		this.tooth6 = root.getChild("tooth6");
		this.tooth7 = root.getChild("tooth7");
		this.tooth8 = root.getChild("tooth8");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -8.0F, -20.0F, 16.0F, 16.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 10.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(83, 27).addBox(8.0F, -3.0F, -20.0F, 3.0F, 6.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 10.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(9, 65).addBox(-11.0F, -3.0F, -20.0F, 3.0F, 6.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 10.0F));

		PartDefinition head4 = partdefinition.addOrReplaceChild("head4",
				CubeListBuilder.create().texOffs(77, 0).addBox(-3.0F, -11.0F, -20.0F, 6.0F, 3.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 10.0F));

		PartDefinition head5 = partdefinition.addOrReplaceChild("head5",
				CubeListBuilder.create().texOffs(10, 39).addBox(-3.0F, 8.0F, -20.0F, 6.0F, 3.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 10.0F));

		PartDefinition neck1 = partdefinition.addOrReplaceChild("neck1",
				CubeListBuilder.create().texOffs(25, 94).addBox(-6.0F, -6.0F, -36.0F, 12.0F, 12.0F, 36.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 20.0F, 33.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition neck4 = partdefinition.addOrReplaceChild("neck4",
				CubeListBuilder.create().texOffs(25, 146).addBox(-2.0F, -8.0F, -38.0F, 4.0F, 2.0F, 38.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 20.0F, 33.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition neck5 = partdefinition.addOrReplaceChild("neck5",
				CubeListBuilder.create().texOffs(125, 189).addBox(-2.0F, 6.0F, -31.0F, 4.0F, 2.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 20.0F, 33.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition neck2 = partdefinition.addOrReplaceChild("neck2",
				CubeListBuilder.create().texOffs(25, 189).addBox(6.0F, -2.0F, -34.0F, 2.0F, 4.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 20.0F, 33.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition neck3 = partdefinition.addOrReplaceChild("neck3",
				CubeListBuilder.create().texOffs(125, 147).addBox(-8.0F, -2.0F, -34.0F, 2.0F, 4.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 20.0F, 33.0F, -0.6981317F, 0.0F, 0.0F));

		PartDefinition tail1 = partdefinition.addOrReplaceChild("tail1",
				CubeListBuilder.create().texOffs(145, 21).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 29.0F));

		PartDefinition tailtip = partdefinition.addOrReplaceChild("tailtip",
				CubeListBuilder.create().texOffs(180, 0).addBox(-1.5F, -1.5F, 0.0F, 3.0F, 3.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 19.5F, 52.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(145, 56).addBox(4.0F, -1.0F, 2.0F, 1.0F, 2.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 29.0F));

		PartDefinition tail3 = partdefinition.addOrReplaceChild("tail3",
				CubeListBuilder.create().texOffs(145, 90).addBox(-5.0F, -1.0F, 2.0F, 1.0F, 2.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 29.0F));

		PartDefinition tail4 = partdefinition.addOrReplaceChild("tail4",
				CubeListBuilder.create().texOffs(145, 76).addBox(-1.0F, -5.0F, 7.0F, 2.0F, 1.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, 29.0F));

		PartDefinition tooth1 = partdefinition.addOrReplaceChild("tooth1",
				CubeListBuilder.create().texOffs(0, 220).addBox(-0.5F, -0.5F, -7.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 9.0F, -10.0F));

		PartDefinition tooth2 = partdefinition.addOrReplaceChild("tooth2",
				CubeListBuilder.create().texOffs(0, 210).addBox(-0.5F, -0.5F, -7.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -9.0F, -10.0F));

		PartDefinition tooth3 = partdefinition.addOrReplaceChild("tooth3",
				CubeListBuilder.create().texOffs(0, 200).addBox(-0.5F, -0.5F, -7.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(9.0F, 0.0F, -10.0F));

		PartDefinition tooth4 = partdefinition.addOrReplaceChild("tooth4",
				CubeListBuilder.create().texOffs(0, 190).addBox(-0.5F, -0.5F, -7.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, 0.0F, -10.0F));

		PartDefinition tooth5 = partdefinition.addOrReplaceChild("tooth5",
				CubeListBuilder.create().texOffs(0, 180).addBox(-0.5F, -0.5F, -7.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, -6.0F, -10.0F));

		PartDefinition tooth6 = partdefinition.addOrReplaceChild("tooth6",
				CubeListBuilder.create().texOffs(0, 170).addBox(-0.5F, -0.5F, -7.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, 6.0F, -10.0F));

		PartDefinition tooth7 = partdefinition.addOrReplaceChild("tooth7",
				CubeListBuilder.create().texOffs(0, 160).addBox(-0.5F, -0.5F, -7.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, -6.0F, -10.0F));

		PartDefinition tooth8 = partdefinition.addOrReplaceChild("tooth8",
				CubeListBuilder.create().texOffs(0, 150).addBox(-0.5F, -0.5F, -7.0F, 1.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.0F, 6.0F, -10.0F));

		return LayerDefinition.create(meshdefinition, 256, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedWormLargeModelAnimation.ConvertedWormLargeModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head1").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail3").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("tail4").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailtip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
