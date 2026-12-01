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

public class ConvertedEntityShimmerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_shimmer_model"), "main");
	private final ModelPart legl2;
	private final ModelPart spine3;
	private final ModelPart legr1;
	private final ModelPart body;
	private final ModelPart spine2;
	private final ModelPart legl3;
	private final ModelPart spine1;
	private final ModelPart legl1;
	private final ModelPart head;
	private final ModelPart body2;
	private final ModelPart legr2;
	private final ModelPart body5;
	private final ModelPart body3;
	private final ModelPart body4;
	private final ModelPart legr3;

	public ConvertedEntityShimmerModel(ModelPart root) {
		this.root = root;
		this.legl2 = root.getChild("legl2");
		this.spine3 = root.getChild("spine3");
		this.legr1 = root.getChild("legr1");
		this.body = root.getChild("body");
		this.spine2 = root.getChild("spine2");
		this.legl3 = root.getChild("legl3");
		this.spine1 = root.getChild("spine1");
		this.legl1 = root.getChild("legl1");
		this.head = root.getChild("head");
		this.body2 = root.getChild("body2");
		this.legr2 = root.getChild("legr2");
		this.body5 = root.getChild("body5");
		this.body3 = root.getChild("body3");
		this.body4 = root.getChild("body4");
		this.legr3 = root.getChild("legr3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition legl2 = partdefinition.addOrReplaceChild("legl2",
				CubeListBuilder.create().texOffs(32, 18).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 18.0F, 2.0F));

		PartDefinition spine3 = partdefinition.addOrReplaceChild("spine3",
				CubeListBuilder.create().texOffs(35, 0).addBox(-1.0F, -6.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 5.5F, -0.6108652F, 0.0F, 0.0F));

		PartDefinition legr1 = partdefinition.addOrReplaceChild("legr1",
				CubeListBuilder.create().texOffs(32, 18).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 18.0F, 5.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, 0.0F, 0.0F, 8.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -3.0F));

		PartDefinition spine2 = partdefinition.addOrReplaceChild("spine2",
				CubeListBuilder.create().texOffs(35, 0).addBox(-1.0F, -6.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 2.0F, -0.6108652F, 0.0F, 0.0F));

		PartDefinition legl3 = partdefinition.addOrReplaceChild("legl3",
				CubeListBuilder.create().texOffs(32, 18).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 18.0F, -1.0F));

		PartDefinition spine1 = partdefinition.addOrReplaceChild("spine1",
				CubeListBuilder.create().texOffs(35, 0).addBox(-1.0F, -6.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 15.0F, -1.5F, -0.6108652F, 0.0F, 0.0F));

		PartDefinition legl1 = partdefinition.addOrReplaceChild("legl1",
				CubeListBuilder.create().texOffs(32, 18).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 18.0F, 5.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 24).addBox(-2.0F, -2.0F, -1.0F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.5F, -4.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(0, 16).addBox(-6.0F, 0.0F, 0.0F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.5F, -2.0F));

		PartDefinition legr2 = partdefinition.addOrReplaceChild("legr2",
				CubeListBuilder.create().texOffs(32, 18).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 18.0F, 2.0F));

		PartDefinition body5 = partdefinition.addOrReplaceChild("body5",
				CubeListBuilder.create().texOffs(35, 5).addBox(-2.0F, -1.0F, 0.0F, 4.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 15.0F, -3.0F));

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(0, 16).addBox(-6.0F, 0.0F, 0.0F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.5F, 1.0F));

		PartDefinition body4 = partdefinition.addOrReplaceChild("body4",
				CubeListBuilder.create().texOffs(0, 16).addBox(-6.0F, 0.0F, 0.0F, 12.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.5F, 4.0F));

		PartDefinition legr3 = partdefinition.addOrReplaceChild("legr3",
				CubeListBuilder.create().texOffs(32, 18).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 18.0F, -1.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityShimmerModelAnimation.ConvertedEntityShimmerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.legl2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
