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

public class ConvertedEntityDeviantBlazeModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_blaze_model"), "main");
	private final ModelPart rod4;
	private final ModelPart rod1p2;
	private final ModelPart rod4p2;
	private final ModelPart head3;
	private final ModelPart rod1;
	private final ModelPart vrod2;
	private final ModelPart vrod2p2;
	private final ModelPart head;
	private final ModelPart rod2;
	private final ModelPart vrod1p2;
	private final ModelPart rod3p2;
	private final ModelPart head2;
	private final ModelPart rod3;
	private final ModelPart rod2p2;
	private final ModelPart vrod1;

	public ConvertedEntityDeviantBlazeModel(ModelPart root) {
		this.root = root;
		this.rod4 = root.getChild("rod4");
		this.rod1p2 = root.getChild("rod1p2");
		this.rod4p2 = root.getChild("rod4p2");
		this.head3 = root.getChild("head3");
		this.rod1 = root.getChild("rod1");
		this.vrod2 = root.getChild("vrod2");
		this.vrod2p2 = root.getChild("vrod2p2");
		this.head = root.getChild("head");
		this.rod2 = root.getChild("rod2");
		this.vrod1p2 = root.getChild("vrod1p2");
		this.rod3p2 = root.getChild("rod3p2");
		this.head2 = root.getChild("head2");
		this.rod3 = root.getChild("rod3");
		this.rod2p2 = root.getChild("rod2p2");
		this.vrod1 = root.getChild("vrod1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition rod4 = partdefinition.addOrReplaceChild("rod4",
				CubeListBuilder.create().texOffs(0, 16).addBox(-6.0F, 5.0F, 4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rod1p2 = partdefinition.addOrReplaceChild("rod1p2",
				CubeListBuilder.create().texOffs(4, 22).addBox(-8.0F, 9.0F, -8.0F, 6.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rod4p2 = partdefinition.addOrReplaceChild("rod4p2",
				CubeListBuilder.create().texOffs(4, 22).addBox(-8.0F, 9.0F, 2.0F, 6.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head3 = partdefinition.addOrReplaceChild("head3",
				CubeListBuilder.create().texOffs(26, 0).addBox(1.0F, -7.0F, -4.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rod1 = partdefinition.addOrReplaceChild("rod1",
				CubeListBuilder.create().texOffs(0, 16).addBox(-6.0F, 5.0F, -6.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition vrod2 = partdefinition.addOrReplaceChild("vrod2",
				CubeListBuilder.create().texOffs(32, 16).addBox(-10.0F, -5.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition vrod2p2 = partdefinition.addOrReplaceChild("vrod2p2",
				CubeListBuilder.create().texOffs(44, 16).mirror().addBox(-16.0F, -5.0F, 0.0F, 6.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rod2 = partdefinition.addOrReplaceChild("rod2",
				CubeListBuilder.create().texOffs(0, 16).addBox(4.0F, 5.0F, -6.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition vrod1p2 = partdefinition.addOrReplaceChild("vrod1p2",
				CubeListBuilder.create().texOffs(44, 16).addBox(10.0F, -5.0F, 0.0F, 6.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rod3p2 = partdefinition.addOrReplaceChild("rod3p2",
				CubeListBuilder.create().texOffs(4, 22).addBox(2.0F, 9.0F, 2.0F, 6.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(26, 0).addBox(-4.0F, -7.0F, -4.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rod3 = partdefinition.addOrReplaceChild("rod3",
				CubeListBuilder.create().texOffs(0, 16).addBox(4.0F, 5.0F, 4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition rod2p2 = partdefinition.addOrReplaceChild("rod2p2",
				CubeListBuilder.create().texOffs(4, 22).addBox(2.0F, 9.0F, -8.0F, 6.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition vrod1 = partdefinition.addOrReplaceChild("vrod1",
				CubeListBuilder.create().texOffs(32, 16).addBox(8.0F, -5.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDeviantBlazeModelAnimation.ConvertedEntityDeviantBlazeModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head3").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.rod4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rod1p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rod4p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rod1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.vrod2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.vrod2p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rod2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.vrod1p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rod3p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rod3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rod2p2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.vrod1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
