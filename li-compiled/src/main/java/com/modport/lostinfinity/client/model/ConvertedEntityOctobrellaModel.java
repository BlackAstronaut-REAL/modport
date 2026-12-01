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

public class ConvertedEntityOctobrellaModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_octobrella_model"), "main");
	private final ModelPart GlowCube;
	private final ModelPart Head;
	private final ModelPart Body;
	private final ModelPart Leg1;
	private final ModelPart Leg1P2;
	private final ModelPart Leg1P3;
	private final ModelPart Leg5;
	private final ModelPart Leg5P2;
	private final ModelPart Leg5P3;
	private final ModelPart Leg2;
	private final ModelPart Leg2P2;
	private final ModelPart Leg2P3;
	private final ModelPart Leg4;
	private final ModelPart Leg4P2;
	private final ModelPart Leg4P3;
	private final ModelPart Leg6;
	private final ModelPart Leg6P2;
	private final ModelPart Leg6P3;
	private final ModelPart Leg8;
	private final ModelPart Leg8P2;
	private final ModelPart Leg8P3;
	private final ModelPart Leg3;
	private final ModelPart Leg3P2;
	private final ModelPart Leg3P3;
	private final ModelPart Leg7;
	private final ModelPart Leg7P2;
	private final ModelPart Leg7P3;

	public ConvertedEntityOctobrellaModel(ModelPart root) {
		this.root = root;
		this.GlowCube = root.getChild("GlowCube");
		this.Head = root.getChild("Head");
		this.Body = root.getChild("Body");
		this.Leg1 = this.Body.getChild("Leg1");
		this.Leg1P2 = this.Leg1.getChild("Leg1P2");
		this.Leg1P3 = this.Leg1P2.getChild("Leg1P3");
		this.Leg5 = this.Body.getChild("Leg5");
		this.Leg5P2 = this.Leg5.getChild("Leg5P2");
		this.Leg5P3 = this.Leg5P2.getChild("Leg5P3");
		this.Leg2 = this.Body.getChild("Leg2");
		this.Leg2P2 = this.Leg2.getChild("Leg2P2");
		this.Leg2P3 = this.Leg2P2.getChild("Leg2P3");
		this.Leg4 = this.Body.getChild("Leg4");
		this.Leg4P2 = this.Leg4.getChild("Leg4P2");
		this.Leg4P3 = this.Leg4P2.getChild("Leg4P3");
		this.Leg6 = this.Body.getChild("Leg6");
		this.Leg6P2 = this.Leg6.getChild("Leg6P2");
		this.Leg6P3 = this.Leg6P2.getChild("Leg6P3");
		this.Leg8 = this.Body.getChild("Leg8");
		this.Leg8P2 = this.Leg8.getChild("Leg8P2");
		this.Leg8P3 = this.Leg8P2.getChild("Leg8P3");
		this.Leg3 = this.Body.getChild("Leg3");
		this.Leg3P2 = this.Leg3.getChild("Leg3P2");
		this.Leg3P3 = this.Leg3P2.getChild("Leg3P3");
		this.Leg7 = this.Body.getChild("Leg7");
		this.Leg7P2 = this.Leg7.getChild("Leg7P2");
		this.Leg7P3 = this.Leg7P2.getChild("Leg7P3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition GlowCube = partdefinition.addOrReplaceChild("GlowCube",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -8.0F, -8.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(65, 12).addBox(-2.0F, -3.0F, -8.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(3, 6).addBox(8.0F, -1.0F, -7.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(3, 6).mirror().addBox(-3.0F, -1.0F, -7.0F, 1.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-3.0F, 15.0F, 3.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(57, 0).addBox(-2.0F, -17.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(-8.0F, -25.0F, -8.0F, 16.0F, 8.0F, 16.0F, new CubeDeformation(0.0F)).texOffs(80, 49).addBox(-6.0F, -28.0F, -6.0F, 12.0F, 3.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition Leg1 = Body.addOrReplaceChild("Leg1",
				CubeListBuilder.create().texOffs(75, 2).addBox(0.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, -20.0F, 0.0F));

		PartDefinition Leg1P2 = Leg1.addOrReplaceChild("Leg1P2",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(10.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg1P3 = Leg1P2.addOrReplaceChild("Leg1P3",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(9.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg5 = Body.addOrReplaceChild("Leg5",
				CubeListBuilder.create().texOffs(75, 2).addBox(0.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -20.0F, 0.0F, 0.0F, 3.1415999F, 0.0F));

		PartDefinition Leg5P2 = Leg5.addOrReplaceChild("Leg5P2",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(10.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg5P3 = Leg5P2.addOrReplaceChild("Leg5P3",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(9.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg2 = Body.addOrReplaceChild("Leg2",
				CubeListBuilder.create().texOffs(75, 2).addBox(0.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -20.0F, 5.0F, 0.0F, -0.7854F, 0.0F));

		PartDefinition Leg2P2 = Leg2.addOrReplaceChild("Leg2P2",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(10.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg2P3 = Leg2P2.addOrReplaceChild("Leg2P3",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(9.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg4 = Body.addOrReplaceChild("Leg4",
				CubeListBuilder.create().texOffs(75, 2).addBox(0.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, -20.0F, 5.0F, 0.0F, -2.3562F, 0.0F));

		PartDefinition Leg4P2 = Leg4.addOrReplaceChild("Leg4P2",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(10.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg4P3 = Leg4P2.addOrReplaceChild("Leg4P3",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(9.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg6 = Body.addOrReplaceChild("Leg6",
				CubeListBuilder.create().texOffs(75, 2).addBox(0.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, -20.0F, -5.0F, 0.0F, 2.3562F, 0.0F));

		PartDefinition Leg6P2 = Leg6.addOrReplaceChild("Leg6P2",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(10.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg6P3 = Leg6P2.addOrReplaceChild("Leg6P3",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(9.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg8 = Body.addOrReplaceChild("Leg8",
				CubeListBuilder.create().texOffs(75, 2).addBox(0.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -20.0F, -5.0F, 0.0F, 0.7854F, 0.0F));

		PartDefinition Leg8P2 = Leg8.addOrReplaceChild("Leg8P2",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(10.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg8P3 = Leg8P2.addOrReplaceChild("Leg8P3",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(9.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg3 = Body.addOrReplaceChild("Leg3",
				CubeListBuilder.create().texOffs(75, 2).addBox(0.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -20.0F, 7.0F, 0.0F, -1.5707999F, 0.0F));

		PartDefinition Leg3P2 = Leg3.addOrReplaceChild("Leg3P2",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(10.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg3P3 = Leg3P2.addOrReplaceChild("Leg3P3",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(9.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg7 = Body.addOrReplaceChild("Leg7",
				CubeListBuilder.create().texOffs(75, 2).addBox(0.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -20.0F, -7.0F, 0.0F, 1.5707999F, 0.0F));

		PartDefinition Leg7P2 = Leg7.addOrReplaceChild("Leg7P2",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(10.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		PartDefinition Leg7P3 = Leg7P2.addOrReplaceChild("Leg7P3",
				CubeListBuilder.create().texOffs(97, 12).addBox(-1.0F, -2.0F, -2.0F, 10.0F, 4.0F, 4.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(9.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.3491F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityOctobrellaModelAnimation.ConvertedEntityOctobrellaModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityOctobrellaModelAnimation.ConvertedEntityOctobrellaModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.GlowCube.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
