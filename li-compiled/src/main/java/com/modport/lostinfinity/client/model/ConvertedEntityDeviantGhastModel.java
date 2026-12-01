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

public class ConvertedEntityDeviantGhastModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_deviant_ghast_model"), "main");
	private final ModelPart t2;
	private final ModelPart t3;
	private final ModelPart leg4;
	private final ModelPart t7;
	private final ModelPart leg1;
	private final ModelPart leg5;
	private final ModelPart leg2;
	private final ModelPart finl;
	private final ModelPart t8;
	private final ModelPart leg8;
	private final ModelPart leg7;
	private final ModelPart finr;
	private final ModelPart t1;
	private final ModelPart leg9;
	private final ModelPart leg10;
	private final ModelPart t4;
	private final ModelPart t6;
	private final ModelPart leg3;
	private final ModelPart body;
	private final ModelPart t5;

	public ConvertedEntityDeviantGhastModel(ModelPart root) {
		this.root = root;
		this.t2 = root.getChild("t2");
		this.t3 = root.getChild("t3");
		this.leg4 = root.getChild("leg4");
		this.t7 = root.getChild("t7");
		this.leg1 = root.getChild("leg1");
		this.leg5 = root.getChild("leg5");
		this.leg2 = root.getChild("leg2");
		this.finl = root.getChild("finl");
		this.t8 = root.getChild("t8");
		this.leg8 = root.getChild("leg8");
		this.leg7 = root.getChild("leg7");
		this.finr = root.getChild("finr");
		this.t1 = root.getChild("t1");
		this.leg9 = root.getChild("leg9");
		this.leg10 = root.getChild("leg10");
		this.t4 = root.getChild("t4");
		this.t6 = root.getChild("t6");
		this.leg3 = root.getChild("leg3");
		this.body = root.getChild("body");
		this.t5 = root.getChild("t5");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition t2 = partdefinition.addOrReplaceChild("t2",
				CubeListBuilder.create().texOffs(45, 35).mirror().addBox(-7.0F, -13.0F, -3.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 8.0F, 0.0F));

		PartDefinition t3 = partdefinition.addOrReplaceChild("t3",
				CubeListBuilder.create().texOffs(54, 35).addBox(-7.0F, -12.0F, 1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 8.0F, 0.0F));

		PartDefinition leg4 = partdefinition.addOrReplaceChild("leg4",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.25F, 15.0F, -5.0F, 0.5818928F, 0.0F, 0.0F));

		PartDefinition t7 = partdefinition.addOrReplaceChild("t7",
				CubeListBuilder.create().texOffs(54, 35).mirror().addBox(5.0F, -12.0F, 1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 8.0F, 0.0F));

		PartDefinition leg1 = partdefinition.addOrReplaceChild("leg1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 13.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.25F, 15.0F, -5.0F, 0.5682792F, 0.0F, 0.0F));

		PartDefinition leg5 = partdefinition.addOrReplaceChild("leg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 10.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.75F, 15.0F, 0.0F, 0.2082178F, 0.0F, 0.0F));

		PartDefinition leg2 = partdefinition.addOrReplaceChild("leg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.75F, 15.0F, -5.0F, 0.4000295F, 0.0F, 0.0F));

		PartDefinition finl = partdefinition.addOrReplaceChild("finl",
				CubeListBuilder.create().texOffs(0, 34).mirror().addBox(0.0F, 0.0F, -7.0F, 14.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(7.0F, 8.0F, 0.0F));

		PartDefinition t8 = partdefinition.addOrReplaceChild("t8",
				CubeListBuilder.create().texOffs(54, 35).addBox(5.0F, -11.0F, 5.0F, 2.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 8.0F, 0.0F));

		PartDefinition leg8 = partdefinition.addOrReplaceChild("leg8",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.25F, 15.0F, 5.0F, 0.5314528F, 0.0F, 0.0F));

		PartDefinition leg7 = partdefinition.addOrReplaceChild("leg7",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.25F, 15.0F, 0.0F, 0.2487094F, 0.0F, 0.0F));

		PartDefinition finr = partdefinition.addOrReplaceChild("finr",
				CubeListBuilder.create().texOffs(0, 34).addBox(-14.0F, 0.0F, -7.0F, 14.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(-7.0F, 8.0F, 0.0F));

		PartDefinition t1 = partdefinition.addOrReplaceChild("t1",
				CubeListBuilder.create().texOffs(45, 35).addBox(-7.0F, -14.0F, -7.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 8.0F, 0.0F));

		PartDefinition leg9 = partdefinition.addOrReplaceChild("leg9",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.75F, 15.0F, 5.0F, 0.3441789F, 0.0F, 0.0F));

		PartDefinition leg10 = partdefinition.addOrReplaceChild("leg10",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.25F, 15.0F, 5.0F, 0.5979498F, 0.0F, 0.0F));

		PartDefinition t4 = partdefinition.addOrReplaceChild("t4",
				CubeListBuilder.create().texOffs(54, 35).mirror().addBox(-7.0F, -11.0F, 5.0F, 2.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 8.0F, 0.0F));

		PartDefinition t6 = partdefinition.addOrReplaceChild("t6",
				CubeListBuilder.create().texOffs(45, 35).addBox(5.0F, -13.0F, -3.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 8.0F, 0.0F));

		PartDefinition leg3 = partdefinition.addOrReplaceChild("leg3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, -1.0F, 2.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.25F, 15.0F, 0.0F, 0.4283038F, 0.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-8.0F, -8.0F, -8.0F, 16.0F, 16.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 8.0F, 0.0F));

		PartDefinition t5 = partdefinition.addOrReplaceChild("t5",
				CubeListBuilder.create().texOffs(45, 35).mirror().addBox(5.0F, -14.0F, -7.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 8.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 64, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityDeviantGhastModelAnimation.ConvertedEntityDeviantGhastModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("leg4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg5").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg8").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg7").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg9").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg10").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.t2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.finl.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.finr.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.t5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
