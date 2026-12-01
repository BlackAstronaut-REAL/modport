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

public class ConvertedEntityDeviantChickenModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_chicken_model"), "main");
	private final ModelPart wingr3;
	private final ModelPart wingr;
	private final ModelPart head3;
	private final ModelPart body;
	private final ModelPart fin3;
	private final ModelPart wingl2;
	private final ModelPart wingr2;
	private final ModelPart fin1;
	private final ModelPart wingl3;
	private final ModelPart legr;
	private final ModelPart fin4;
	private final ModelPart head2;
	private final ModelPart legl;
	private final ModelPart head;
	private final ModelPart wingl;
	private final ModelPart fin2;
	private final ModelPart fin5;

	public ConvertedEntityDeviantChickenModel(ModelPart root) {
		this.root = root;
		this.wingr3 = root.getChild("wingr3");
		this.wingr = root.getChild("wingr");
		this.head3 = root.getChild("head3");
		this.body = root.getChild("body");
		this.fin3 = root.getChild("fin3");
		this.wingl2 = root.getChild("wingl2");
		this.wingr2 = root.getChild("wingr2");
		this.fin1 = root.getChild("fin1");
		this.wingl3 = root.getChild("wingl3");
		this.legr = root.getChild("legr");
		this.fin4 = root.getChild("fin4");
		this.head2 = root.getChild("head2");
		this.legl = root.getChild("legl");
		this.head = root.getChild("head");
		this.wingl = root.getChild("wingl");
		this.fin2 = root.getChild("fin2");
		this.fin5 = root.getChild("fin5");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition wingr3 = partdefinition.addOrReplaceChild("wingr3",
				CubeListBuilder.create().texOffs(33, 5).mirror().addBox(0.0F, 4.0F, 1.0F, 1.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-4.0F, 7.0F, 0.0F));

		PartDefinition wingr = partdefinition.addOrReplaceChild("wingr",
				CubeListBuilder.create().texOffs(24, 13).addBox(0.0F, 0.0F, -3.0F, 1.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 7.0F, 0.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(14, 0).addBox(-2.0F, -4.0F, -4.0F, 4.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.0F, -4.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 9).addBox(-3.0F, -4.0F, -3.0F, 6.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 0.0F, 1.5707964F, 0.0F, 0.0F));

		PartDefinition fin3 = partdefinition.addOrReplaceChild("fin3",
				CubeListBuilder.create().texOffs(45, 15).addBox(-1.5F, -1.8F, -2.7F, 1.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 0.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition wingl2 = partdefinition.addOrReplaceChild("wingl2",
				CubeListBuilder.create().texOffs(33, 5).addBox(-1.0F, 4.0F, -3.0F, 1.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(4.0F, 7.0F, 0.0F));

		PartDefinition wingr2 = partdefinition.addOrReplaceChild("wingr2",
				CubeListBuilder.create().texOffs(33, 5).mirror().addBox(0.0F, 4.0F, -3.0F, 1.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-4.0F, 7.0F, 0.0F));

		PartDefinition fin1 = partdefinition.addOrReplaceChild("fin1",
				CubeListBuilder.create().texOffs(45, 15).addBox(-2.5F, -3.8F, -1.8F, 1.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 0.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition wingl3 = partdefinition.addOrReplaceChild("wingl3",
				CubeListBuilder.create().texOffs(33, 5).addBox(-1.0F, 4.0F, 1.0F, 1.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(4.0F, 7.0F, 0.0F));

		PartDefinition legr = partdefinition.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(45, 0).addBox(-1.0F, 0.0F, -3.0F, 3.0F, 11.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 13.0F, 1.0F));

		PartDefinition fin4 = partdefinition.addOrReplaceChild("fin4",
				CubeListBuilder.create().texOffs(45, 15).addBox(-0.5F, -3.8F, -2.7F, 1.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 0.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(14, 4).addBox(-1.0F, -2.0F, -3.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.0F, -4.0F));

		PartDefinition legl = partdefinition.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(45, 0).addBox(-1.0F, 0.0F, -3.0F, 3.0F, 11.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, 13.0F, 1.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -6.0F, -2.0F, 4.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.0F, -4.0F));

		PartDefinition wingl = partdefinition.addOrReplaceChild("wingl",
				CubeListBuilder.create().texOffs(24, 13).addBox(-1.0F, 0.0F, -3.0F, 1.0F, 4.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(4.0F, 7.0F, 0.0F));

		PartDefinition fin2 = partdefinition.addOrReplaceChild("fin2",
				CubeListBuilder.create().texOffs(45, 15).addBox(0.5F, -1.8F, -2.7F, 1.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 0.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition fin5 = partdefinition.addOrReplaceChild("fin5",
				CubeListBuilder.create().texOffs(45, 15).addBox(1.5F, -3.8F, -1.8F, 1.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 0.0F, 0.7853982F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantChickenModelAnimation.ConvertedEntityDeviantChickenModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDeviantChickenModelAnimation.ConvertedEntityDeviantChickenModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head3").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.wingr3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingl2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingl3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fin5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
