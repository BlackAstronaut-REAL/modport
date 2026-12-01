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

public class ConvertedEntityOrbiterModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_orbiter_model"), "main");
	private final ModelPart Body;
	private final ModelPart Orbit;
	private final ModelPart Orbit2;
	private final ModelPart Body2;

	public ConvertedEntityOrbiterModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Orbit = root.getChild("Orbit");
		this.Orbit2 = root.getChild("Orbit2");
		this.Body2 = root.getChild("Body2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 36).addBox(-7.0F, -6.0F, -7.0F, 14.0F, 14.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(38, 10).addBox(7.0F, -5.0F, -6.0F, 1.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(38, 10).addBox(-8.0F, -5.0F, -6.0F, 1.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(1, 23).addBox(-6.0F, -7.0F, -6.0F, 12.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(1, 23).addBox(-6.0F, 8.0F, -6.0F, 12.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 10).addBox(-6.0F, -5.0F, -8.0F, 12.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 10).addBox(-6.0F, -5.0F, 7.0F, 12.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, 0.0F));

		PartDefinition Orbit = partdefinition.addOrReplaceChild("Orbit",
				CubeListBuilder.create().texOffs(0, 0).addBox(-11.0F, -12.0F, -1.0F, 22.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(56, 40).addBox(11.0F, -10.0F, -1.0F, 2.0F, 22.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(56, 40).mirror().addBox(-13.0F, -10.0F, -1.0F, 2.0F, 22.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 5).addBox(-11.0F, 12.0F, -1.0F, 22.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, 0.0F));

		PartDefinition Orbit2 = partdefinition.addOrReplaceChild("Orbit2",
				CubeListBuilder.create().texOffs(64, 0).addBox(-11.0F, -12.0F, -1.0F, 22.0F, 2.0F, 2.0F, new CubeDeformation(0.25F)).texOffs(120, 40).addBox(11.0F, -10.0F, -1.0F, 2.0F, 22.0F, 2.0F, new CubeDeformation(0.25F)).texOffs(120, 40).mirror().addBox(-13.0F, -10.0F, -1.0F, 2.0F, 22.0F, 2.0F, new CubeDeformation(0.25F)).mirror(false).texOffs(64, 5).addBox(-11.0F, 12.0F, -1.0F, 22.0F, 2.0F, 2.0F, new CubeDeformation(0.25F)), PartPose.offset(0.0F, 5.0F, 0.0F));

		PartDefinition Body2 = partdefinition.addOrReplaceChild("Body2",
				CubeListBuilder.create().texOffs(64, 36).addBox(-7.0F, -6.0F, -7.0F, 14.0F, 14.0F, 14.0F, new CubeDeformation(0.2F)).texOffs(102, 10).addBox(7.0F, -5.0F, -6.0F, 1.0F, 12.0F, 12.0F, new CubeDeformation(0.2F)).texOffs(102, 10).addBox(-8.0F, -5.0F, -6.0F, 1.0F, 12.0F, 12.0F, new CubeDeformation(0.2F)).texOffs(65, 23).addBox(-6.0F, -7.0F, -6.0F, 12.0F, 1.0F, 12.0F, new CubeDeformation(0.2F)).texOffs(65, 23).addBox(-6.0F, 8.0F, -6.0F, 12.0F, 1.0F, 12.0F, new CubeDeformation(0.2F)).texOffs(64, 10).addBox(-6.0F, -5.0F, -8.0F, 12.0F, 12.0F, 1.0F, new CubeDeformation(0.2F)).texOffs(64, 10).addBox(-6.0F, -5.0F, 7.0F, 12.0F, 12.0F, 1.0F, new CubeDeformation(0.2F)), PartPose.offset(0.0F, 5.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityOrbiterModelAnimation.ConvertedEntityOrbiterModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Orbit.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Orbit2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
