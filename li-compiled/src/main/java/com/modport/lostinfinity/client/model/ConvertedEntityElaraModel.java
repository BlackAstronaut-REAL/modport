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

public class ConvertedEntityElaraModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_elara_model"), "main");
	private final ModelPart vplate1;
	private final ModelPart wep1;
	private final ModelPart bodyhplate;
	private final ModelPart hplate2;
	private final ModelPart armR3;
	private final ModelPart armL3;
	private final ModelPart wingconnector;
	private final ModelPart head;
	private final ModelPart body4;
	private final ModelPart body3;
	private final ModelPart wep2;
	private final ModelPart armR;
	private final ModelPart armR2;
	private final ModelPart legL;
	private final ModelPart vplate2;
	private final ModelPart legR;
	private final ModelPart hair;
	private final ModelPart hplate1;
	private final ModelPart wingL;
	private final ModelPart body2;
	private final ModelPart armL2;
	private final ModelPart wingR;
	private final ModelPart vplate3;
	private final ModelPart armL;
	private final ModelPart body;

	public ConvertedEntityElaraModel(ModelPart root) {
		this.root = root;
		this.vplate1 = root.getChild("vplate1");
		this.wep1 = root.getChild("wep1");
		this.bodyhplate = root.getChild("bodyhplate");
		this.hplate2 = root.getChild("hplate2");
		this.armR3 = root.getChild("armR3");
		this.armL3 = root.getChild("armL3");
		this.wingconnector = root.getChild("wingconnector");
		this.head = root.getChild("head");
		this.body4 = root.getChild("body4");
		this.body3 = root.getChild("body3");
		this.wep2 = root.getChild("wep2");
		this.armR = root.getChild("armR");
		this.armR2 = root.getChild("armR2");
		this.legL = root.getChild("legL");
		this.vplate2 = root.getChild("vplate2");
		this.legR = root.getChild("legR");
		this.hair = root.getChild("hair");
		this.hplate1 = root.getChild("hplate1");
		this.wingL = root.getChild("wingL");
		this.body2 = root.getChild("body2");
		this.armL2 = root.getChild("armL2");
		this.wingR = root.getChild("wingR");
		this.vplate3 = root.getChild("vplate3");
		this.armL = root.getChild("armL");
		this.body = root.getChild("body");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition vplate1 = partdefinition.addOrReplaceChild("vplate1",
				CubeListBuilder.create().texOffs(16, 48).mirror().addBox(-0.5F, -3.0F, -3.0F, 1.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-4.8000002F, -2.0F, 0.0F));

		PartDefinition wep1 = partdefinition.addOrReplaceChild("wep1",
				CubeListBuilder.create().texOffs(74, 39).addBox(-3.0999999F, 13.0F, -18.0F, 1.0F, 1.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2094395F));

		PartDefinition bodyhplate = partdefinition.addOrReplaceChild("bodyhplate",
				CubeListBuilder.create().texOffs(0, 37).mirror().addBox(-1.5F, -1.3F, -1.5F, 3.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 4.0F, 0.1F));

		PartDefinition hplate2 = partdefinition.addOrReplaceChild("hplate2",
				CubeListBuilder.create().texOffs(0, 46).addBox(-2.5F, -1.3F, -2.5F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 12.0F, 0.1F));

		PartDefinition armR3 = partdefinition.addOrReplaceChild("armR3",
				CubeListBuilder.create().texOffs(42, 29).addBox(-4.1999998F, 10.0F, -1.5F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2094395F));

		PartDefinition armL3 = partdefinition.addOrReplaceChild("armL3",
				CubeListBuilder.create().texOffs(42, 29).mirror().addBox(1.2F, 10.0F, -1.5F, 3.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(7.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2094395F));

		PartDefinition wingconnector = partdefinition.addOrReplaceChild("wingconnector",
				CubeListBuilder.create().texOffs(63, 10).mirror().addBox(-4.0F, 0.0F, 0.0F, 8.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, -4.0F, 3.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, 0.0F));

		PartDefinition body4 = partdefinition.addOrReplaceChild("body4",
				CubeListBuilder.create().texOffs(16, 40).mirror().addBox(-4.0F, 10.0F, -2.0F, 8.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition body3 = partdefinition.addOrReplaceChild("body3",
				CubeListBuilder.create().texOffs(16, 32).mirror().addBox(-4.0F, 0.0F, -2.0F, 8.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition wep2 = partdefinition.addOrReplaceChild("wep2",
				CubeListBuilder.create().texOffs(99, 42).addBox(-5.5F, 10.3999996F, -21.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2094395F));

		PartDefinition armR = partdefinition.addOrReplaceChild("armR",
				CubeListBuilder.create().texOffs(40, 0).addBox(-5.0F, -2.0F, -3.0F, 6.0F, 5.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.3490658F));

		PartDefinition armR2 = partdefinition.addOrReplaceChild("armR2",
				CubeListBuilder.create().texOffs(40, 16).addBox(-4.0F, 2.5F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2792527F));

		PartDefinition legL = partdefinition.addOrReplaceChild("legL",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.0F, 12.0F, 0.1F));

		PartDefinition vplate2 = partdefinition.addOrReplaceChild("vplate2",
				CubeListBuilder.create().texOffs(16, 48).mirror().addBox(-0.5F, -3.0F, -3.0F, 1.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(4.8000002F, -2.0F, 0.0F));

		PartDefinition legR = partdefinition.addOrReplaceChild("legR",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.0F, 0.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 12.0F, 0.1F));

		PartDefinition hair = partdefinition.addOrReplaceChild("hair",
				CubeListBuilder.create().texOffs(89, 0).addBox(-4.5F, -8.3000002F, -4.3000002F, 9.0F, 17.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -4.0F, 0.0F));

		PartDefinition hplate1 = partdefinition.addOrReplaceChild("hplate1",
				CubeListBuilder.create().texOffs(0, 46).mirror().addBox(-2.5F, -1.3F, -2.5F, 5.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(3.0F, 12.0F, 0.1F));

		PartDefinition wingL = partdefinition.addOrReplaceChild("wingL",
				CubeListBuilder.create().texOffs(60, 28).mirror().addBox(0.0F, -7.5F, -0.5F, 16.0F, 30.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(1.0F, -7.0F, 5.0F, 0.0F, -0.6108652F, 0.0F));

		PartDefinition body2 = partdefinition.addOrReplaceChild("body2",
				CubeListBuilder.create().texOffs(16, 16).mirror().addBox(2.0F, 2.0F, -2.0F, 2.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, -3.0F, 0.0F));

		PartDefinition armL2 = partdefinition.addOrReplaceChild("armL2",
				CubeListBuilder.create().texOffs(40, 16).mirror().addBox(0.0F, 2.5F, -2.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(7.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2792527F));

		PartDefinition wingR = partdefinition.addOrReplaceChild("wingR",
				CubeListBuilder.create().texOffs(60, 28).mirror().addBox(0.0F, -7.5F, -0.5F, 16.0F, 30.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-1.0F, -7.0F, 5.0F, 0.0F, -2.5307274F, 0.0F));

		PartDefinition vplate3 = partdefinition.addOrReplaceChild("vplate3",
				CubeListBuilder.create().texOffs(33, 48).mirror().addBox(-0.5F, -3.0F, -3.0F, 1.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 3.0F, 0.0F));

		PartDefinition armL = partdefinition.addOrReplaceChild("armL",
				CubeListBuilder.create().texOffs(40, 0).mirror().addBox(-1.0F, -2.0F, -3.0F, 6.0F, 5.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(7.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.3490658F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 2.0F, -2.0F, 2.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -3.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityElaraModelAnimation.ConvertedEntityElaraModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityElaraModelAnimation.ConvertedEntityElaraModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.vplate1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wep1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodyhplate.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hplate2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armR3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armL3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingconnector.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wep2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armR2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.vplate2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hair.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.hplate1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armL2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wingR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.vplate3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
