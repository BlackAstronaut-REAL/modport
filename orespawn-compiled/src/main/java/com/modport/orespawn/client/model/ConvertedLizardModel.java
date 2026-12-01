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

public class ConvertedLizardModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_lizard_model"), "main");
	private final ModelPart BodyBack;
	private final ModelPart TopBackLeftLeg;
	private final ModelPart TailTip;
	private final ModelPart BodyFront;
	private final ModelPart TailBase1;
	private final ModelPart Tail2;
	private final ModelPart Tail3;
	private final ModelPart Tail4;
	private final ModelPart Neck;
	private final ModelPart TopFrontLeftLeg;
	private final ModelPart TopBackRightLeg;
	private final ModelPart BottomBackRightLeg;
	private final ModelPart TopFrontRightLeg;
	private final ModelPart BottomBackLeftLeg;
	private final ModelPart BottomFrontRightLeg;
	private final ModelPart BottomFrontLeftLeg;
	private final ModelPart BodyCenter;
	private final ModelPart Toe7;
	private final ModelPart Toe6;
	private final ModelPart BackLeftFoot;
	private final ModelPart Toe4;
	private final ModelPart Toe5;
	private final ModelPart BackRightFoot;
	private final ModelPart Toe8;
	private final ModelPart Toe1;
	private final ModelPart FrontLeftFoot;
	private final ModelPart Toe3;
	private final ModelPart Toe2;
	private final ModelPart FrontRightFoot;
	private final ModelPart FinRidge7;
	private final ModelPart FinRidge6;
	private final ModelPart FinRidge5;
	private final ModelPart FinRidge4;
	private final ModelPart FinRidge3;
	private final ModelPart FinRidge2;
	private final ModelPart FinRidge1;
	private final ModelPart Fin10;
	private final ModelPart Fin9;
	private final ModelPart Fin8;
	private final ModelPart Fin7;
	private final ModelPart Fin6;
	private final ModelPart Fin5;
	private final ModelPart Fin3;
	private final ModelPart Fin2;
	private final ModelPart Tooth11;
	private final ModelPart Tooth10;
	private final ModelPart Tooth8;
	private final ModelPart Tooth7;
	private final ModelPart Tooth6;
	private final ModelPart Tooth5;
	private final ModelPart Tooth4;
	private final ModelPart Tooth3;
	private final ModelPart Tooth2;
	private final ModelPart CenterRightNose;
	private final ModelPart CenterLeftNose;
	private final ModelPart Tooth1;
	private final ModelPart BottomNose;
	private final ModelPart TopNose;
	private final ModelPart JawTop;
	private final ModelPart CenterMiddleNose;
	private final ModelPart RightEye;
	private final ModelPart LeftEye;
	private final ModelPart Tooth16;
	private final ModelPart Tooth15;
	private final ModelPart Tooth14;
	private final ModelPart Tooth13;
	private final ModelPart Tooth12;
	private final ModelPart Tooth9;
	private final ModelPart BottomJaw;
	private final ModelPart Hat1;
	private final ModelPart Hat2;

	public ConvertedLizardModel(ModelPart root) {
		this.root = root;
		this.BodyBack = root.getChild("BodyBack");
		this.TopBackLeftLeg = root.getChild("TopBackLeftLeg");
		this.TailTip = root.getChild("TailTip");
		this.BodyFront = root.getChild("BodyFront");
		this.TailBase1 = root.getChild("TailBase1");
		this.Tail2 = root.getChild("Tail2");
		this.Tail3 = root.getChild("Tail3");
		this.Tail4 = root.getChild("Tail4");
		this.Neck = root.getChild("Neck");
		this.TopFrontLeftLeg = root.getChild("TopFrontLeftLeg");
		this.TopBackRightLeg = root.getChild("TopBackRightLeg");
		this.BottomBackRightLeg = root.getChild("BottomBackRightLeg");
		this.TopFrontRightLeg = root.getChild("TopFrontRightLeg");
		this.BottomBackLeftLeg = root.getChild("BottomBackLeftLeg");
		this.BottomFrontRightLeg = root.getChild("BottomFrontRightLeg");
		this.BottomFrontLeftLeg = root.getChild("BottomFrontLeftLeg");
		this.BodyCenter = root.getChild("BodyCenter");
		this.Toe7 = root.getChild("Toe7");
		this.Toe6 = root.getChild("Toe6");
		this.BackLeftFoot = root.getChild("BackLeftFoot");
		this.Toe4 = root.getChild("Toe4");
		this.Toe5 = root.getChild("Toe5");
		this.BackRightFoot = root.getChild("BackRightFoot");
		this.Toe8 = root.getChild("Toe8");
		this.Toe1 = root.getChild("Toe1");
		this.FrontLeftFoot = root.getChild("FrontLeftFoot");
		this.Toe3 = root.getChild("Toe3");
		this.Toe2 = root.getChild("Toe2");
		this.FrontRightFoot = root.getChild("FrontRightFoot");
		this.FinRidge7 = root.getChild("FinRidge7");
		this.FinRidge6 = root.getChild("FinRidge6");
		this.FinRidge5 = root.getChild("FinRidge5");
		this.FinRidge4 = root.getChild("FinRidge4");
		this.FinRidge3 = root.getChild("FinRidge3");
		this.FinRidge2 = root.getChild("FinRidge2");
		this.FinRidge1 = root.getChild("FinRidge1");
		this.Fin10 = root.getChild("Fin10");
		this.Fin9 = root.getChild("Fin9");
		this.Fin8 = root.getChild("Fin8");
		this.Fin7 = root.getChild("Fin7");
		this.Fin6 = root.getChild("Fin6");
		this.Fin5 = root.getChild("Fin5");
		this.Fin3 = root.getChild("Fin3");
		this.Fin2 = root.getChild("Fin2");
		this.Tooth11 = root.getChild("Tooth11");
		this.Tooth10 = root.getChild("Tooth10");
		this.Tooth8 = root.getChild("Tooth8");
		this.Tooth7 = root.getChild("Tooth7");
		this.Tooth6 = root.getChild("Tooth6");
		this.Tooth5 = root.getChild("Tooth5");
		this.Tooth4 = root.getChild("Tooth4");
		this.Tooth3 = root.getChild("Tooth3");
		this.Tooth2 = root.getChild("Tooth2");
		this.CenterRightNose = root.getChild("CenterRightNose");
		this.CenterLeftNose = root.getChild("CenterLeftNose");
		this.Tooth1 = root.getChild("Tooth1");
		this.BottomNose = root.getChild("BottomNose");
		this.TopNose = root.getChild("TopNose");
		this.JawTop = root.getChild("JawTop");
		this.CenterMiddleNose = root.getChild("CenterMiddleNose");
		this.RightEye = root.getChild("RightEye");
		this.LeftEye = root.getChild("LeftEye");
		this.Tooth16 = root.getChild("Tooth16");
		this.Tooth15 = root.getChild("Tooth15");
		this.Tooth14 = root.getChild("Tooth14");
		this.Tooth13 = root.getChild("Tooth13");
		this.Tooth12 = root.getChild("Tooth12");
		this.Tooth9 = root.getChild("Tooth9");
		this.BottomJaw = root.getChild("BottomJaw");
		this.Hat1 = root.getChild("Hat1");
		this.Hat2 = root.getChild("Hat2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition BodyBack = partdefinition.addOrReplaceChild("BodyBack",
				CubeListBuilder.create().texOffs(92, 48).addBox(-4.0F, -4.0F, 0.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, 0.0F));

		PartDefinition TopBackLeftLeg = partdefinition.addOrReplaceChild("TopBackLeftLeg",
				CubeListBuilder.create().texOffs(54, 32).addBox(0.0F, -2.0F, -2.0F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 13.0F, 2.0F, 0.0F, 0.0F, 0.2617994F));

		PartDefinition TailTip = partdefinition.addOrReplaceChild("TailTip",
				CubeListBuilder.create().texOffs(100, 118).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 41.0F));

		PartDefinition BodyFront = partdefinition.addOrReplaceChild("BodyFront",
				CubeListBuilder.create().texOffs(92, 16).addBox(-4.0F, -4.0F, -8.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -8.0F));

		PartDefinition TailBase1 = partdefinition.addOrReplaceChild("TailBase1",
				CubeListBuilder.create().texOffs(88, 64).addBox(-3.0F, -3.0F, 0.0F, 6.0F, 6.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, 7.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition Tail2 = partdefinition.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(95, 84).addBox(-2.0F, -2.0F, 0.0F, 4.0F, 4.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 17.0F, 19.0F, -0.5235988F, 0.0F, 0.0F));

		PartDefinition Tail3 = partdefinition.addOrReplaceChild("Tail3",
				CubeListBuilder.create().texOffs(100, 98).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 21.0F, 26.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition Tail4 = partdefinition.addOrReplaceChild("Tail4",
				CubeListBuilder.create().texOffs(100, 108).addBox(-1.0F, -1.0F, 0.0F, 2.0F, 2.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 23.0F, 33.0F));

		PartDefinition Neck = partdefinition.addOrReplaceChild("Neck",
				CubeListBuilder.create().texOffs(100, 9).addBox(-3.0F, -2.0F, -2.0F, 6.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -16.0F));

		PartDefinition TopFrontLeftLeg = partdefinition.addOrReplaceChild("TopFrontLeftLeg",
				CubeListBuilder.create().texOffs(26, 12).addBox(0.0F, -2.0F, -2.0F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 13.0F, -12.0F, 0.0F, 0.0F, 0.2617994F));

		PartDefinition TopBackRightLeg = partdefinition.addOrReplaceChild("TopBackRightLeg",
				CubeListBuilder.create().texOffs(26, 32).addBox(-8.0F, -2.0F, -2.0F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 13.0F, 2.0F, 0.0F, 0.0F, -0.2617994F));

		PartDefinition BottomBackRightLeg = partdefinition.addOrReplaceChild("BottomBackRightLeg",
				CubeListBuilder.create().texOffs(25, 26).addBox(-12.0F, -8.0F, -2.0F, 9.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 13.0F, 2.0F, 0.0F, 0.0F, -1.308997F));

		PartDefinition TopFrontRightLeg = partdefinition.addOrReplaceChild("TopFrontRightLeg",
				CubeListBuilder.create().texOffs(54, 12).addBox(-8.0F, -2.0F, -2.0F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 13.0F, -12.0F, 0.0F, 0.0F, -0.2617994F));

		PartDefinition BottomBackLeftLeg = partdefinition.addOrReplaceChild("BottomBackLeftLeg",
				CubeListBuilder.create().texOffs(53, 26).addBox(3.0F, -8.0F, -2.0F, 9.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 13.0F, 2.0F, 0.0F, 0.0F, 1.308997F));

		PartDefinition BottomFrontRightLeg = partdefinition.addOrReplaceChild("BottomFrontRightLeg",
				CubeListBuilder.create().texOffs(53, 18).addBox(-12.0F, -8.0F, -2.0F, 9.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-3.0F, 13.0F, -12.0F, 0.0F, 0.0F, -1.308997F));

		PartDefinition BottomFrontLeftLeg = partdefinition.addOrReplaceChild("BottomFrontLeftLeg",
				CubeListBuilder.create().texOffs(25, 18).addBox(3.0F, -8.0F, -2.0F, 9.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, 13.0F, -12.0F, 0.0F, 0.0F, 1.308997F));

		PartDefinition BodyCenter = partdefinition.addOrReplaceChild("BodyCenter",
				CubeListBuilder.create().texOffs(92, 32).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -4.0F));

		PartDefinition Toe7 = partdefinition.addOrReplaceChild("Toe7",
				CubeListBuilder.create().texOffs(104, 0).addBox(10.0F, 10.0F, -5.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 13.0F, 2.0F));

		PartDefinition Toe6 = partdefinition.addOrReplaceChild("Toe6",
				CubeListBuilder.create().texOffs(108, 0).addBox(8.0F, 10.0F, -5.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 13.0F, 2.0F));

		PartDefinition BackLeftFoot = partdefinition.addOrReplaceChild("BackLeftFoot",
				CubeListBuilder.create().texOffs(20, 0).addBox(7.0F, 9.0F, -4.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 13.0F, 2.0F));

		PartDefinition Toe4 = partdefinition.addOrReplaceChild("Toe4",
				CubeListBuilder.create().texOffs(80, 0).addBox(-11.0F, 10.0F, -5.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 13.0F, 2.0F));

		PartDefinition Toe5 = partdefinition.addOrReplaceChild("Toe5",
				CubeListBuilder.create().texOffs(84, 0).addBox(-9.0F, 10.0F, -5.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 13.0F, 2.0F));

		PartDefinition BackRightFoot = partdefinition.addOrReplaceChild("BackRightFoot",
				CubeListBuilder.create().texOffs(60, 0).addBox(-11.0F, 9.0F, -4.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 13.0F, 2.0F));

		PartDefinition Toe8 = partdefinition.addOrReplaceChild("Toe8",
				CubeListBuilder.create().texOffs(100, 0).addBox(10.0F, 10.0F, -5.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 13.0F, -12.0F));

		PartDefinition Toe1 = partdefinition.addOrReplaceChild("Toe1",
				CubeListBuilder.create().texOffs(96, 0).addBox(8.0F, 10.0F, -5.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 13.0F, -12.0F));

		PartDefinition FrontLeftFoot = partdefinition.addOrReplaceChild("FrontLeftFoot",
				CubeListBuilder.create().texOffs(40, 0).addBox(7.0F, 9.0F, -4.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, 13.0F, -12.0F));

		PartDefinition Toe3 = partdefinition.addOrReplaceChild("Toe3",
				CubeListBuilder.create().texOffs(88, 0).addBox(-11.0F, 10.0F, -5.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 13.0F, -12.0F));

		PartDefinition Toe2 = partdefinition.addOrReplaceChild("Toe2",
				CubeListBuilder.create().texOffs(92, 0).addBox(-9.0F, 10.0F, -5.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 13.0F, -12.0F));

		PartDefinition FrontRightFoot = partdefinition.addOrReplaceChild("FrontRightFoot",
				CubeListBuilder.create().texOffs(0, 0).addBox(-11.0F, 9.0F, -4.0F, 4.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-3.0F, 13.0F, -12.0F));

		PartDefinition FinRidge7 = partdefinition.addOrReplaceChild("FinRidge7",
				CubeListBuilder.create().texOffs(0, 99).addBox(0.0F, -13.0F, 0.0F, 2.0F, 13.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 10.0F, -4.5F, -0.9666439F, 0.0F, 0.0F));

		PartDefinition FinRidge6 = partdefinition.addOrReplaceChild("FinRidge6",
				CubeListBuilder.create().texOffs(6, 98).addBox(0.0F, -13.0F, 0.0F, 2.0F, 13.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 10.0F, -4.0F, -0.5205006F, 0.0F, 0.0F));

		PartDefinition FinRidge5 = partdefinition.addOrReplaceChild("FinRidge5",
				CubeListBuilder.create().texOffs(12, 99).addBox(0.0F, -13.0F, 0.0F, 2.0F, 13.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, 10.0F, -4.0F));

		PartDefinition FinRidge4 = partdefinition.addOrReplaceChild("FinRidge4",
				CubeListBuilder.create().texOffs(6, 114).addBox(0.0F, -13.0F, 0.0F, 2.0F, 13.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 10.0F, -3.5F, 0.9666439F, 0.0F, 0.0F));

		PartDefinition FinRidge3 = partdefinition.addOrReplaceChild("FinRidge3",
				CubeListBuilder.create().texOffs(12, 115).addBox(0.0F, -13.0F, 0.0F, 2.0F, 13.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 10.0F, -4.0F, 0.5205006F, 0.0F, 0.0F));

		PartDefinition FinRidge2 = partdefinition.addOrReplaceChild("FinRidge2",
				CubeListBuilder.create().texOffs(0, 84).addBox(0.0F, -13.0F, 0.0F, 2.0F, 13.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 10.0F, -4.5F, -1.375609F, 0.0F, 0.0F));

		PartDefinition FinRidge1 = partdefinition.addOrReplaceChild("FinRidge1",
				CubeListBuilder.create().texOffs(0, 114).addBox(0.0F, -13.0F, 0.0F, 2.0F, 13.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 10.0F, -3.5F, 1.412787F, 0.0F, 0.0F));

		PartDefinition Fin10 = partdefinition.addOrReplaceChild("Fin10",
				CubeListBuilder.create().texOffs(0, 58).addBox(0.0F, -13.0F, -2.0F, 0.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.5F, -5.0F, 0.2094395F, 0.0F, 0.0F));

		PartDefinition Fin9 = partdefinition.addOrReplaceChild("Fin9",
				CubeListBuilder.create().texOffs(7, 84).addBox(0.0F, -11.0F, 0.0F, 0.0F, 11.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, -5.0F, 1.570796F, 0.0F, 0.0F));

		PartDefinition Fin8 = partdefinition.addOrReplaceChild("Fin8",
				CubeListBuilder.create().texOffs(12, 34).addBox(0.0F, -7.0F, -4.0F, 0.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 1.0F, -1.570796F, 0.0F, 0.0F));

		PartDefinition Fin7 = partdefinition.addOrReplaceChild("Fin7",
				CubeListBuilder.create().texOffs(12, 46).addBox(0.0F, -8.0F, -4.0F, 0.0F, 8.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, 1.0F, -1.0332561F, 0.0F, 0.0F));

		PartDefinition Fin6 = partdefinition.addOrReplaceChild("Fin6",
				CubeListBuilder.create().texOffs(0, 31).addBox(0.0F, -10.0F, -4.0F, 0.0F, 10.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, -1.0F, -0.7267386F, 0.0F, 0.0F));

		PartDefinition Fin5 = partdefinition.addOrReplaceChild("Fin5",
				CubeListBuilder.create().texOffs(30, 59).addBox(0.0F, -12.0F, -5.0F, 0.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, -2.0F, -0.3003206F, 0.0F, 0.0F));

		PartDefinition Fin3 = partdefinition.addOrReplaceChild("Fin3",
				CubeListBuilder.create().texOffs(14, 60).addBox(0.0F, -12.0F, -3.0F, 0.0F, 12.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, -4.0F, 0.7073231F, 0.0F, 0.0F));

		PartDefinition Fin2 = partdefinition.addOrReplaceChild("Fin2",
				CubeListBuilder.create().texOffs(14, 79).addBox(0.0F, -12.0F, -4.0F, 0.0F, 11.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 10.0F, -4.0F, 1.0487469F, 0.0F, 0.0F));

		PartDefinition Tooth11 = partdefinition.addOrReplaceChild("Tooth11",
				CubeListBuilder.create().texOffs(24, 110).addBox(3.0F, 3.0F, -8.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition Tooth10 = partdefinition.addOrReplaceChild("Tooth10",
				CubeListBuilder.create().texOffs(24, 106).addBox(3.0F, 3.0F, -10.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition Tooth8 = partdefinition.addOrReplaceChild("Tooth8",
				CubeListBuilder.create().texOffs(28, 95).addBox(3.0F, 3.0F, -14.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition Tooth7 = partdefinition.addOrReplaceChild("Tooth7",
				CubeListBuilder.create().texOffs(70, 106).addBox(-4.0F, 3.0F, -10.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition Tooth6 = partdefinition.addOrReplaceChild("Tooth6",
				CubeListBuilder.create().texOffs(70, 102).addBox(-4.0F, 3.0F, -12.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition Tooth5 = partdefinition.addOrReplaceChild("Tooth5",
				CubeListBuilder.create().texOffs(66, 95).addBox(-4.0F, 3.0F, -14.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition Tooth4 = partdefinition.addOrReplaceChild("Tooth4",
				CubeListBuilder.create().texOffs(60, 95).addBox(1.0F, 3.0F, -14.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition Tooth3 = partdefinition.addOrReplaceChild("Tooth3",
				CubeListBuilder.create().texOffs(34, 95).addBox(-2.0F, 3.0F, -14.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition Tooth2 = partdefinition.addOrReplaceChild("Tooth2",
				CubeListBuilder.create().texOffs(70, 110).addBox(-4.0F, 3.0F, -8.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition CenterRightNose = partdefinition.addOrReplaceChild("CenterRightNose",
				CubeListBuilder.create().texOffs(40, 88).addBox(-4.0F, 0.0F, -14.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition CenterLeftNose = partdefinition.addOrReplaceChild("CenterLeftNose",
				CubeListBuilder.create().texOffs(54, 88).addBox(3.0F, 0.0F, -14.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition Tooth1 = partdefinition.addOrReplaceChild("Tooth1",
				CubeListBuilder.create().texOffs(24, 102).addBox(3.0F, 3.0F, -12.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition BottomNose = partdefinition.addOrReplaceChild("BottomNose",
				CubeListBuilder.create().texOffs(40, 90).addBox(-4.0F, 1.0F, -14.0F, 8.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition TopNose = partdefinition.addOrReplaceChild("TopNose",
				CubeListBuilder.create().texOffs(40, 84).addBox(-4.0F, -3.0F, -14.0F, 8.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition JawTop = partdefinition.addOrReplaceChild("JawTop",
				CubeListBuilder.create().texOffs(28, 97).addBox(-4.0F, -3.0F, -13.0F, 8.0F, 6.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition CenterMiddleNose = partdefinition.addOrReplaceChild("CenterMiddleNose",
				CubeListBuilder.create().texOffs(46, 88).addBox(-1.0F, 0.0F, -14.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition RightEye = partdefinition.addOrReplaceChild("RightEye",
				CubeListBuilder.create().texOffs(116, 10).addBox(-2.0F, -4.0F, -4.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -18.0F, 0.0F, 0.7853982F, 0.3490659F));

		PartDefinition LeftEye = partdefinition.addOrReplaceChild("LeftEye",
				CubeListBuilder.create().texOffs(94, 10).addBox(0.0F, -4.0F, -4.0F, 2.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, -18.0F, 0.0F, -0.7853982F, -0.3490659F));

		PartDefinition Tooth16 = partdefinition.addOrReplaceChild("Tooth16",
				CubeListBuilder.create().texOffs(24, 97).addBox(3.0F, -1.0F, -10.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, -19.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition Tooth15 = partdefinition.addOrReplaceChild("Tooth15",
				CubeListBuilder.create().texOffs(70, 97).addBox(-4.0F, -1.0F, -10.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, -19.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition Tooth14 = partdefinition.addOrReplaceChild("Tooth14",
				CubeListBuilder.create().texOffs(42, 95).addBox(-2.0F, -1.0F, -10.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, -19.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition Tooth13 = partdefinition.addOrReplaceChild("Tooth13",
				CubeListBuilder.create().texOffs(52, 95).addBox(1.0F, -1.0F, -10.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, -19.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition Tooth12 = partdefinition.addOrReplaceChild("Tooth12",
				CubeListBuilder.create().texOffs(24, 114).addBox(3.0F, -1.0F, -7.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, -19.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition Tooth9 = partdefinition.addOrReplaceChild("Tooth9",
				CubeListBuilder.create().texOffs(70, 114).addBox(-4.0F, -1.0F, -7.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, -19.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition BottomJaw = partdefinition.addOrReplaceChild("BottomJaw",
				CubeListBuilder.create().texOffs(31, 116).addBox(-4.0F, 0.0F, -10.0F, 8.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, -19.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition Hat1 = partdefinition.addOrReplaceChild("Hat1",
				CubeListBuilder.create().texOffs(30, 40).addBox(-2.0F, -4.0F, -6.0F, 4.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		PartDefinition Hat2 = partdefinition.addOrReplaceChild("Hat2",
				CubeListBuilder.create().texOffs(30, 40).addBox(-1.5F, -6.0F, -4.0F, 3.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 12.0F, -18.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedLizardModelAnimation.ConvertedLizardModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedLizardModelAnimation.ConvertedLizardModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.BodyBack.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TopBackLeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailTip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyFront.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailBase1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TopFrontLeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TopBackRightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BottomBackRightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TopFrontRightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BottomBackLeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BottomFrontRightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BottomFrontLeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyCenter.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Toe7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Toe6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BackLeftFoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Toe4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Toe5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BackRightFoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Toe8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Toe1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FrontLeftFoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Toe3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Toe2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FrontRightFoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FinRidge7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FinRidge6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FinRidge5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FinRidge4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FinRidge3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FinRidge2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.FinRidge1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Fin10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Fin9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Fin8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Fin7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Fin6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Fin5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Fin3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Fin2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CenterRightNose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CenterLeftNose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BottomNose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TopNose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.JawTop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CenterMiddleNose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightEye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftEye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tooth9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BottomJaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hat1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Hat2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
