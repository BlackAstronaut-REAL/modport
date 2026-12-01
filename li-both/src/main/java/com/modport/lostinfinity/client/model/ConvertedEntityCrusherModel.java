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

public class ConvertedEntityCrusherModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_crusher_model"), "main");
	private final ModelPart body;
	private final ModelPart spiral;

	public ConvertedEntityCrusherModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.spiral = root.getChild("spiral");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, 23.0F, -8.0F, 16.0F, 2.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(44, 19).addBox(2.0F, 25.0F, -7.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(44, 19).addBox(2.0F, 25.0F, 2.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(44, 19).addBox(-7.0F, 25.0F, 2.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(0, 18).addBox(-7.0F, 21.0F, -7.0F, 14.0F, 2.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(0, 34).addBox(-3.0F, 7.0F, -3.0F, 6.0F, 14.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(0, 6).addBox(-2.0F, 3.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(44, 19).addBox(-7.0F, 25.0F, -7.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(64, 0).addBox(-8.0F, -15.0F, -8.0F, 16.0F, 2.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(108, 19).addBox(2.0F, -16.0F, -7.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(108, 19).addBox(2.0F, -16.0F, 2.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(64, 18).addBox(-7.0F, -13.0F, -7.0F, 14.0F, 2.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(108, 19).addBox(-7.0F, -16.0F, 2.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(64, 34).addBox(-3.0F, -11.0F, -3.0F, 6.0F, 14.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(108, 19).addBox(-7.0F, -16.0F, -7.0F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, 0.0F));

		PartDefinition spiral = partdefinition.addOrReplaceChild("spiral",
				CubeListBuilder.create().texOffs(26, 36).addBox(5.0F, 1.0F, 5.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(26, 46).addBox(-7.0F, -1.0F, 5.0F, 14.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(26, 52).addBox(-7.0F, -5.0F, -7.0F, 14.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(26, 52).mirror().addBox(-7.0F, -15.0F, 5.0F, 14.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(26, 46).addBox(-7.0F, -19.0F, -7.0F, 14.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(45, 46).addBox(5.0F, -17.0F, -7.0F, 2.0F, 2.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(45, 46).addBox(-7.0F, -3.0F, -7.0F, 2.0F, 2.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(36, 36).addBox(-7.0F, -25.0F, -7.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityCrusherModelAnimation.ConvertedEntityCrusherModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spiral.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
