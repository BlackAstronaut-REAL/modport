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

public class ConvertedMantisModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_mantis_model"), "main");
	private final ModelPart lfleg1;
	private final ModelPart lfleg2;
	private final ModelPart lfleg3;
	private final ModelPart lfleg4;
	private final ModelPart lrleg1;
	private final ModelPart lrleg2;
	private final ModelPart lrleg3;
	private final ModelPart lrleg4;
	private final ModelPart abdomen;
	private final ModelPart thorax;
	private final ModelPart neck1;
	private final ModelPart neck2;
	private final ModelPart head1;
	private final ModelPart head2;
	private final ModelPart leye;
	private final ModelPart reye;
	private final ModelPart lantenna;
	private final ModelPart rantenna;
	private final ModelPart larm1;
	private final ModelPart larm2;
	private final ModelPart larm3;
	private final ModelPart lfwing;
	private final ModelPart rfwing;
	private final ModelPart lrwing;
	private final ModelPart rrwing;
	private final ModelPart rarm1;
	private final ModelPart rarm2;
	private final ModelPart rarm3;
	private final ModelPart rlfleg3;
	private final ModelPart rfleg4;
	private final ModelPart rfleg2;
	private final ModelPart rfleg1;
	private final ModelPart rrleg3;
	private final ModelPart rrleg4;
	private final ModelPart rrleg2;
	private final ModelPart rrleg1;

	public ConvertedMantisModel(ModelPart root) {
		this.root = root;
		this.lfleg1 = root.getChild("lfleg1");
		this.lfleg2 = root.getChild("lfleg2");
		this.lfleg3 = root.getChild("lfleg3");
		this.lfleg4 = root.getChild("lfleg4");
		this.lrleg1 = root.getChild("lrleg1");
		this.lrleg2 = root.getChild("lrleg2");
		this.lrleg3 = root.getChild("lrleg3");
		this.lrleg4 = root.getChild("lrleg4");
		this.abdomen = root.getChild("abdomen");
		this.thorax = root.getChild("thorax");
		this.neck1 = root.getChild("neck1");
		this.neck2 = root.getChild("neck2");
		this.head1 = root.getChild("head1");
		this.head2 = root.getChild("head2");
		this.leye = root.getChild("leye");
		this.reye = root.getChild("reye");
		this.lantenna = root.getChild("lantenna");
		this.rantenna = root.getChild("rantenna");
		this.larm1 = root.getChild("larm1");
		this.larm2 = root.getChild("larm2");
		this.larm3 = root.getChild("larm3");
		this.lfwing = root.getChild("lfwing");
		this.rfwing = root.getChild("rfwing");
		this.lrwing = root.getChild("lrwing");
		this.rrwing = root.getChild("rrwing");
		this.rarm1 = root.getChild("rarm1");
		this.rarm2 = root.getChild("rarm2");
		this.rarm3 = root.getChild("rarm3");
		this.rlfleg3 = root.getChild("rlfleg3");
		this.rfleg4 = root.getChild("rfleg4");
		this.rfleg2 = root.getChild("rfleg2");
		this.rfleg1 = root.getChild("rfleg1");
		this.rrleg3 = root.getChild("rrleg3");
		this.rrleg4 = root.getChild("rrleg4");
		this.rrleg2 = root.getChild("rrleg2");
		this.rrleg1 = root.getChild("rrleg1");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition lfleg1 = partdefinition.addOrReplaceChild("lfleg1",
				CubeListBuilder.create().texOffs(28, 35).addBox(0.0F, 0.0F, 0.0F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(27.0F, 16.0F, -3.0F, 0.0F, 0.0F, -0.6283185F));

		PartDefinition lfleg2 = partdefinition.addOrReplaceChild("lfleg2",
				CubeListBuilder.create().texOffs(0, 32).addBox(0.0F, 0.0F, 0.0F, 1.0F, 22.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(21.0F, -5.0F, -3.0F, 0.0F, 0.0F, -0.2792527F));

		PartDefinition lfleg3 = partdefinition.addOrReplaceChild("lfleg3",
				CubeListBuilder.create().texOffs(64, 2).addBox(0.0F, 0.0F, 0.0F, 20.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -5.0F, 0.0F, 0.0F, 0.1570796F, 0.0F));

		PartDefinition lfleg4 = partdefinition.addOrReplaceChild("lfleg4",
				CubeListBuilder.create().texOffs(64, 20).addBox(15.0F, 0.0F, -2.0F, 4.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -5.0F, 0.0F, 0.0F, 0.1570796F, 0.0F));

		PartDefinition lrleg1 = partdefinition.addOrReplaceChild("lrleg1",
				CubeListBuilder.create().texOffs(35, 35).addBox(0.0F, 0.0F, 0.0F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, 18.0F, 11.0F, 0.0F, 0.0F, -0.8726646F));

		PartDefinition lrleg2 = partdefinition.addOrReplaceChild("lrleg2",
				CubeListBuilder.create().texOffs(14, 32).addBox(0.0F, 0.0F, 0.0F, 1.0F, 22.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(21.0F, 0.0F, 11.0F, 0.0F, 0.0F, -0.5410521F));

		PartDefinition lrleg3 = partdefinition.addOrReplaceChild("lrleg3",
				CubeListBuilder.create().texOffs(64, 11).addBox(0.0F, 0.0F, 0.0F, 20.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 0.0F, 8.0F, 0.0F, -0.1570796F, 0.0F));

		PartDefinition lrleg4 = partdefinition.addOrReplaceChild("lrleg4",
				CubeListBuilder.create().texOffs(64, 36).addBox(15.0F, 0.0F, -2.0F, 4.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 0.0F, 8.0F, 0.0F, -0.1570796F, 0.0F));

		PartDefinition abdomen = partdefinition.addOrReplaceChild("abdomen",
				CubeListBuilder.create().texOffs(118, 0).addBox(0.0F, 0.0F, 0.0F, 9.0F, 5.0F, 53.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -11.0F, 0.0F, -0.5061455F, 0.0F, 0.0F));

		PartDefinition thorax = partdefinition.addOrReplaceChild("thorax",
				CubeListBuilder.create().texOffs(145, 62).addBox(0.0F, 0.0F, 0.0F, 15.0F, 3.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -14.0F, -12.0F, -0.2443461F, 0.0F, 0.0F));

		PartDefinition neck1 = partdefinition.addOrReplaceChild("neck1",
				CubeListBuilder.create().texOffs(145, 82).addBox(0.0F, 0.0F, 0.0F, 9.0F, 1.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -15.0F, -27.0F, -0.0698132F, 0.0F, 0.0F));

		PartDefinition neck2 = partdefinition.addOrReplaceChild("neck2",
				CubeListBuilder.create().texOffs(40, 150).addBox(0.0F, 0.0F, 0.0F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -15.0F, -29.0F));

		PartDefinition head1 = partdefinition.addOrReplaceChild("head1",
				CubeListBuilder.create().texOffs(0, 150).addBox(0.0F, 0.0F, 0.0F, 2.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -16.0F, -30.0F, 0.0F, 0.0F, 0.1396263F));

		PartDefinition head2 = partdefinition.addOrReplaceChild("head2",
				CubeListBuilder.create().texOffs(10, 150).addBox(-2.0F, 0.0F, 0.0F, 2.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -16.0F, -30.0F, 0.0F, 0.0F, -0.1745329F));

		PartDefinition leye = partdefinition.addOrReplaceChild("leye",
				CubeListBuilder.create().texOffs(20, 150).addBox(1.0F, 0.0F, -0.5F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -16.0F, -30.0F, 0.0F, 0.0F, 0.1396263F));

		PartDefinition reye = partdefinition.addOrReplaceChild("reye",
				CubeListBuilder.create().texOffs(30, 150).addBox(-3.0F, 0.0F, -0.5F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -16.0F, -30.0F, 0.0F, 0.0F, -0.1745329F));

		PartDefinition lantenna = partdefinition.addOrReplaceChild("lantenna",
				CubeListBuilder.create().texOffs(53, 150).addBox(0.0F, -20.0F, 0.0F, 1.0F, 20.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -16.0F, -30.0F, 0.0F, 0.0F, 0.2792527F));

		PartDefinition rantenna = partdefinition.addOrReplaceChild("rantenna",
				CubeListBuilder.create().texOffs(60, 150).addBox(-1.0F, -20.0F, 0.0F, 1.0F, 20.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -16.0F, -30.0F, 0.0F, 0.0F, -0.2792527F));

		PartDefinition larm1 = partdefinition.addOrReplaceChild("larm1",
				CubeListBuilder.create().texOffs(51, 0).addBox(0.0F, 0.0F, -1.0F, 1.0F, 23.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -14.0F, -23.0F, 0.0349066F, 0.0F, 0.0F));

		PartDefinition larm2 = partdefinition.addOrReplaceChild("larm2",
				CubeListBuilder.create().texOffs(30, 0).addBox(0.0F, -18.0F, -2.0F, 1.0F, 18.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 8.0F, -22.0F, 0.5585054F, 0.0F, 0.0F));

		PartDefinition larm3 = partdefinition.addOrReplaceChild("larm3",
				CubeListBuilder.create().texOffs(16, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 21.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(2.0F, -7.0F, -33.0F));

		PartDefinition lfwing = partdefinition.addOrReplaceChild("lfwing",
				CubeListBuilder.create().texOffs(0, 67).addBox(0.0F, 0.0F, 0.0F, 48.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -11.0F, 0.0F, -0.2268928F, 0.0F, -0.6981317F));

		PartDefinition rfwing = partdefinition.addOrReplaceChild("rfwing",
				CubeListBuilder.create().texOffs(0, 83).addBox(-48.0F, 0.0F, 0.0F, 48.0F, 1.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -11.0F, 0.0F, -0.2268928F, 0.0F, 0.6981317F));

		PartDefinition lrwing = partdefinition.addOrReplaceChild("lrwing",
				CubeListBuilder.create().texOffs(0, 100).addBox(0.0F, 0.0F, 0.0F, 42.0F, 1.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -6.0F, 10.0F, -0.2268928F, 0.0F, -0.3490659F));

		PartDefinition rrwing = partdefinition.addOrReplaceChild("rrwing",
				CubeListBuilder.create().texOffs(0, 122).addBox(-42.0F, 0.0F, 0.0F, 42.0F, 1.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -6.0F, 10.0F, -0.2268928F, 0.0F, 0.3490659F));

		PartDefinition rarm1 = partdefinition.addOrReplaceChild("rarm1",
				CubeListBuilder.create().texOffs(38, 0).addBox(0.0F, 0.0F, -1.0F, 1.0F, 23.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -14.0F, -23.0F, 0.0349066F, 0.0F, 0.0F));

		PartDefinition rarm2 = partdefinition.addOrReplaceChild("rarm2",
				CubeListBuilder.create().texOffs(22, 0).addBox(0.0F, -18.0F, -2.0F, 1.0F, 18.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 8.0F, -22.0F, 0.5585054F, 0.0F, 0.0F));

		PartDefinition rarm3 = partdefinition.addOrReplaceChild("rarm3",
				CubeListBuilder.create().texOffs(10, 0).addBox(0.0F, 0.0F, 0.0F, 1.0F, 21.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -7.0F, -33.0F));

		PartDefinition rlfleg3 = partdefinition.addOrReplaceChild("rlfleg3",
				CubeListBuilder.create().texOffs(64, 6).addBox(-20.0F, 0.0F, 0.0F, 20.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -5.0F, 0.0F, 0.0F, -0.1570796F, 0.0F));

		PartDefinition rfleg4 = partdefinition.addOrReplaceChild("rfleg4",
				CubeListBuilder.create().texOffs(64, 28).addBox(-19.0F, 0.0F, -2.0F, 4.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -5.0F, 0.0F, 0.0F, -0.1570796F, 0.0F));

		PartDefinition rfleg2 = partdefinition.addOrReplaceChild("rfleg2",
				CubeListBuilder.create().texOffs(7, 32).addBox(0.0F, 0.0F, 0.0F, 1.0F, 22.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-21.0F, -5.0F, -3.0F, 0.0F, 0.0F, 0.2792527F));

		PartDefinition rfleg1 = partdefinition.addOrReplaceChild("rfleg1",
				CubeListBuilder.create().texOffs(42, 35).addBox(0.0F, 0.0F, 0.0F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-27.0F, 16.0F, -3.0F, 0.0F, 0.0F, 0.6283185F));

		PartDefinition rrleg3 = partdefinition.addOrReplaceChild("rrleg3",
				CubeListBuilder.create().texOffs(64, 16).addBox(-20.0F, 0.0F, 0.0F, 20.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 0.0F, 8.0F, 0.0F, 0.1570796F, 0.0F));

		PartDefinition rrleg4 = partdefinition.addOrReplaceChild("rrleg4",
				CubeListBuilder.create().texOffs(64, 44).addBox(-19.0F, 0.0F, -2.0F, 4.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 0.0F, 8.0F, 0.0F, 0.1570796F, 0.0F));

		PartDefinition rrleg2 = partdefinition.addOrReplaceChild("rrleg2",
				CubeListBuilder.create().texOffs(21, 32).addBox(0.0F, 0.0F, 0.0F, 1.0F, 22.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-21.0F, 0.0F, 11.0F, 0.0F, 0.0F, 0.5410521F));

		PartDefinition rrleg1 = partdefinition.addOrReplaceChild("rrleg1",
				CubeListBuilder.create().texOffs(49, 35).addBox(0.0F, 0.0F, 0.0F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-32.0F, 18.0F, 11.0F, 0.0F, 0.0F, 0.8726646F));

		return LayerDefinition.create(meshdefinition, 256, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedMantisModelAnimation.ConvertedMantisModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head1").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.lfleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.abdomen.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.thorax.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.reye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lantenna.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rantenna.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lfwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lrwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrwing.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rlfleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rfleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rrleg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
