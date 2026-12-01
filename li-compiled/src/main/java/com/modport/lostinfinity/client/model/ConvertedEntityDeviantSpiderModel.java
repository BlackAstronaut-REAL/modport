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

public class ConvertedEntityDeviantSpiderModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_spider_model"), "main");
	private final ModelPart leg7;
	private final ModelPart pincer3;
	private final ModelPart pincer4;
	private final ModelPart body1;
	private final ModelPart fin3;
	private final ModelPart horn2;
	private final ModelPart fin1;
	private final ModelPart head;
	private final ModelPart fin2;
	private final ModelPart leg1;
	private final ModelPart fin4;
	private final ModelPart pincer1;
	private final ModelPart pincer2;
	private final ModelPart leg2;
	private final ModelPart leg4;
	private final ModelPart leg6;
	private final ModelPart leg3;
	private final ModelPart leg8;
	private final ModelPart horn1;
	private final ModelPart leg5;
	private final ModelPart body2;

	public ConvertedEntityDeviantSpiderModel(ModelPart root) {
		this.root = root;
		this.leg7 = root.getChild("leg7");
		this.pincer3 = root.getChild("pincer3");
		this.pincer4 = root.getChild("pincer4");
		this.body1 = root.getChild("body1");
		this.fin3 = root.getChild("fin3");
		this.horn2 = root.getChild("horn2");
		this.fin1 = root.getChild("fin1");
		this.head = root.getChild("head");
		this.fin2 = root.getChild("fin2");
		this.leg1 = root.getChild("leg1");
		this.fin4 = root.getChild("fin4");
		this.pincer1 = root.getChild("pincer1");
		this.pincer2 = root.getChild("pincer2");
		this.leg2 = root.getChild("leg2");
		this.leg4 = root.getChild("leg4");
		this.leg6 = root.getChild("leg6");
		this.leg3 = root.getChild("leg3");
		this.leg8 = root.getChild("leg8");
		this.horn1 = root.getChild("horn1");
		this.leg5 = root.getChild("leg5");
		this.body2 = root.getChild("body2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition leg7 = partdefinition.addOrReplaceChild("leg7",
				CubeListBuilder.create().texOffs(18, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 15.0F, -1.0F, 0.0F, 0.7853982F, 0.7853982F));

		PartDefinition pincer3 = partdefinition.addOrReplaceChild("pincer3",
				CubeListBuilder.create().texOffs(45, 48).addBox(-3.0F, 1.5F, -11.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -3.0F));

		PartDefinition pincer4 = partdefinition.addOrReplaceChild("pincer4",
				CubeListBuilder.create().texOffs(45, 48).mirror().addBox(1.0F, 1.5F, -11.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 15.0F, -3.0F));

		PartDefinition body1 = partdefinition.addOrReplaceChild("body1",
				CubeListBuilder.create().texOffs(0, 12).addBox(-5.0F, -4.0F, -6.0F, 10.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 9.0F));

		PartDefinition fin3 = partdefinition.addOrReplaceChild("fin3",
				CubeListBuilder.create().texOffs(0, 34).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, 5.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition horn2 = partdefinition.addOrReplaceChild("horn2",
				CubeListBuilder.create().texOffs(39, 26).addBox(-2.0F, -2.0F, -11.0F, 4.0F, 4.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 15.0F, -3.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition fin1 = partdefinition.addOrReplaceChild("fin1",
				CubeListBuilder.create().texOffs(0, 34).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, 13.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(32, 4).addBox(-4.0F, -4.0F, -8.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -3.0F));

		PartDefinition fin2 = partdefinition.addOrReplaceChild("fin2",
				CubeListBuilder.create().texOffs(0, 34).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, 9.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition leg1 = partdefinition.addOrReplaceChild("leg1",
				CubeListBuilder.create().texOffs(18, 0).addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 15.0F, 2.0F, 0.0F, 0.7853982F, -0.7853982F));

		PartDefinition fin4 = partdefinition.addOrReplaceChild("fin4",
				CubeListBuilder.create().texOffs(0, 34).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 15.0F, 1.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition pincer1 = partdefinition.addOrReplaceChild("pincer1",
				CubeListBuilder.create().texOffs(32, 48).mirror().addBox(-5.0F, 1.0F, -11.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 15.0F, -3.0F));

		PartDefinition pincer2 = partdefinition.addOrReplaceChild("pincer2",
				CubeListBuilder.create().texOffs(32, 48).addBox(3.0F, 1.0F, -11.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -3.0F));

		PartDefinition leg2 = partdefinition.addOrReplaceChild("leg2",
				CubeListBuilder.create().texOffs(18, 0).addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 15.0F, 0.0F, 0.0F, -0.3926991F, -0.5811946F));

		PartDefinition leg4 = partdefinition.addOrReplaceChild("leg4",
				CubeListBuilder.create().texOffs(18, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 15.0F, 2.0F, 0.0F, -0.7853982F, 0.7853982F));

		PartDefinition leg6 = partdefinition.addOrReplaceChild("leg6",
				CubeListBuilder.create().texOffs(18, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 15.0F, 0.0F, 0.0F, 0.3926991F, 0.5811946F));

		PartDefinition leg3 = partdefinition.addOrReplaceChild("leg3",
				CubeListBuilder.create().texOffs(18, 0).addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 15.0F, -1.0F, 0.0F, -0.7853982F, -0.7853982F));

		PartDefinition leg8 = partdefinition.addOrReplaceChild("leg8",
				CubeListBuilder.create().texOffs(18, 0).addBox(-15.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 15.0F, 1.0F, 0.0F, 0.3926991F, -0.5811946F));

		PartDefinition horn1 = partdefinition.addOrReplaceChild("horn1",
				CubeListBuilder.create().texOffs(39, 40).addBox(-1.5F, -1.5F, -14.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 15.0F, -3.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition leg5 = partdefinition.addOrReplaceChild("leg5",
				CubeListBuilder.create().texOffs(18, 0).addBox(-1.0F, -1.0F, -1.0F, 16.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 15.0F, 1.0F, 0.0F, -0.3926991F, 0.5811946F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantSpiderModelAnimation.ConvertedEntityDeviantSpiderModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDeviantSpiderModelAnimation.ConvertedEntityDeviantSpiderModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.leg7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.pincer3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.pincer4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.pincer1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.pincer2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
