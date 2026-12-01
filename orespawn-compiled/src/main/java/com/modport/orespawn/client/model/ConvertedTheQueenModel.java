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

public class ConvertedTheQueenModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_the_queen_model"), "main");
	private final ModelPart LCClaw1;
	private final ModelPart LThigh;
	private final ModelPart LUpperLeg;
	private final ModelPart TailTip;
	private final ModelPart Tail1;
	private final ModelPart Tail2;
	private final ModelPart Tail3;
	private final ModelPart Tail4;
	private final ModelPart Tail5;
	private final ModelPart Tail6;
	private final ModelPart Tail7;
	private final ModelPart Body1;
	private final ModelPart NeckC1;
	private final ModelPart LLowerLeg;
	private final ModelPart LFoot;
	private final ModelPart LLClaw1;
	private final ModelPart LRClaw1;
	private final ModelPart LCClaw2;
	private final ModelPart LLClaw2;
	private final ModelPart TailSpike;
	private final ModelPart LRClaw2;
	private final ModelPart LClawRear;
	private final ModelPart NeckL1;
	private final ModelPart NeckR1;
	private final ModelPart RThigh;
	private final ModelPart RUpperLeg;
	private final ModelPart RLowerLeg;
	private final ModelPart RFoot;
	private final ModelPart RClawRear;
	private final ModelPart RLClaw1;
	private final ModelPart RCClaw1;
	private final ModelPart RRClaw1;
	private final ModelPart RLClaw2;
	private final ModelPart RCClaw2;
	private final ModelPart RRClaw2;
	private final ModelPart NeckL2;
	private final ModelPart NeckC2;
	private final ModelPart NeckR2;
	private final ModelPart NeckL3;
	private final ModelPart NeckC3;
	private final ModelPart NeckR3;
	private final ModelPart NeckL4;
	private final ModelPart LHead1;
	private final ModelPart LHead2;
	private final ModelPart LHead3;
	private final ModelPart LJaw1;
	private final ModelPart LJaw2;
	private final ModelPart LJaw3;
	private final ModelPart LTooth1;
	private final ModelPart LTooth2;
	private final ModelPart LTooth3;
	private final ModelPart LTooth4;
	private final ModelPart NeckC4;
	private final ModelPart NeckR4;
	private final ModelPart CHead1;
	private final ModelPart RHead1;
	private final ModelPart CHead2;
	private final ModelPart RHead2;
	private final ModelPart CHead3;
	private final ModelPart RHead3;
	private final ModelPart CJaw1;
	private final ModelPart CJaw2;
	private final ModelPart CJaw3;
	private final ModelPart RJaw1;
	private final ModelPart RJaw2;
	private final ModelPart RJaw3;
	private final ModelPart CTooth3;
	private final ModelPart CTooth4;
	private final ModelPart CTooth1;
	private final ModelPart CTooth2;
	private final ModelPart RTooth3;
	private final ModelPart RTooth4;
	private final ModelPart RTooth1;
	private final ModelPart RTooth2;
	private final ModelPart LLEye;
	private final ModelPart LREye;
	private final ModelPart CLEye;
	private final ModelPart CREye;
	private final ModelPart RLEye;
	private final ModelPart RREye;
	private final ModelPart LHeadMane;
	private final ModelPart CHeadMane;
	private final ModelPart RHeadMane;
	private final ModelPart LLNoseSpike;
	private final ModelPart LRNoseSpike;
	private final ModelPart CLNoseSpike;
	private final ModelPart CRNoseSpike;
	private final ModelPart RLNoseSpike;
	private final ModelPart RRNoseSpike;
	private final ModelPart Back1;
	private final ModelPart Back2;
	private final ModelPart Lwing1;
	private final ModelPart Lwing2;
	private final ModelPart Lwing3;
	private final ModelPart Lwing4;
	private final ModelPart Lwing5;
	private final ModelPart Lwing6;
	private final ModelPart Lwing7;
	private final ModelPart Lwing9;
	private final ModelPart Lwing8;
	private final ModelPart Lwing10;
	private final ModelPart Rwing1;
	private final ModelPart Rwing2;
	private final ModelPart Rwing3;
	private final ModelPart Rwing4;
	private final ModelPart Rwing5;
	private final ModelPart Rwing6;
	private final ModelPart Rwing7;
	private final ModelPart Rwing8;
	private final ModelPart Rwing9;
	private final ModelPart Rwing10;
	private final ModelPart TailTip2;
	private final ModelPart Ridge1;
	private final ModelPart Ridge2;
	private final ModelPart Ridge3;
	private final ModelPart Ridge4;
	private final ModelPart Ridge5;
	private final ModelPart Ridge6;
	private final ModelPart NeckBone1;
	private final ModelPart NeckBone2;
	private final ModelPart NeckBone3;
	private final ModelPart PowerCube1;
	private final ModelPart Rib1;
	private final ModelPart Rib2;
	private final ModelPart Rib3;
	private final ModelPart Rib4;
	private final ModelPart Rib5;
	private final ModelPart Rib6;
	private final ModelPart PowerCube2;
	private final ModelPart PowerCube3;

	public ConvertedTheQueenModel(ModelPart root) {
		this.root = root;
		this.LCClaw1 = root.getChild("LCClaw1");
		this.LThigh = root.getChild("LThigh");
		this.LUpperLeg = root.getChild("LUpperLeg");
		this.TailTip = root.getChild("TailTip");
		this.Tail1 = root.getChild("Tail1");
		this.Tail2 = root.getChild("Tail2");
		this.Tail3 = root.getChild("Tail3");
		this.Tail4 = root.getChild("Tail4");
		this.Tail5 = root.getChild("Tail5");
		this.Tail6 = root.getChild("Tail6");
		this.Tail7 = root.getChild("Tail7");
		this.Body1 = root.getChild("Body1");
		this.NeckC1 = root.getChild("NeckC1");
		this.LLowerLeg = root.getChild("LLowerLeg");
		this.LFoot = root.getChild("LFoot");
		this.LLClaw1 = root.getChild("LLClaw1");
		this.LRClaw1 = root.getChild("LRClaw1");
		this.LCClaw2 = root.getChild("LCClaw2");
		this.LLClaw2 = root.getChild("LLClaw2");
		this.TailSpike = root.getChild("TailSpike");
		this.LRClaw2 = root.getChild("LRClaw2");
		this.LClawRear = root.getChild("LClawRear");
		this.NeckL1 = root.getChild("NeckL1");
		this.NeckR1 = root.getChild("NeckR1");
		this.RThigh = root.getChild("RThigh");
		this.RUpperLeg = root.getChild("RUpperLeg");
		this.RLowerLeg = root.getChild("RLowerLeg");
		this.RFoot = root.getChild("RFoot");
		this.RClawRear = root.getChild("RClawRear");
		this.RLClaw1 = root.getChild("RLClaw1");
		this.RCClaw1 = root.getChild("RCClaw1");
		this.RRClaw1 = root.getChild("RRClaw1");
		this.RLClaw2 = root.getChild("RLClaw2");
		this.RCClaw2 = root.getChild("RCClaw2");
		this.RRClaw2 = root.getChild("RRClaw2");
		this.NeckL2 = root.getChild("NeckL2");
		this.NeckC2 = root.getChild("NeckC2");
		this.NeckR2 = root.getChild("NeckR2");
		this.NeckL3 = root.getChild("NeckL3");
		this.NeckC3 = root.getChild("NeckC3");
		this.NeckR3 = root.getChild("NeckR3");
		this.NeckL4 = root.getChild("NeckL4");
		this.LHead1 = root.getChild("LHead1");
		this.LHead2 = root.getChild("LHead2");
		this.LHead3 = root.getChild("LHead3");
		this.LJaw1 = root.getChild("LJaw1");
		this.LJaw2 = root.getChild("LJaw2");
		this.LJaw3 = root.getChild("LJaw3");
		this.LTooth1 = root.getChild("LTooth1");
		this.LTooth2 = root.getChild("LTooth2");
		this.LTooth3 = root.getChild("LTooth3");
		this.LTooth4 = root.getChild("LTooth4");
		this.NeckC4 = root.getChild("NeckC4");
		this.NeckR4 = root.getChild("NeckR4");
		this.CHead1 = root.getChild("CHead1");
		this.RHead1 = root.getChild("RHead1");
		this.CHead2 = root.getChild("CHead2");
		this.RHead2 = root.getChild("RHead2");
		this.CHead3 = root.getChild("CHead3");
		this.RHead3 = root.getChild("RHead3");
		this.CJaw1 = root.getChild("CJaw1");
		this.CJaw2 = root.getChild("CJaw2");
		this.CJaw3 = root.getChild("CJaw3");
		this.RJaw1 = root.getChild("RJaw1");
		this.RJaw2 = root.getChild("RJaw2");
		this.RJaw3 = root.getChild("RJaw3");
		this.CTooth3 = root.getChild("CTooth3");
		this.CTooth4 = root.getChild("CTooth4");
		this.CTooth1 = root.getChild("CTooth1");
		this.CTooth2 = root.getChild("CTooth2");
		this.RTooth3 = root.getChild("RTooth3");
		this.RTooth4 = root.getChild("RTooth4");
		this.RTooth1 = root.getChild("RTooth1");
		this.RTooth2 = root.getChild("RTooth2");
		this.LLEye = root.getChild("LLEye");
		this.LREye = root.getChild("LREye");
		this.CLEye = root.getChild("CLEye");
		this.CREye = root.getChild("CREye");
		this.RLEye = root.getChild("RLEye");
		this.RREye = root.getChild("RREye");
		this.LHeadMane = root.getChild("LHeadMane");
		this.CHeadMane = root.getChild("CHeadMane");
		this.RHeadMane = root.getChild("RHeadMane");
		this.LLNoseSpike = root.getChild("LLNoseSpike");
		this.LRNoseSpike = root.getChild("LRNoseSpike");
		this.CLNoseSpike = root.getChild("CLNoseSpike");
		this.CRNoseSpike = root.getChild("CRNoseSpike");
		this.RLNoseSpike = root.getChild("RLNoseSpike");
		this.RRNoseSpike = root.getChild("RRNoseSpike");
		this.Back1 = root.getChild("Back1");
		this.Back2 = root.getChild("Back2");
		this.Lwing1 = root.getChild("Lwing1");
		this.Lwing2 = root.getChild("Lwing2");
		this.Lwing3 = root.getChild("Lwing3");
		this.Lwing4 = root.getChild("Lwing4");
		this.Lwing5 = root.getChild("Lwing5");
		this.Lwing6 = root.getChild("Lwing6");
		this.Lwing7 = root.getChild("Lwing7");
		this.Lwing9 = root.getChild("Lwing9");
		this.Lwing8 = root.getChild("Lwing8");
		this.Lwing10 = root.getChild("Lwing10");
		this.Rwing1 = root.getChild("Rwing1");
		this.Rwing2 = root.getChild("Rwing2");
		this.Rwing3 = root.getChild("Rwing3");
		this.Rwing4 = root.getChild("Rwing4");
		this.Rwing5 = root.getChild("Rwing5");
		this.Rwing6 = root.getChild("Rwing6");
		this.Rwing7 = root.getChild("Rwing7");
		this.Rwing8 = root.getChild("Rwing8");
		this.Rwing9 = root.getChild("Rwing9");
		this.Rwing10 = root.getChild("Rwing10");
		this.TailTip2 = root.getChild("TailTip2");
		this.Ridge1 = root.getChild("Ridge1");
		this.Ridge2 = root.getChild("Ridge2");
		this.Ridge3 = root.getChild("Ridge3");
		this.Ridge4 = root.getChild("Ridge4");
		this.Ridge5 = root.getChild("Ridge5");
		this.Ridge6 = root.getChild("Ridge6");
		this.NeckBone1 = root.getChild("NeckBone1");
		this.NeckBone2 = root.getChild("NeckBone2");
		this.NeckBone3 = root.getChild("NeckBone3");
		this.PowerCube1 = root.getChild("PowerCube1");
		this.Rib1 = root.getChild("Rib1");
		this.Rib2 = root.getChild("Rib2");
		this.Rib3 = root.getChild("Rib3");
		this.Rib4 = root.getChild("Rib4");
		this.Rib5 = root.getChild("Rib5");
		this.Rib6 = root.getChild("Rib6");
		this.PowerCube2 = root.getChild("PowerCube2");
		this.PowerCube3 = root.getChild("PowerCube3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition LCClaw1 = partdefinition.addOrReplaceChild("LCClaw1",
				CubeListBuilder.create().texOffs(0, 1450).addBox(-5.0F, -5.0F, -18.0F, 10.0F, 10.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(52.0F, -2.0F, -7.0F, 0.3839724F, 0.0F, 0.0F));

		PartDefinition LThigh = partdefinition.addOrReplaceChild("LThigh",
				CubeListBuilder.create().texOffs(0, 1050).addBox(0.0F, -14.0F, -21.0F, 26.0F, 34.0F, 42.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(40.0F, -91.0F, 2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition LUpperLeg = partdefinition.addOrReplaceChild("LUpperLeg",
				CubeListBuilder.create().texOffs(0, 1137).addBox(0.0F, 12.0F, -16.0F, 24.0F, 52.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(40.0F, -91.0F, 2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition TailTip = partdefinition.addOrReplaceChild("TailTip",
				CubeListBuilder.create().texOffs(500, 102).addBox(-54.0F, -3.0F, 0.0F, 106.0F, 6.0F, 36.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -86.0F, 308.0F));

		PartDefinition Tail1 = partdefinition.addOrReplaceChild("Tail1",
				CubeListBuilder.create().texOffs(500, 614).addBox(-32.0F, 0.0F, 0.0F, 64.0F, 50.0F, 58.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -114.0F, 29.0F));

		PartDefinition Tail2 = partdefinition.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(500, 520).addBox(-25.0F, -19.0F, -3.0F, 50.0F, 42.0F, 46.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -90.0F, 79.0F));

		PartDefinition Tail3 = partdefinition.addOrReplaceChild("Tail3",
				CubeListBuilder.create().texOffs(500, 432).addBox(-20.0F, -18.0F, 0.0F, 40.0F, 36.0F, 45.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -88.0F, 117.0F));

		PartDefinition Tail4 = partdefinition.addOrReplaceChild("Tail4",
				CubeListBuilder.create().texOffs(500, 355).addBox(-16.0F, -15.0F, 0.0F, 32.0F, 30.0F, 38.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -87.0F, 156.0F));

		PartDefinition Tail5 = partdefinition.addOrReplaceChild("Tail5",
				CubeListBuilder.create().texOffs(500, 286).addBox(-13.0F, -12.0F, 0.0F, 26.0F, 24.0F, 38.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -87.0F, 189.0F));

		PartDefinition Tail6 = partdefinition.addOrReplaceChild("Tail6",
				CubeListBuilder.create().texOffs(500, 218).addBox(-10.0F, -9.0F, 0.0F, 20.0F, 18.0F, 44.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -87.0F, 222.0F));

		PartDefinition Tail7 = partdefinition.addOrReplaceChild("Tail7",
				CubeListBuilder.create().texOffs(500, 150).addBox(-8.0F, -6.0F, -7.0F, 16.0F, 12.0F, 49.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -87.0F, 268.0F));

		PartDefinition Body1 = partdefinition.addOrReplaceChild("Body1",
				CubeListBuilder.create().texOffs(500, 732).addBox(-40.0F, -32.0F, -24.0F, 80.0F, 62.0F, 60.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -89.0F, 1.0F));

		PartDefinition NeckC1 = partdefinition.addOrReplaceChild("NeckC1",
				CubeListBuilder.create().texOffs(700, 1100).addBox(-12.0F, -12.0F, -24.0F, 24.0F, 24.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -113.0F, -76.0F, -0.1047198F, 0.0F, 0.0F));

		PartDefinition LLowerLeg = partdefinition.addOrReplaceChild("LLowerLeg",
				CubeListBuilder.create().texOffs(0, 1220).addBox(-10.0F, 0.0F, -10.0F, 20.0F, 59.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(52.0F, -52.0F, 36.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition LFoot = partdefinition.addOrReplaceChild("LFoot",
				CubeListBuilder.create().texOffs(0, 1307).addBox(-18.0F, 59.0F, -10.0F, 34.0F, 12.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(53.0F, -52.0F, 36.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition LLClaw1 = partdefinition.addOrReplaceChild("LLClaw1",
				CubeListBuilder.create().texOffs(0, 1400).addBox(-5.0F, -5.0F, -18.0F, 10.0F, 10.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(66.0F, -2.0F, -7.0F, 0.3839724F, 0.0F, 0.0F));

		PartDefinition LRClaw1 = partdefinition.addOrReplaceChild("LRClaw1",
				CubeListBuilder.create().texOffs(0, 1500).addBox(-5.0F, -5.0F, -18.0F, 10.0F, 10.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(38.0F, -2.0F, -7.0F, 0.3839724F, 0.0F, 0.0F));

		PartDefinition LCClaw2 = partdefinition.addOrReplaceChild("LCClaw2",
				CubeListBuilder.create().texOffs(0, 1600).addBox(-2.0F, -7.0F, -46.0F, 4.0F, 7.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(52.0F, -2.0F, -7.0F, 0.6457718F, 0.0F, 0.0F));

		PartDefinition LLClaw2 = partdefinition.addOrReplaceChild("LLClaw2",
				CubeListBuilder.create().texOffs(0, 1550).addBox(-2.0F, -7.0F, -46.0F, 4.0F, 7.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(66.0F, -2.0F, -7.0F, 0.6457718F, 0.0F, 0.0F));

		PartDefinition TailSpike = partdefinition.addOrReplaceChild("TailSpike",
				CubeListBuilder.create().texOffs(800, 0).addBox(-2.0F, -1.0F, -7.0F, 4.0F, 4.0F, 82.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -87.0F, 375.0F));

		PartDefinition LRClaw2 = partdefinition.addOrReplaceChild("LRClaw2",
				CubeListBuilder.create().texOffs(0, 1650).addBox(-2.0F, -7.0F, -46.0F, 4.0F, 7.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(38.0F, -2.0F, -7.0F, 0.6457718F, 0.0F, 0.0F));

		PartDefinition LClawRear = partdefinition.addOrReplaceChild("LClawRear",
				CubeListBuilder.create().texOffs(0, 1350).addBox(-2.0F, -3.0F, 0.0F, 4.0F, 9.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(52.0F, 4.0F, 4.0F, -0.9250245F, 0.0F, 0.0F));

		PartDefinition NeckL1 = partdefinition.addOrReplaceChild("NeckL1",
				CubeListBuilder.create().texOffs(500, 1100).addBox(-12.0F, -12.0F, -24.0F, 24.0F, 24.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(30.0F, -113.0F, -76.0F, -0.0523599F, -0.1047198F, 0.0F));

		PartDefinition NeckR1 = partdefinition.addOrReplaceChild("NeckR1",
				CubeListBuilder.create().texOffs(900, 1100).addBox(-12.0F, -12.0F, -24.0F, 24.0F, 24.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-30.0F, -113.0F, -76.0F, -0.0523599F, 0.1047198F, 0.0F));

		PartDefinition RThigh = partdefinition.addOrReplaceChild("RThigh",
				CubeListBuilder.create().texOffs(200, 1050).addBox(0.0F, -14.0F, -21.0F, 26.0F, 34.0F, 42.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-66.0F, -91.0F, 2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition RUpperLeg = partdefinition.addOrReplaceChild("RUpperLeg",
				CubeListBuilder.create().texOffs(200, 1137).addBox(0.0F, 12.0F, -16.0F, 24.0F, 52.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-64.0F, -91.0F, 2.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition RLowerLeg = partdefinition.addOrReplaceChild("RLowerLeg",
				CubeListBuilder.create().texOffs(200, 1220).addBox(-3.0F, 0.0F, -10.0F, 20.0F, 59.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-59.0F, -52.0F, 36.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition RFoot = partdefinition.addOrReplaceChild("RFoot",
				CubeListBuilder.create().texOffs(200, 1307).addBox(-10.0F, 59.0F, -10.0F, 34.0F, 12.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-59.0F, -52.0F, 36.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition RClawRear = partdefinition.addOrReplaceChild("RClawRear",
				CubeListBuilder.create().texOffs(200, 1350).addBox(-2.0F, -3.0F, 0.0F, 4.0F, 9.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-52.0F, 4.0F, 4.0F, -0.9250245F, 0.0F, 0.0F));

		PartDefinition RLClaw1 = partdefinition.addOrReplaceChild("RLClaw1",
				CubeListBuilder.create().texOffs(200, 1400).addBox(-5.0F, -5.0F, -18.0F, 10.0F, 10.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-38.0F, -2.0F, -7.0F, 0.3839724F, 0.0F, 0.0F));

		PartDefinition RCClaw1 = partdefinition.addOrReplaceChild("RCClaw1",
				CubeListBuilder.create().texOffs(200, 1450).addBox(-5.0F, -5.0F, -18.0F, 10.0F, 10.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-52.0F, -2.0F, -7.0F, 0.3839724F, 0.0F, 0.0F));

		PartDefinition RRClaw1 = partdefinition.addOrReplaceChild("RRClaw1",
				CubeListBuilder.create().texOffs(200, 1500).addBox(-5.0F, -5.0F, -18.0F, 10.0F, 10.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-66.0F, -2.0F, -7.0F, 0.3839724F, 0.0F, 0.0F));

		PartDefinition RLClaw2 = partdefinition.addOrReplaceChild("RLClaw2",
				CubeListBuilder.create().texOffs(200, 1550).addBox(-2.0F, -7.0F, -46.0F, 4.0F, 7.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-38.0F, -2.0F, -7.0F, 0.6457718F, 0.0F, 0.0F));

		PartDefinition RCClaw2 = partdefinition.addOrReplaceChild("RCClaw2",
				CubeListBuilder.create().texOffs(200, 1600).addBox(-2.0F, -7.0F, -46.0F, 4.0F, 7.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-52.0F, -2.0F, -7.0F, 0.6457718F, 0.0F, 0.0F));

		PartDefinition RRClaw2 = partdefinition.addOrReplaceChild("RRClaw2",
				CubeListBuilder.create().texOffs(200, 1650).addBox(-2.0F, -7.0F, -46.0F, 4.0F, 7.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-66.0F, -2.0F, -7.0F, 0.6457718F, 0.0F, 0.0F));

		PartDefinition NeckL2 = partdefinition.addOrReplaceChild("NeckL2",
				CubeListBuilder.create().texOffs(500, 1154).addBox(-11.0F, -11.0F, -40.0F, 22.0F, 22.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, -114.0F, -95.0F, 0.0F, -0.1745329F, 0.0F));

		PartDefinition NeckC2 = partdefinition.addOrReplaceChild("NeckC2",
				CubeListBuilder.create().texOffs(700, 1154).addBox(-11.0F, -11.0F, -40.0F, 22.0F, 22.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -115.0F, -95.0F, -0.1570796F, 0.0F, 0.0F));

		PartDefinition NeckR2 = partdefinition.addOrReplaceChild("NeckR2",
				CubeListBuilder.create().texOffs(900, 1154).addBox(-11.0F, -11.0F, -40.0F, 22.0F, 22.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-32.0F, -114.0F, -95.0F, -0.0523599F, 0.1745329F, 0.0F));

		PartDefinition NeckL3 = partdefinition.addOrReplaceChild("NeckL3",
				CubeListBuilder.create().texOffs(500, 1222).addBox(-10.0F, -10.0F, -40.0F, 20.0F, 20.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(38.0F, -114.0F, -131.0F, 0.0698132F, -0.2617994F, 0.0F));

		PartDefinition NeckC3 = partdefinition.addOrReplaceChild("NeckC3",
				CubeListBuilder.create().texOffs(700, 1222).addBox(-10.0F, -10.0F, -40.0F, 20.0F, 20.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -120.0F, -131.0F, -0.2094395F, 0.0F, 0.0F));

		PartDefinition NeckR3 = partdefinition.addOrReplaceChild("NeckR3",
				CubeListBuilder.create().texOffs(900, 1222).addBox(-10.0F, -10.0F, -40.0F, 20.0F, 20.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-37.0F, -116.0F, -128.0F, -0.0523599F, 0.3141593F, 0.0F));

		PartDefinition NeckL4 = partdefinition.addOrReplaceChild("NeckL4",
				CubeListBuilder.create().texOffs(500, 1300).addBox(-9.0F, -9.0F, -40.0F, 18.0F, 18.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(46.0F, -112.0F, -163.0F, 0.1396263F, -0.3839724F, 0.0F));

		PartDefinition LHead1 = partdefinition.addOrReplaceChild("LHead1",
				CubeListBuilder.create().texOffs(500, 1425).addBox(-13.0F, -13.0F, -30.0F, 26.0F, 26.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -114.0F, -195.0F, 0.1396263F, -0.3839724F, 0.0F));

		PartDefinition LHead2 = partdefinition.addOrReplaceChild("LHead2",
				CubeListBuilder.create().texOffs(500, 1550).addBox(-10.0F, -7.0F, -58.0F, 20.0F, 20.0F, 28.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -114.0F, -195.0F, 0.1396263F, -0.3839724F, 0.0F));

		PartDefinition LHead3 = partdefinition.addOrReplaceChild("LHead3",
				CubeListBuilder.create().texOffs(500, 1605).addBox(-8.0F, -3.0F, -83.0F, 16.0F, 16.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -114.0F, -195.0F, 0.1396263F, -0.3839724F, 0.0F));

		PartDefinition LJaw1 = partdefinition.addOrReplaceChild("LJaw1",
				CubeListBuilder.create().texOffs(500, 1660).addBox(-14.0F, -2.0F, -14.0F, 28.0F, 7.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -100.0F, -196.0F, 0.2443461F, -0.3839724F, 0.0F));

		PartDefinition LJaw2 = partdefinition.addOrReplaceChild("LJaw2",
				CubeListBuilder.create().texOffs(500, 1700).addBox(-12.0F, -2.0F, -55.0F, 24.0F, 6.0F, 46.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -100.0F, -196.0F, 0.2443461F, -0.3839724F, 0.0F));

		PartDefinition LJaw3 = partdefinition.addOrReplaceChild("LJaw3",
				CubeListBuilder.create().texOffs(500, 1765).addBox(-10.0F, -2.0F, -77.0F, 20.0F, 6.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -100.0F, -196.0F, 0.2443461F, -0.3839724F, 0.0F));

		PartDefinition LTooth1 = partdefinition.addOrReplaceChild("LTooth1",
				CubeListBuilder.create().texOffs(10, 0).addBox(-10.0F, -10.0F, -77.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -100.0F, -196.0F, 0.2443461F, -0.3839724F, 0.0F));

		PartDefinition LTooth2 = partdefinition.addOrReplaceChild("LTooth2",
				CubeListBuilder.create().texOffs(20, 0).addBox(8.0F, -10.0F, -77.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -100.0F, -196.0F, 0.2443461F, -0.3839724F, 0.0F));

		PartDefinition LTooth3 = partdefinition.addOrReplaceChild("LTooth3",
				CubeListBuilder.create().texOffs(30, 0).addBox(-12.0F, -8.0F, -55.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -100.0F, -196.0F, 0.2443461F, -0.3839724F, 0.0F));

		PartDefinition LTooth4 = partdefinition.addOrReplaceChild("LTooth4",
				CubeListBuilder.create().texOffs(40, 0).addBox(10.0F, -8.0F, -55.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -100.0F, -196.0F, 0.2443461F, -0.3839724F, 0.0F));

		PartDefinition NeckC4 = partdefinition.addOrReplaceChild("NeckC4",
				CubeListBuilder.create().texOffs(700, 1300).addBox(-9.0F, -9.0F, -40.0F, 18.0F, 18.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -126.0F, -162.0F, -0.2617994F, 0.0F, 0.0F));

		PartDefinition NeckR4 = partdefinition.addOrReplaceChild("NeckR4",
				CubeListBuilder.create().texOffs(900, 1300).addBox(-9.0F, -9.0F, -40.0F, 18.0F, 18.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-47.0F, -118.0F, -161.0F, -0.1047198F, 0.3665191F, 0.0F));

		PartDefinition CHead1 = partdefinition.addOrReplaceChild("CHead1",
				CubeListBuilder.create().texOffs(700, 1425).addBox(-13.0F, -13.0F, -30.0F, 26.0F, 26.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -141.0F, -195.0F, -0.296706F, 0.0F, 0.0F));

		PartDefinition RHead1 = partdefinition.addOrReplaceChild("RHead1",
				CubeListBuilder.create().texOffs(900, 1425).addBox(-13.0F, -13.0F, -30.0F, 26.0F, 26.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-60.0F, -128.0F, -195.0F, -0.122173F, 0.418879F, 0.0F));

		PartDefinition CHead2 = partdefinition.addOrReplaceChild("CHead2",
				CubeListBuilder.create().texOffs(700, 1550).addBox(-10.0F, -7.0F, -58.0F, 20.0F, 20.0F, 28.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -141.0F, -195.0F, -0.296706F, 0.0F, 0.0F));

		PartDefinition RHead2 = partdefinition.addOrReplaceChild("RHead2",
				CubeListBuilder.create().texOffs(900, 1550).addBox(-10.0F, -7.0F, -58.0F, 20.0F, 20.0F, 28.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-60.0F, -128.0F, -195.0F, -0.122173F, 0.418879F, 0.0F));

		PartDefinition CHead3 = partdefinition.addOrReplaceChild("CHead3",
				CubeListBuilder.create().texOffs(700, 1605).addBox(-8.0F, -3.0F, -83.0F, 16.0F, 16.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -141.0F, -195.0F, -0.296706F, 0.0F, 0.0F));

		PartDefinition RHead3 = partdefinition.addOrReplaceChild("RHead3",
				CubeListBuilder.create().texOffs(900, 1605).addBox(-8.0F, -3.0F, -83.0F, 16.0F, 16.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-60.0F, -128.0F, -195.0F, -0.122173F, 0.418879F, 0.0F));

		PartDefinition CJaw1 = partdefinition.addOrReplaceChild("CJaw1",
				CubeListBuilder.create().texOffs(700, 1660).addBox(-14.0F, -2.0F, -14.0F, 28.0F, 7.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -130.0F, -201.0F, -0.1047198F, 0.0F, 0.0F));

		PartDefinition CJaw2 = partdefinition.addOrReplaceChild("CJaw2",
				CubeListBuilder.create().texOffs(700, 1700).addBox(-12.0F, -2.0F, -55.0F, 24.0F, 6.0F, 46.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -130.0F, -201.0F, -0.1047198F, 0.0F, 0.0F));

		PartDefinition CJaw3 = partdefinition.addOrReplaceChild("CJaw3",
				CubeListBuilder.create().texOffs(700, 1765).addBox(-10.0F, -2.0F, -77.0F, 20.0F, 6.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -130.0F, -201.0F, -0.1047198F, 0.0F, 0.0F));

		PartDefinition RJaw1 = partdefinition.addOrReplaceChild("RJaw1",
				CubeListBuilder.create().texOffs(900, 1660).addBox(-14.0F, -2.0F, -14.0F, 28.0F, 7.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-62.0F, -115.0F, -200.0F, 0.1570796F, 0.418879F, 0.0F));

		PartDefinition RJaw2 = partdefinition.addOrReplaceChild("RJaw2",
				CubeListBuilder.create().texOffs(900, 1700).addBox(-12.0F, -2.0F, -55.0F, 24.0F, 6.0F, 46.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-62.0F, -115.0F, -200.0F, 0.1570796F, 0.418879F, 0.0F));

		PartDefinition RJaw3 = partdefinition.addOrReplaceChild("RJaw3",
				CubeListBuilder.create().texOffs(900, 1765).addBox(-10.0F, -2.0F, -77.0F, 20.0F, 6.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-62.0F, -115.0F, -200.0F, 0.1570796F, 0.418879F, 0.0F));

		PartDefinition CTooth3 = partdefinition.addOrReplaceChild("CTooth3",
				CubeListBuilder.create().texOffs(70, 0).addBox(-12.0F, -8.0F, -55.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -130.0F, -201.0F, -0.1047198F, 0.0F, 0.0F));

		PartDefinition CTooth4 = partdefinition.addOrReplaceChild("CTooth4",
				CubeListBuilder.create().texOffs(80, 0).addBox(10.0F, -8.0F, -55.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -130.0F, -201.0F, -0.1047198F, 0.0F, 0.0F));

		PartDefinition CTooth1 = partdefinition.addOrReplaceChild("CTooth1",
				CubeListBuilder.create().texOffs(50, 0).addBox(-10.0F, -10.0F, -77.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -130.0F, -201.0F, -0.1047198F, 0.0F, 0.0F));

		PartDefinition CTooth2 = partdefinition.addOrReplaceChild("CTooth2",
				CubeListBuilder.create().texOffs(60, 0).addBox(8.0F, -10.0F, -77.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -130.0F, -201.0F, -0.1047198F, 0.0F, 0.0F));

		PartDefinition RTooth3 = partdefinition.addOrReplaceChild("RTooth3",
				CubeListBuilder.create().texOffs(110, 0).addBox(-12.0F, -8.0F, -55.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-62.0F, -115.0F, -200.0F, 0.1570796F, 0.418879F, 0.0F));

		PartDefinition RTooth4 = partdefinition.addOrReplaceChild("RTooth4",
				CubeListBuilder.create().texOffs(120, 0).addBox(10.0F, -8.0F, -55.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-62.0F, -115.0F, -200.0F, 0.1570796F, 0.418879F, 0.0F));

		PartDefinition RTooth1 = partdefinition.addOrReplaceChild("RTooth1",
				CubeListBuilder.create().texOffs(90, 0).addBox(-10.0F, -10.0F, -77.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-62.0F, -115.0F, -200.0F, 0.1570796F, 0.418879F, 0.0F));

		PartDefinition RTooth2 = partdefinition.addOrReplaceChild("RTooth2",
				CubeListBuilder.create().texOffs(100, 0).addBox(8.0F, -10.0F, -77.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-62.0F, -115.0F, -200.0F, 0.1570796F, 0.418879F, 0.0F));

		PartDefinition LLEye = partdefinition.addOrReplaceChild("LLEye",
				CubeListBuilder.create().texOffs(500, 1500).addBox(13.0F, -12.0F, -29.0F, 2.0F, 6.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -114.0F, -195.0F, 0.1396263F, -0.3839724F, 0.0F));

		PartDefinition LREye = partdefinition.addOrReplaceChild("LREye",
				CubeListBuilder.create().texOffs(533, 1500).addBox(-15.0F, -12.0F, -29.0F, 2.0F, 6.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -114.0F, -195.0F, 0.1396263F, -0.3839724F, 0.0F));

		PartDefinition CLEye = partdefinition.addOrReplaceChild("CLEye",
				CubeListBuilder.create().texOffs(700, 1500).addBox(13.0F, -12.0F, -29.0F, 2.0F, 6.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -141.0F, -195.0F, -0.296706F, 0.0F, 0.0F));

		PartDefinition CREye = partdefinition.addOrReplaceChild("CREye",
				CubeListBuilder.create().texOffs(733, 1500).addBox(-15.0F, -12.0F, -29.0F, 2.0F, 6.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -141.0F, -195.0F, -0.296706F, 0.0F, 0.0F));

		PartDefinition RLEye = partdefinition.addOrReplaceChild("RLEye",
				CubeListBuilder.create().texOffs(900, 1500).addBox(13.0F, -12.0F, -29.0F, 2.0F, 6.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-60.0F, -128.0F, -195.0F, -0.122173F, 0.418879F, 0.0F));

		PartDefinition RREye = partdefinition.addOrReplaceChild("RREye",
				CubeListBuilder.create().texOffs(933, 1500).addBox(-15.0F, -12.0F, -29.0F, 2.0F, 5.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-60.0F, -128.0F, -195.0F, -0.122173F, 0.418879F, 0.0F));

		PartDefinition LHeadMane = partdefinition.addOrReplaceChild("LHeadMane",
				CubeListBuilder.create().texOffs(500, 1375).addBox(0.0F, -14.0F, 0.0F, 1.0F, 23.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -114.0F, -195.0F, 0.5235988F, -0.3839724F, 0.0F));

		PartDefinition CHeadMane = partdefinition.addOrReplaceChild("CHeadMane",
				CubeListBuilder.create().texOffs(700, 1375).addBox(0.0F, -14.0F, 0.0F, 1.0F, 23.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -141.0F, -195.0F, 0.1047198F, 0.0F, 0.0F));

		PartDefinition RHeadMane = partdefinition.addOrReplaceChild("RHeadMane",
				CubeListBuilder.create().texOffs(900, 1375).addBox(0.0F, -14.0F, 0.0F, 1.0F, 23.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-60.0F, -128.0F, -195.0F, 0.3665191F, 0.418879F, 0.0F));

		PartDefinition LLNoseSpike = partdefinition.addOrReplaceChild("LLNoseSpike",
				CubeListBuilder.create().texOffs(0, 300).addBox(24.0F, -23.0F, -76.0F, 1.0F, 1.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -114.0F, -195.0F, 0.4014257F, -0.1570796F, 0.0F));

		PartDefinition LRNoseSpike = partdefinition.addOrReplaceChild("LRNoseSpike",
				CubeListBuilder.create().texOffs(0, 325).addBox(-26.0F, -24.0F, -75.0F, 1.0F, 1.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(59.0F, -114.0F, -195.0F, 0.418879F, -0.6283185F, 0.0F));

		PartDefinition CLNoseSpike = partdefinition.addOrReplaceChild("CLNoseSpike",
				CubeListBuilder.create().texOffs(0, 350).addBox(24.0F, -23.0F, -76.0F, 1.0F, 1.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -141.0F, -195.0F, -0.0523599F, 0.2443461F, 0.0F));

		PartDefinition CRNoseSpike = partdefinition.addOrReplaceChild("CRNoseSpike",
				CubeListBuilder.create().texOffs(0, 375).addBox(-26.0F, -24.0F, -75.0F, 1.0F, 1.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -141.0F, -195.0F, -0.0349066F, -0.2617994F, 0.0F));

		PartDefinition RLNoseSpike = partdefinition.addOrReplaceChild("RLNoseSpike",
				CubeListBuilder.create().texOffs(0, 400).addBox(24.0F, -23.0F, -76.0F, 1.0F, 1.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-60.0F, -128.0F, -195.0F, 0.1396263F, 0.6457718F, 0.0F));

		PartDefinition RRNoseSpike = partdefinition.addOrReplaceChild("RRNoseSpike",
				CubeListBuilder.create().texOffs(0, 425).addBox(-26.0F, -24.0F, -75.0F, 1.0F, 1.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-60.0F, -128.0F, -195.0F, 0.1570796F, 0.1745329F, 0.0F));

		PartDefinition Back1 = partdefinition.addOrReplaceChild("Back1",
				CubeListBuilder.create().texOffs(167, 186).addBox(0.0F, 0.0F, 0.0F, 30.0F, 15.0F, 49.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-45.0F, -127.0F, -58.0F, -0.0698132F, 0.0F, 0.0F));

		PartDefinition Back2 = partdefinition.addOrReplaceChild("Back2",
				CubeListBuilder.create().texOffs(0, 186).addBox(0.0F, 0.0F, 0.0F, 30.0F, 15.0F, 49.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(15.0F, -127.0F, -58.0F, -0.0698132F, 0.0F, 0.0F));

		PartDefinition Lwing1 = partdefinition.addOrReplaceChild("Lwing1",
				CubeListBuilder.create().texOffs(250, 1000).addBox(0.0F, 0.0F, 0.0F, 87.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(40.0F, -121.0F, -50.0F, 0.0F, 0.0349066F, 0.0F));

		PartDefinition Lwing2 = partdefinition.addOrReplaceChild("Lwing2",
				CubeListBuilder.create().texOffs(1220, 782).addBox(0.0F, 2.0F, 0.0F, 87.0F, 1.0F, 110.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(40.0F, -121.0F, -49.0F, 0.0F, 0.0349066F, 0.0F));

		PartDefinition Lwing3 = partdefinition.addOrReplaceChild("Lwing3",
				CubeListBuilder.create().texOffs(250, 975).addBox(0.0F, 0.0F, 0.0F, 188.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(124.0F, -121.0F, -53.0F));

		PartDefinition Lwing4 = partdefinition.addOrReplaceChild("Lwing4",
				CubeListBuilder.create().texOffs(1341, 625).addBox(0.0F, 2.0F, 0.0F, 188.0F, 1.0F, 147.0F, new CubeDeformation(0.0F)), PartPose.offset(124.0F, -121.0F, -50.0F));

		PartDefinition Lwing5 = partdefinition.addOrReplaceChild("Lwing5",
				CubeListBuilder.create().texOffs(245, 950).addBox(0.0F, 0.0F, 0.0F, 87.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(309.0F, -121.0F, -53.0F, 0.0F, -0.0349066F, 0.0F));

		PartDefinition Lwing6 = partdefinition.addOrReplaceChild("Lwing6",
				CubeListBuilder.create().texOffs(1300, 1300).addBox(0.0F, 2.0F, 1.0F, 87.0F, 1.0F, 125.0F, new CubeDeformation(0.0F)), PartPose.offset(309.0F, -121.0F, -50.0F));

		PartDefinition Lwing7 = partdefinition.addOrReplaceChild("Lwing7",
				CubeListBuilder.create().texOffs(250, 900).addBox(0.0F, 0.0F, 0.0F, 140.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(124.0F, -121.0F, -53.0F, 0.0F, 0.0F, 0.2617994F));

		PartDefinition Lwing9 = partdefinition.addOrReplaceChild("Lwing9",
				CubeListBuilder.create().texOffs(250, 925).addBox(0.0F, 0.0F, 0.0F, 170.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(124.0F, -121.0F, -53.0F, 0.0F, 0.0F, -0.2617994F));

		PartDefinition Lwing8 = partdefinition.addOrReplaceChild("Lwing8",
				CubeListBuilder.create().texOffs(1300, 1156).addBox(0.0F, 2.0F, 0.0F, 140.0F, 1.0F, 120.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(124.0F, -121.0F, -50.0F, 0.0F, 0.0F, 0.2617994F));

		PartDefinition Lwing10 = partdefinition.addOrReplaceChild("Lwing10",
				CubeListBuilder.create().texOffs(1392, 326).addBox(0.0F, 2.0F, 0.0F, 170.0F, 1.0F, 136.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(124.0F, -121.0F, -50.0F, 0.0F, 0.0F, -0.2617994F));

		PartDefinition Rwing1 = partdefinition.addOrReplaceChild("Rwing1",
				CubeListBuilder.create().texOffs(650, 1000).addBox(-87.0F, 0.0F, 0.0F, 87.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-40.0F, -121.0F, -50.0F, 0.0F, -0.0349066F, 0.0F));

		PartDefinition Rwing2 = partdefinition.addOrReplaceChild("Rwing2",
				CubeListBuilder.create().texOffs(1619, 782).addBox(-87.0F, 2.0F, 0.0F, 87.0F, 1.0F, 110.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-40.0F, -121.0F, -49.0F, 0.0F, -0.0349066F, 0.0F));

		PartDefinition Rwing3 = partdefinition.addOrReplaceChild("Rwing3",
				CubeListBuilder.create().texOffs(550, 950).addBox(-188.0F, 0.0F, 0.0F, 188.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-124.0F, -121.0F, -53.0F));

		PartDefinition Rwing4 = partdefinition.addOrReplaceChild("Rwing4",
				CubeListBuilder.create().texOffs(1341, 470).addBox(-188.0F, 2.0F, 0.0F, 188.0F, 1.0F, 147.0F, new CubeDeformation(0.0F)), PartPose.offset(-124.0F, -121.0F, -53.0F));

		PartDefinition Rwing5 = partdefinition.addOrReplaceChild("Rwing5",
				CubeListBuilder.create().texOffs(750, 975).addBox(-87.0F, 0.0F, 0.0F, 87.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-309.0F, -121.0F, -53.0F, 0.0F, 0.0349066F, 0.0F));

		PartDefinition Rwing6 = partdefinition.addOrReplaceChild("Rwing6",
				CubeListBuilder.create().texOffs(1300, 1436).addBox(-87.0F, 2.0F, 1.0F, 87.0F, 1.0F, 125.0F, new CubeDeformation(0.0F)), PartPose.offset(-309.0F, -121.0F, -50.0F));

		PartDefinition Rwing7 = partdefinition.addOrReplaceChild("Rwing7",
				CubeListBuilder.create().texOffs(650, 900).addBox(-140.0F, 0.0F, 0.0F, 140.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-124.0F, -121.0F, -53.0F, 0.0F, 0.0F, -0.2617994F));

		PartDefinition Rwing8 = partdefinition.addOrReplaceChild("Rwing8",
				CubeListBuilder.create().texOffs(1300, 1024).addBox(-140.0F, 2.0F, 0.0F, 140.0F, 1.0F, 120.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-124.0F, -121.0F, -53.0F, 0.0F, 0.0F, -0.2617994F));

		PartDefinition Rwing9 = partdefinition.addOrReplaceChild("Rwing9",
				CubeListBuilder.create().texOffs(621, 925).addBox(-170.0F, 0.0F, 0.0F, 170.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-124.0F, -121.0F, -53.0F, 0.0F, 0.0F, 0.2617994F));

		PartDefinition Rwing10 = partdefinition.addOrReplaceChild("Rwing10",
				CubeListBuilder.create().texOffs(1391, 184).addBox(-170.0F, 2.0F, 0.0F, 170.0F, 1.0F, 136.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-124.0F, -121.0F, -53.0F, 0.0F, 0.0F, 0.2617994F));

		PartDefinition TailTip2 = partdefinition.addOrReplaceChild("TailTip2",
				CubeListBuilder.create().texOffs(500, 63).addBox(-35.0F, -2.0F, 36.0F, 70.0F, 4.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -86.0F, 308.0F));

		PartDefinition Ridge1 = partdefinition.addOrReplaceChild("Ridge1",
				CubeListBuilder.create().texOffs(850, 717).addBox(-1.0F, 0.0F, 0.0F, 3.0F, 10.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -122.0F, -75.0F, 0.3665191F, 0.0F, 0.0F));

		PartDefinition Ridge2 = partdefinition.addOrReplaceChild("Ridge2",
				CubeListBuilder.create().texOffs(850, 676).addBox(-1.0F, 0.0F, 0.0F, 3.0F, 10.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -122.0F, -50.0F, 0.3665191F, 0.0F, 0.0F));

		PartDefinition Ridge3 = partdefinition.addOrReplaceChild("Ridge3",
				CubeListBuilder.create().texOffs(800, 600).addBox(-1.0F, 0.0F, 0.0F, 3.0F, 20.0F, 49.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -120.0F, -20.0F, 0.3665191F, 0.0F, 0.0F));

		PartDefinition Ridge4 = partdefinition.addOrReplaceChild("Ridge4",
				CubeListBuilder.create().texOffs(800, 550).addBox(-1.0F, 3.0F, 9.0F, 3.0F, 10.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -114.0F, 29.0F, 0.3665191F, 0.0F, 0.0F));

		PartDefinition Ridge5 = partdefinition.addOrReplaceChild("Ridge5",
				CubeListBuilder.create().texOffs(800, 500).addBox(-1.0F, 13.0F, 33.0F, 3.0F, 10.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -114.0F, 29.0F, 0.3665191F, 0.0F, 0.0F));

		PartDefinition Ridge6 = partdefinition.addOrReplaceChild("Ridge6",
				CubeListBuilder.create().texOffs(638, 165).addBox(-1.0F, 2.0F, 20.0F, 3.0F, 10.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -87.0F, 268.0F, 0.3665191F, 0.0F, 0.0F));

		PartDefinition NeckBone1 = partdefinition.addOrReplaceChild("NeckBone1",
				CubeListBuilder.create().texOffs(300, 2).addBox(0.0F, 0.0F, 0.0F, 5.0F, 11.0F, 57.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.0F, -123.0F, -79.0F));

		PartDefinition NeckBone2 = partdefinition.addOrReplaceChild("NeckBone2",
				CubeListBuilder.create().texOffs(300, 78).addBox(0.0F, 0.0F, 0.0F, 5.0F, 11.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(27.0F, -123.0F, -79.0F));

		PartDefinition NeckBone3 = partdefinition.addOrReplaceChild("NeckBone3",
				CubeListBuilder.create().texOffs(365, 78).addBox(0.0F, 0.0F, 0.0F, 5.0F, 11.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(-33.0F, -123.0F, -79.0F));

		PartDefinition PowerCube1 = partdefinition.addOrReplaceChild("PowerCube1",
				CubeListBuilder.create().texOffs(0, 484).addBox(-15.0F, -15.0F, -15.0F, 30.0F, 30.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -86.0F, -50.0F));

		PartDefinition Rib1 = partdefinition.addOrReplaceChild("Rib1",
				CubeListBuilder.create().texOffs(0, 39).addBox(-2.0F, -2.0F, -12.0F, 4.0F, 4.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(29.0F, -71.0F, -67.0F, 0.5235988F, 0.6632251F, 0.0F));

		PartDefinition Rib2 = partdefinition.addOrReplaceChild("Rib2",
				CubeListBuilder.create().texOffs(0, 78).addBox(-2.0F, -2.0F, -10.0F, 4.0F, 4.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(28.0F, -66.0F, -53.0F, 0.5235988F, 0.6632251F, 0.0F));

		PartDefinition Rib3 = partdefinition.addOrReplaceChild("Rib3",
				CubeListBuilder.create().texOffs(0, 113).addBox(-2.0F, -2.0F, -10.0F, 4.0F, 4.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(30.0F, -83.0F, -70.0F, 0.5235988F, 0.6632251F, 0.0F));

		PartDefinition Rib4 = partdefinition.addOrReplaceChild("Rib4",
				CubeListBuilder.create().texOffs(64, 38).addBox(-2.0F, -2.0F, -12.0F, 4.0F, 4.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-29.0F, -71.0F, -67.0F, 0.5235988F, -0.6632251F, 0.0F));

		PartDefinition Rib5 = partdefinition.addOrReplaceChild("Rib5",
				CubeListBuilder.create().texOffs(65, 76).addBox(-2.0F, -2.0F, -10.0F, 4.0F, 4.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-30.0F, -83.0F, -70.0F, 0.5235988F, -0.6632251F, 0.0F));

		PartDefinition Rib6 = partdefinition.addOrReplaceChild("Rib6",
				CubeListBuilder.create().texOffs(63, 112).addBox(-2.0F, -2.0F, -10.0F, 4.0F, 4.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-28.0F, -66.0F, -53.0F, 0.5235988F, -0.6632251F, 0.0F));

		PartDefinition PowerCube2 = partdefinition.addOrReplaceChild("PowerCube2",
				CubeListBuilder.create().texOffs(0, 556).addBox(-20.0F, -20.0F, -20.0F, 40.0F, 40.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -86.0F, -50.0F));

		PartDefinition PowerCube3 = partdefinition.addOrReplaceChild("PowerCube3",
				CubeListBuilder.create().texOffs(0, 646).addBox(-25.0F, -25.0F, -25.0F, 50.0F, 50.0F, 50.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -86.0F, -50.0F));

		return LayerDefinition.create(meshdefinition, 2048, 2048);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedTheQueenModelAnimation.ConvertedTheQueenModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("LThigh").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("LUpperLeg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("TailTip").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail1").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail3").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail4").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail5").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail6").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail7").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("LLowerLeg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("LFoot").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("TailSpike").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("RThigh").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("RUpperLeg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("RLowerLeg").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("RFoot").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("LHead1").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("TailTip2").ifPresent(part -> { part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.LCClaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LThigh.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LUpperLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailTip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckC1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LLowerLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LFoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LLClaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LRClaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LCClaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LLClaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailSpike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LRClaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LClawRear.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckL1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckR1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RThigh.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RUpperLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RLowerLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RFoot.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RClawRear.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RLClaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RCClaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RRClaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RLClaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RCClaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RRClaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckL2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckC2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckR2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckL3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckC3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckR3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckL4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LHead1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LHead2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LHead3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LJaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LJaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LJaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LTooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LTooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LTooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LTooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckC4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckR4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CHead1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RHead1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CHead2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RHead2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CHead3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RHead3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CJaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CJaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CJaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RJaw1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RJaw2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RJaw3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CTooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CTooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CTooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CTooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RTooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RTooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RTooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RTooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LLEye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LREye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CLEye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CREye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RLEye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RREye.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LHeadMane.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CHeadMane.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RHeadMane.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LLNoseSpike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LRNoseSpike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CLNoseSpike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.CRNoseSpike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RLNoseSpike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RRNoseSpike.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Back1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Back2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lwing10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rwing10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailTip2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Ridge1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Ridge2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Ridge3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Ridge4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Ridge5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Ridge6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckBone1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckBone2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.NeckBone3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.PowerCube1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rib1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rib2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rib3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rib4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rib5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rib6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.PowerCube2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.PowerCube3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
