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

public class ConvertedEntityFyreweedModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_fyreweed_model"), "main");
	private final ModelPart bulb;
	private final ModelPart bulb5;
	private final ModelPart bulb3;
	private final ModelPart bulb4;
	private final ModelPart vine1;
	private final ModelPart bulb2;
	private final ModelPart bulb6;
	private final ModelPart vine2;

	public ConvertedEntityFyreweedModel(ModelPart root) {
		this.root = root;
		this.bulb = root.getChild("bulb");
		this.bulb5 = root.getChild("bulb5");
		this.bulb3 = root.getChild("bulb3");
		this.bulb4 = root.getChild("bulb4");
		this.vine1 = root.getChild("vine1");
		this.bulb2 = root.getChild("bulb2");
		this.bulb6 = root.getChild("bulb6");
		this.vine2 = root.getChild("vine2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition bulb = partdefinition.addOrReplaceChild("bulb",
				CubeListBuilder.create().texOffs(0, 39).addBox(-6.0F, 16.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -5.0F, 0.0F));

		PartDefinition bulb5 = partdefinition.addOrReplaceChild("bulb5",
				CubeListBuilder.create().texOffs(0, 39).addBox(3.0F, 14.0F, 3.0F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -5.0F, 0.0F));

		PartDefinition bulb3 = partdefinition.addOrReplaceChild("bulb3",
				CubeListBuilder.create().texOffs(0, 39).addBox(-6.0F, 14.0F, -6.0F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -5.0F, 0.0F));

		PartDefinition bulb4 = partdefinition.addOrReplaceChild("bulb4",
				CubeListBuilder.create().texOffs(0, 39).addBox(3.0F, 14.0F, -6.0F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -5.0F, 0.0F));

		PartDefinition vine1 = partdefinition.addOrReplaceChild("vine1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 16.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -5.0F, 0.0F));

		PartDefinition bulb2 = partdefinition.addOrReplaceChild("bulb2",
				CubeListBuilder.create().texOffs(10, 17).addBox(-5.0F, 17.0F, -5.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -5.0F, 0.0F));

		PartDefinition bulb6 = partdefinition.addOrReplaceChild("bulb6",
				CubeListBuilder.create().texOffs(0, 39).addBox(-6.0F, 14.0F, 3.0F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -5.0F, 0.0F));

		PartDefinition vine2 = partdefinition.addOrReplaceChild("vine2",
				CubeListBuilder.create().texOffs(43, 0).addBox(-1.0F, 0.0F, -4.0F, 1.0F, 16.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -5.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityFyreweedModelAnimation.ConvertedEntityFyreweedModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.bulb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bulb5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bulb3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bulb4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.vine1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bulb2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bulb6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.vine2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
