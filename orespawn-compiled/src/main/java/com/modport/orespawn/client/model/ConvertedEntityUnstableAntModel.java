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

public class ConvertedEntityUnstableAntModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_entity_unstable_ant_model"), "main");
	private final ModelPart thorax;
	private final ModelPart thorax1;
	private final ModelPart thorax3;
	private final ModelPart abdomen;
	private final ModelPart abdomen1;
	private final ModelPart head;
	private final ModelPart jawsr;
	private final ModelPart jawsl;
	private final ModelPart llegtop1;
	private final ModelPart llegbot1;
	private final ModelPart llegtop2;
	private final ModelPart llegbot2;
	private final ModelPart llegtop3;
	private final ModelPart llegbot3;
	private final ModelPart rlegtop1;
	private final ModelPart rlegbot1;
	private final ModelPart rlegtop2;
	private final ModelPart rlegbot2;
	private final ModelPart rlegtop3;
	private final ModelPart rlegbot3;

	public ConvertedEntityUnstableAntModel(ModelPart root) {
		this.root = root;
		this.thorax = root.getChild("thorax");
		this.thorax1 = root.getChild("thorax1");
		this.thorax3 = root.getChild("thorax3");
		this.abdomen = root.getChild("abdomen");
		this.abdomen1 = root.getChild("abdomen1");
		this.head = root.getChild("head");
		this.jawsr = root.getChild("jawsr");
		this.jawsl = root.getChild("jawsl");
		this.llegtop1 = root.getChild("llegtop1");
		this.llegbot1 = root.getChild("llegbot1");
		this.llegtop2 = root.getChild("llegtop2");
		this.llegbot2 = root.getChild("llegbot2");
		this.llegtop3 = root.getChild("llegtop3");
		this.llegbot3 = root.getChild("llegbot3");
		this.rlegtop1 = root.getChild("rlegtop1");
		this.rlegbot1 = root.getChild("rlegbot1");
		this.rlegtop2 = root.getChild("rlegtop2");
		this.rlegbot2 = root.getChild("rlegbot2");
		this.rlegtop3 = root.getChild("rlegtop3");
		this.rlegbot3 = root.getChild("rlegbot3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition thorax = partdefinition.addOrReplaceChild("thorax",
				CubeListBuilder.create().texOffs(22, 0).addBox(0.0F, 0.0F, 0.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition thorax1 = partdefinition.addOrReplaceChild("thorax1",
				CubeListBuilder.create().texOffs(18, 0).addBox(1.0F, 1.0F, -1.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition thorax3 = partdefinition.addOrReplaceChild("thorax3",
				CubeListBuilder.create().texOffs(34, 0).addBox(1.0F, 1.0F, 3.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition abdomen = partdefinition.addOrReplaceChild("abdomen",
				CubeListBuilder.create().texOffs(38, 0).addBox(0.0F, 0.0F, 4.0F, 3.0F, 3.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition abdomen1 = partdefinition.addOrReplaceChild("abdomen1",
				CubeListBuilder.create().texOffs(54, 0).addBox(1.0F, 1.0F, 9.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(6, 0).addBox(0.0F, -1.0F, -4.0F, 3.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition jawsr = partdefinition.addOrReplaceChild("jawsr",
				CubeListBuilder.create().texOffs(0, 9).addBox(-1.0F, 0.0F, -6.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition jawsl = partdefinition.addOrReplaceChild("jawsl",
				CubeListBuilder.create().texOffs(0, 14).addBox(3.0F, 0.0F, -6.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 17.0F, 0.0F));

		PartDefinition llegtop1 = partdefinition.addOrReplaceChild("llegtop1",
				CubeListBuilder.create().texOffs(15, 10).addBox(3.0F, 1.0F, 1.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 0.0F, 0.0F, 0.0F, 0.3839724F));

		PartDefinition llegbot1 = partdefinition.addOrReplaceChild("llegbot1",
				CubeListBuilder.create().texOffs(15, 19).addBox(5.0F, -3.0F, 1.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 0.0F, 0.0F, 0.0F, 1.064651F));

		PartDefinition llegtop2 = partdefinition.addOrReplaceChild("llegtop2",
				CubeListBuilder.create().texOffs(15, 13).addBox(3.0F, 1.0F, 2.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 0.0F, 0.0F, -0.2094395F, 0.3839724F));

		PartDefinition llegbot2 = partdefinition.addOrReplaceChild("llegbot2",
				CubeListBuilder.create().texOffs(15, 22).addBox(5.0F, -3.0F, 2.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 0.0F, 0.0F, -0.2268928F, 1.064651F));

		PartDefinition llegtop3 = partdefinition.addOrReplaceChild("llegtop3",
				CubeListBuilder.create().texOffs(15, 16).addBox(3.0F, 1.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 0.0F, 0.0F, 0.3490659F, 0.3839724F));

		PartDefinition llegbot3 = partdefinition.addOrReplaceChild("llegbot3",
				CubeListBuilder.create().texOffs(15, 25).addBox(5.0F, -3.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 0.0F, 0.0F, 0.3490659F, 1.064651F));

		PartDefinition rlegtop1 = partdefinition.addOrReplaceChild("rlegtop1",
				CubeListBuilder.create().texOffs(25, 10).addBox(-4.0F, 2.0F, 1.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 0.0F, 0.0F, 0.0F, -0.4712389F));

		PartDefinition rlegbot1 = partdefinition.addOrReplaceChild("rlegbot1",
				CubeListBuilder.create().texOffs(25, 19).addBox(-7.0F, 0.0F, 1.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 0.0F, 0.0F, 0.0F, -0.9773844F));

		PartDefinition rlegtop2 = partdefinition.addOrReplaceChild("rlegtop2",
				CubeListBuilder.create().texOffs(25, 13).addBox(-4.0F, 2.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 0.0F, 0.0F, -0.5934119F, -0.4712389F));

		PartDefinition rlegbot2 = partdefinition.addOrReplaceChild("rlegbot2",
				CubeListBuilder.create().texOffs(25, 22).addBox(-7.0F, 0.0F, 0.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 0.0F, 0.0F, -0.5934119F, -0.9773844F));

		PartDefinition rlegtop3 = partdefinition.addOrReplaceChild("rlegtop3",
				CubeListBuilder.create().texOffs(25, 16).addBox(-4.0F, 2.0F, 2.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 0.0F, 0.0F, 0.418879F, -0.4712389F));

		PartDefinition rlegbot3 = partdefinition.addOrReplaceChild("rlegbot3",
				CubeListBuilder.create().texOffs(25, 25).addBox(-7.0F, 0.0F, 2.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 0.0F, 0.0F, 0.418879F, -0.9773844F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityUnstableAntModelAnimation.ConvertedEntityUnstableAntModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityUnstableAntModelAnimation.ConvertedEntityUnstableAntModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.thorax.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.thorax1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.thorax3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.abdomen.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.abdomen1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawsr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawsl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.llegtop1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.llegbot1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.llegtop2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.llegbot2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.llegtop3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.llegbot3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rlegtop1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rlegbot1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rlegtop2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rlegbot2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rlegtop3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rlegbot3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
