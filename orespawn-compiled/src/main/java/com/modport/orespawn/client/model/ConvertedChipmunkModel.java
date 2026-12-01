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

public class ConvertedChipmunkModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_chipmunk_model"), "main");
	private final ModelPart Cheek2;
	private final ModelPart Leg1;
	private final ModelPart Leg2;
	private final ModelPart Leg3;
	private final ModelPart Leg4;
	private final ModelPart Tail2;
	private final ModelPart Neck;
	private final ModelPart Head;
	private final ModelPart MouthUnder;
	private final ModelPart Cheek1;
	private final ModelPart Ear2;
	private final ModelPart Nose;
	private final ModelPart Ear1;
	private final ModelPart Body;
	private final ModelPart BodyTail;
	private final ModelPart Tail1;
	private final ModelPart Hat1;
	private final ModelPart Hat2;

	public ConvertedChipmunkModel(ModelPart root) {
		this.root = root;
		this.Cheek2 = root.getChild("Cheek2");
		this.Leg1 = root.getChild("Leg1");
		this.Leg2 = root.getChild("Leg2");
		this.Leg3 = root.getChild("Leg3");
		this.Leg4 = root.getChild("Leg4");
		this.Tail2 = root.getChild("Tail2");
		this.Neck = root.getChild("Neck");
		this.Head = root.getChild("Head");
		this.MouthUnder = root.getChild("MouthUnder");
		this.Cheek1 = root.getChild("Cheek1");
		this.Ear2 = root.getChild("Ear2");
		this.Nose = root.getChild("Nose");
		this.Ear1 = root.getChild("Ear1");
		this.Body = root.getChild("Body");
		this.BodyTail = root.getChild("BodyTail");
		this.Tail1 = root.getChild("Tail1");
		this.Hat1 = root.getChild("Hat1");
		this.Hat2 = root.getChild("Hat2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Cheek2 = partdefinition.addOrReplaceChild("Cheek2",
				CubeListBuilder.create().texOffs(14, 0).addBox(0.5F, -1.5F, -3.5F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, -3.0F));

		PartDefinition Leg1 = partdefinition.addOrReplaceChild("Leg1",
				CubeListBuilder.create().texOffs(22, 7).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 23.0F, -4.0F));

		PartDefinition Leg2 = partdefinition.addOrReplaceChild("Leg2",
				CubeListBuilder.create().texOffs(22, 9).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 23.0F, -4.0F));

		PartDefinition Leg3 = partdefinition.addOrReplaceChild("Leg3",
				CubeListBuilder.create().texOffs(22, 11).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 23.0F, 0.0F));

		PartDefinition Leg4 = partdefinition.addOrReplaceChild("Leg4",
				CubeListBuilder.create().texOffs(22, 13).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 23.0F, 0.0F));

		PartDefinition Tail2 = partdefinition.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(28, 15).addBox(-0.5F, 1.0F, 2.5F, 3.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 20.0F, 1.0F, 0.7662421F, 0.0F, 0.0F));

		PartDefinition Neck = partdefinition.addOrReplaceChild("Neck",
				CubeListBuilder.create().texOffs(26, 9).addBox(0.0F, 0.0F, 0.0F, 3.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, 22.0F, -5.0F, 1.570796F, 0.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -3.0F, 0.0F, 4.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 20.0F, -3.0F, 1.570796F, 0.0F, 0.0F));

		PartDefinition MouthUnder = partdefinition.addOrReplaceChild("MouthUnder",
				CubeListBuilder.create().texOffs(20, 4).addBox(-1.0F, -1.9F, -3.8F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, -3.0F));

		PartDefinition Cheek1 = partdefinition.addOrReplaceChild("Cheek1",
				CubeListBuilder.create().texOffs(22, 0).addBox(-2.5F, -1.5F, -3.5F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, -3.0F));

		PartDefinition Ear2 = partdefinition.addOrReplaceChild("Ear2",
				CubeListBuilder.create().texOffs(18, 11).addBox(1.0F, 0.0F, 3.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 20.0F, -3.0F, 1.570796F, 0.0F, 0.0F));

		PartDefinition Nose = partdefinition.addOrReplaceChild("Nose",
				CubeListBuilder.create().texOffs(18, 7).addBox(-0.5F, -2.0F, -4.1999998F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, -3.0F));

		PartDefinition Ear1 = partdefinition.addOrReplaceChild("Ear1",
				CubeListBuilder.create().texOffs(18, 9).addBox(-2.0F, 0.0F, 3.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 20.0F, -3.0F, 1.570796F, 0.0F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 7).addBox(0.0F, 0.0F, 0.0F, 4.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 20.0F, -4.0F));

		PartDefinition BodyTail = partdefinition.addOrReplaceChild("BodyTail",
				CubeListBuilder.create().texOffs(0, 15).addBox(0.0F, 0.0F, 0.0F, 5.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.5F, 19.0F, -1.0F));

		PartDefinition Tail1 = partdefinition.addOrReplaceChild("Tail1",
				CubeListBuilder.create().texOffs(16, 15).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 20.0F, 1.0F, 0.3064968F, 0.0F, 0.0F));

		PartDefinition Hat1 = partdefinition.addOrReplaceChild("Hat1",
				CubeListBuilder.create().texOffs(40, 0).addBox(-2.5F, -4.0F, -4.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, -3.0F));

		PartDefinition Hat2 = partdefinition.addOrReplaceChild("Hat2",
				CubeListBuilder.create().texOffs(40, 0).addBox(-2.0F, -6.0F, -3.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 20.0F, -3.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedChipmunkModelAnimation.ConvertedChipmunkModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedChipmunkModelAnimation.ConvertedChipmunkModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Cheek2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.MouthUnder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Cheek1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Ear2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Nose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Ear1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyTail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hat1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hat2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
