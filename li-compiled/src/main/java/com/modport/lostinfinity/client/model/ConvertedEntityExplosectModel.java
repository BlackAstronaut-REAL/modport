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

public class ConvertedEntityExplosectModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_explosect_model"), "main");
	private final ModelPart body;
	private final ModelPart wingL;
	private final ModelPart wingL2;
	private final ModelPart body3;
	private final ModelPart wingR;
	private final ModelPart head;
	private final ModelPart body2;
	private final ModelPart wingR2;

	public ConvertedEntityExplosectModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.wingL = root.getChild("wingL");
		this.wingL2 = root.getChild("wingL2");
		this.body3 = root.getChild("body3");
		this.wingR = root.getChild("wingR");
		this.head = root.getChild("head");
		this.body2 = root.getChild("body2");
		this.wingR2 = root.getChild("wingR2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 4.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.5F, -3.0F));

		PartDefinition wingL = partdefinition.addOrReplaceChild("wingL",
				CubeListBuilder.create().texOffs(27, 23).addBox(0.0F, 0.0F, -3.5F, 10.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(3.5F, 15.0F, 1.0F));

		PartDefinition wingL2 = partdefinition.addOrReplaceChild("wingL2",
				CubeListBuilder.create().texOffs(27, 23).addBox(0.0F, 0.0F, -3.5F, 10.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(3.5F, 15.5F, 9.0F));

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(33, 0).addBox(1.5F, -0.5F, 0.0F, 2.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -1.5F));

		PartDefinition wingR = partdefinition.addOrReplaceChild("wingR",
				CubeListBuilder.create().texOffs(27, 23).mirror().addBox(-10.0F, 0.0F, -3.5F, 10.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-3.3F, 15.0F, 1.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 20).addBox(-3.0F, -3.0F, -5.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, -3.5F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(33, 0).addBox(-3.5F, -0.5F, 0.0F, 2.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -1.5F));

		PartDefinition wingR2 = partdefinition.addOrReplaceChild("wingR2",
				CubeListBuilder.create().texOffs(27, 23).mirror().addBox(-10.0F, 0.0F, -3.5F, 10.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-3.3F, 15.5F, 9.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityExplosectModelAnimation.ConvertedEntityExplosectModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingL2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingR2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
