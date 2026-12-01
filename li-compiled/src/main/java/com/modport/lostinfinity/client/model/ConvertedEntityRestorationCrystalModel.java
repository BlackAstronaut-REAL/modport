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

public class ConvertedEntityRestorationCrystalModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_restoration_crystal_model"), "main");
	private final ModelPart shape3;
	private final ModelPart crys4;
	private final ModelPart crys2;
	private final ModelPart shape2;
	private final ModelPart crys1;
	private final ModelPart crys3;
	private final ModelPart shape1;

	public ConvertedEntityRestorationCrystalModel(ModelPart root) {
		this.root = root;
		this.shape3 = root.getChild("shape3");
		this.crys4 = root.getChild("crys4");
		this.crys2 = root.getChild("crys2");
		this.shape2 = root.getChild("shape2");
		this.crys1 = root.getChild("crys1");
		this.crys3 = root.getChild("crys3");
		this.shape1 = root.getChild("shape1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition shape3 = partdefinition.addOrReplaceChild("shape3",
				CubeListBuilder.create().texOffs(0, 34).addBox(-3.0F, 0.0F, -3.0F, 6.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 8.0F, 0.0F));

		PartDefinition crys4 = partdefinition.addOrReplaceChild("crys4",
				CubeListBuilder.create().texOffs(0, 0).addBox(4.0F, -13.0F, -8.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition crys2 = partdefinition.addOrReplaceChild("crys2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -13.0F, 4.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition shape2 = partdefinition.addOrReplaceChild("shape2",
				CubeListBuilder.create().texOffs(0, 20).addBox(-4.0F, 0.0F, -4.0F, 8.0F, 4.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, 0.0F));

		PartDefinition crys1 = partdefinition.addOrReplaceChild("crys1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -13.0F, -8.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition crys3 = partdefinition.addOrReplaceChild("crys3",
				CubeListBuilder.create().texOffs(0, 0).addBox(4.0F, -13.0F, 4.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition shape1 = partdefinition.addOrReplaceChild("shape1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, 0.0F, -8.0F, 16.0F, 2.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityRestorationCrystalModelAnimation.ConvertedEntityRestorationCrystalModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.shape3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.crys4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.crys2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.shape2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.crys1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.crys3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.shape1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
