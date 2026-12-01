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

public class ConvertedEntityBombDroneModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_bomb_drone_model"), "main");
	private final ModelPart Drone;
	private final ModelPart Rotor1;
	private final ModelPart Rotor3;
	private final ModelPart Rotor2;
	private final ModelPart Rotor4;

	public ConvertedEntityBombDroneModel(ModelPart root) {
		this.root = root;
		this.Drone = root.getChild("Drone");
		this.Rotor1 = this.Drone.getChild("Rotor1");
		this.Rotor3 = this.Drone.getChild("Rotor3");
		this.Rotor2 = this.Drone.getChild("Rotor2");
		this.Rotor4 = this.Drone.getChild("Rotor4");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Drone = partdefinition.addOrReplaceChild("Drone",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, 2.0F, -8.0F, 16.0F, 3.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(0, 36).addBox(2.0F, 5.0F, -7.0F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.5F)).texOffs(0, 36).addBox(-7.0F, 5.0F, -7.0F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.5F)).texOffs(0, 36).addBox(-7.0F, 5.0F, 2.0F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.5F)).texOffs(0, 36).addBox(2.0F, 5.0F, 2.0F, 5.0F, 3.0F, 5.0F, new CubeDeformation(0.5F)).texOffs(38, 29).addBox(-0.5F, -4.9000001F, -6.0F, 1.0F, 7.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(0, 19).addBox(-5.0F, -4.0F, -5.0F, 10.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(0, 45).addBox(-5.0F, 1.0F, -5.0F, 10.0F, 1.0F, 10.0F, new CubeDeformation(0.2F)).texOffs(31, 20).addBox(-6.0F, -5.0F, -0.5F, 12.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		PartDefinition Rotor1 = Drone.addOrReplaceChild("Rotor1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, -2.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(5, 0).addBox(0.5F, 0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(5, 6).addBox(-0.5F, 0.5F, -2.5F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(5, 10).addBox(-0.5F, 0.5F, 0.5F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(5, 3).addBox(-2.5F, 0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 7.0F, -4.5F));

		PartDefinition Rotor3 = Drone.addOrReplaceChild("Rotor3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, -2.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(5, 0).addBox(0.5F, 0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(5, 6).addBox(-0.5F, 0.5F, -2.5F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(5, 10).addBox(-0.5F, 0.5F, 0.5F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(5, 3).addBox(-2.5F, 0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(4.5F, 7.0F, 4.5F));

		PartDefinition Rotor2 = Drone.addOrReplaceChild("Rotor2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, -2.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(5, 0).addBox(0.5F, 0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(5, 6).addBox(-0.5F, 0.5F, -2.5F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(5, 10).addBox(-0.5F, 0.5F, 0.5F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(5, 3).addBox(-2.5F, 0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.5F, 7.0F, -4.5F));

		PartDefinition Rotor4 = Drone.addOrReplaceChild("Rotor4",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, -2.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(5, 0).addBox(0.5F, 0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(5, 6).addBox(-0.5F, 0.5F, -2.5F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(5, 10).addBox(-0.5F, 0.5F, 0.5F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(5, 3).addBox(-2.5F, 0.5F, -0.5F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.5F, 7.0F, 4.5F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityBombDroneModelAnimation.ConvertedEntityBombDroneModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Drone.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
