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

public class ConvertedEmperorScorpionModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_emperor_scorpion_model"), "main");
	private final ModelPart Head;
	private final ModelPart Seg1;
	private final ModelPart Seg2;
	private final ModelPart Seg3;
	private final ModelPart Seg4;
	private final ModelPart Seg5;
	private final ModelPart Seg6;
	private final ModelPart Seg7;
	private final ModelPart Seg8;
	private final ModelPart Tailseg1;
	private final ModelPart Tailseg2;
	private final ModelPart Tailseg3;
	private final ModelPart Tailseg4;
	private final ModelPart Tailseg5;
	private final ModelPart Tailseg6;
	private final ModelPart Tailseg7;
	private final ModelPart Tailseg8;
	private final ModelPart Stinger1;
	private final ModelPart Stinger2;
	private final ModelPart Stinger3;
	private final ModelPart LeftShoulder;
	private final ModelPart LeftArmSeg1;
	private final ModelPart LeftArmSeg2;
	private final ModelPart LeftArmSeg3;
	private final ModelPart LeftArmSeg4;
	private final ModelPart RightShoulder;
	private final ModelPart RightArmSeg1;
	private final ModelPart RightArmSeg2;
	private final ModelPart RightArmSeg3;
	private final ModelPart RightArmSeg4;
	private final ModelPart RightPincer;
	private final ModelPart LeftPincer;
	private final ModelPart Lefteye;
	private final ModelPart Righteye;
	private final ModelPart RightMandible;
	private final ModelPart LeftMandible;
	private final ModelPart RightManPart2;
	private final ModelPart LeftManPart2;
	private final ModelPart Leg1Seg1;
	private final ModelPart Leg1Seg2;
	private final ModelPart Leg1Seg3;
	private final ModelPart Leg1Seg4;
	private final ModelPart Leg1Seg5;
	private final ModelPart Leg2Seg1;
	private final ModelPart Leg2Seg2;
	private final ModelPart Leg2Seg3;
	private final ModelPart Leg2Seg4;
	private final ModelPart Leg2Seg5;
	private final ModelPart Leg3Seg1;
	private final ModelPart Leg3Seg2;
	private final ModelPart Leg3Seg3;
	private final ModelPart Leg3Seg4;
	private final ModelPart Leg3Seg5;
	private final ModelPart Leg4Seg1;
	private final ModelPart Leg4Seg2;
	private final ModelPart Leg4Seg3;
	private final ModelPart Leg4Seg4;
	private final ModelPart Leg4Seg5;
	private final ModelPart Leg5Seg1;
	private final ModelPart Leg5Seg2;
	private final ModelPart Leg5Seg3;
	private final ModelPart Leg5Seg4;
	private final ModelPart Leg5Seg5;
	private final ModelPart Leg6Seg1;
	private final ModelPart Leg6Seg2;
	private final ModelPart Leg6Seg3;
	private final ModelPart Leg6Seg4;
	private final ModelPart Leg6Seg5;
	private final ModelPart Leg7Seg1;
	private final ModelPart Leg7Seg2;
	private final ModelPart Leg7Seg3;
	private final ModelPart Leg7Seg4;
	private final ModelPart Leg7Seg5;
	private final ModelPart Leg8Seg1;
	private final ModelPart Leg8Seg2;
	private final ModelPart Leg8Seg3;
	private final ModelPart Leg8Seg4;
	private final ModelPart Leg8Seg5;

	public ConvertedEmperorScorpionModel(ModelPart root) {
		this.root = root;
		this.Head = root.getChild("Head");
		this.Seg1 = root.getChild("Seg1");
		this.Seg2 = root.getChild("Seg2");
		this.Seg3 = root.getChild("Seg3");
		this.Seg4 = root.getChild("Seg4");
		this.Seg5 = root.getChild("Seg5");
		this.Seg6 = root.getChild("Seg6");
		this.Seg7 = root.getChild("Seg7");
		this.Seg8 = root.getChild("Seg8");
		this.Tailseg1 = root.getChild("Tailseg1");
		this.Tailseg2 = root.getChild("Tailseg2");
		this.Tailseg3 = root.getChild("Tailseg3");
		this.Tailseg4 = root.getChild("Tailseg4");
		this.Tailseg5 = root.getChild("Tailseg5");
		this.Tailseg6 = root.getChild("Tailseg6");
		this.Tailseg7 = root.getChild("Tailseg7");
		this.Tailseg8 = root.getChild("Tailseg8");
		this.Stinger1 = root.getChild("Stinger1");
		this.Stinger2 = root.getChild("Stinger2");
		this.Stinger3 = root.getChild("Stinger3");
		this.LeftShoulder = root.getChild("LeftShoulder");
		this.LeftArmSeg1 = root.getChild("LeftArmSeg1");
		this.LeftArmSeg2 = root.getChild("LeftArmSeg2");
		this.LeftArmSeg3 = root.getChild("LeftArmSeg3");
		this.LeftArmSeg4 = root.getChild("LeftArmSeg4");
		this.RightShoulder = root.getChild("RightShoulder");
		this.RightArmSeg1 = root.getChild("RightArmSeg1");
		this.RightArmSeg2 = root.getChild("RightArmSeg2");
		this.RightArmSeg3 = root.getChild("RightArmSeg3");
		this.RightArmSeg4 = root.getChild("RightArmSeg4");
		this.RightPincer = root.getChild("RightPincer");
		this.LeftPincer = root.getChild("LeftPincer");
		this.Lefteye = root.getChild("Lefteye");
		this.Righteye = root.getChild("Righteye");
		this.RightMandible = root.getChild("RightMandible");
		this.LeftMandible = root.getChild("LeftMandible");
		this.RightManPart2 = root.getChild("RightManPart2");
		this.LeftManPart2 = root.getChild("LeftManPart2");
		this.Leg1Seg1 = root.getChild("Leg1Seg1");
		this.Leg1Seg2 = root.getChild("Leg1Seg2");
		this.Leg1Seg3 = root.getChild("Leg1Seg3");
		this.Leg1Seg4 = root.getChild("Leg1Seg4");
		this.Leg1Seg5 = root.getChild("Leg1Seg5");
		this.Leg2Seg1 = root.getChild("Leg2Seg1");
		this.Leg2Seg2 = root.getChild("Leg2Seg2");
		this.Leg2Seg3 = root.getChild("Leg2Seg3");
		this.Leg2Seg4 = root.getChild("Leg2Seg4");
		this.Leg2Seg5 = root.getChild("Leg2Seg5");
		this.Leg3Seg1 = root.getChild("Leg3Seg1");
		this.Leg3Seg2 = root.getChild("Leg3Seg2");
		this.Leg3Seg3 = root.getChild("Leg3Seg3");
		this.Leg3Seg4 = root.getChild("Leg3Seg4");
		this.Leg3Seg5 = root.getChild("Leg3Seg5");
		this.Leg4Seg1 = root.getChild("Leg4Seg1");
		this.Leg4Seg2 = root.getChild("Leg4Seg2");
		this.Leg4Seg3 = root.getChild("Leg4Seg3");
		this.Leg4Seg4 = root.getChild("Leg4Seg4");
		this.Leg4Seg5 = root.getChild("Leg4Seg5");
		this.Leg5Seg1 = root.getChild("Leg5Seg1");
		this.Leg5Seg2 = root.getChild("Leg5Seg2");
		this.Leg5Seg3 = root.getChild("Leg5Seg3");
		this.Leg5Seg4 = root.getChild("Leg5Seg4");
		this.Leg5Seg5 = root.getChild("Leg5Seg5");
		this.Leg6Seg1 = root.getChild("Leg6Seg1");
		this.Leg6Seg2 = root.getChild("Leg6Seg2");
		this.Leg6Seg3 = root.getChild("Leg6Seg3");
		this.Leg6Seg4 = root.getChild("Leg6Seg4");
		this.Leg6Seg5 = root.getChild("Leg6Seg5");
		this.Leg7Seg1 = root.getChild("Leg7Seg1");
		this.Leg7Seg2 = root.getChild("Leg7Seg2");
		this.Leg7Seg3 = root.getChild("Leg7Seg3");
		this.Leg7Seg4 = root.getChild("Leg7Seg4");
		this.Leg7Seg5 = root.getChild("Leg7Seg5");
		this.Leg8Seg1 = root.getChild("Leg8Seg1");
		this.Leg8Seg2 = root.getChild("Leg8Seg2");
		this.Leg8Seg3 = root.getChild("Leg8Seg3");
		this.Leg8Seg4 = root.getChild("Leg8Seg4");
		this.Leg8Seg5 = root.getChild("Leg8Seg5");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 104).addBox(-9.0F, -4.0F, -16.0F, 18.0F, 8.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, -8.0F));

		PartDefinition Seg1 = partdefinition.addOrReplaceChild("Seg1",
				CubeListBuilder.create().texOffs(0, 78).addBox(-9.0F, -4.0F, 0.0F, 18.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, -8.0F));

		PartDefinition Seg2 = partdefinition.addOrReplaceChild("Seg2",
				CubeListBuilder.create().texOffs(0, 65).addBox(-8.5F, -4.0999999F, 4.0F, 17.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, -8.0F));

		PartDefinition Seg3 = partdefinition.addOrReplaceChild("Seg3",
				CubeListBuilder.create().texOffs(0, 50).addBox(-9.5F, -4.0F, 8.0F, 19.0F, 8.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, -8.0F));

		PartDefinition Seg4 = partdefinition.addOrReplaceChild("Seg4",
				CubeListBuilder.create().texOffs(0, 35).addBox(-9.0F, -4.0999999F, 13.0F, 18.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, -8.0F));

		PartDefinition Seg5 = partdefinition.addOrReplaceChild("Seg5",
				CubeListBuilder.create().texOffs(45, 91).addBox(-8.5F, -4.0F, 19.0F, 17.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, -8.0F));

		PartDefinition Seg6 = partdefinition.addOrReplaceChild("Seg6",
				CubeListBuilder.create().texOffs(45, 79).addBox(-8.0F, -4.0999999F, 22.0F, 16.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, -8.0F));

		PartDefinition Seg7 = partdefinition.addOrReplaceChild("Seg7",
				CubeListBuilder.create().texOffs(43, 66).addBox(-7.0F, -4.0F, 25.0F, 14.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, -8.0F));

		PartDefinition Seg8 = partdefinition.addOrReplaceChild("Seg8",
				CubeListBuilder.create().texOffs(49, 53).addBox(-5.5F, -4.0999999F, 28.0F, 11.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, -8.0F));

		PartDefinition Tailseg1 = partdefinition.addOrReplaceChild("Tailseg1",
				CubeListBuilder.create().texOffs(92, 0).addBox(-4.0F, -1.0F, 0.0F, 8.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.0F, 20.0F, 0.5948578F, 0.0F, 0.0F));

		PartDefinition Tailseg2 = partdefinition.addOrReplaceChild("Tailseg2",
				CubeListBuilder.create().texOffs(90, 15).addBox(-3.5F, -2.0F, 0.0F, 7.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 27.0F, 1.07818F, 0.0F, 0.0F));

		PartDefinition Tailseg3 = partdefinition.addOrReplaceChild("Tailseg3",
				CubeListBuilder.create().texOffs(96, 32).addBox(-3.0F, -2.0F, 1.0F, 6.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.0F, 32.0F, 1.710216F, 0.0F, 0.0F));

		PartDefinition Tailseg4 = partdefinition.addOrReplaceChild("Tailseg4",
				CubeListBuilder.create().texOffs(96, 47).addBox(-2.5F, -2.0F, 0.0F, 5.0F, 4.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -7.0F, 31.0F, 2.267895F, 0.0F, 0.0F));

		PartDefinition Tailseg5 = partdefinition.addOrReplaceChild("Tailseg5",
				CubeListBuilder.create().texOffs(98, 63).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 4.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -14.0F, 25.0F, 2.8999319F, 0.0F, 0.0F));

		PartDefinition Tailseg6 = partdefinition.addOrReplaceChild("Tailseg6",
				CubeListBuilder.create().texOffs(98, 79).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 4.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -17.0F, 16.0F, -2.6025031F, 0.0F, 0.0F));

		PartDefinition Tailseg7 = partdefinition.addOrReplaceChild("Tailseg7",
				CubeListBuilder.create().texOffs(94, 95).addBox(-3.0F, -2.0F, 0.0F, 6.0F, 4.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -12.0F, 8.0F, -0.2230717F, 0.0F, 0.0F));

		PartDefinition Tailseg8 = partdefinition.addOrReplaceChild("Tailseg8",
				CubeListBuilder.create().texOffs(102, 111).addBox(-4.0F, -2.0F, 4.0F, 8.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -12.0F, 8.0F, -0.2230717F, 0.0F, 0.0F));

		PartDefinition Stinger1 = partdefinition.addOrReplaceChild("Stinger1",
				CubeListBuilder.create().texOffs(83, 0).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -10.0F, 18.0F, 0.2230717F, 0.0F, 0.0F));

		PartDefinition Stinger2 = partdefinition.addOrReplaceChild("Stinger2",
				CubeListBuilder.create().texOffs(83, 0).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -10.5F, 20.5F, -0.2602503F, 0.0F, 0.0F));

		PartDefinition Stinger3 = partdefinition.addOrReplaceChild("Stinger3",
				CubeListBuilder.create().texOffs(79, 5).addBox(-0.5F, -0.5F, 0.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -10.0F, 23.0F, -0.8551081F, 0.0F, 0.0F));

		PartDefinition LeftShoulder = partdefinition.addOrReplaceChild("LeftShoulder",
				CubeListBuilder.create().texOffs(69, 103).addBox(-3.0F, -3.0F, -4.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 13.0F, -22.0F, 0.0F, -0.8551081F, 0.0F));

		PartDefinition LeftArmSeg1 = partdefinition.addOrReplaceChild("LeftArmSeg1",
				CubeListBuilder.create().texOffs(55, 0).addBox(-3.0F, -3.0F, -10.0F, 4.0F, 6.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 13.0F, -24.0F, 0.0F, -2.0448239F, 0.0F));

		PartDefinition LeftArmSeg2 = partdefinition.addOrReplaceChild("LeftArmSeg2",
				CubeListBuilder.create().texOffs(130, 0).addBox(-7.0F, -3.0F, -17.0F, 8.0F, 6.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(19.0F, 13.0F, -22.0F, 0.0F, -0.7435722F, 0.0F));

		PartDefinition LeftArmSeg3 = partdefinition.addOrReplaceChild("LeftArmSeg3",
				CubeListBuilder.create().texOffs(130, 50).addBox(-3.0F, -3.0F, -24.0F, 4.0F, 6.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(29.0F, 13.0F, -33.0F, 0.0F, 0.3717861F, 0.0F));

		PartDefinition LeftArmSeg4 = partdefinition.addOrReplaceChild("LeftArmSeg4",
				CubeListBuilder.create().texOffs(181, 0).addBox(-3.0F, -3.0F, -14.0F, 8.0F, 6.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(29.0F, 13.0F, -33.0F, 0.0F, 1.487144F, 0.0F));

		PartDefinition RightShoulder = partdefinition.addOrReplaceChild("RightShoulder",
				CubeListBuilder.create().texOffs(69, 103).addBox(-3.0F, -3.0F, -4.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 13.0F, -22.0F, 0.0F, 0.8551066F, 0.0F));

		PartDefinition RightArmSeg1 = partdefinition.addOrReplaceChild("RightArmSeg1",
				CubeListBuilder.create().texOffs(55, 0).addBox(-1.0F, -3.0F, -10.0F, 4.0F, 6.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 13.0F, -24.0F, 0.0F, 2.0448279F, 0.0F));

		PartDefinition RightArmSeg2 = partdefinition.addOrReplaceChild("RightArmSeg2",
				CubeListBuilder.create().texOffs(130, 0).addBox(-1.0F, -3.0F, -17.0F, 8.0F, 6.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-19.0F, 13.0F, -22.0F, 0.0F, 0.7435801F, 0.0F));

		PartDefinition RightArmSeg3 = partdefinition.addOrReplaceChild("RightArmSeg3",
				CubeListBuilder.create().texOffs(130, 50).addBox(-1.0F, -3.0F, -24.0F, 4.0F, 6.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-29.0F, 13.0F, -33.0F, 0.0F, -0.37179F, 0.0F));

		PartDefinition RightArmSeg4 = partdefinition.addOrReplaceChild("RightArmSeg4",
				CubeListBuilder.create().texOffs(181, 0).addBox(-5.0F, -3.0F, -14.0F, 8.0F, 6.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-29.0F, 13.0F, -33.0F, 0.0F, -1.487143F, 0.0F));

		PartDefinition RightPincer = partdefinition.addOrReplaceChild("RightPincer",
				CubeListBuilder.create().texOffs(130, 24).addBox(-1.0F, -3.0F, -19.0F, 2.0F, 6.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, 13.0F, -33.0F, 0.0F, -0.0743611F, 0.0F));

		PartDefinition LeftPincer = partdefinition.addOrReplaceChild("LeftPincer",
				CubeListBuilder.create().texOffs(130, 24).addBox(-1.0F, -3.0F, -19.0F, 2.0F, 6.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(17.0F, 13.0F, -33.0F, 0.0F, 0.0743685F, 0.0F));

		PartDefinition Lefteye = partdefinition.addOrReplaceChild("Lefteye",
				CubeListBuilder.create().texOffs(0, 113).addBox(-0.5F, -5.0F, -7.5F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.0F, -8.0F, 0.0F, 0.0F, 0.2974289F));

		PartDefinition Righteye = partdefinition.addOrReplaceChild("Righteye",
				CubeListBuilder.create().texOffs(0, 113).addBox(-2.5F, -5.0F, -7.5F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 13.0F, -8.0F, 0.0F, 0.0F, -0.2974216F));

		PartDefinition RightMandible = partdefinition.addOrReplaceChild("RightMandible",
				CubeListBuilder.create().texOffs(76, 55).addBox(-2.0F, -3.0F, -4.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 13.0F, -23.0F, 0.1115358F, 0.3346075F, 0.0F));

		PartDefinition LeftMandible = partdefinition.addOrReplaceChild("LeftMandible",
				CubeListBuilder.create().texOffs(76, 55).addBox(-2.0F, -3.0F, -4.0F, 4.0F, 4.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 13.0F, -23.0F, 0.111544F, -0.3346145F, 0.0F));

		PartDefinition RightManPart2 = partdefinition.addOrReplaceChild("RightManPart2",
				CubeListBuilder.create().texOffs(82, 64).addBox(-0.5F, -0.5F, -6.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 11.0F, -26.0F, 1.189716F, 0.0F, 0.0F));

		PartDefinition LeftManPart2 = partdefinition.addOrReplaceChild("LeftManPart2",
				CubeListBuilder.create().texOffs(82, 64).addBox(-0.5F, -0.5F, -6.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 11.0F, -26.0F, 1.188848F, 0.0F, 0.0F));

		PartDefinition Leg1Seg1 = partdefinition.addOrReplaceChild("Leg1Seg1",
				CubeListBuilder.create().texOffs(20, 20).addBox(0.0F, -1.5F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(9.0F, 13.0F, -10.0F));

		PartDefinition Leg1Seg2 = partdefinition.addOrReplaceChild("Leg1Seg2",
				CubeListBuilder.create().texOffs(21, 0).addBox(0.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 13.0F, -10.0F, 0.0F, 0.0F, -0.9294576F));

		PartDefinition Leg1Seg3 = partdefinition.addOrReplaceChild("Leg1Seg3",
				CubeListBuilder.create().texOffs(15, 8).addBox(0.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(18.0F, 3.0F, -10.0F, 0.0F, 0.0F, 0.6320361F));

		PartDefinition Leg1Seg4 = partdefinition.addOrReplaceChild("Leg1Seg4",
				CubeListBuilder.create().texOffs(0, 14).addBox(0.0F, -1.5F, -1.5F, 3.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(26.0F, 12.0F, -10.0F));

		PartDefinition Leg1Seg5 = partdefinition.addOrReplaceChild("Leg1Seg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, -1.5F, 7.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(27.0F, 19.0F, -10.0F, 0.0F, 0.0F, 0.669215F));

		PartDefinition Leg2Seg1 = partdefinition.addOrReplaceChild("Leg2Seg1",
				CubeListBuilder.create().texOffs(20, 20).addBox(0.0F, -1.5F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(8.5F, 13.0F, -4.0F));

		PartDefinition Leg2Seg2 = partdefinition.addOrReplaceChild("Leg2Seg2",
				CubeListBuilder.create().texOffs(21, 0).addBox(0.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 13.0F, -4.0F, 0.0F, 0.0F, -0.9294576F));

		PartDefinition Leg2Seg3 = partdefinition.addOrReplaceChild("Leg2Seg3",
				CubeListBuilder.create().texOffs(15, 8).addBox(0.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(18.0F, 3.0F, -4.0F, 0.0F, 0.0F, 0.6320361F));

		PartDefinition Leg2Seg4 = partdefinition.addOrReplaceChild("Leg2Seg4",
				CubeListBuilder.create().texOffs(0, 14).addBox(0.0F, -1.5F, -1.5F, 3.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(26.0F, 12.0F, -4.0F));

		PartDefinition Leg2Seg5 = partdefinition.addOrReplaceChild("Leg2Seg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, -1.5F, 7.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(27.0F, 19.0F, -4.0F, 0.0F, 0.0F, 0.669215F));

		PartDefinition Leg3Seg1 = partdefinition.addOrReplaceChild("Leg3Seg1",
				CubeListBuilder.create().texOffs(20, 20).addBox(0.0F, -1.5F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(9.5F, 13.0F, 2.0F));

		PartDefinition Leg3Seg2 = partdefinition.addOrReplaceChild("Leg3Seg2",
				CubeListBuilder.create().texOffs(21, 0).addBox(0.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 13.0F, 2.0F, 0.0F, 0.0F, -0.9294576F));

		PartDefinition Leg3Seg3 = partdefinition.addOrReplaceChild("Leg3Seg3",
				CubeListBuilder.create().texOffs(15, 8).addBox(0.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(18.0F, 3.0F, 2.0F, 0.0F, 0.0F, 0.6320361F));

		PartDefinition Leg3Seg4 = partdefinition.addOrReplaceChild("Leg3Seg4",
				CubeListBuilder.create().texOffs(0, 14).addBox(0.0F, -1.5F, -1.5F, 3.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(26.0F, 12.0F, 2.0F));

		PartDefinition Leg3Seg5 = partdefinition.addOrReplaceChild("Leg3Seg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, -1.5F, 7.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(27.0F, 19.0F, 2.0F, 0.0F, 0.0F, 0.669215F));

		PartDefinition Leg4Seg1 = partdefinition.addOrReplaceChild("Leg4Seg1",
				CubeListBuilder.create().texOffs(20, 20).addBox(0.0F, -1.5F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(9.0F, 13.0F, 8.0F));

		PartDefinition Leg4Seg2 = partdefinition.addOrReplaceChild("Leg4Seg2",
				CubeListBuilder.create().texOffs(21, 0).addBox(0.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 13.0F, 8.0F, 0.0F, 0.0F, -0.9294576F));

		PartDefinition Leg4Seg3 = partdefinition.addOrReplaceChild("Leg4Seg3",
				CubeListBuilder.create().texOffs(15, 8).addBox(0.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(18.0F, 3.0F, 8.0F, 0.0F, 0.0F, 0.6320361F));

		PartDefinition Leg4Seg4 = partdefinition.addOrReplaceChild("Leg4Seg4",
				CubeListBuilder.create().texOffs(0, 14).addBox(0.0F, -1.5F, -1.5F, 3.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(26.0F, 12.0F, 8.0F));

		PartDefinition Leg4Seg5 = partdefinition.addOrReplaceChild("Leg4Seg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, -1.5F, 7.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(27.0F, 19.0F, 8.0F, 0.0F, 0.0F, 0.669215F));

		PartDefinition Leg5Seg1 = partdefinition.addOrReplaceChild("Leg5Seg1",
				CubeListBuilder.create().texOffs(20, 20).addBox(-4.0F, -1.5F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, 13.0F, -10.0F));

		PartDefinition Leg5Seg2 = partdefinition.addOrReplaceChild("Leg5Seg2",
				CubeListBuilder.create().texOffs(21, 0).addBox(-13.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 14.0F, -10.0F, 0.0F, 0.0F, 0.9294653F));

		PartDefinition Leg5Seg3 = partdefinition.addOrReplaceChild("Leg5Seg3",
				CubeListBuilder.create().texOffs(15, 8).addBox(-13.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-18.0F, 4.0F, -10.0F, 0.0F, 0.0F, -0.6320364F));

		PartDefinition Leg5Seg4 = partdefinition.addOrReplaceChild("Leg5Seg4",
				CubeListBuilder.create().texOffs(0, 14).addBox(-3.0F, -1.5F, -1.5F, 3.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-26.0F, 12.0F, -10.0F));

		PartDefinition Leg5Seg5 = partdefinition.addOrReplaceChild("Leg5Seg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, -1.5F, 7.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-27.0F, 19.0F, -10.0F, 0.0F, 0.0F, 2.2400081F));

		PartDefinition Leg6Seg1 = partdefinition.addOrReplaceChild("Leg6Seg1",
				CubeListBuilder.create().texOffs(20, 20).addBox(-4.0F, -1.5F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-8.5F, 13.0F, -4.0F));

		PartDefinition Leg6Seg2 = partdefinition.addOrReplaceChild("Leg6Seg2",
				CubeListBuilder.create().texOffs(21, 0).addBox(-13.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 14.0F, -4.0F, 0.0F, 0.0F, 0.9294576F));

		PartDefinition Leg6Seg3 = partdefinition.addOrReplaceChild("Leg6Seg3",
				CubeListBuilder.create().texOffs(15, 8).addBox(-13.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-18.0F, 4.0F, -4.0F, 0.0F, 0.0F, -0.6320361F));

		PartDefinition Leg6Seg4 = partdefinition.addOrReplaceChild("Leg6Seg4",
				CubeListBuilder.create().texOffs(0, 14).addBox(-3.0F, -1.5F, -1.5F, 3.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-26.0F, 12.0F, -4.0F));

		PartDefinition Leg6Seg5 = partdefinition.addOrReplaceChild("Leg6Seg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, -1.5F, 7.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-27.0F, 19.0F, -4.0F, 0.0F, 0.0F, 2.2400081F));

		PartDefinition Leg7Seg1 = partdefinition.addOrReplaceChild("Leg7Seg1",
				CubeListBuilder.create().texOffs(20, 20).addBox(-4.0F, -1.5F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.5F, 13.0F, 2.0F));

		PartDefinition Leg7Seg2 = partdefinition.addOrReplaceChild("Leg7Seg2",
				CubeListBuilder.create().texOffs(21, 0).addBox(-13.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 14.0F, 2.0F, 0.0F, 0.0F, 0.9294576F));

		PartDefinition Leg7Seg3 = partdefinition.addOrReplaceChild("Leg7Seg3",
				CubeListBuilder.create().texOffs(15, 8).addBox(-13.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-18.0F, 4.0F, 2.0F, 0.0F, 0.0F, -0.6320361F));

		PartDefinition Leg7Seg4 = partdefinition.addOrReplaceChild("Leg7Seg4",
				CubeListBuilder.create().texOffs(0, 14).addBox(-3.0F, -1.5F, -1.5F, 3.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-26.0F, 12.0F, 2.0F));

		PartDefinition Leg7Seg5 = partdefinition.addOrReplaceChild("Leg7Seg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, -1.5F, 7.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-27.0F, 19.0F, 2.0F, 0.0F, 0.0F, 2.2400081F));

		PartDefinition Leg8Seg1 = partdefinition.addOrReplaceChild("Leg8Seg1",
				CubeListBuilder.create().texOffs(20, 20).addBox(-4.0F, -1.5F, -2.0F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, 13.0F, 8.0F));

		PartDefinition Leg8Seg2 = partdefinition.addOrReplaceChild("Leg8Seg2",
				CubeListBuilder.create().texOffs(21, 0).addBox(-12.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 14.0F, 8.0F, 0.0F, 0.0F, 0.9294576F));

		PartDefinition Leg8Seg3 = partdefinition.addOrReplaceChild("Leg8Seg3",
				CubeListBuilder.create().texOffs(15, 8).addBox(-13.0F, -1.5F, -1.5F, 13.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-18.0F, 4.0F, 8.0F, 0.0F, 0.0F, -0.6320361F));

		PartDefinition Leg8Seg4 = partdefinition.addOrReplaceChild("Leg8Seg4",
				CubeListBuilder.create().texOffs(0, 14).addBox(-3.0F, -1.5F, -1.5F, 3.0F, 10.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-26.0F, 12.0F, 8.0F));

		PartDefinition Leg8Seg5 = partdefinition.addOrReplaceChild("Leg8Seg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, -1.5F, -1.5F, 7.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-27.0F, 19.0F, 8.0F, 0.0F, 0.0F, 2.2400081F));

		return LayerDefinition.create(meshdefinition, 256, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEmperorScorpionModelAnimation.ConvertedEmperorScorpionModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEmperorScorpionModelAnimation.ConvertedEmperorScorpionModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Seg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Seg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Seg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Seg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Seg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Seg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Seg7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Seg8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailseg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailseg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailseg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailseg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailseg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailseg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailseg7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tailseg8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Stinger1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Stinger2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Stinger3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftShoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArmSeg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArmSeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArmSeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArmSeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightShoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArmSeg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArmSeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArmSeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArmSeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightPincer.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftPincer.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lefteye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Righteye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightMandible.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftMandible.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightManPart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftManPart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1Seg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1Seg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1Seg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1Seg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg1Seg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2Seg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2Seg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2Seg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2Seg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg2Seg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3Seg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3Seg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3Seg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3Seg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg3Seg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg4Seg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg4Seg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg4Seg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg4Seg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg4Seg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg5Seg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg5Seg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg5Seg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg5Seg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg5Seg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg6Seg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg6Seg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg6Seg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg6Seg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg6Seg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg7Seg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg7Seg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg7Seg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg7Seg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg7Seg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg8Seg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg8Seg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg8Seg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg8Seg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Leg8Seg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
