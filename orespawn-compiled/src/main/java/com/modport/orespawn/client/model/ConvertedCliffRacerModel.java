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

public class ConvertedCliffRacerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_cliff_racer_model"), "main");
	private final ModelPart Body;
	private final ModelPart Fins;
	private final ModelPart LWing;
	private final ModelPart RWing;
	private final ModelPart Tail;
	private final ModelPart TailEnd;
	private final ModelPart Head;
	private final ModelPart Beak;

	public ConvertedCliffRacerModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Fins = root.getChild("Fins");
		this.LWing = root.getChild("LWing");
		this.RWing = root.getChild("RWing");
		this.Tail = root.getChild("Tail");
		this.TailEnd = root.getChild("TailEnd");
		this.Head = root.getChild("Head");
		this.Beak = root.getChild("Beak");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 52).addBox(0.0F, 0.0F, 0.0F, 3.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 15.0F, -4.0F));

		PartDefinition Fins = partdefinition.addOrReplaceChild("Fins",
				CubeListBuilder.create().texOffs(0, 40).addBox(0.0F, -4.0F, 0.0F, 1.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -1.0F));

		PartDefinition LWing = partdefinition.addOrReplaceChild("LWing",
				CubeListBuilder.create().texOffs(0, 31).addBox(0.0F, 0.0F, 0.0F, 7.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, 15.0F, -2.0F));

		PartDefinition RWing = partdefinition.addOrReplaceChild("RWing",
				CubeListBuilder.create().texOffs(39, 0).addBox(-7.0F, 0.0F, 0.0F, 7.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 15.0F, -2.0F));

		PartDefinition Tail = partdefinition.addOrReplaceChild("Tail",
				CubeListBuilder.create().texOffs(0, 16).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 6.0F));

		PartDefinition TailEnd = partdefinition.addOrReplaceChild("TailEnd",
				CubeListBuilder.create().texOffs(0, 10).addBox(0.0F, -1.0F, 9.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.5F, 15.0F, 6.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(28, 21).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-0.5F, 14.0F, -6.0F));

		PartDefinition Beak = partdefinition.addOrReplaceChild("Beak",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.5F, -8.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedCliffRacerModelAnimation.ConvertedCliffRacerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Tail").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("TailEnd").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Fins.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LWing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RWing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailEnd.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Beak.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
