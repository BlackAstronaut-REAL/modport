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

public class ConvertedEntityRisingPhantomModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_rising_phantom_model"), "main");
	private final ModelPart BodyBlock_r1;
	private final ModelPart Head;
	private final ModelPart LeftArm;
	private final ModelPart LArm3_r1;
	private final ModelPart LArm2_r1;
	private final ModelPart RightArm;
	private final ModelPart LArm4_r1;
	private final ModelPart LArm3_r2;
	private final ModelPart Tentacle1;
	private final ModelPart BodyBlock_r2;
	private final ModelPart Tentacle2;
	private final ModelPart BodyBlock_r3;
	private final ModelPart Tentacle3;
	private final ModelPart BodyBlock_r4;

	public ConvertedEntityRisingPhantomModel(ModelPart root) {
		this.root = root;
		this.BodyBlock_r1 = root.getChild("BodyBlock_r1");
		this.Head = root.getChild("Head");
		this.LeftArm = root.getChild("LeftArm");
		this.LArm3_r1 = this.LeftArm.getChild("LArm3_r1");
		this.LArm2_r1 = this.LeftArm.getChild("LArm2_r1");
		this.RightArm = root.getChild("RightArm");
		this.LArm4_r1 = this.RightArm.getChild("LArm4_r1");
		this.LArm3_r2 = this.RightArm.getChild("LArm3_r2");
		this.Tentacle1 = root.getChild("Tentacle1");
		this.BodyBlock_r2 = this.Tentacle1.getChild("BodyBlock_r2");
		this.Tentacle2 = root.getChild("Tentacle2");
		this.BodyBlock_r3 = this.Tentacle2.getChild("BodyBlock_r3");
		this.Tentacle3 = root.getChild("Tentacle3");
		this.BodyBlock_r4 = this.Tentacle3.getChild("BodyBlock_r4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition BodyBlock_r1 = partdefinition.addOrReplaceChild("BodyBlock_r1",
				CubeListBuilder.create().texOffs(33, 18).addBox(-5.0F, -11.0F, 0.0F, 10.0F, 12.0F, 6.0F, new CubeDeformation(0.4F)).texOffs(0, 18).addBox(-5.0F, -11.0F, 0.0F, 10.0F, 16.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(32, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.4F)), PartPose.offset(0.0F, -11.0F, 0.0F));

		PartDefinition LeftArm = partdefinition.addOrReplaceChild("LeftArm",
				CubeListBuilder.create(), PartPose.offset(6.0F, -10.0F, 2.5F));

		PartDefinition LArm3_r1 = LeftArm.addOrReplaceChild("LArm3_r1",
				CubeListBuilder.create().texOffs(43, 51).addBox(3.0F, -2.5F, -9.5F, 4.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(23, 51).addBox(3.0F, -2.5F, -4.5F, 4.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -9.0F, 0.6981F, -0.0873F, 0.0F));

		PartDefinition LArm2_r1 = LeftArm.addOrReplaceChild("LArm2_r1",
				CubeListBuilder.create().texOffs(62, 52).addBox(-2.0F, -6.0F, -10.5F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 51).addBox(-2.0F, -2.0F, -6.5F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.6981F, -0.5236F, 0.0F));

		PartDefinition RightArm = partdefinition.addOrReplaceChild("RightArm",
				CubeListBuilder.create(), PartPose.offset(-6.0F, -10.0F, 2.5F));

		PartDefinition LArm4_r1 = RightArm.addOrReplaceChild("LArm4_r1",
				CubeListBuilder.create().texOffs(43, 51).mirror().addBox(-7.0F, -2.5F, -9.5F, 4.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(23, 51).mirror().addBox(-7.0F, -2.5F, -4.5F, 4.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, -9.0F, 0.6981F, 0.0873F, 0.0F));

		PartDefinition LArm3_r2 = RightArm.addOrReplaceChild("LArm3_r2",
				CubeListBuilder.create().texOffs(62, 52).mirror().addBox(-2.0F, -6.0F, -10.5F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 51).mirror().addBox(-2.0F, -2.0F, -6.5F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.6981F, 0.5236F, 0.0F));

		PartDefinition Tentacle1 = partdefinition.addOrReplaceChild("Tentacle1",
				CubeListBuilder.create(), PartPose.offset(3.5F, 3.0F, 5.0F));

		PartDefinition BodyBlock_r2 = Tentacle1.addOrReplaceChild("BodyBlock_r2",
				CubeListBuilder.create().texOffs(67, 19).addBox(1.0F, 3.0F, 1.0F, 5.0F, 12.0F, 5.0F, new CubeDeformation(-1.5F)), PartPose.offsetAndRotation(-3.5F, -4.0F, -5.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Tentacle2 = partdefinition.addOrReplaceChild("Tentacle2",
				CubeListBuilder.create(), PartPose.offset(-3.5F, 3.0F, 5.0F));

		PartDefinition BodyBlock_r3 = Tentacle2.addOrReplaceChild("BodyBlock_r3",
				CubeListBuilder.create().texOffs(67, 19).addBox(1.0F, 3.0F, 1.0F, 5.0F, 12.0F, 5.0F, new CubeDeformation(-1.5F)), PartPose.offsetAndRotation(-3.5F, -4.0F, -5.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition Tentacle3 = partdefinition.addOrReplaceChild("Tentacle3",
				CubeListBuilder.create(), PartPose.offset(-0.5F, 4.0F, 3.0F));

		PartDefinition BodyBlock_r4 = Tentacle3.addOrReplaceChild("BodyBlock_r4",
				CubeListBuilder.create().texOffs(67, 19).addBox(1.5F, 3.0F, 1.0F, 5.0F, 12.0F, 5.0F, new CubeDeformation(-1.5F)), PartPose.offsetAndRotation(-3.5F, -4.0F, -5.0F, 0.2618F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityRisingPhantomModelAnimation.ConvertedEntityRisingPhantomModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("LeftArm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.0F * limbSwingAmount);
		this.getAnyDescendantWithName("RightArm").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.0F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.BodyBlock_r1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tentacle1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tentacle2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tentacle3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
