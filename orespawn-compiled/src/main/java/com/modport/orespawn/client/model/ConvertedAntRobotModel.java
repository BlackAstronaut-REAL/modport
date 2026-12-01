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
import org.joml.Vector3f;

public class ConvertedAntRobotModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_ant_robot_model"), "main");
	private final ModelPart Leg1;
	private final ModelPart Leg2;
	private final ModelPart Leg3;
	private final ModelPart Foot1;
	private final ModelPart Foot2;
	private final ModelPart Foot3;
	private final ModelPart Foot4;
	private final ModelPart Foot5;
	private final ModelPart Foot6;
	private final ModelPart Foot7;
	private final ModelPart Body;
	private final ModelPart Abdomen;
	private final ModelPart Head;
	private final ModelPart Jet1;
	private final ModelPart Jet2;
	private final ModelPart Hip1;
	private final ModelPart Hip2;
	private final ModelPart LJaw1;
	private final ModelPart RJaw1;
	private final ModelPart LJaw2;
	private final ModelPart RJaw2;
	private final ModelPart LAntenna;
	private final ModelPart RAntenna;
	private final ModelPart Hip3;
	private final ModelPart Hip4;
	private final ModelPart Hip5;
	private final ModelPart Hip6;

	public ConvertedAntRobotModel(ModelPart root) {
		this.root = root;
		this.Leg1 = root.getChild("Leg1");
		this.Leg2 = root.getChild("Leg2");
		this.Leg3 = root.getChild("Leg3");
		this.Foot1 = root.getChild("Foot1");
		this.Foot2 = root.getChild("Foot2");
		this.Foot3 = root.getChild("Foot3");
		this.Foot4 = root.getChild("Foot4");
		this.Foot5 = root.getChild("Foot5");
		this.Foot6 = root.getChild("Foot6");
		this.Foot7 = root.getChild("Foot7");
		this.Body = root.getChild("Body");
		this.Abdomen = root.getChild("Abdomen");
		this.Head = root.getChild("Head");
		this.Jet1 = root.getChild("Jet1");
		this.Jet2 = root.getChild("Jet2");
		this.Hip1 = root.getChild("Hip1");
		this.Hip2 = root.getChild("Hip2");
		this.LJaw1 = root.getChild("LJaw1");
		this.RJaw1 = root.getChild("RJaw1");
		this.LJaw2 = root.getChild("LJaw2");
		this.RJaw2 = root.getChild("RJaw2");
		this.LAntenna = root.getChild("LAntenna");
		this.RAntenna = root.getChild("RAntenna");
		this.Hip3 = root.getChild("Hip3");
		this.Hip4 = root.getChild("Hip4");
		this.Hip5 = root.getChild("Hip5");
		this.Hip6 = root.getChild("Hip6");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Leg1 = partdefinition.addOrReplaceChild("Leg1",
				CubeListBuilder.create().texOffs(19, 40).addBox(-1.5F, -1.5F, 0.0F, 3.0F, 3.0F, 50.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 0.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition Leg2 = partdefinition.addOrReplaceChild("Leg2",
				CubeListBuilder.create().texOffs(19, 41).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 50.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -35.0F, 35.0F));

		PartDefinition Leg3 = partdefinition.addOrReplaceChild("Leg3",
				CubeListBuilder.create().texOffs(20, 42).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 50.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -35.0F, 85.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition Foot1 = partdefinition.addOrReplaceChild("Foot1",
				CubeListBuilder.create().texOffs(28, 0).addBox(-2.5F, -0.5F, 50.0F, 5.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -35.0F, 85.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition Foot2 = partdefinition.addOrReplaceChild("Foot2",
				CubeListBuilder.create().texOffs(30, 4).addBox(1.5F, -0.5F, 52.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -35.0F, 85.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition Foot3 = partdefinition.addOrReplaceChild("Foot3",
				CubeListBuilder.create().texOffs(44, 0).addBox(-0.5F, -0.5F, 52.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -35.0F, 85.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition Foot4 = partdefinition.addOrReplaceChild("Foot4",
				CubeListBuilder.create().texOffs(30, 9).addBox(-2.5F, -0.5F, 52.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -35.0F, 85.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition Foot5 = partdefinition.addOrReplaceChild("Foot5",
				CubeListBuilder.create().texOffs(40, 8).addBox(-0.5F, -2.5F, 50.0F, 1.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -35.0F, 85.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition Foot6 = partdefinition.addOrReplaceChild("Foot6",
				CubeListBuilder.create().texOffs(48, 9).addBox(-0.5F, -2.5F, 52.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -35.0F, 85.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition Foot7 = partdefinition.addOrReplaceChild("Foot7",
				CubeListBuilder.create().texOffs(48, 14).addBox(-0.5F, 1.5F, 52.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -35.0F, 85.0F, -0.7853982F, 0.0F, 0.0F));

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 151).addBox(-11.0F, 0.0F, -16.0F, 22.0F, 14.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Abdomen = partdefinition.addOrReplaceChild("Abdomen",
				CubeListBuilder.create().texOffs(0, 199).addBox(-15.0F, -10.0F, 16.0F, 30.0F, 22.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 120).addBox(-7.0F, 4.0F, -34.0F, 14.0F, 11.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition Jet1 = partdefinition.addOrReplaceChild("Jet1",
				CubeListBuilder.create().texOffs(78, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 6.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, -12.0F, 35.0F));

		PartDefinition Jet2 = partdefinition.addOrReplaceChild("Jet2",
				CubeListBuilder.create().texOffs(78, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 6.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(-14.0F, -12.0F, 35.0F));

		PartDefinition Hip1 = partdefinition.addOrReplaceChild("Hip1",
				CubeListBuilder.create().texOffs(0, 96).addBox(0.0F, 0.0F, 0.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(11.0F, 9.0F, -3.0F));

		PartDefinition Hip2 = partdefinition.addOrReplaceChild("Hip2",
				CubeListBuilder.create().texOffs(0, 96).addBox(0.0F, 0.0F, 0.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-17.0F, 9.0F, -3.0F));

		PartDefinition LJaw1 = partdefinition.addOrReplaceChild("LJaw1",
				CubeListBuilder.create().texOffs(0, 33).addBox(-2.0F, 0.0F, -2.0F, 17.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 13.0F, -33.0F, 0.0F, 0.8901179F, 0.0F));

		PartDefinition RJaw1 = partdefinition.addOrReplaceChild("RJaw1",
				CubeListBuilder.create().texOffs(0, 33).addBox(-2.0F, 0.0F, -2.0F, 17.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 13.0F, -33.0F, 0.0F, 2.216568F, 0.0F));

		PartDefinition LJaw2 = partdefinition.addOrReplaceChild("LJaw2",
				CubeListBuilder.create().texOffs(0, 27).addBox(12.0F, 0.0F, 5.0F, 17.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 13.0F, -33.0F, 0.0F, 1.37881F, 0.0F));

		PartDefinition RJaw2 = partdefinition.addOrReplaceChild("RJaw2",
				CubeListBuilder.create().texOffs(0, 27).addBox(12.0F, 0.0F, -8.0F, 17.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 13.0F, -33.0F, 0.0F, 1.745329F, 0.0F));

		PartDefinition LAntenna = partdefinition.addOrReplaceChild("LAntenna",
				CubeListBuilder.create().texOffs(70, 0).addBox(-0.5F, -12.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.0F, -32.0F, 0.0F, 0.0F, 0.5410521F));

		PartDefinition RAntenna = partdefinition.addOrReplaceChild("RAntenna",
				CubeListBuilder.create().texOffs(70, 0).addBox(-0.5F, -12.0F, -0.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 4.0F, -32.0F, 0.0F, 0.0F, -0.5410521F));

		PartDefinition Hip3 = partdefinition.addOrReplaceChild("Hip3",
				CubeListBuilder.create().texOffs(0, 96).addBox(0.0F, 0.0F, 0.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-17.0F, 9.0F, 10.0F));

		PartDefinition Hip4 = partdefinition.addOrReplaceChild("Hip4",
				CubeListBuilder.create().texOffs(0, 96).addBox(0.0F, 0.0F, 0.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(11.0F, 9.0F, 10.0F));

		PartDefinition Hip5 = partdefinition.addOrReplaceChild("Hip5",
				CubeListBuilder.create().texOffs(0, 96).addBox(0.0F, 0.0F, 0.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(11.0F, 9.0F, -16.0F));

		PartDefinition Hip6 = partdefinition.addOrReplaceChild("Hip6",
				CubeListBuilder.create().texOffs(0, 96).addBox(0.0F, 0.0F, 0.0F, 6.0F, 6.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-17.0F, 9.0F, -16.0F));

		return LayerDefinition.create(meshdefinition, 128, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Leg1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Leg3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Foot1").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Foot2").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Foot3").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Foot4").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Foot5").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Foot6").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Foot7").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Foot1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Foot2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Foot3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Foot4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Foot5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Foot6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Foot7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Abdomen.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Jet1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Jet2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LJaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RJaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LJaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RJaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LAntenna.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RAntenna.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hip6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
