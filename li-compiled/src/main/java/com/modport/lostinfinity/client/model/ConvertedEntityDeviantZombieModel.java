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

public class ConvertedEntityDeviantZombieModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_zombie_model"), "main");
	private final ModelPart arml2;
	private final ModelPart body3;
	private final ModelPart armr2;
	private final ModelPart head2;
	private final ModelPart legr;
	private final ModelPart head;
	private final ModelPart legl;
	private final ModelPart body;
	private final ModelPart armr;
	private final ModelPart body2;
	private final ModelPart arml;

	public ConvertedEntityDeviantZombieModel(ModelPart root) {
		this.root = root;
		this.arml2 = root.getChild("arml2");
		this.body3 = root.getChild("body3");
		this.armr2 = root.getChild("armr2");
		this.head2 = root.getChild("head2");
		this.legr = root.getChild("legr");
		this.head = root.getChild("head");
		this.legl = root.getChild("legl");
		this.body = root.getChild("body");
		this.armr = root.getChild("armr");
		this.body2 = root.getChild("body2");
		this.arml = root.getChild("arml");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition arml2 = partdefinition.addOrReplaceChild("arml2",
				CubeListBuilder.create().texOffs(46, 28).mirror().addBox(2.0F, 10.0F, -2.0F, 1.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, 2.0F, 0.5F));

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(36, 47).addBox(-4.5F, 0.0F, -2.0F, 9.0F, 12.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.3490658F, 0.0F, 0.0F));

		PartDefinition armr2 = partdefinition.addOrReplaceChild("armr2",
				CubeListBuilder.create().texOffs(46, 28).addBox(-3.0F, 10.0F, -2.0F, 1.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 2.0F, 0.5F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(0, 46).addBox(-4.5F, -8.5F, -4.5F, 9.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 0.0F));

		PartDefinition legr = partdefinition.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 10.0F, 4.5F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 0.0F));

		PartDefinition legl = partdefinition.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, 10.0F, 4.5F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.3490658F, 0.0F, 0.0F));

		PartDefinition armr = partdefinition.addOrReplaceChild("armr",
				CubeListBuilder.create().texOffs(48, 0).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 2.0F, 0.5F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(27, 33).addBox(-2.0F, 0.0F, 2.0F, 4.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.3490658F, 0.0F, 0.0F));

		PartDefinition arml = partdefinition.addOrReplaceChild("arml",
				CubeListBuilder.create().texOffs(48, 0).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, 2.0F, 0.5F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantZombieModelAnimation.ConvertedEntityDeviantZombieModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDeviantZombieModelAnimation.ConvertedEntityDeviantZombieModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head2").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.arml2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
