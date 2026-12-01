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

public class ConvertedCockateilModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_cockateil_model"), "main");
	private final ModelPart Body;
	private final ModelPart Head;
	private final ModelPart Beak;
	private final ModelPart LowerBeak;
	private final ModelPart feather2;
	private final ModelPart feather1;
	private final ModelPart feather3;
	private final ModelPart tailfeather1;
	private final ModelPart rwing1;
	private final ModelPart lwing1;
	private final ModelPart leg;
	private final ModelPart otherleg;
	private final ModelPart lwing2;
	private final ModelPart rwing2;
	private final ModelPart tailfeather2;
	private final ModelPart tailfeather3;

	public ConvertedCockateilModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Head = root.getChild("Head");
		this.Beak = root.getChild("Beak");
		this.LowerBeak = root.getChild("LowerBeak");
		this.feather2 = root.getChild("feather2");
		this.feather1 = root.getChild("feather1");
		this.feather3 = root.getChild("feather3");
		this.tailfeather1 = root.getChild("tailfeather1");
		this.rwing1 = root.getChild("rwing1");
		this.lwing1 = root.getChild("lwing1");
		this.leg = root.getChild("leg");
		this.otherleg = root.getChild("otherleg");
		this.lwing2 = root.getChild("lwing2");
		this.rwing2 = root.getChild("rwing2");
		this.tailfeather2 = root.getChild("tailfeather2");
		this.tailfeather3 = root.getChild("tailfeather3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 5.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 18.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(22, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, -3.0F));

		PartDefinition Beak = partdefinition.addOrReplaceChild("Beak",
				CubeListBuilder.create().texOffs(0, 21).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 17.0F, -6.0F));

		PartDefinition LowerBeak = partdefinition.addOrReplaceChild("LowerBeak",
				CubeListBuilder.create().texOffs(1, 17).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 18.0F, -4.0F));

		PartDefinition feather2 = partdefinition.addOrReplaceChild("feather2",
				CubeListBuilder.create().texOffs(15, 9).addBox(0.0F, -2.5F, -0.75F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 16.0F, 0.0F, -0.6426736F, 0.0F, 0.0F));

		PartDefinition feather1 = partdefinition.addOrReplaceChild("feather1",
				CubeListBuilder.create().texOffs(11, 9).addBox(0.0F, -2.5F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 16.0F, -2.0F, -0.2230717F, 0.0F, 0.0F));

		PartDefinition feather3 = partdefinition.addOrReplaceChild("feather3",
				CubeListBuilder.create().texOffs(19, 9).addBox(0.0F, -3.0F, 0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 16.0F, 1.0F, -1.2762589F, 0.0F, 0.0F));

		PartDefinition tailfeather1 = partdefinition.addOrReplaceChild("tailfeather1",
				CubeListBuilder.create().texOffs(46, 15).addBox(0.0F, 0.0F, 0.0F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 6.0F));

		PartDefinition rwing1 = partdefinition.addOrReplaceChild("rwing1",
				CubeListBuilder.create().texOffs(23, 9).addBox(0.0F, 0.0F, 0.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 18.0F, 1.0F, 0.0F, 0.0F, 1.595066F));

		PartDefinition lwing1 = partdefinition.addOrReplaceChild("lwing1",
				CubeListBuilder.create().texOffs(33, 9).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 18.0F, 1.0F, 0.0F, 0.0F, -1.561488F));

		PartDefinition leg = partdefinition.addOrReplaceChild("leg",
				CubeListBuilder.create().texOffs(4, 12).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 21.0F, 3.0F, 0.8726646F, 0.0F, 0.0F));

		PartDefinition otherleg = partdefinition.addOrReplaceChild("otherleg",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 21.0F, 3.0F, 0.6108652F, 0.0F, 0.0F));

		PartDefinition lwing2 = partdefinition.addOrReplaceChild("lwing2",
				CubeListBuilder.create().texOffs(10, 14).addBox(4.0F, 0.0F, 0.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(4.0F, 18.0F, 1.0F));

		PartDefinition rwing2 = partdefinition.addOrReplaceChild("rwing2",
				CubeListBuilder.create().texOffs(10, 19).addBox(-7.0F, 0.0F, 0.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 18.0F, 1.0F));

		PartDefinition tailfeather2 = partdefinition.addOrReplaceChild("tailfeather2",
				CubeListBuilder.create().texOffs(44, 20).addBox(-0.5F, 0.0F, 3.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 6.0F));

		PartDefinition tailfeather3 = partdefinition.addOrReplaceChild("tailfeather3",
				CubeListBuilder.create().texOffs(36, 26).addBox(-1.0F, 0.0F, 7.0F, 5.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 18.0F, 6.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedCockateilModelAnimation.ConvertedCockateilModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("leg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Beak.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LowerBeak.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.feather2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.feather1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.feather3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailfeather1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lwing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.otherleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailfeather2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tailfeather3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
