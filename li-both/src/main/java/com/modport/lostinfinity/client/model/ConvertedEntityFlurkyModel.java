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

public class ConvertedEntityFlurkyModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_flurky_model"), "main");
	private final ModelPart tail;
	private final ModelPart legr;
	private final ModelPart legl;
	private final ModelPart headbottom;
	private final ModelPart headbottom2;
	private final ModelPart headbottom4;
	private final ModelPart headtop3;
	private final ModelPart armr;
	private final ModelPart tail2;
	private final ModelPart body;
	private final ModelPart headbottom3;
	private final ModelPart headtop;
	private final ModelPart arml;
	private final ModelPart headtop2;

	public ConvertedEntityFlurkyModel(ModelPart root) {
		this.root = root;
		this.tail = root.getChild("tail");
		this.legr = root.getChild("legr");
		this.legl = root.getChild("legl");
		this.headbottom = root.getChild("headbottom");
		this.headbottom2 = this.headbottom.getChild("headbottom2");
		this.headbottom4 = this.headbottom.getChild("headbottom4");
		this.headtop3 = this.headbottom.getChild("headtop3");
		this.armr = root.getChild("armr");
		this.tail2 = root.getChild("tail2");
		this.body = root.getChild("body");
		this.headbottom3 = this.headbottom.getChild("headbottom3");
		this.headtop = this.headbottom.getChild("headtop");
		this.arml = root.getChild("arml");
		this.headtop2 = this.headbottom.getChild("headtop2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition tail = partdefinition.addOrReplaceChild("tail",
				CubeListBuilder.create().texOffs(2, 46).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 1.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition legr = partdefinition.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, 12.0F, 0.1F));

		PartDefinition legl = partdefinition.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, 12.0F, 0.1F));

		PartDefinition headbottom = partdefinition.addOrReplaceChild("headbottom",
				CubeListBuilder.create().texOffs(0, 34).addBox(-4.0F, -2.0F, -4.0F, 8.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition headbottom2 = headbottom.addOrReplaceChild("headbottom2",
				CubeListBuilder.create().texOffs(34, 34).addBox(-3.5F, -3.0F, -3.5F, 7.0F, 1.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition headbottom4 = headbottom.addOrReplaceChild("headbottom4",
				CubeListBuilder.create().texOffs(26, 34).addBox(0.3F, -5.0F, -2.5F, 3.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition headtop3 = headbottom.addOrReplaceChild("headtop3",
				CubeListBuilder.create().texOffs(25, 0).addBox(-4.0F, -13.0F, -1.0F, 3.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, 4.0F));

		PartDefinition armr = partdefinition.addOrReplaceChild("armr",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 2.0F, 0.0F));

		PartDefinition tail2 = partdefinition.addOrReplaceChild("tail2",
				CubeListBuilder.create().texOffs(12, 46).addBox(-1.5F, 12.0F, -1.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 1.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition headbottom3 = headbottom.addOrReplaceChild("headbottom3",
				CubeListBuilder.create().texOffs(26, 34).addBox(-3.3F, -5.0F, -2.5F, 3.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition headtop = headbottom.addOrReplaceChild("headtop",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -8.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, 4.0F));

		PartDefinition arml = partdefinition.addOrReplaceChild("arml",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-1.0F, -2.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, 2.0F, 0.0F));

		PartDefinition headtop2 = headbottom.addOrReplaceChild("headtop2",
				CubeListBuilder.create().texOffs(25, 0).addBox(1.0F, -13.0F, -1.0F, 3.0F, 5.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, 4.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityFlurkyModelAnimation.ConvertedEntityFlurkyModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("tail").ifPresent(part -> { part.yRot += Mth.sin(ageInTicks * 0.1F - 0.0F * 0.5F) * 0.12F; });
		this.getAnyDescendantWithName("tail2").ifPresent(part -> { part.yRot += Mth.sin(ageInTicks * 0.1F - 1.0F * 0.5F) * 0.12F; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.tail.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
