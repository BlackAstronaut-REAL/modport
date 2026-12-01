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

public class ConvertedEntitySightwalkerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_sightwalker_model"), "main");
	private final ModelPart Body;
	private final ModelPart head;
	private final ModelPart LeftLeg;
	private final ModelPart LeftLeg_r1;
	private final ModelPart LeftLeg_r2;
	private final ModelPart RightLeg;
	private final ModelPart LeftLeg_r3;
	private final ModelPart LeftLeg_r4;

	public ConvertedEntitySightwalkerModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.head = root.getChild("head");
		this.LeftLeg = root.getChild("LeftLeg");
		this.LeftLeg_r1 = this.LeftLeg.getChild("LeftLeg_r1");
		this.LeftLeg_r2 = this.LeftLeg.getChild("LeftLeg_r2");
		this.RightLeg = root.getChild("RightLeg");
		this.LeftLeg_r3 = this.RightLeg.getChild("LeftLeg_r3");
		this.LeftLeg_r4 = this.RightLeg.getChild("LeftLeg_r4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-6.0F, -17.5F, -4.5F, 3.0F, 7.0F, 9.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 16).addBox(3.0F, -17.5F, -4.5F, 3.0F, 7.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -19.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition LeftLeg = partdefinition.addOrReplaceChild("LeftLeg",
				CubeListBuilder.create().texOffs(38, 15).mirror().addBox(2.5999999F, 27.0F, -1.5F, 3.0F, 14.0F, 3.0F, new CubeDeformation(-0.3F)).mirror(false).texOffs(48, 6).mirror().addBox(2.0999999F, 39.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(-0.3F)).mirror(false).texOffs(48, 6).mirror().addBox(2.0999999F, 33.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(-0.3F)).mirror(false), PartPose.offset(4.9000001F, -16.0F, 0.0F));

		PartDefinition LeftLeg_r1 = LeftLeg.addOrReplaceChild("LeftLeg_r1",
				CubeListBuilder.create().texOffs(48, 0).mirror().addBox(-0.5F, 2.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(-0.15F)).mirror(false).texOffs(48, 0).mirror().addBox(-0.5F, -4.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(-0.15F)).mirror(false).texOffs(48, 0).mirror().addBox(-0.5F, 7.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(-0.15F)).mirror(false).texOffs(52, 11).mirror().addBox(0.0F, -7.0F, -1.5F, 3.0F, 18.0F, 3.0F, new CubeDeformation(-0.15F)).mirror(false), PartPose.offsetAndRotation(1.6F, 17.0F, 0.0F, 0.0F, 0.0F, -0.0873F));

		PartDefinition LeftLeg_r2 = LeftLeg.addOrReplaceChild("LeftLeg_r2",
				CubeListBuilder.create().texOffs(35, 3).mirror().addBox(-3.0F, 1.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(25, 17).mirror().addBox(-2.5F, -7.0F, -1.5F, 3.0F, 12.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(2.5F, 6.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition RightLeg = partdefinition.addOrReplaceChild("RightLeg",
				CubeListBuilder.create().texOffs(38, 15).addBox(-5.5999999F, 27.0F, -1.5F, 3.0F, 14.0F, 3.0F, new CubeDeformation(-0.3F)).texOffs(48, 6).addBox(-6.0999999F, 39.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(-0.3F)).texOffs(48, 6).addBox(-6.0999999F, 33.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(-0.3F)), PartPose.offset(-4.9000001F, -16.0F, 0.0F));

		PartDefinition LeftLeg_r3 = RightLeg.addOrReplaceChild("LeftLeg_r3",
				CubeListBuilder.create().texOffs(48, 0).addBox(-3.5F, 2.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(-0.15F)).texOffs(48, 0).addBox(-3.5F, -4.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(-0.15F)).texOffs(48, 0).addBox(-3.5F, 7.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(-0.15F)).texOffs(52, 11).addBox(-3.0F, -7.0F, -1.5F, 3.0F, 18.0F, 3.0F, new CubeDeformation(-0.15F)), PartPose.offsetAndRotation(-1.6F, 17.0F, 0.0F, 0.0F, 0.0F, 0.0873F));

		PartDefinition LeftLeg_r4 = RightLeg.addOrReplaceChild("LeftLeg_r4",
				CubeListBuilder.create().texOffs(35, 3).addBox(-1.0F, 1.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(25, 17).addBox(-0.5F, -7.0F, -1.5F, 3.0F, 12.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.5F, 6.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntitySightwalkerModelAnimation.ConvertedEntitySightwalkerModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
