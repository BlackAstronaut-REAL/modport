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

public class ConvertedEntityDeviantAmalgamModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_amalgam_model"), "main");
	private final ModelPart legflt;
	private final ModelPart rightarm;
	private final ModelPart staff2;
	private final ModelPart legfrt;
	private final ModelPart legfrm;
	private final ModelPart legflm;
	private final ModelPart backfins;
	private final ModelPart legfr;
	private final ModelPart headoutside;
	private final ModelPart head;
	private final ModelPart body;
	private final ModelPart legfl;
	private final ModelPart staff1;
	private final ModelPart leftarm;

	public ConvertedEntityDeviantAmalgamModel(ModelPart root) {
		this.root = root;
		this.legflt = root.getChild("legflt");
		this.rightarm = root.getChild("rightarm");
		this.staff2 = root.getChild("staff2");
		this.legfrt = root.getChild("legfrt");
		this.legfrm = root.getChild("legfrm");
		this.legflm = root.getChild("legflm");
		this.backfins = root.getChild("backfins");
		this.legfr = root.getChild("legfr");
		this.headoutside = root.getChild("headoutside");
		this.head = root.getChild("head");
		this.body = root.getChild("body");
		this.legfl = root.getChild("legfl");
		this.staff1 = root.getChild("staff1");
		this.leftarm = root.getChild("leftarm");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition legflt = partdefinition.addOrReplaceChild("legflt",
				CubeListBuilder.create().texOffs(80, 0).mirror().addBox(-6.0F, -2.0F, -2.0F, 8.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(8.0F, 13.0F, -2.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition rightarm = partdefinition.addOrReplaceChild("rightarm",
				CubeListBuilder.create().texOffs(40, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 17.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 2.0F, 0.0F, 0.0F, 0.0F, 0.4363323F));

		PartDefinition staff2 = partdefinition.addOrReplaceChild("staff2",
				CubeListBuilder.create().texOffs(38, 50).addBox(-3.0F, -9.0F, -12.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 2.0F, 0.0F, 0.6108652F, 0.0F, 0.4363323F));

		PartDefinition legfrt = partdefinition.addOrReplaceChild("legfrt",
				CubeListBuilder.create().texOffs(80, 0).addBox(-2.0F, -2.0F, -2.0F, 8.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, 13.0F, -2.0F, 0.0F, -0.7853982F, 0.0F));

		PartDefinition legfrm = partdefinition.addOrReplaceChild("legfrm",
				CubeListBuilder.create().texOffs(90, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 13.0F, -2.0F));

		PartDefinition legflm = partdefinition.addOrReplaceChild("legflm",
				CubeListBuilder.create().texOffs(90, 16).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, 13.0F, -2.0F));

		PartDefinition backfins = partdefinition.addOrReplaceChild("backfins",
				CubeListBuilder.create().texOffs(50, 0).addBox(-3.0F, 0.0F, 0.0F, 6.0F, 18.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 2.0F, 0.0F));

		PartDefinition legfr = partdefinition.addOrReplaceChild("legfr",
				CubeListBuilder.create().texOffs(100, 16).addBox(-2.0F, 2.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.0F, 13.0F, -2.0F));

		PartDefinition headoutside = partdefinition.addOrReplaceChild("headoutside",
				CubeListBuilder.create().texOffs(0, 18).addBox(-4.5F, -8.5F, -4.5F, 9.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(10, 38).addBox(-5.0F, 0.0F, -2.0F, 10.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition legfl = partdefinition.addOrReplaceChild("legfl",
				CubeListBuilder.create().texOffs(100, 16).addBox(-2.0F, 2.0F, -2.0F, 4.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, 13.0F, -2.0F));

		PartDefinition staff1 = partdefinition.addOrReplaceChild("staff1",
				CubeListBuilder.create().texOffs(58, 35).addBox(-0.5F, -3.0F, -9.0F, 1.0F, 18.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 2.0F, 0.0F, 0.6108652F, 0.0F, 0.4363323F));

		PartDefinition leftarm = partdefinition.addOrReplaceChild("leftarm",
				CubeListBuilder.create().texOffs(40, 0).mirror().addBox(-1.0F, 0.0F, -1.0F, 2.0F, 16.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(5.0F, 2.0F, 0.0F, 0.0F, 0.0F, -0.4363323F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantAmalgamModelAnimation.ConvertedEntityDeviantAmalgamModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDeviantAmalgamModelAnimation.ConvertedEntityDeviantAmalgamModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.legflt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rightarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.staff2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfrt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfrm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legflm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.backfins.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headoutside.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legfl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.staff1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leftarm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
