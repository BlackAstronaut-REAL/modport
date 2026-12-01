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

public class ConvertedEntityDeviantSnowmanModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_snowman_model"), "main");
	private final ModelPart head;
	private final ModelPart arml;
	private final ModelPart arml2;
	private final ModelPart bodybot3;
	private final ModelPart armr;
	private final ModelPart arml3;
	private final ModelPart bodytopinside;
	private final ModelPart armr2;
	private final ModelPart bodytop;
	private final ModelPart armr3;
	private final ModelPart bodybot2;
	private final ModelPart bodybot;
	private final ModelPart bodytop2;
	private final ModelPart bodytop3;

	public ConvertedEntityDeviantSnowmanModel(ModelPart root) {
		this.root = root;
		this.head = root.getChild("head");
		this.arml = root.getChild("arml");
		this.arml2 = root.getChild("arml2");
		this.bodybot3 = root.getChild("bodybot3");
		this.armr = root.getChild("armr");
		this.arml3 = root.getChild("arml3");
		this.bodytopinside = root.getChild("bodytopinside");
		this.armr2 = root.getChild("armr2");
		this.bodytop = root.getChild("bodytop");
		this.armr3 = root.getChild("armr3");
		this.bodybot2 = root.getChild("bodybot2");
		this.bodybot = root.getChild("bodybot");
		this.bodytop2 = root.getChild("bodytop2");
		this.bodytop3 = root.getChild("bodytop3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -8.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, 4.0F, 0.0F));

		PartDefinition arml = partdefinition.addOrReplaceChild("arml",
				CubeListBuilder.create().texOffs(32, 0).mirror().addBox(-1.0F, 0.0F, -1.0F, 12.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offset(5.0F, 9.0F, 0.0F));

		PartDefinition arml2 = partdefinition.addOrReplaceChild("arml2",
				CubeListBuilder.create().texOffs(32, 0).mirror().addBox(-1.0F, 0.0F, -1.0F, 12.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offset(5.0F, 6.0F, -1.5F));

		PartDefinition bodybot3 = partdefinition.addOrReplaceChild("bodybot3",
				CubeListBuilder.create().texOffs(47, 5).addBox(8.0F, -2.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition armr = partdefinition.addOrReplaceChild("armr",
				CubeListBuilder.create().texOffs(32, 0).mirror().addBox(-1.0F, 0.0F, -1.0F, 12.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(-5.0F, 9.0F, 0.0F, 0.0F, 3.1415927F, 0.0F));

		PartDefinition arml3 = partdefinition.addOrReplaceChild("arml3",
				CubeListBuilder.create().texOffs(32, 0).mirror().addBox(-1.0F, 0.0F, -1.0F, 12.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offset(5.0F, 4.0F, 1.5F));

		PartDefinition bodytopinside = partdefinition.addOrReplaceChild("bodytopinside",
				CubeListBuilder.create().texOffs(36, 36).addBox(-3.5F, 6.5F, -3.5F, 7.0F, 7.0F, 7.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, 13.0F, 0.0F));

		PartDefinition armr2 = partdefinition.addOrReplaceChild("armr2",
				CubeListBuilder.create().texOffs(32, 0).mirror().addBox(-1.0F, 0.0F, -1.0F, 12.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(-5.0F, 6.0F, -1.5F, 0.0F, 3.1415927F, 0.0F));

		PartDefinition bodytop = partdefinition.addOrReplaceChild("bodytop",
				CubeListBuilder.create().texOffs(0, 16).addBox(-5.0F, -10.0F, -5.0F, 10.0F, 10.0F, 10.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, 13.0F, 0.0F));

		PartDefinition armr3 = partdefinition.addOrReplaceChild("armr3",
				CubeListBuilder.create().texOffs(32, 0).mirror().addBox(-1.0F, 0.0F, -1.0F, 12.0F, 2.0F, 2.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(-5.0F, 4.0F, 1.5F, 0.0F, 3.1415927F, 0.0F));

		PartDefinition bodybot2 = partdefinition.addOrReplaceChild("bodybot2",
				CubeListBuilder.create().texOffs(47, 5).addBox(-12.0F, -2.0F, -2.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, 16.0F, 0.0F));

		PartDefinition bodybot = partdefinition.addOrReplaceChild("bodybot",
				CubeListBuilder.create().texOffs(0, 39).addBox(-6.0F, -12.0F, -6.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition bodytop2 = partdefinition.addOrReplaceChild("bodytop2",
				CubeListBuilder.create().texOffs(33, 5).addBox(-4.0F, -10.0F, 4.0F, 2.0F, 10.0F, 10.0F, new CubeDeformation(-0.5F)), PartPose.offset(0.0F, 13.0F, 0.0F));

		PartDefinition bodytop3 = partdefinition.addOrReplaceChild("bodytop3",
				CubeListBuilder.create().texOffs(33, 5).mirror().addBox(3.0F, -10.0F, 4.0F, 2.0F, 10.0F, 10.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offset(0.0F, 13.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDeviantSnowmanModelAnimation.ConvertedEntityDeviantSnowmanModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybot3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arml3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodytopinside.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodytop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.armr3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybot2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodytop2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodytop3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
