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

public class ConvertedEntityGnawerModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_gnawer_model"), "main");
	private final ModelPart legfr;
	private final ModelPart tendril4;
	private final ModelPart legfl;
	private final ModelPart tendril3;
	private final ModelPart tendril2;
	private final ModelPart mouthbr;
	private final ModelPart legbr;
	private final ModelPart body;
	private final ModelPart body2;
	private final ModelPart legbl;
	private final ModelPart mouthbl;
	private final ModelPart tendril1;
	private final ModelPart mouthtl;
	private final ModelPart mouthtr;
	private final ModelPart head;

	public ConvertedEntityGnawerModel(ModelPart root) {
		this.root = root;
		this.legfr = root.getChild("legfr");
		this.tendril4 = root.getChild("tendril4");
		this.legfl = root.getChild("legfl");
		this.tendril3 = root.getChild("tendril3");
		this.tendril2 = root.getChild("tendril2");
		this.mouthbr = root.getChild("mouthbr");
		this.legbr = root.getChild("legbr");
		this.body = root.getChild("body");
		this.body2 = root.getChild("body2");
		this.legbl = root.getChild("legbl");
		this.mouthbl = root.getChild("mouthbl");
		this.tendril1 = root.getChild("tendril1");
		this.mouthtl = root.getChild("mouthtl");
		this.mouthtr = root.getChild("mouthtr");
		this.head = root.getChild("head");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition legfr = partdefinition.addOrReplaceChild("legfr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 18.0F, -2.0F));

		PartDefinition tendril4 = partdefinition.addOrReplaceChild("tendril4",
				CubeListBuilder.create().texOffs(26, 0).addBox(-0.5F, -0.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(1.5F, 12.0F, -7.5F));

		PartDefinition legfl = partdefinition.addOrReplaceChild("legfl",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 18.0F, -2.0F));

		PartDefinition tendril3 = partdefinition.addOrReplaceChild("tendril3",
				CubeListBuilder.create().texOffs(26, 0).addBox(-0.5F, -0.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.5F, 12.0F, -7.5F));

		PartDefinition tendril2 = partdefinition.addOrReplaceChild("tendril2",
				CubeListBuilder.create().texOffs(26, 0).addBox(-0.5F, -0.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.5F, 14.5F, -7.5F));

		PartDefinition mouthbr = partdefinition.addOrReplaceChild("mouthbr",
				CubeListBuilder.create().texOffs(34, 18).addBox(-2.0F, -2.0F, -7.0F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 15.0F, -8.0F));

		PartDefinition legbr = partdefinition.addOrReplaceChild("legbr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 18.0F, 10.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(28, 38).addBox(-5.0F, -10.0F, -7.0F, 10.0F, 16.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 11.0F, 5.0F, 1.5707964F, 0.0F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(0, 28).addBox(-3.0F, -5.0F, -7.0F, 6.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 11.5F, 5.0F));

		PartDefinition legbl = partdefinition.addOrReplaceChild("legbl",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 18.0F, 10.0F));

		PartDefinition mouthbl = partdefinition.addOrReplaceChild("mouthbl",
				CubeListBuilder.create().texOffs(34, 18).mirror().addBox(-2.0F, -2.0F, -7.0F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.0F, 15.0F, -8.0F));

		PartDefinition tendril1 = partdefinition.addOrReplaceChild("tendril1",
				CubeListBuilder.create().texOffs(26, 0).addBox(-0.5F, -0.5F, -5.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(1.5F, 14.5F, -7.5F));

		PartDefinition mouthtl = partdefinition.addOrReplaceChild("mouthtl",
				CubeListBuilder.create().texOffs(34, 1).mirror().addBox(-2.0F, -2.0F, -7.0F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.0F, 11.0F, -8.0F));

		PartDefinition mouthtr = partdefinition.addOrReplaceChild("mouthtr",
				CubeListBuilder.create().texOffs(34, 1).addBox(-2.0F, -2.0F, -7.0F, 4.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 11.0F, -8.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, -4.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityGnawerModelAnimation.ConvertedEntityGnawerModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityGnawerModelAnimation.ConvertedEntityGnawerModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.legfr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tendril4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tendril3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tendril2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouthbr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legbl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouthbl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tendril1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouthtl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouthtr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
