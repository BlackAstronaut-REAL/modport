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

public class ConvertedEntityAspectModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_aspect_model"), "main");
	private final ModelPart horn3;
	private final ModelPart horn5;
	private final ModelPart backfin;
	private final ModelPart headinside;
	private final ModelPart horn1;
	private final ModelPart horn4;
	private final ModelPart horn2;
	private final ModelPart horn6;
	private final ModelPart head;

	public ConvertedEntityAspectModel(ModelPart root) {
		this.root = root;
		this.horn3 = root.getChild("horn3");
		this.horn5 = root.getChild("horn5");
		this.backfin = root.getChild("backfin");
		this.headinside = root.getChild("headinside");
		this.horn1 = root.getChild("horn1");
		this.horn4 = root.getChild("horn4");
		this.horn2 = root.getChild("horn2");
		this.horn6 = root.getChild("horn6");
		this.head = root.getChild("head");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition horn3 = partdefinition.addOrReplaceChild("horn3",
				CubeListBuilder.create().texOffs(0, 55).addBox(-5.0F, -5.5F, -9.5F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, 0.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition horn5 = partdefinition.addOrReplaceChild("horn5",
				CubeListBuilder.create().texOffs(15, 55).addBox(-4.5F, -8.5F, -9.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, 0.0F, -0.1221731F, 0.0F, 0.0F));

		PartDefinition backfin = partdefinition.addOrReplaceChild("backfin",
				CubeListBuilder.create().texOffs(31, 37).addBox(-3.5F, -0.5F, 3.0F, 7.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, 0.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition headinside = partdefinition.addOrReplaceChild("headinside",
				CubeListBuilder.create().texOffs(0, 26).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, 0.0F));

		PartDefinition horn1 = partdefinition.addOrReplaceChild("horn1",
				CubeListBuilder.create().texOffs(0, 43).addBox(-5.5F, -4.5F, -7.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, 0.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition horn4 = partdefinition.addOrReplaceChild("horn4",
				CubeListBuilder.create().texOffs(0, 55).addBox(3.0F, -5.5F, -9.5F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, 0.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition horn2 = partdefinition.addOrReplaceChild("horn2",
				CubeListBuilder.create().texOffs(0, 43).addBox(2.5F, -4.5F, -7.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, 0.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition horn6 = partdefinition.addOrReplaceChild("horn6",
				CubeListBuilder.create().texOffs(15, 55).addBox(3.5F, -8.5F, -9.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 5.0F, 0.0F, -0.1221731F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -6.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 5.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityAspectModelAnimation.ConvertedEntityAspectModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.horn3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.backfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headinside.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.horn6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
