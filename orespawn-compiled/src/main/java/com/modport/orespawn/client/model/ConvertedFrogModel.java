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

public class ConvertedFrogModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_frog_model"), "main");
	private final ModelPart body;
	private final ModelPart jaw;
	private final ModelPart lfleg;
	private final ModelPart rfleg;
	private final ModelPart lleg1;
	private final ModelPart rleg1;
	private final ModelPart lleg2;
	private final ModelPart rleg2;
	private final ModelPart leye;
	private final ModelPart reye;

	public ConvertedFrogModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.jaw = root.getChild("jaw");
		this.lfleg = root.getChild("lfleg");
		this.rfleg = root.getChild("rfleg");
		this.lleg1 = root.getChild("lleg1");
		this.rleg1 = root.getChild("rleg1");
		this.lleg2 = root.getChild("lleg2");
		this.rleg2 = root.getChild("rleg2");
		this.leye = root.getChild("leye");
		this.reye = root.getChild("reye");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(41, 0).addBox(-4.0F, -10.0F, 0.0F, 8.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 24.0F, 2.0F, 0.7330383F, 0.0F, 0.0F));

		PartDefinition jaw = partdefinition.addOrReplaceChild("jaw",
				CubeListBuilder.create().texOffs(42, 15).addBox(-4.0F, -8.0F, 0.0F, 8.0F, 8.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 24.0F, 2.0F, 1.22173F, 0.0F, 0.0F));

		PartDefinition lfleg = partdefinition.addOrReplaceChild("lfleg",
				CubeListBuilder.create().texOffs(14, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 20.0F, 0.0F, -0.5235988F, 0.0F, -0.4712389F));

		PartDefinition rfleg = partdefinition.addOrReplaceChild("rfleg",
				CubeListBuilder.create().texOffs(20, 0).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 20.0F, 0.0F, -0.5235988F, 0.0F, 0.4712389F));

		PartDefinition lleg1 = partdefinition.addOrReplaceChild("lleg1",
				CubeListBuilder.create().texOffs(10, 8).addBox(0.0F, -9.0F, -1.0F, 1.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 24.0F, 3.0F, 0.0F, 0.0F, 0.2268928F));

		PartDefinition rleg1 = partdefinition.addOrReplaceChild("rleg1",
				CubeListBuilder.create().texOffs(18, 8).addBox(-1.0F, -9.0F, -1.0F, 1.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 24.0F, 3.0F, 0.0F, 0.0F, -0.2268928F));

		PartDefinition lleg2 = partdefinition.addOrReplaceChild("lleg2",
				CubeListBuilder.create().texOffs(11, 20).addBox(0.0F, 0.0F, 0.0F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 15.0F, 3.0F, 0.0F, 0.0F, -0.3839724F));

		PartDefinition rleg2 = partdefinition.addOrReplaceChild("rleg2",
				CubeListBuilder.create().texOffs(19, 20).addBox(-1.0F, 0.0F, 0.0F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 15.0F, 3.0F, 0.0F, 0.0F, 0.3839724F));

		PartDefinition leye = partdefinition.addOrReplaceChild("leye",
				CubeListBuilder.create().texOffs(0, 8).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 17.0F, -2.0F, 0.7330383F, 0.0F, 0.0F));

		PartDefinition reye = partdefinition.addOrReplaceChild("reye",
				CubeListBuilder.create().texOffs(0, 4).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 17.0F, -2.0F, 0.7330383F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedFrogModelAnimation.ConvertedFrogModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedFrogModelAnimation.ConvertedFrogModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.reye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
