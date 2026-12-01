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

public class ConvertedEntityVeloModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_velo_model"), "main");
	private final ModelPart legr;
	private final ModelPart spike10;
	private final ModelPart spike7;
	private final ModelPart body;
	private final ModelPart arml3;
	private final ModelPart spike4;
	private final ModelPart armrp;
	private final ModelPart bobble3;
	private final ModelPart spike6;
	private final ModelPart spike9;
	private final ModelPart spike8;
	private final ModelPart arml2;
	private final ModelPart headcase;
	private final ModelPart spike11;
	private final ModelPart spike5;
	private final ModelPart headcase2;
	private final ModelPart legl;
	private final ModelPart bobble2;
	private final ModelPart spike2;
	private final ModelPart bobble1;
	private final ModelPart spike1;
	private final ModelPart spike12;
	private final ModelPart arml;
	private final ModelPart head;
	private final ModelPart headcase3;
	private final ModelPart armr2;
	private final ModelPart armr;
	private final ModelPart armr3;
	private final ModelPart spike3;
	private final ModelPart armlp;

	public ConvertedEntityVeloModel(ModelPart root) {
		this.root = root;
		this.legr = root.getChild("legr");
		this.spike10 = root.getChild("spike10");
		this.spike7 = root.getChild("spike7");
		this.body = root.getChild("body");
		this.arml3 = root.getChild("arml3");
		this.spike4 = root.getChild("spike4");
		this.armrp = root.getChild("armrp");
		this.bobble3 = root.getChild("bobble3");
		this.spike6 = root.getChild("spike6");
		this.spike9 = root.getChild("spike9");
		this.spike8 = root.getChild("spike8");
		this.arml2 = root.getChild("arml2");
		this.headcase = root.getChild("headcase");
		this.spike11 = root.getChild("spike11");
		this.spike5 = root.getChild("spike5");
		this.headcase2 = root.getChild("headcase2");
		this.legl = root.getChild("legl");
		this.bobble2 = root.getChild("bobble2");
		this.spike2 = root.getChild("spike2");
		this.bobble1 = root.getChild("bobble1");
		this.spike1 = root.getChild("spike1");
		this.spike12 = root.getChild("spike12");
		this.arml = root.getChild("arml");
		this.head = root.getChild("head");
		this.headcase3 = root.getChild("headcase3");
		this.armr2 = root.getChild("armr2");
		this.armr = root.getChild("armr");
		this.armr3 = root.getChild("armr3");
		this.spike3 = root.getChild("spike3");
		this.armlp = root.getChild("armlp");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition legr = partdefinition.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 13.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.4000001F, 11.0F, 2.4000001F));

		PartDefinition spike10 = partdefinition.addOrReplaceChild("spike10",
				CubeListBuilder.create().texOffs(16, 33).addBox(1.5F, 8.5F, 2.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition spike7 = partdefinition.addOrReplaceChild("spike7",
				CubeListBuilder.create().texOffs(16, 42).addBox(-9.5F, 5.0F, 6.0F, 8.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 0.0F, -2.0F, 8.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition arml3 = partdefinition.addOrReplaceChild("arml3",
				CubeListBuilder.create().texOffs(40, 43).mirror().addBox(-2.0F, 10.0F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(7.0F, 2.0F, 0.0F));

		PartDefinition spike4 = partdefinition.addOrReplaceChild("spike4",
				CubeListBuilder.create().texOffs(16, 42).mirror().addBox(1.5F, 1.5F, 6.0F, 8.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition armrp = partdefinition.addOrReplaceChild("armrp",
				CubeListBuilder.create().texOffs(40, 51).addBox(-4.0F, -1.5F, -2.5F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 2.0F, 0.0F, -1.134464F, 0.0F, 0.0F));

		PartDefinition bobble3 = partdefinition.addOrReplaceChild("bobble3",
				CubeListBuilder.create().texOffs(62, 43).addBox(-2.0F, 11.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, 6.0F, -10.5F));

		PartDefinition spike6 = partdefinition.addOrReplaceChild("spike6",
				CubeListBuilder.create().texOffs(16, 33).addBox(1.5F, 5.0F, 2.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition spike9 = partdefinition.addOrReplaceChild("spike9",
				CubeListBuilder.create().texOffs(16, 33).addBox(-3.5F, 8.5F, 2.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition spike8 = partdefinition.addOrReplaceChild("spike8",
				CubeListBuilder.create().texOffs(16, 42).mirror().addBox(1.5F, 5.0F, 6.0F, 8.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition arml2 = partdefinition.addOrReplaceChild("arml2",
				CubeListBuilder.create().texOffs(40, 30).mirror().addBox(-2.5F, 4.0F, -2.5F, 5.0F, 6.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(7.0F, 2.0F, 0.0F));

		PartDefinition headcase = partdefinition.addOrReplaceChild("headcase",
				CubeListBuilder.create().texOffs(34, 0).addBox(-4.5F, -8.5F, -4.5F, 9.0F, 6.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition spike11 = partdefinition.addOrReplaceChild("spike11",
				CubeListBuilder.create().texOffs(16, 42).addBox(-9.5F, 8.5F, 6.0F, 8.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition spike5 = partdefinition.addOrReplaceChild("spike5",
				CubeListBuilder.create().texOffs(16, 33).addBox(-3.5F, 5.0F, 2.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition headcase2 = partdefinition.addOrReplaceChild("headcase2",
				CubeListBuilder.create().texOffs(73, 0).addBox(-3.5F, -9.5F, -9.0F, 2.0F, 2.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition legl = partdefinition.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 13.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.4000001F, 11.0F, 2.4000001F));

		PartDefinition bobble2 = partdefinition.addOrReplaceChild("bobble2",
				CubeListBuilder.create().texOffs(73, 29).addBox(-3.0F, 10.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, 6.0F, -10.5F));

		PartDefinition spike2 = partdefinition.addOrReplaceChild("spike2",
				CubeListBuilder.create().texOffs(16, 33).addBox(1.5F, 1.5F, 2.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition bobble1 = partdefinition.addOrReplaceChild("bobble1",
				CubeListBuilder.create().texOffs(62, 29).addBox(-0.8F, 0.0F, -1.5F, 1.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, 6.0F, -10.5F));

		PartDefinition spike1 = partdefinition.addOrReplaceChild("spike1",
				CubeListBuilder.create().texOffs(16, 33).addBox(-3.5F, 1.5F, 2.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition spike12 = partdefinition.addOrReplaceChild("spike12",
				CubeListBuilder.create().texOffs(16, 42).mirror().addBox(1.5F, 8.5F, 6.0F, 8.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition arml = partdefinition.addOrReplaceChild("arml",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(-3.0F, -2.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(7.0F, 2.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition headcase3 = partdefinition.addOrReplaceChild("headcase3",
				CubeListBuilder.create().texOffs(73, 0).addBox(1.5F, -9.5F, -9.0F, 2.0F, 2.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition armr2 = partdefinition.addOrReplaceChild("armr2",
				CubeListBuilder.create().texOffs(40, 30).addBox(-2.5F, 4.0F, -2.5F, 5.0F, 6.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 2.0F, 0.0F, -1.134464F, 0.0F, 0.0F));

		PartDefinition armr = partdefinition.addOrReplaceChild("armr",
				CubeListBuilder.create().texOffs(40, 16).addBox(-3.0F, -2.0F, -3.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 2.0F, 0.0F, -1.134464F, 0.0F, 0.0F));

		PartDefinition armr3 = partdefinition.addOrReplaceChild("armr3",
				CubeListBuilder.create().texOffs(40, 43).addBox(-2.0F, 10.0F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 2.0F, 0.0F, -1.134464F, 0.0F, 0.0F));

		PartDefinition spike3 = partdefinition.addOrReplaceChild("spike3",
				CubeListBuilder.create().texOffs(16, 42).addBox(-9.5F, 1.5F, 6.0F, 8.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.2617994F, 0.0F, 0.0F));

		PartDefinition armlp = partdefinition.addOrReplaceChild("armlp",
				CubeListBuilder.create().texOffs(40, 51).mirror().addBox(3.0F, -1.5F, -2.5F, 1.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(7.0F, 2.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityVeloModelAnimation.ConvertedEntityVeloModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityVeloModelAnimation.ConvertedEntityVeloModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.legr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armrp.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bobble3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headcase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headcase2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bobble2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bobble1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headcase3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spike3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armlp.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
