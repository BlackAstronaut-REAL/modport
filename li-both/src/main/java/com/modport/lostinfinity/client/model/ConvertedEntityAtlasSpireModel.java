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

public class ConvertedEntityAtlasSpireModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_atlas_spire_model"), "main");
	private final ModelPart flap6;
	private final ModelPart orb;
	private final ModelPart base1;
	private final ModelPart base2;
	private final ModelPart orbring;
	private final ModelPart flap1;
	private final ModelPart flap3;
	private final ModelPart flap5;
	private final ModelPart base3;
	private final ModelPart flap8;
	private final ModelPart flap4;
	private final ModelPart flap7;
	private final ModelPart flap2;

	public ConvertedEntityAtlasSpireModel(ModelPart root) {
		this.root = root;
		this.flap6 = root.getChild("flap6");
		this.orb = root.getChild("orb");
		this.base1 = root.getChild("base1");
		this.base2 = root.getChild("base2");
		this.orbring = this.orb.getChild("orbring");
		this.flap1 = root.getChild("flap1");
		this.flap3 = root.getChild("flap3");
		this.flap5 = root.getChild("flap5");
		this.base3 = root.getChild("base3");
		this.flap8 = root.getChild("flap8");
		this.flap4 = root.getChild("flap4");
		this.flap7 = root.getChild("flap7");
		this.flap2 = root.getChild("flap2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition flap6 = partdefinition.addOrReplaceChild("flap6",
				CubeListBuilder.create().texOffs(51, 2).addBox(-4.0F, -10.0F, 0.0F, 8.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 12.5F, 0.0F, -0.5235988F, -1.5707963F, 0.0F));

		PartDefinition orb = partdefinition.addOrReplaceChild("orb",
				CubeListBuilder.create().texOffs(21, 27).addBox(-5.0F, -5.0F, -5.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, 0.0F));

		PartDefinition base1 = partdefinition.addOrReplaceChild("base1",
				CubeListBuilder.create().texOffs(55, 8).addBox(-9.0F, 0.0F, -9.0F, 18.0F, 10.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, 0.0F));

		PartDefinition base2 = partdefinition.addOrReplaceChild("base2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, 0.0F, -8.0F, 16.0F, 8.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 4.0F, 0.0F));

		PartDefinition orbring = orb.addOrReplaceChild("orbring",
				CubeListBuilder.create().texOffs(0, 32).addBox(-1.0F, -8.0F, -8.0F, 2.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition flap1 = partdefinition.addOrReplaceChild("flap1",
				CubeListBuilder.create().texOffs(51, 2).addBox(-4.0F, -10.0F, 0.0F, 8.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.5F, -9.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition flap3 = partdefinition.addOrReplaceChild("flap3",
				CubeListBuilder.create().texOffs(51, 2).addBox(-4.0F, -10.0F, 0.0F, 8.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 22.0F, -9.5F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition flap5 = partdefinition.addOrReplaceChild("flap5",
				CubeListBuilder.create().texOffs(51, 2).addBox(-4.0F, -10.0F, 0.0F, 8.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 12.5F, 0.0F, 0.5235988F, -1.5707963F, 0.0F));

		PartDefinition base3 = partdefinition.addOrReplaceChild("base3",
				CubeListBuilder.create().texOffs(40, 39).addBox(-11.0F, 0.0F, -11.0F, 22.0F, 2.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 22.0F, 0.0F));

		PartDefinition flap8 = partdefinition.addOrReplaceChild("flap8",
				CubeListBuilder.create().texOffs(51, 2).addBox(-4.0F, -10.0F, 0.0F, 8.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 22.0F, 0.0F, -0.2617994F, -1.5707963F, 0.0F));

		PartDefinition flap4 = partdefinition.addOrReplaceChild("flap4",
				CubeListBuilder.create().texOffs(51, 2).addBox(-4.0F, -10.0F, 0.0F, 8.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 22.0F, 8.5F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition flap7 = partdefinition.addOrReplaceChild("flap7",
				CubeListBuilder.create().texOffs(51, 2).addBox(-4.0F, -10.0F, 0.0F, 8.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, 22.0F, 0.0F, 0.2617994F, -1.5707963F, 0.0F));

		PartDefinition flap2 = partdefinition.addOrReplaceChild("flap2",
				CubeListBuilder.create().texOffs(51, 2).addBox(-4.0F, -10.0F, 0.0F, 8.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.5F, 8.0F, -0.5235988F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityAtlasSpireModelAnimation.ConvertedEntityAtlasSpireModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.flap6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.orb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.base1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.base2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flap1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flap3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flap5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.base3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flap8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flap4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flap7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flap2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
