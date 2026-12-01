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

public class ConvertedEntityDeviantCowModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_cow_model"), "main");
	private final ModelPart lflt;
	private final ModelPart spinec2;
	private final ModelPart lfl;
	private final ModelPart lbr;
	private final ModelPart h1;
	private final ModelPart lblf;
	private final ModelPart spinec4;
	private final ModelPart spinec1;
	private final ModelPart head;
	private final ModelPart spine1;
	private final ModelPart lbl;
	private final ModelPart lbrt;
	private final ModelPart spine2;
	private final ModelPart lfrt;
	private final ModelPart lblt;
	private final ModelPart lbrf;
	private final ModelPart spinec3;
	private final ModelPart h2;
	private final ModelPart body;
	private final ModelPart lflf;
	private final ModelPart lfr;
	private final ModelPart lfrf;

	public ConvertedEntityDeviantCowModel(ModelPart root) {
		this.root = root;
		this.lflt = root.getChild("lflt");
		this.spinec2 = root.getChild("spinec2");
		this.lfl = root.getChild("lfl");
		this.lbr = root.getChild("lbr");
		this.h1 = root.getChild("h1");
		this.lblf = root.getChild("lblf");
		this.spinec4 = root.getChild("spinec4");
		this.spinec1 = root.getChild("spinec1");
		this.head = root.getChild("head");
		this.spine1 = root.getChild("spine1");
		this.lbl = root.getChild("lbl");
		this.lbrt = root.getChild("lbrt");
		this.spine2 = root.getChild("spine2");
		this.lfrt = root.getChild("lfrt");
		this.lblt = root.getChild("lblt");
		this.lbrf = root.getChild("lbrf");
		this.spinec3 = root.getChild("spinec3");
		this.h2 = root.getChild("h2");
		this.body = root.getChild("body");
		this.lflf = root.getChild("lflf");
		this.lfr = root.getChild("lfr");
		this.lfrf = root.getChild("lfrf");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition lflt = partdefinition.addOrReplaceChild("lflt",
				CubeListBuilder.create().texOffs(0, 39).mirror().addBox(-8.0F, -2.0F, -3.0F, 6.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(12.0F, 4.0F, -6.0F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition spinec2 = partdefinition.addOrReplaceChild("spinec2",
				CubeListBuilder.create().texOffs(45, 43).addBox(4.0F, -15.0F, -2.5F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition lfl = partdefinition.addOrReplaceChild("lfl",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 8.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(12.0F, 4.0F, -6.0F));

		PartDefinition lbr = partdefinition.addOrReplaceChild("lbr",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 8.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-12.0F, 4.0F, 11.0F));

		PartDefinition h1 = partdefinition.addOrReplaceChild("h1",
				CubeListBuilder.create().texOffs(22, 0).addBox(-5.0F, -5.0F, -4.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, -8.0F));

		PartDefinition lblf = partdefinition.addOrReplaceChild("lblf",
				CubeListBuilder.create().texOffs(85, 39).addBox(-2.0F, -3.0F, 0.0F, 10.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(12.0F, 4.0F, 11.0F));

		PartDefinition spinec4 = partdefinition.addOrReplaceChild("spinec4",
				CubeListBuilder.create().texOffs(45, 43).addBox(-6.0F, -17.0F, 3.5F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 2.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition spinec1 = partdefinition.addOrReplaceChild("spinec1",
				CubeListBuilder.create().texOffs(45, 43).addBox(-6.0F, -15.0F, -2.5F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -4.0F, -6.0F, 8.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, -8.0F));

		PartDefinition spine1 = partdefinition.addOrReplaceChild("spine1",
				CubeListBuilder.create().texOffs(86, 4).addBox(-5.0F, -10.0F, 6.0F, 1.0F, 24.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 2.0F, 1.5707963F, 0.0F, 0.0F));

		PartDefinition lbl = partdefinition.addOrReplaceChild("lbl",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 8.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(12.0F, 4.0F, 11.0F));

		PartDefinition lbrt = partdefinition.addOrReplaceChild("lbrt",
				CubeListBuilder.create().texOffs(0, 39).addBox(2.0F, -2.0F, -3.0F, 6.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 4.0F, 11.0F, 0.0F, 0.0F, 0.5235988F));

		PartDefinition spine2 = partdefinition.addOrReplaceChild("spine2",
				CubeListBuilder.create().texOffs(86, 4).mirror().addBox(4.0F, -10.0F, 6.0F, 1.0F, 24.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 8.0F, 2.0F, 1.5707963F, 0.0F, 0.0F));

		PartDefinition lfrt = partdefinition.addOrReplaceChild("lfrt",
				CubeListBuilder.create().texOffs(0, 39).addBox(2.0F, -2.0F, -3.0F, 6.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 4.0F, -6.0F, 0.0F, 0.0F, 0.5235988F));

		PartDefinition lblt = partdefinition.addOrReplaceChild("lblt",
				CubeListBuilder.create().texOffs(0, 39).mirror().addBox(-8.0F, -2.0F, -3.0F, 6.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(12.0F, 4.0F, 11.0F, 0.0F, 0.0F, -0.5235988F));

		PartDefinition lbrf = partdefinition.addOrReplaceChild("lbrf",
				CubeListBuilder.create().texOffs(85, 39).mirror().addBox(-8.0F, -3.0F, 0.0F, 10.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-12.0F, 4.0F, 11.0F));

		PartDefinition spinec3 = partdefinition.addOrReplaceChild("spinec3",
				CubeListBuilder.create().texOffs(45, 43).addBox(4.0F, -17.0F, 3.5F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 2.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition h2 = partdefinition.addOrReplaceChild("h2",
				CubeListBuilder.create().texOffs(22, 0).addBox(4.0F, -5.0F, -4.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 6.0F, -8.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(20, 4).addBox(-9.0F, -10.0F, -8.0F, 18.0F, 24.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 8.0F, 2.0F, 1.5707963F, 0.0F, 0.0F));

		PartDefinition lflf = partdefinition.addOrReplaceChild("lflf",
				CubeListBuilder.create().texOffs(85, 39).addBox(-2.0F, -3.0F, 0.0F, 10.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(12.0F, 4.0F, -6.0F));

		PartDefinition lfr = partdefinition.addOrReplaceChild("lfr",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 8.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-12.0F, 4.0F, -6.0F));

		PartDefinition lfrf = partdefinition.addOrReplaceChild("lfrf",
				CubeListBuilder.create().texOffs(85, 39).mirror().addBox(-8.0F, -3.0F, 0.0F, 10.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-12.0F, 4.0F, -6.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantCowModelAnimation.ConvertedEntityDeviantCowModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.lflt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spinec2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lblf.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spinec4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spinec1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbrt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfrt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lblt.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbrf.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spinec3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.h2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lflf.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfrf.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
