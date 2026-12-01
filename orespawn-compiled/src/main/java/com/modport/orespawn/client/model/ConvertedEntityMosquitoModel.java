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

public class ConvertedEntityMosquitoModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_entity_mosquito_model"), "main");
	private final ModelPart body;
	private final ModelPart leftwing1;
	private final ModelPart rightwing1;
	private final ModelPart leftwing2;
	private final ModelPart rightwing2;

	public ConvertedEntityMosquitoModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.leftwing1 = root.getChild("leftwing1");
		this.rightwing1 = root.getChild("rightwing1");
		this.leftwing2 = root.getChild("leftwing2");
		this.rightwing2 = root.getChild("rightwing2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(8, 18).addBox(0.0F, 0.0F, -2.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition leftwing1 = partdefinition.addOrReplaceChild("leftwing1",
				CubeListBuilder.create().texOffs(16, 13).addBox(1.0F, 0.0F, -1.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 17.0F, 0.0F));

		PartDefinition rightwing1 = partdefinition.addOrReplaceChild("rightwing1",
				CubeListBuilder.create().texOffs(2, 13).addBox(-4.0F, 0.0F, -1.0F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition leftwing2 = partdefinition.addOrReplaceChild("leftwing2",
				CubeListBuilder.create().texOffs(15, 8).addBox(0.0F, 0.0F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 17.0F, 0.0F));

		PartDefinition rightwing2 = partdefinition.addOrReplaceChild("rightwing2",
				CubeListBuilder.create().texOffs(2, 8).addBox(-5.0F, 0.0F, 0.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityMosquitoModelAnimation.ConvertedEntityMosquitoModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftwing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
