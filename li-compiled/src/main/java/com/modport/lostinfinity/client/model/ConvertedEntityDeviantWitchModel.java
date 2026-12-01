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

public class ConvertedEntityDeviantWitchModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_witch_model"), "main");
	private final ModelPart legl;
	private final ModelPart head;
	private final ModelPart hat1;
	private final ModelPart nose1;
	private final ModelPart nose2;
	private final ModelPart armc;
	private final ModelPart hat2;
	private final ModelPart hat3;
	private final ModelPart coat;
	private final ModelPart armr;
	private final ModelPart wingl;
	private final ModelPart hat4;
	private final ModelPart hatspin;
	private final ModelPart hatspin2;
	private final ModelPart body;
	private final ModelPart legr;
	private final ModelPart arml;
	private final ModelPart wingr;

	public ConvertedEntityDeviantWitchModel(ModelPart root) {
		this.root = root;
		this.legl = root.getChild("legl");
		this.head = root.getChild("head");
		this.hat1 = this.head.getChild("hat1");
		this.nose1 = this.head.getChild("nose1");
		this.nose2 = this.nose1.getChild("nose2");
		this.armc = root.getChild("armc");
		this.hat2 = this.hat1.getChild("hat2");
		this.hat3 = this.hat2.getChild("hat3");
		this.coat = root.getChild("coat");
		this.armr = root.getChild("armr");
		this.wingl = root.getChild("wingl");
		this.hat4 = this.hat3.getChild("hat4");
		this.hatspin = root.getChild("hatspin");
		this.hatspin2 = root.getChild("hatspin2");
		this.body = root.getChild("body");
		this.legr = root.getChild("legr");
		this.arml = root.getChild("arml");
		this.wingr = root.getChild("wingr");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition legl = partdefinition.addOrReplaceChild("legl",
				CubeListBuilder.create().texOffs(0, 22).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(2.0F, 12.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -10.0F, -4.0F, 8.0F, 10.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition hat1 = head.addOrReplaceChild("hat1",
				CubeListBuilder.create().texOffs(0, 64).addBox(0.0F, 0.0F, 0.0F, 10.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, -10.0299997F, -5.0F));

		PartDefinition nose1 = head.addOrReplaceChild("nose1",
				CubeListBuilder.create().texOffs(24, 0).addBox(-1.0F, -1.0F, -6.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, 0.0F, 0.0F, 0.0F, 0.0436332F));

		PartDefinition nose2 = nose1.addOrReplaceChild("nose2",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(0.0F, 3.0F, -6.75F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, -2.0F, 0.0F));

		PartDefinition armc = partdefinition.addOrReplaceChild("armc",
				CubeListBuilder.create().texOffs(40, 38).addBox(-4.0F, 2.0F, -2.0F, 8.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, -1.0F, -0.749968F, 0.0F, 0.0F));

		PartDefinition hat2 = hat1.addOrReplaceChild("hat2",
				CubeListBuilder.create().texOffs(0, 76).addBox(0.0F, 0.0F, 0.0F, 7.0F, 4.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.75F, -4.0F, 2.0F, -0.0523599F, 0.0F, 0.0261799F));

		PartDefinition hat3 = hat2.addOrReplaceChild("hat3",
				CubeListBuilder.create().texOffs(0, 87).addBox(0.0F, 0.0F, 0.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.75F, -4.0F, 2.0F, -0.1047198F, 0.0F, 0.0523599F));

		PartDefinition coat = partdefinition.addOrReplaceChild("coat",
				CubeListBuilder.create().texOffs(0, 38).addBox(-4.0F, 0.0F, -3.0F, 8.0F, 18.0F, 6.0F, new CubeDeformation(0.5F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition armr = partdefinition.addOrReplaceChild("armr",
				CubeListBuilder.create().texOffs(44, 22).addBox(-8.0F, -2.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, -1.0F, -0.749968F, 0.0F, 0.0F));

		PartDefinition wingl = partdefinition.addOrReplaceChild("wingl",
				CubeListBuilder.create().texOffs(40, 69).mirror().addBox(-0.5F, -7.0F, 0.0F, 1.0F, 18.0F, 10.0F, new CubeDeformation(0.5F)).mirror(false), PartPose.offset(2.5F, 4.0F, 4.0F));

		PartDefinition hat4 = hat3.addOrReplaceChild("hat4",
				CubeListBuilder.create().texOffs(0, 95).addBox(0.0F, 0.0F, 0.0F, 1.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.75F, -2.0F, 2.0F, -0.2094395F, 0.0F, 0.1047198F));

		PartDefinition hatspin = partdefinition.addOrReplaceChild("hatspin",
				CubeListBuilder.create().texOffs(16, 98).addBox(7.0F, -1.5F, -1.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -10.0F, 0.0F));

		PartDefinition hatspin2 = partdefinition.addOrReplaceChild("hatspin2",
				CubeListBuilder.create().texOffs(16, 98).addBox(-10.0F, -1.5F, -1.5F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -10.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 20).addBox(-4.0F, 0.0F, -3.0F, 8.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition legr = partdefinition.addOrReplaceChild("legr",
				CubeListBuilder.create().texOffs(0, 22).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, 12.0F, 0.0F));

		PartDefinition arml = partdefinition.addOrReplaceChild("arml",
				CubeListBuilder.create().texOffs(44, 22).addBox(4.0F, -2.0F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, -1.0F, -0.749968F, 0.0F, 0.0F));

		PartDefinition wingr = partdefinition.addOrReplaceChild("wingr",
				CubeListBuilder.create().texOffs(40, 69).addBox(-0.5F, -7.0F, 0.0F, 1.0F, 18.0F, 10.0F, new CubeDeformation(0.5F)), PartPose.offset(-2.5F, 4.0F, 4.0F));

		return LayerDefinition.create(meshdefinition, 64, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDeviantWitchModelAnimation.ConvertedEntityDeviantWitchModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDeviantWitchModelAnimation.ConvertedEntityDeviantWitchModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.legl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armc.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.coat.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hatspin.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hatspin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
