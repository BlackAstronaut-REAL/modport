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

public class ConvertedEntityTNTZombieModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_tntzombie_model"), "main");
	private final ModelPart Body;
	private final ModelPart Body_r1;
	private final ModelPart Body_r2;
	private final ModelPart head;
	private final ModelPart LeftArm;
	private final ModelPart RightLeg;
	private final ModelPart LeftLeg;
	private final ModelPart RightArm;

	public ConvertedEntityTNTZombieModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Body_r1 = this.Body.getChild("Body_r1");
		this.Body_r2 = this.Body.getChild("Body_r2");
		this.head = root.getChild("head");
		this.LeftArm = root.getChild("LeftArm");
		this.RightLeg = root.getChild("RightLeg");
		this.LeftLeg = root.getChild("LeftLeg");
		this.RightArm = root.getChild("RightArm");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create(), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Body_r1 = Body.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(0, 32).addBox(-8.0F, -8.0F, -4.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(-4.0F)).texOffs(16, 16).addBox(-4.0F, -6.0F, -4.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.1F)), PartPose.offsetAndRotation(0.0F, 6.0F, 0.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Body_r2 = Body.addOrReplaceChild("Body_r2",
				CubeListBuilder.create().texOffs(41, 0).addBox(-3.5F, -9.0F, 2.0F, 7.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(41, 0).addBox(-3.5F, -9.0F, -3.0F, 7.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(58, 0).addBox(3.5F, -9.0F, -3.0F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(58, 0).addBox(-4.5F, -9.0F, -3.0F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(58, 0).addBox(-4.5F, -9.0F, 2.0F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(58, 0).addBox(3.5F, -9.0F, 2.0F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 6.0F, 0.0F, -1.309F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 2.0F, -4.0F));

		PartDefinition LeftArm = partdefinition.addOrReplaceChild("LeftArm",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, -1.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, 2.0F, -3.0F));

		PartDefinition RightLeg = partdefinition.addOrReplaceChild("RightLeg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 0.0F));

		PartDefinition LeftLeg = partdefinition.addOrReplaceChild("LeftLeg",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, 12.0F, 0.0F));

		PartDefinition RightArm = partdefinition.addOrReplaceChild("RightArm",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -1.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 2.0F, -3.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityTNTZombieModelAnimation.ConvertedEntityTNTZombieModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityTNTZombieModelAnimation.ConvertedEntityTNTZombieModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
