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

public class ConvertedCaveFisherModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_cave_fisher_model"), "main");
	private final ModelPart Nose;
	private final ModelPart EyeLeft;
	private final ModelPart HeadMid;
	private final ModelPart HeadEnd;
	private final ModelPart TailTuft;
	private final ModelPart EyeRight;
	private final ModelPart BodyTopLeft4;
	private final ModelPart BodyTopRight4;
	private final ModelPart BodyTopLeft1;
	private final ModelPart BodyTopRight1;
	private final ModelPart BodyTopRight2;
	private final ModelPart BodyTopLeft2;
	private final ModelPart BodyTopRight3;
	private final ModelPart BodyTopLeft3;
	private final ModelPart HeadBase;
	private final ModelPart TailBase;
	private final ModelPart BodyLow2;
	private final ModelPart BodyLow1;
	private final ModelPart Spine5;
	private final ModelPart Spine1;
	private final ModelPart Spine2;
	private final ModelPart Spine3;
	private final ModelPart Spine4;
	private final ModelPart RightArmSeg4;
	private final ModelPart LeftArmSeg1;
	private final ModelPart LeftArmSeg3;
	private final ModelPart RightArmSeg2;
	private final ModelPart RightArmSeg1;
	private final ModelPart LeftArmSeg5;
	private final ModelPart LeftArmSeg2;
	private final ModelPart LeftClawTop;
	private final ModelPart RightArmSeg3;
	private final ModelPart RightArmSeg5;
	private final ModelPart LeftArmSeg4;
	private final ModelPart LeftClawBase;
	private final ModelPart RightClawBase;
	private final ModelPart LeftClawLow;
	private final ModelPart RightClawTop;
	private final ModelPart RightClawLow;
	private final ModelPart LBLeg1;
	private final ModelPart LBLeg3;
	private final ModelPart RBLeg1;
	private final ModelPart RBLeg3;
	private final ModelPart LBLeg2;
	private final ModelPart RBLeg2;
	private final ModelPart LBLeg4;
	private final ModelPart RBLeg4;
	private final ModelPart RBLeg5;
	private final ModelPart LBLeg6;
	private final ModelPart RBLeg6;
	private final ModelPart LBLeg5;
	private final ModelPart RFLeg1;
	private final ModelPart RFLeg2;
	private final ModelPart RFLeg3;
	private final ModelPart RFLeg4;
	private final ModelPart RFLeg5;
	private final ModelPart RFLeg6;
	private final ModelPart RMLeg1;
	private final ModelPart RMLeg2;
	private final ModelPart RMLeg3;
	private final ModelPart RMLeg4;
	private final ModelPart RMLeg5;
	private final ModelPart RMLeg6;
	private final ModelPart LFLeg1;
	private final ModelPart LFLeg2;
	private final ModelPart LFLeg3;
	private final ModelPart LFLeg4;
	private final ModelPart LFLeg5;
	private final ModelPart LFLeg6;
	private final ModelPart LMLeg1;
	private final ModelPart LMLeg2;
	private final ModelPart LMLeg4;
	private final ModelPart LMLeg3;
	private final ModelPart LMLeg5;
	private final ModelPart LMLeg6;

	public ConvertedCaveFisherModel(ModelPart root) {
		this.root = root;
		this.Nose = root.getChild("Nose");
		this.EyeLeft = root.getChild("EyeLeft");
		this.HeadMid = root.getChild("HeadMid");
		this.HeadEnd = root.getChild("HeadEnd");
		this.TailTuft = root.getChild("TailTuft");
		this.EyeRight = root.getChild("EyeRight");
		this.BodyTopLeft4 = root.getChild("BodyTopLeft4");
		this.BodyTopRight4 = root.getChild("BodyTopRight4");
		this.BodyTopLeft1 = root.getChild("BodyTopLeft1");
		this.BodyTopRight1 = root.getChild("BodyTopRight1");
		this.BodyTopRight2 = root.getChild("BodyTopRight2");
		this.BodyTopLeft2 = root.getChild("BodyTopLeft2");
		this.BodyTopRight3 = root.getChild("BodyTopRight3");
		this.BodyTopLeft3 = root.getChild("BodyTopLeft3");
		this.HeadBase = root.getChild("HeadBase");
		this.TailBase = root.getChild("TailBase");
		this.BodyLow2 = root.getChild("BodyLow2");
		this.BodyLow1 = root.getChild("BodyLow1");
		this.Spine5 = root.getChild("Spine5");
		this.Spine1 = root.getChild("Spine1");
		this.Spine2 = root.getChild("Spine2");
		this.Spine3 = root.getChild("Spine3");
		this.Spine4 = root.getChild("Spine4");
		this.RightArmSeg4 = root.getChild("RightArmSeg4");
		this.LeftArmSeg1 = root.getChild("LeftArmSeg1");
		this.LeftArmSeg3 = root.getChild("LeftArmSeg3");
		this.RightArmSeg2 = root.getChild("RightArmSeg2");
		this.RightArmSeg1 = root.getChild("RightArmSeg1");
		this.LeftArmSeg5 = root.getChild("LeftArmSeg5");
		this.LeftArmSeg2 = root.getChild("LeftArmSeg2");
		this.LeftClawTop = root.getChild("LeftClawTop");
		this.RightArmSeg3 = root.getChild("RightArmSeg3");
		this.RightArmSeg5 = root.getChild("RightArmSeg5");
		this.LeftArmSeg4 = root.getChild("LeftArmSeg4");
		this.LeftClawBase = root.getChild("LeftClawBase");
		this.RightClawBase = root.getChild("RightClawBase");
		this.LeftClawLow = root.getChild("LeftClawLow");
		this.RightClawTop = root.getChild("RightClawTop");
		this.RightClawLow = root.getChild("RightClawLow");
		this.LBLeg1 = root.getChild("LBLeg1");
		this.LBLeg3 = root.getChild("LBLeg3");
		this.RBLeg1 = root.getChild("RBLeg1");
		this.RBLeg3 = root.getChild("RBLeg3");
		this.LBLeg2 = root.getChild("LBLeg2");
		this.RBLeg2 = root.getChild("RBLeg2");
		this.LBLeg4 = root.getChild("LBLeg4");
		this.RBLeg4 = root.getChild("RBLeg4");
		this.RBLeg5 = root.getChild("RBLeg5");
		this.LBLeg6 = root.getChild("LBLeg6");
		this.RBLeg6 = root.getChild("RBLeg6");
		this.LBLeg5 = root.getChild("LBLeg5");
		this.RFLeg1 = root.getChild("RFLeg1");
		this.RFLeg2 = root.getChild("RFLeg2");
		this.RFLeg3 = root.getChild("RFLeg3");
		this.RFLeg4 = root.getChild("RFLeg4");
		this.RFLeg5 = root.getChild("RFLeg5");
		this.RFLeg6 = root.getChild("RFLeg6");
		this.RMLeg1 = root.getChild("RMLeg1");
		this.RMLeg2 = root.getChild("RMLeg2");
		this.RMLeg3 = root.getChild("RMLeg3");
		this.RMLeg4 = root.getChild("RMLeg4");
		this.RMLeg5 = root.getChild("RMLeg5");
		this.RMLeg6 = root.getChild("RMLeg6");
		this.LFLeg1 = root.getChild("LFLeg1");
		this.LFLeg2 = root.getChild("LFLeg2");
		this.LFLeg3 = root.getChild("LFLeg3");
		this.LFLeg4 = root.getChild("LFLeg4");
		this.LFLeg5 = root.getChild("LFLeg5");
		this.LFLeg6 = root.getChild("LFLeg6");
		this.LMLeg1 = root.getChild("LMLeg1");
		this.LMLeg2 = root.getChild("LMLeg2");
		this.LMLeg4 = root.getChild("LMLeg4");
		this.LMLeg3 = root.getChild("LMLeg3");
		this.LMLeg5 = root.getChild("LMLeg5");
		this.LMLeg6 = root.getChild("LMLeg6");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Nose = partdefinition.addOrReplaceChild("Nose",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, -0.5F, -12.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, -4.0F));

		PartDefinition EyeLeft = partdefinition.addOrReplaceChild("EyeLeft",
				CubeListBuilder.create().texOffs(0, 28).addBox(0.5F, -2.5F, -2.5F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, -4.0F));

		PartDefinition HeadMid = partdefinition.addOrReplaceChild("HeadMid",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.5F, -1.5F, -5.0F, 5.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, -4.0F));

		PartDefinition HeadEnd = partdefinition.addOrReplaceChild("HeadEnd",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -1.0F, -6.0F, 4.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, -4.0F));

		PartDefinition TailTuft = partdefinition.addOrReplaceChild("TailTuft",
				CubeListBuilder.create().texOffs(0, 23).addBox(-2.0F, -1.0F, 3.0F, 4.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, 10.0F));

		PartDefinition EyeRight = partdefinition.addOrReplaceChild("EyeRight",
				CubeListBuilder.create().texOffs(0, 28).addBox(-3.5F, -2.5F, -2.5F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, -4.0F));

		PartDefinition BodyTopLeft4 = partdefinition.addOrReplaceChild("BodyTopLeft4",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.2000008F, 7.0F, 0.1047198F, 0.1047198F, 0.1047198F));

		PartDefinition BodyTopRight4 = partdefinition.addOrReplaceChild("BodyTopRight4",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, 0.0F, 0.0F, 6.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 16.2000008F, 7.0F, 0.1047198F, -0.1047198F, -0.1047198F));

		PartDefinition BodyTopLeft1 = partdefinition.addOrReplaceChild("BodyTopLeft1",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 5.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, -4.0F, 0.1745329F, 0.1745329F, 0.1047198F));

		PartDefinition BodyTopRight1 = partdefinition.addOrReplaceChild("BodyTopRight1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, 0.0F, 0.0F, 5.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, -4.0F, 0.1745329F, -0.1745329F, -0.1047198F));

		PartDefinition BodyTopRight2 = partdefinition.addOrReplaceChild("BodyTopRight2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, 0.0F, 0.0F, 7.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 16.0F, -1.0F, 0.2094395F, -0.1745329F, -0.1047198F));

		PartDefinition BodyTopLeft2 = partdefinition.addOrReplaceChild("BodyTopLeft2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, 0.0F, 0.0F, 7.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, -1.0F, 0.2094395F, 0.1745329F, 0.1047198F));

		PartDefinition BodyTopRight3 = partdefinition.addOrReplaceChild("BodyTopRight3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.0F, 0.0F, 0.0F, 6.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, 16.0F, 3.0F, 0.1396263F, -0.1396263F, -0.1047198F));

		PartDefinition BodyTopLeft3 = partdefinition.addOrReplaceChild("BodyTopLeft3",
				CubeListBuilder.create().texOffs(0, 0).addBox(0.0F, 0.0F, 0.0F, 6.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 3.0F, 0.1396263F, 0.1396263F, 0.1047198F));

		PartDefinition HeadBase = partdefinition.addOrReplaceChild("HeadBase",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -2.0F, -3.0F, 6.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, -4.0F));

		PartDefinition TailBase = partdefinition.addOrReplaceChild("TailBase",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.0F, -2.0F, 0.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 19.0F, 10.0F));

		PartDefinition BodyLow2 = partdefinition.addOrReplaceChild("BodyLow2",
				CubeListBuilder.create().texOffs(34, 0).addBox(0.0F, 0.0F, 0.0F, 8.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 18.2999992F, 3.0F));

		PartDefinition BodyLow1 = partdefinition.addOrReplaceChild("BodyLow1",
				CubeListBuilder.create().texOffs(34, 0).addBox(0.0F, 0.0F, 0.0F, 8.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.0F, 18.7000008F, -4.0F));

		PartDefinition Spine5 = partdefinition.addOrReplaceChild("Spine5",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 16.0F, 8.6000004F));

		PartDefinition Spine1 = partdefinition.addOrReplaceChild("Spine1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, -4.1999998F, 0.2443461F, 0.0F, 0.0F));

		PartDefinition Spine2 = partdefinition.addOrReplaceChild("Spine2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, -1.2F, 0.3141593F, 0.0F, 0.0F));

		PartDefinition Spine3 = partdefinition.addOrReplaceChild("Spine3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 1.8F, 0.2792527F, 0.0F, 0.0F));

		PartDefinition Spine4 = partdefinition.addOrReplaceChild("Spine4",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 1.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 3.8F, 0.1745329F, 0.0F, 0.0F));

		PartDefinition RightArmSeg4 = partdefinition.addOrReplaceChild("RightArmSeg4",
				CubeListBuilder.create().texOffs(0, 0).addBox(-3.2F, -1.0F, -10.5F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.6999998F, 17.5F, -3.0F, 0.0F, 0.0872665F, 0.0F));

		PartDefinition LeftArmSeg1 = partdefinition.addOrReplaceChild("LeftArmSeg1",
				CubeListBuilder.create().texOffs(0, 13).addBox(-0.5F, -0.5F, -4.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.6999998F, 17.5F, -3.0F, 0.0F, -0.5235988F, 0.0F));

		PartDefinition LeftArmSeg3 = partdefinition.addOrReplaceChild("LeftArmSeg3",
				CubeListBuilder.create().texOffs(0, 13).addBox(1.0F, -0.5F, -8.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.6999998F, 17.5F, -3.0F, 0.0F, -0.1745329F, 0.0F));

		PartDefinition RightArmSeg2 = partdefinition.addOrReplaceChild("RightArmSeg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.5F, -1.0F, -6.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.6999998F, 17.5F, -3.0F, 0.0F, 0.3490659F, 0.0F));

		PartDefinition RightArmSeg1 = partdefinition.addOrReplaceChild("RightArmSeg1",
				CubeListBuilder.create().texOffs(0, 13).addBox(-0.5F, -0.5F, -4.0F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.6999998F, 17.5F, -3.0F, 0.0F, 0.5235988F, 0.0F));

		PartDefinition LeftArmSeg5 = partdefinition.addOrReplaceChild("LeftArmSeg5",
				CubeListBuilder.create().texOffs(0, 13).addBox(2.4000001F, -0.5F, -12.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(4.6999998F, 17.5F, -3.0F));

		PartDefinition LeftArmSeg2 = partdefinition.addOrReplaceChild("LeftArmSeg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-0.5F, -1.0F, -6.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.6999998F, 17.5F, -3.0F, 0.0F, -0.3490659F, 0.0F));

		PartDefinition LeftClawTop = partdefinition.addOrReplaceChild("LeftClawTop",
				CubeListBuilder.create().texOffs(15, 15).addBox(1.8F, 4.6999998F, -15.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.6999998F, 17.5F, -3.0F, -0.5410521F, 0.0F, 0.0F));

		PartDefinition RightArmSeg3 = partdefinition.addOrReplaceChild("RightArmSeg3",
				CubeListBuilder.create().texOffs(0, 13).addBox(-2.0F, -0.5F, -8.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.6999998F, 17.5F, -3.0F, 0.0F, 0.1745329F, 0.0F));

		PartDefinition RightArmSeg5 = partdefinition.addOrReplaceChild("RightArmSeg5",
				CubeListBuilder.create().texOffs(0, 13).addBox(-3.5999999F, -0.5F, -12.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.6999998F, 17.5F, -3.0F));

		PartDefinition LeftArmSeg4 = partdefinition.addOrReplaceChild("LeftArmSeg4",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.1F, -1.0F, -10.5F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.6999998F, 17.5F, -3.0F, 0.0F, -0.0872665F, 0.0F));

		PartDefinition LeftClawBase = partdefinition.addOrReplaceChild("LeftClawBase",
				CubeListBuilder.create().texOffs(0, 0).addBox(1.8F, -1.0F, -13.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(4.6999998F, 17.5F, -3.0F));

		PartDefinition RightClawBase = partdefinition.addOrReplaceChild("RightClawBase",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.1999998F, -1.0F, -13.0F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-4.6999998F, 17.5F, -3.0F));

		PartDefinition LeftClawLow = partdefinition.addOrReplaceChild("LeftClawLow",
				CubeListBuilder.create().texOffs(25, 25).addBox(1.8F, -4.3000002F, -15.0F, 2.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.6999998F, 17.5F, -3.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition RightClawTop = partdefinition.addOrReplaceChild("RightClawTop",
				CubeListBuilder.create().texOffs(15, 15).addBox(-4.1999998F, 4.6999998F, -15.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.6999998F, 17.5F, -3.0F, -0.5410521F, 0.0F, 0.0F));

		PartDefinition RightClawLow = partdefinition.addOrReplaceChild("RightClawLow",
				CubeListBuilder.create().texOffs(25, 25).addBox(-4.1999998F, -4.3000002F, -15.0F, 2.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.6999998F, 17.5F, -3.0F, 0.3490659F, 0.0F, 0.0F));

		PartDefinition LBLeg1 = partdefinition.addOrReplaceChild("LBLeg1",
				CubeListBuilder.create().texOffs(0, 13).addBox(0.5F, -0.5F, -0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 8.5F, 0.0F, 0.0F, -0.4363323F));

		PartDefinition LBLeg3 = partdefinition.addOrReplaceChild("LBLeg3",
				CubeListBuilder.create().texOffs(2, 0).addBox(5.0999999F, -1.5F, -1.0F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 8.5F, 0.0F, 0.0F, -0.5759587F));

		PartDefinition RBLeg1 = partdefinition.addOrReplaceChild("RBLeg1",
				CubeListBuilder.create().texOffs(0, 13).addBox(-3.5F, -0.5F, -0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 8.5F, 0.0F, 0.0F, 0.4363323F));

		PartDefinition RBLeg3 = partdefinition.addOrReplaceChild("RBLeg3",
				CubeListBuilder.create().texOffs(2, 0).addBox(-8.1000004F, -1.5F, -1.0F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 8.5F, 0.0F, 0.0F, 0.5759587F));

		PartDefinition LBLeg2 = partdefinition.addOrReplaceChild("LBLeg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.5F, 0.5F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 8.5F, 0.0F, 0.0F, -0.9599311F));

		PartDefinition RBLeg2 = partdefinition.addOrReplaceChild("RBLeg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.5F, 0.5F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 8.5F, 0.0F, 0.0F, 0.9599311F));

		PartDefinition LBLeg4 = partdefinition.addOrReplaceChild("LBLeg4",
				CubeListBuilder.create().texOffs(0, 13).addBox(5.0F, -3.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 8.5F, 0.0F, 0.0F, -0.2094395F));

		PartDefinition RBLeg4 = partdefinition.addOrReplaceChild("RBLeg4",
				CubeListBuilder.create().texOffs(0, 13).addBox(-6.0F, -3.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 8.5F, 0.0F, 0.0F, 0.2094395F));

		PartDefinition RBLeg5 = partdefinition.addOrReplaceChild("RBLeg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.4000001F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 8.5F, 0.0F, 0.0F, 0.1047198F));

		PartDefinition LBLeg6 = partdefinition.addOrReplaceChild("LBLeg6",
				CubeListBuilder.create().texOffs(0, 13).addBox(5.5F, 3.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 18.0F, 8.5F));

		PartDefinition RBLeg6 = partdefinition.addOrReplaceChild("RBLeg6",
				CubeListBuilder.create().texOffs(0, 13).addBox(-6.5F, 3.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 18.0F, 8.5F));

		PartDefinition LBLeg5 = partdefinition.addOrReplaceChild("LBLeg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(4.5999999F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 8.5F, 0.0F, 0.0F, -0.1047198F));

		PartDefinition RFLeg1 = partdefinition.addOrReplaceChild("RFLeg1",
				CubeListBuilder.create().texOffs(0, 13).addBox(-3.5F, -0.5F, -0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 0.5F, 0.0F, 0.0F, 0.4363323F));

		PartDefinition RFLeg2 = partdefinition.addOrReplaceChild("RFLeg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.5F, 0.5F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 0.5F, 0.0F, 0.0F, 0.9599311F));

		PartDefinition RFLeg3 = partdefinition.addOrReplaceChild("RFLeg3",
				CubeListBuilder.create().texOffs(2, 0).addBox(-8.1000004F, -1.5F, -1.0F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 0.5F, 0.0F, 0.0F, 0.5759587F));

		PartDefinition RFLeg4 = partdefinition.addOrReplaceChild("RFLeg4",
				CubeListBuilder.create().texOffs(0, 13).addBox(-6.0F, -3.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 0.5F, 0.0F, 0.0F, 0.2094395F));

		PartDefinition RFLeg5 = partdefinition.addOrReplaceChild("RFLeg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.4000001F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 0.5F, 0.0F, 0.0F, 0.1047198F));

		PartDefinition RFLeg6 = partdefinition.addOrReplaceChild("RFLeg6",
				CubeListBuilder.create().texOffs(0, 13).addBox(-6.5F, 3.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 18.0F, 0.5F));

		PartDefinition RMLeg1 = partdefinition.addOrReplaceChild("RMLeg1",
				CubeListBuilder.create().texOffs(0, 13).addBox(-3.5F, -0.5F, -0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 4.5F, 0.0F, 0.0F, 0.4363323F));

		PartDefinition RMLeg2 = partdefinition.addOrReplaceChild("RMLeg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-5.5F, 0.5F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 4.5F, 0.0F, 0.0F, 0.9599311F));

		PartDefinition RMLeg3 = partdefinition.addOrReplaceChild("RMLeg3",
				CubeListBuilder.create().texOffs(2, 0).addBox(-8.1000004F, -1.5F, -1.0F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 4.5F, 0.0F, 0.0F, 0.5759587F));

		PartDefinition RMLeg4 = partdefinition.addOrReplaceChild("RMLeg4",
				CubeListBuilder.create().texOffs(0, 13).addBox(-6.0F, -3.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 4.5F, 0.0F, 0.0F, 0.2094395F));

		PartDefinition RMLeg5 = partdefinition.addOrReplaceChild("RMLeg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.4000001F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 18.0F, 4.5F, 0.0F, 0.0F, 0.1047198F));

		PartDefinition RMLeg6 = partdefinition.addOrReplaceChild("RMLeg6",
				CubeListBuilder.create().texOffs(0, 13).addBox(-6.5F, 3.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 18.0F, 4.5F));

		PartDefinition LFLeg1 = partdefinition.addOrReplaceChild("LFLeg1",
				CubeListBuilder.create().texOffs(0, 13).addBox(0.5F, -0.5F, -0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 0.5F, 0.0F, 0.0F, -0.4363323F));

		PartDefinition LFLeg2 = partdefinition.addOrReplaceChild("LFLeg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.5F, 0.5F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 0.5F, 0.0F, 0.0F, -0.9599311F));

		PartDefinition LFLeg3 = partdefinition.addOrReplaceChild("LFLeg3",
				CubeListBuilder.create().texOffs(2, 0).addBox(5.0999999F, -1.5F, -1.0F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 0.5F, 0.0F, 0.0F, -0.5759587F));

		PartDefinition LFLeg4 = partdefinition.addOrReplaceChild("LFLeg4",
				CubeListBuilder.create().texOffs(0, 13).addBox(5.0F, -3.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 0.5F, 0.0F, 0.0F, -0.2094395F));

		PartDefinition LFLeg5 = partdefinition.addOrReplaceChild("LFLeg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(4.5999999F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 0.5F, 0.0F, 0.0F, -0.1047198F));

		PartDefinition LFLeg6 = partdefinition.addOrReplaceChild("LFLeg6",
				CubeListBuilder.create().texOffs(0, 13).addBox(5.5F, 3.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 18.0F, 0.5F));

		PartDefinition LMLeg1 = partdefinition.addOrReplaceChild("LMLeg1",
				CubeListBuilder.create().texOffs(0, 13).addBox(0.5F, -0.5F, -0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 4.5F, 0.0F, 0.0F, -0.4363323F));

		PartDefinition LMLeg2 = partdefinition.addOrReplaceChild("LMLeg2",
				CubeListBuilder.create().texOffs(0, 0).addBox(2.5F, 0.5F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 4.5F, 0.0F, 0.0F, -0.9599311F));

		PartDefinition LMLeg4 = partdefinition.addOrReplaceChild("LMLeg4",
				CubeListBuilder.create().texOffs(0, 13).addBox(5.0F, -3.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 4.5F, 0.0F, 0.0F, -0.2094395F));

		PartDefinition LMLeg3 = partdefinition.addOrReplaceChild("LMLeg3",
				CubeListBuilder.create().texOffs(2, 0).addBox(5.0999999F, -1.5F, -1.0F, 3.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 4.5F, 0.0F, 0.0F, -0.5759587F));

		PartDefinition LMLeg5 = partdefinition.addOrReplaceChild("LMLeg5",
				CubeListBuilder.create().texOffs(0, 0).addBox(4.5999999F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 18.0F, 4.5F, 0.0F, 0.0F, -0.1047198F));

		PartDefinition LMLeg6 = partdefinition.addOrReplaceChild("LMLeg6",
				CubeListBuilder.create().texOffs(0, 13).addBox(5.5F, 3.0F, -0.5F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 18.0F, 4.5F));

		return LayerDefinition.create(meshdefinition, 64, 32);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedCaveFisherModelAnimation.ConvertedCaveFisherModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedCaveFisherModelAnimation.ConvertedCaveFisherModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("HeadMid").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Nose.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.EyeLeft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HeadMid.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HeadEnd.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailTuft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.EyeRight.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyTopLeft4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyTopRight4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyTopLeft1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyTopRight1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyTopRight2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyTopLeft2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyTopRight3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyTopLeft3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.HeadBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyLow2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyLow1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Spine5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Spine1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Spine2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Spine3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Spine4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArmSeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArmSeg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArmSeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArmSeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArmSeg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArmSeg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArmSeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftClawTop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArmSeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArmSeg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArmSeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftClawBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightClawBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftClawLow.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightClawTop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightClawLow.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LBLeg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LBLeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RBLeg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RBLeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LBLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RBLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LBLeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RBLeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RBLeg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LBLeg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RBLeg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LBLeg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RFLeg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RFLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RFLeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RFLeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RFLeg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RFLeg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RMLeg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RMLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RMLeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RMLeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RMLeg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RMLeg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LFLeg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LFLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LFLeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LFLeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LFLeg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LFLeg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LMLeg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LMLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LMLeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LMLeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LMLeg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LMLeg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
