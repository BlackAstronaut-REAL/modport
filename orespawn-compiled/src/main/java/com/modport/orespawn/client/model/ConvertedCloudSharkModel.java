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

public class ConvertedCloudSharkModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_cloud_shark_model"), "main");
	private final ModelPart body;
	private final ModelPart head;
	private final ModelPart jaw;
	private final ModelPart topfin;
	private final ModelPart bbody;
	private final ModelPart fins;
	private final ModelPart leftfin;
	private final ModelPart rightfin;

	public ConvertedCloudSharkModel(ModelPart root) {
		this.root = root;
		this.body = root.getChild("body");
		this.head = root.getChild("head");
		this.jaw = root.getChild("jaw");
		this.topfin = root.getChild("topfin");
		this.bbody = root.getChild("bbody");
		this.fins = root.getChild("fins");
		this.leftfin = root.getChild("leftfin");
		this.rightfin = root.getChild("rightfin");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 8.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 11.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 51).addBox(-2.5F, 0.0F, -8.0F, 5.0F, 5.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 11.0F, 0.0F));

		PartDefinition jaw = partdefinition.addOrReplaceChild("jaw",
				CubeListBuilder.create().texOffs(42, 0).addBox(-2.5F, 0.0F, -6.0F, 5.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 15.0F, 0.0F, 0.5056291F, 0.0F, 0.0F));

		PartDefinition topfin = partdefinition.addOrReplaceChild("topfin",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.5F, 11.0F, 5.0F, 0.935765F, 0.0F, 0.0F));

		PartDefinition bbody = partdefinition.addOrReplaceChild("bbody",
				CubeListBuilder.create().texOffs(0, 9).addBox(-2.0F, 0.0F, 0.0F, 4.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 11.0F, 15.0F));

		PartDefinition fins = partdefinition.addOrReplaceChild("fins",
				CubeListBuilder.create().texOffs(0, 24).addBox(0.0F, 0.0F, 0.0F, 0.0F, 10.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 16.0F, 16.0F, 0.9220296F, 0.0F, 0.0F));

		PartDefinition leftfin = partdefinition.addOrReplaceChild("leftfin",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 16.0F, 6.0F, -0.6108652F, 1.134464F, -0.6108652F));

		PartDefinition rightfin = partdefinition.addOrReplaceChild("rightfin",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 0.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 16.0F, 6.0F, -0.6283185F, -1.134464F, 0.6108652F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedCloudSharkModelAnimation.ConvertedCloudSharkModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.topfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bbody.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fins.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightfin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
