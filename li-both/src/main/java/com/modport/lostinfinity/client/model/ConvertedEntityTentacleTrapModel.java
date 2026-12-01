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
import org.joml.Vector3f;

public class ConvertedEntityTentacleTrapModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_tentacle_trap_model"), "main");
	private final ModelPart Tentacles;
	private final ModelPart Tentacle2;
	private final ModelPart body_r1;
	private final ModelPart Tentacle;
	private final ModelPart body_r2;
	private final ModelPart Tentacle3;
	private final ModelPart body_r3;

	public ConvertedEntityTentacleTrapModel(ModelPart root) {
		this.root = root;
		this.Tentacles = root.getChild("Tentacles");
		this.Tentacle2 = this.Tentacles.getChild("Tentacle2");
		this.body_r1 = this.Tentacle2.getChild("body_r1");
		this.Tentacle = this.Tentacles.getChild("Tentacle");
		this.body_r2 = this.Tentacle.getChild("body_r2");
		this.Tentacle3 = this.Tentacles.getChild("Tentacle3");
		this.body_r3 = this.Tentacle3.getChild("body_r3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Tentacles = partdefinition.addOrReplaceChild("Tentacles",
				CubeListBuilder.create(), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition Tentacle2 = Tentacles.addOrReplaceChild("Tentacle2",
				CubeListBuilder.create().texOffs(1, 0).addBox(-3.0F, -3.0F, -0.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(8.0F, 5.0F, 7.5F, 1.5708F, -2.0944F, 0.0F));

		PartDefinition body_r1 = Tentacle2.addOrReplaceChild("body_r1",
				CubeListBuilder.create().texOffs(1, 0).addBox(-3.0F, -2.0F, -7.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 29.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition Tentacle = Tentacles.addOrReplaceChild("Tentacle",
				CubeListBuilder.create().texOffs(1, 0).addBox(-3.0F, -3.0F, -0.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, -7.5F, 1.5708F, 0.0F, 0.0F));

		PartDefinition body_r2 = Tentacle.addOrReplaceChild("body_r2",
				CubeListBuilder.create().texOffs(1, 0).addBox(-3.0F, -2.0F, -7.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 29.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition Tentacle3 = Tentacles.addOrReplaceChild("Tentacle3",
				CubeListBuilder.create().texOffs(1, 0).addBox(-3.0F, -3.0F, -0.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(-7.0F, 5.0F, 7.5F, 1.5708F, 2.0944F, 0.0F));

		PartDefinition body_r3 = Tentacle3.addOrReplaceChild("body_r3",
				CubeListBuilder.create().texOffs(1, 0).addBox(-3.0F, -2.0F, -7.5F, 6.0F, 6.0F, 25.0F, new CubeDeformation(-1.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 29.0F, -0.1745F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Tentacles.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
