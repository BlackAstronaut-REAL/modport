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

public class ConvertedGodzillaModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_godzilla_model"), "main");
	private final ModelPart LToe1;
	private final ModelPart LToe3;
	private final ModelPart LToe2;
	private final ModelPart LToe9;
	private final ModelPart LToe8;
	private final ModelPart LToe7;
	private final ModelPart LToe6;
	private final ModelPart LToe5;
	private final ModelPart LToe4;
	private final ModelPart RToe9;
	private final ModelPart RToe6;
	private final ModelPart RToe5;
	private final ModelPart RToe2;
	private final ModelPart RToe1;
	private final ModelPart RToe4;
	private final ModelPart RToe7;
	private final ModelPart RToe8;
	private final ModelPart RToe3;
	private final ModelPart LThigh;
	private final ModelPart LLowerLeg;
	private final ModelPart LUpperLeg;
	private final ModelPart TailTip;
	private final ModelPart RLegLower;
	private final ModelPart RLegUpper;
	private final ModelPart RThigh;
	private final ModelPart LowerJaw;
	private final ModelPart TailBase;
	private final ModelPart Tail2;
	private final ModelPart Tail3;
	private final ModelPart Tail4;
	private final ModelPart Tail5;
	private final ModelPart Tail6;
	private final ModelPart Tail7;
	private final ModelPart BodyBottom;
	private final ModelPart RLowerArm;
	private final ModelPart BodyCenter;
	private final ModelPart Neck;
	private final ModelPart TopJaw;
	private final ModelPart Head;
	private final ModelPart BodyTop;
	private final ModelPart RShoulder;
	private final ModelPart RThumbTip;
	private final ModelPart RUpperArm;
	private final ModelPart RHand;
	private final ModelPart RThumbBase;
	private final ModelPart R3rdFingerTip;
	private final ModelPart R3rdFingerBase;
	private final ModelPart RIndexTip;
	private final ModelPart RIndexBase;
	private final ModelPart LShoulder;
	private final ModelPart LUpperArm;
	private final ModelPart LLowerArm;
	private final ModelPart LIndexBase;
	private final ModelPart LIndexTip;
	private final ModelPart LHand;
	private final ModelPart LThumbBase;
	private final ModelPart LThumbTip;
	private final ModelPart L3rdFingerTip;
	private final ModelPart L3rdFingerBase;
	private final ModelPart Lspikes1;
	private final ModelPart Rspikes1;
	private final ModelPart Lspike2;
	private final ModelPart Rspike2;
	private final ModelPart Lspike3;
	private final ModelPart Rspike3;
	private final ModelPart Lspike4;
	private final ModelPart Rspike4;
	private final ModelPart Lspike5;
	private final ModelPart Rspike5;
	private final ModelPart Spike6;
	private final ModelPart Spikes7;

	public ConvertedGodzillaModel(ModelPart root) {
		this.root = root;
		this.LToe1 = root.getChild("LToe1");
		this.LToe3 = root.getChild("LToe3");
		this.LToe2 = root.getChild("LToe2");
		this.LToe9 = root.getChild("LToe9");
		this.LToe8 = root.getChild("LToe8");
		this.LToe7 = root.getChild("LToe7");
		this.LToe6 = root.getChild("LToe6");
		this.LToe5 = root.getChild("LToe5");
		this.LToe4 = root.getChild("LToe4");
		this.RToe9 = root.getChild("RToe9");
		this.RToe6 = root.getChild("RToe6");
		this.RToe5 = root.getChild("RToe5");
		this.RToe2 = root.getChild("RToe2");
		this.RToe1 = root.getChild("RToe1");
		this.RToe4 = root.getChild("RToe4");
		this.RToe7 = root.getChild("RToe7");
		this.RToe8 = root.getChild("RToe8");
		this.RToe3 = root.getChild("RToe3");
		this.LThigh = root.getChild("LThigh");
		this.LLowerLeg = root.getChild("LLowerLeg");
		this.LUpperLeg = root.getChild("LUpperLeg");
		this.TailTip = root.getChild("TailTip");
		this.RLegLower = root.getChild("RLegLower");
		this.RLegUpper = root.getChild("RLegUpper");
		this.RThigh = root.getChild("RThigh");
		this.LowerJaw = root.getChild("LowerJaw");
		this.TailBase = root.getChild("TailBase");
		this.Tail2 = root.getChild("Tail2");
		this.Tail3 = root.getChild("Tail3");
		this.Tail4 = root.getChild("Tail4");
		this.Tail5 = root.getChild("Tail5");
		this.Tail6 = root.getChild("Tail6");
		this.Tail7 = root.getChild("Tail7");
		this.BodyBottom = root.getChild("BodyBottom");
		this.RLowerArm = root.getChild("RLowerArm");
		this.BodyCenter = root.getChild("BodyCenter");
		this.Neck = root.getChild("Neck");
		this.TopJaw = root.getChild("TopJaw");
		this.Head = root.getChild("Head");
		this.BodyTop = root.getChild("BodyTop");
		this.RShoulder = root.getChild("RShoulder");
		this.RThumbTip = root.getChild("RThumbTip");
		this.RUpperArm = root.getChild("RUpperArm");
		this.RHand = root.getChild("RHand");
		this.RThumbBase = root.getChild("RThumbBase");
		this.R3rdFingerTip = root.getChild("R3rdFingerTip");
		this.R3rdFingerBase = root.getChild("R3rdFingerBase");
		this.RIndexTip = root.getChild("RIndexTip");
		this.RIndexBase = root.getChild("RIndexBase");
		this.LShoulder = root.getChild("LShoulder");
		this.LUpperArm = root.getChild("LUpperArm");
		this.LLowerArm = root.getChild("LLowerArm");
		this.LIndexBase = root.getChild("LIndexBase");
		this.LIndexTip = root.getChild("LIndexTip");
		this.LHand = root.getChild("LHand");
		this.LThumbBase = root.getChild("LThumbBase");
		this.LThumbTip = root.getChild("LThumbTip");
		this.L3rdFingerTip = root.getChild("L3rdFingerTip");
		this.L3rdFingerBase = root.getChild("L3rdFingerBase");
		this.Lspikes1 = root.getChild("Lspikes1");
		this.Rspikes1 = root.getChild("Rspikes1");
		this.Lspike2 = root.getChild("Lspike2");
		this.Rspike2 = root.getChild("Rspike2");
		this.Lspike3 = root.getChild("Lspike3");
		this.Rspike3 = root.getChild("Rspike3");
		this.Lspike4 = root.getChild("Lspike4");
		this.Rspike4 = root.getChild("Rspike4");
		this.Lspike5 = root.getChild("Lspike5");
		this.Rspike5 = root.getChild("Rspike5");
		this.Spike6 = root.getChild("Spike6");
		this.Spikes7 = root.getChild("Spikes7");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition LToe1 = partdefinition.addOrReplaceChild("LToe1",
				CubeListBuilder.create().texOffs(45, 1002).addBox(-5.0F, -2.0F, -40.0F, 10.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(54.0F, 16.0F, 6.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition LToe3 = partdefinition.addOrReplaceChild("LToe3",
				CubeListBuilder.create().texOffs(0, 955).addBox(-8.0F, -8.0F, -26.0F, 16.0F, 16.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(54.0F, 16.0F, 6.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition LToe2 = partdefinition.addOrReplaceChild("LToe2",
				CubeListBuilder.create().texOffs(0, 1002).addBox(-7.0F, -6.0F, -34.0F, 14.0F, 14.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(54.0F, 16.0F, 6.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition LToe9 = partdefinition.addOrReplaceChild("LToe9",
				CubeListBuilder.create().texOffs(0, 955).addBox(-8.0F, -8.0F, -26.0F, 16.0F, 16.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(54.0F, 16.0F, 6.0F, 0.0F, -0.7853982F, 0.0F));

		PartDefinition LToe8 = partdefinition.addOrReplaceChild("LToe8",
				CubeListBuilder.create().texOffs(0, 1002).addBox(-7.0F, -6.0F, -34.0F, 14.0F, 14.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(54.0F, 16.0F, 6.0F, 0.0F, -0.7853982F, 0.0F));

		PartDefinition LToe7 = partdefinition.addOrReplaceChild("LToe7",
				CubeListBuilder.create().texOffs(45, 1002).addBox(-5.0F, -2.0F, -40.0F, 10.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(54.0F, 16.0F, 6.0F, 0.0F, -0.7853982F, 0.0F));

		PartDefinition LToe6 = partdefinition.addOrReplaceChild("LToe6",
				CubeListBuilder.create().texOffs(92, 955).addBox(-8.0F, -8.0F, -26.0F, 16.0F, 16.0F, 36.0F, new CubeDeformation(0.0F)), PartPose.offset(54.0F, 16.0F, 6.0F));

		PartDefinition LToe5 = partdefinition.addOrReplaceChild("LToe5",
				CubeListBuilder.create().texOffs(0, 1002).addBox(-7.0F, -6.0F, -34.0F, 14.0F, 14.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(54.0F, 16.0F, 6.0F));

		PartDefinition LToe4 = partdefinition.addOrReplaceChild("LToe4",
				CubeListBuilder.create().texOffs(45, 1002).addBox(-5.0F, -2.0F, -40.0F, 10.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(54.0F, 16.0F, 6.0F));

		PartDefinition RToe9 = partdefinition.addOrReplaceChild("RToe9",
				CubeListBuilder.create().texOffs(0, 955).addBox(-8.0F, -8.0F, -26.0F, 16.0F, 16.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-54.0F, 16.0F, 6.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition RToe6 = partdefinition.addOrReplaceChild("RToe6",
				CubeListBuilder.create().texOffs(92, 955).addBox(-8.0F, -8.0F, -26.0F, 16.0F, 16.0F, 36.0F, new CubeDeformation(0.0F)), PartPose.offset(-54.0F, 16.0F, 6.0F));

		PartDefinition RToe5 = partdefinition.addOrReplaceChild("RToe5",
				CubeListBuilder.create().texOffs(0, 1002).addBox(-7.0F, -6.0F, -34.0F, 14.0F, 14.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offset(-54.0F, 16.0F, 6.0F));

		PartDefinition RToe2 = partdefinition.addOrReplaceChild("RToe2",
				CubeListBuilder.create().texOffs(0, 1002).addBox(-7.0F, -6.0F, -34.0F, 14.0F, 14.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-54.0F, 16.0F, 6.0F, 0.0F, -0.7853982F, 0.0F));

		PartDefinition RToe1 = partdefinition.addOrReplaceChild("RToe1",
				CubeListBuilder.create().texOffs(45, 1002).addBox(-5.0F, -2.0F, -40.0F, 10.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-54.0F, 16.0F, 6.0F, 0.0F, -0.7853982F, 0.0F));

		PartDefinition RToe4 = partdefinition.addOrReplaceChild("RToe4",
				CubeListBuilder.create().texOffs(45, 1002).addBox(-5.0F, -2.0F, -40.0F, 10.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-54.0F, 16.0F, 6.0F));

		PartDefinition RToe7 = partdefinition.addOrReplaceChild("RToe7",
				CubeListBuilder.create().texOffs(45, 1002).addBox(-5.0F, -2.0F, -40.0F, 10.0F, 10.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-54.0F, 16.0F, 6.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition RToe8 = partdefinition.addOrReplaceChild("RToe8",
				CubeListBuilder.create().texOffs(0, 1002).addBox(-7.0F, -6.0F, -34.0F, 14.0F, 14.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-54.0F, 16.0F, 6.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition RToe3 = partdefinition.addOrReplaceChild("RToe3",
				CubeListBuilder.create().texOffs(0, 955).addBox(-8.0F, -8.0F, -26.0F, 16.0F, 16.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-54.0F, 16.0F, 6.0F, 0.0F, -0.7853982F, 0.0F));

		PartDefinition LThigh = partdefinition.addOrReplaceChild("LThigh",
				CubeListBuilder.create().texOffs(192, 350).addBox(0.0F, -14.0F, -21.0F, 28.0F, 28.0F, 42.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(40.0F, -91.0F, 2.0F, -0.5585054F, 0.0F, 0.0F));

		PartDefinition LLowerLeg = partdefinition.addOrReplaceChild("LLowerLeg",
				CubeListBuilder.create().texOffs(202, 556).addBox(-15.0F, -62.0F, -15.0F, 30.0F, 62.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(54.0F, 14.0F, 6.0F, 0.1745329F, -0.1308997F, 0.0F));

		PartDefinition LUpperLeg = partdefinition.addOrReplaceChild("LUpperLeg",
				CubeListBuilder.create().texOffs(152, 420).addBox(-16.0F, -52.0F, -16.0F, 32.0F, 52.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(56.0F, -36.0F, -5.0F, -0.1745329F, -0.3926991F, -0.0872665F));

		PartDefinition TailTip = partdefinition.addOrReplaceChild("TailTip",
				CubeListBuilder.create().texOffs(0, 694).addBox(-6.0F, 0.0F, -5.0F, 12.0F, 21.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 18.0F, 203.0F, 1.53589F, 0.0F, 0.0F));

		PartDefinition RLegLower = partdefinition.addOrReplaceChild("RLegLower",
				CubeListBuilder.create().texOffs(200, 646).addBox(-15.0F, -62.0F, -15.0F, 30.0F, 62.0F, 30.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-54.0F, 16.0F, 6.0F, 0.1745329F, 0.1308997F, 0.0F));

		PartDefinition RLegUpper = partdefinition.addOrReplaceChild("RLegUpper",
				CubeListBuilder.create().texOffs(152, 420).addBox(-16.0F, -52.0F, -16.0F, 32.0F, 52.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-56.0F, -36.0F, -5.0F, -0.1745329F, 0.3926991F, 0.0872665F));

		PartDefinition RThigh = partdefinition.addOrReplaceChild("RThigh",
				CubeListBuilder.create().texOffs(192, 350).addBox(-28.0F, -14.0F, -21.0F, 28.0F, 28.0F, 42.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-40.0F, -91.0F, 2.0F, -0.5585054F, 0.0F, 0.0F));

		PartDefinition LowerJaw = partdefinition.addOrReplaceChild("LowerJaw",
				CubeListBuilder.create().texOffs(272, 0).addBox(-13.0F, -5.0F, -50.0F, 26.0F, 11.0F, 50.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -142.0F, -109.0F, 0.5235988F, 0.0F, 0.0F));

		PartDefinition TailBase = partdefinition.addOrReplaceChild("TailBase",
				CubeListBuilder.create().texOffs(0, 240).addBox(-32.0F, 0.0F, -29.0F, 64.0F, 40.0F, 58.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -73.0F, 26.0F, 0.7853982F, 0.0F, 0.0F));

		PartDefinition Tail2 = partdefinition.addOrReplaceChild("Tail2",
				CubeListBuilder.create().texOffs(0, 338).addBox(-25.0F, 0.0F, -23.0F, 50.0F, 36.0F, 46.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -48.0F, 48.0F, 0.6981317F, 0.0F, 0.0F));

		PartDefinition Tail3 = partdefinition.addOrReplaceChild("Tail3",
				CubeListBuilder.create().texOffs(0, 420).addBox(-20.0F, 0.0F, -18.0F, 40.0F, 36.0F, 36.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 66.0F, 0.8726646F, 0.0F, 0.0F));

		PartDefinition Tail4 = partdefinition.addOrReplaceChild("Tail4",
				CubeListBuilder.create().texOffs(0, 492).addBox(-16.0F, 0.0F, -14.0F, 32.0F, 42.0F, 28.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -3.0F, 87.0F, 1.134464F, 0.0F, 0.0F));

		PartDefinition Tail5 = partdefinition.addOrReplaceChild("Tail5",
				CubeListBuilder.create().texOffs(0, 556).addBox(-13.0F, 0.0F, -11.0F, 26.0F, 42.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 12.0F, 116.0F, 1.53589F, 0.0F, 0.0F));

		PartDefinition Tail6 = partdefinition.addOrReplaceChild("Tail6",
				CubeListBuilder.create().texOffs(0, 614).addBox(-10.0F, 0.0F, -9.0F, 20.0F, 32.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 14.0F, 154.0F, 1.53589F, 0.0F, 0.0F));

		PartDefinition Tail7 = partdefinition.addOrReplaceChild("Tail7",
				CubeListBuilder.create().texOffs(0, 658).addBox(-8.0F, 0.0F, -7.0F, 16.0F, 22.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 16.0F, 185.0F, 1.53589F, 0.0F, 0.0F));

		PartDefinition BodyBottom = partdefinition.addOrReplaceChild("BodyBottom",
				CubeListBuilder.create().texOffs(0, 104).addBox(-40.0F, 0.0F, -36.0F, 80.0F, 64.0F, 72.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -112.0F, -20.0F, 0.8726646F, 0.0F, 0.0F));

		PartDefinition RLowerArm = partdefinition.addOrReplaceChild("RLowerArm",
				CubeListBuilder.create().texOffs(245, 240).addBox(-48.0F, -11.0F, -11.0F, 48.0F, 22.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-80.0F, -115.0F, -61.0F, 0.0F, -0.7853982F, -0.2617994F));

		PartDefinition BodyCenter = partdefinition.addOrReplaceChild("BodyCenter",
				CubeListBuilder.create().texOffs(0, 0).addBox(-36.0F, -32.0F, -32.0F, 72.0F, 40.0F, 64.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -112.0F, -20.0F, 1.134464F, 0.0F, 0.0F));

		PartDefinition Neck = partdefinition.addOrReplaceChild("Neck",
				CubeListBuilder.create().texOffs(0, 720).addBox(-23.0F, -23.0F, -32.0F, 46.0F, 46.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -144.0F, -71.0F, -0.0698132F, 0.0F, 0.0F));

		PartDefinition TopJaw = partdefinition.addOrReplaceChild("TopJaw",
				CubeListBuilder.create().texOffs(0, 892).addBox(-14.0F, -8.0F, -73.0F, 28.0F, 26.0F, 33.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -156.0F, -98.0F, 0.0872665F, 0.0F, 0.0F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 808).addBox(-17.0F, -18.0F, -40.0F, 34.0F, 36.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -156.0F, -98.0F, 0.0872665F, 0.0F, 0.0F));

		PartDefinition BodyTop = partdefinition.addOrReplaceChild("BodyTop",
				CubeListBuilder.create().texOffs(0, 0).addBox(-36.0F, -32.0F, -32.0F, 72.0F, 40.0F, 64.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -126.0F, -50.0F, 1.308997F, 0.0F, 0.0F));

		PartDefinition RShoulder = partdefinition.addOrReplaceChild("RShoulder",
				CubeListBuilder.create().texOffs(304, 96).addBox(-16.0F, -32.0F, -32.0F, 16.0F, 42.0F, 46.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-36.0F, -130.0F, -42.0F, 1.308997F, 0.0F, 0.0F));

		PartDefinition RThumbTip = partdefinition.addOrReplaceChild("RThumbTip",
				CubeListBuilder.create().texOffs(422, 18).addBox(5.0F, 1.0F, -43.0F, 8.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(-115.0F, -100.0F, -99.0F));

		PartDefinition RUpperArm = partdefinition.addOrReplaceChild("RUpperArm",
				CubeListBuilder.create().texOffs(304, 184).addBox(-54.0F, -13.0F, -13.0F, 54.0F, 26.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-38.0F, -130.0F, -52.0F, 0.0F, -0.2617994F, -0.3490659F));

		PartDefinition RHand = partdefinition.addOrReplaceChild("RHand",
				CubeListBuilder.create().texOffs(245, 292).addBox(-13.0F, -13.0F, -13.0F, 26.0F, 26.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-115.0F, -100.0F, -99.0F, -1.071467F, 2.007129F, 0.1745329F));

		PartDefinition RThumbBase = partdefinition.addOrReplaceChild("RThumbBase",
				CubeListBuilder.create().texOffs(424, 57).addBox(2.0F, 1.0F, -32.0F, 8.0F, 8.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-115.0F, -100.0F, -99.0F, 0.0F, -0.1047198F, 0.0F));

		PartDefinition R3rdFingerTip = partdefinition.addOrReplaceChild("R3rdFingerTip",
				CubeListBuilder.create().texOffs(422, 18).addBox(-10.0F, 0.0F, -41.0F, 8.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-115.0F, -100.0F, -99.0F, 0.0F, 0.6806784F, 0.0F));

		PartDefinition R3rdFingerBase = partdefinition.addOrReplaceChild("R3rdFingerBase",
				CubeListBuilder.create().texOffs(424, 57).addBox(-11.0F, -3.0F, -30.0F, 8.0F, 8.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-115.0F, -100.0F, -99.0F, 0.122173F, 0.6457718F, 0.0F));

		PartDefinition RIndexTip = partdefinition.addOrReplaceChild("RIndexTip",
				CubeListBuilder.create().texOffs(422, 18).addBox(-4.0F, -12.0F, -43.0F, 8.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-115.0F, -100.0F, -99.0F, -0.2094395F, 0.1745329F, 0.0F));

		PartDefinition RIndexBase = partdefinition.addOrReplaceChild("RIndexBase",
				CubeListBuilder.create().texOffs(424, 57).addBox(-4.0F, -9.0F, -34.0F, 8.0F, 8.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-115.0F, -100.0F, -99.0F, -0.2792527F, 0.1570796F, 0.0F));

		PartDefinition LShoulder = partdefinition.addOrReplaceChild("LShoulder",
				CubeListBuilder.create().texOffs(304, 96).addBox(0.0F, -32.0F, -32.0F, 16.0F, 42.0F, 46.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(36.0F, -130.0F, -42.0F, 1.308997F, 0.0F, 0.0F));

		PartDefinition LUpperArm = partdefinition.addOrReplaceChild("LUpperArm",
				CubeListBuilder.create().texOffs(304, 184).addBox(0.0F, -13.0F, -13.0F, 54.0F, 26.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(38.0F, -130.0F, -52.0F, 0.0F, 0.296706F, 0.3490659F));

		PartDefinition LLowerArm = partdefinition.addOrReplaceChild("LLowerArm",
				CubeListBuilder.create().texOffs(245, 240).addBox(0.0F, -11.0F, -11.0F, 48.0F, 22.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(80.0F, -115.0F, -61.0F, 0.0F, 0.7853982F, 0.2617994F));

		PartDefinition LIndexBase = partdefinition.addOrReplaceChild("LIndexBase",
				CubeListBuilder.create().texOffs(424, 57).addBox(-4.0F, -13.0F, -32.0F, 8.0F, 8.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(115.0F, -100.0F, -99.0F, -0.1570796F, -0.1396263F, 0.0F));

		PartDefinition LIndexTip = partdefinition.addOrReplaceChild("LIndexTip",
				CubeListBuilder.create().texOffs(422, 18).addBox(-1.0F, -18.0F, -41.0F, 8.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(115.0F, -100.0F, -99.0F, 0.0F, -0.0349066F, 0.0F));

		PartDefinition LHand = partdefinition.addOrReplaceChild("LHand",
				CubeListBuilder.create().texOffs(245, 292).addBox(-13.0F, -13.0F, -13.0F, 26.0F, 26.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(115.0F, -100.0F, -99.0F, 0.9599311F, 1.308997F, 0.1745329F));

		PartDefinition LThumbBase = partdefinition.addOrReplaceChild("LThumbBase",
				CubeListBuilder.create().texOffs(424, 57).addBox(-8.0F, -2.0F, -32.0F, 8.0F, 8.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(115.0F, -100.0F, -98.0F, 0.1396263F, 0.2617994F, 0.0F));

		PartDefinition LThumbTip = partdefinition.addOrReplaceChild("LThumbTip",
				CubeListBuilder.create().texOffs(422, 18).addBox(-12.0F, 2.0F, -40.0F, 8.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(115.0F, -100.0F, -99.0F, 0.0F, 0.1396263F, 0.0F));

		PartDefinition L3rdFingerTip = partdefinition.addOrReplaceChild("L3rdFingerTip",
				CubeListBuilder.create().texOffs(422, 18).addBox(9.0F, 2.0F, -42.0F, 8.0F, 8.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(115.0F, -100.0F, -99.0F, 0.0349066F, -0.3316126F, 0.0F));

		PartDefinition L3rdFingerBase = partdefinition.addOrReplaceChild("L3rdFingerBase",
				CubeListBuilder.create().texOffs(424, 57).addBox(4.0F, -5.0F, -33.0F, 8.0F, 8.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(115.0F, -100.0F, -99.0F, 0.2617994F, -0.4712389F, 0.0F));

		PartDefinition Lspikes1 = partdefinition.addOrReplaceChild("Lspikes1",
				CubeListBuilder.create().texOffs(500, 0).addBox(0.0F, -10.0F, 0.0F, 0.0F, 10.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -168.0F, -86.0F, -0.0872665F, 0.0F, -0.0174533F));

		PartDefinition Rspikes1 = partdefinition.addOrReplaceChild("Rspikes1",
				CubeListBuilder.create().texOffs(500, 0).addBox(0.0F, -10.0F, 0.0F, 0.0F, 10.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, -168.0F, -86.0F, -0.0872665F, 0.0F, -0.0174533F));

		PartDefinition Lspike2 = partdefinition.addOrReplaceChild("Lspike2",
				CubeListBuilder.create().texOffs(500, 30).addBox(0.0F, -25.0F, 0.0F, 0.0F, 25.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, -162.0F, -63.0F, -0.2617994F, 0.0F, -0.0174533F));

		PartDefinition Rspike2 = partdefinition.addOrReplaceChild("Rspike2",
				CubeListBuilder.create().texOffs(500, 30).addBox(0.0F, -25.0F, 0.0F, 0.0F, 25.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, -162.0F, -63.0F, -0.2617994F, 0.0F, -0.0174533F));

		PartDefinition Lspike3 = partdefinition.addOrReplaceChild("Lspike3",
				CubeListBuilder.create().texOffs(500, 80).addBox(0.0F, -45.0F, 0.0F, 0.0F, 45.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.0F, -153.0F, -32.0F, -0.4363323F, 0.0F, -0.0174533F));

		PartDefinition Rspike3 = partdefinition.addOrReplaceChild("Rspike3",
				CubeListBuilder.create().texOffs(500, 80).addBox(0.0F, -45.0F, 0.0F, 0.0F, 45.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-14.0F, -153.0F, -32.0F, -0.4363323F, 0.0F, -0.0174533F));

		PartDefinition Lspike4 = partdefinition.addOrReplaceChild("Lspike4",
				CubeListBuilder.create().texOffs(500, 165).addBox(0.0F, -50.0F, 0.0F, 0.0F, 50.0F, 36.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(18.0F, -131.0F, 13.0F, -0.715585F, 0.0F, -0.0174533F));

		PartDefinition Rspike4 = partdefinition.addOrReplaceChild("Rspike4",
				CubeListBuilder.create().texOffs(500, 165).addBox(0.0F, -50.0F, 0.0F, 0.0F, 50.0F, 36.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-18.0F, -131.0F, 13.0F, -0.715585F, 0.0F, -0.0174533F));

		PartDefinition Lspike5 = partdefinition.addOrReplaceChild("Lspike5",
				CubeListBuilder.create().texOffs(500, 255).addBox(12.0F, -67.0F, 5.0F, 0.0F, 39.0F, 27.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -73.0F, 26.0F, -0.7853982F, 0.0F, -0.0174533F));

		PartDefinition Rspike5 = partdefinition.addOrReplaceChild("Rspike5",
				CubeListBuilder.create().texOffs(500, 255).addBox(-12.0F, -67.0F, 5.0F, 0.0F, 39.0F, 27.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -73.0F, 26.0F, -0.7853982F, 0.0F, -0.0174533F));

		PartDefinition Spike6 = partdefinition.addOrReplaceChild("Spike6",
				CubeListBuilder.create().texOffs(500, 325).addBox(0.0F, -48.0F, 11.0F, 0.0F, 25.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -48.0F, 48.0F, -0.8901179F, 0.0F, -0.0174533F));

		PartDefinition Spikes7 = partdefinition.addOrReplaceChild("Spikes7",
				CubeListBuilder.create().texOffs(500, 376).addBox(0.0F, -29.0F, 20.0F, 0.0F, 10.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 66.0F, -0.7504916F, 0.0F, -0.0174533F));

		return LayerDefinition.create(meshdefinition, 1024, 1024);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedGodzillaModelAnimation.ConvertedGodzillaModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedGodzillaModelAnimation.ConvertedGodzillaModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.LToe1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LToe3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LToe2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LToe9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LToe8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LToe7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LToe6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LToe5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LToe4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RToe9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RToe6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RToe5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RToe2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RToe1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RToe4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RToe7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RToe8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RToe3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LThigh.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LLowerLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LUpperLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailTip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RLegLower.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RLegUpper.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RThigh.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LowerJaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TailBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Tail7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyBottom.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RLowerArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyCenter.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Neck.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.TopJaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.BodyTop.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RShoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RThumbTip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RUpperArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RHand.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RThumbBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.R3rdFingerTip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.R3rdFingerBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RIndexTip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RIndexBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LShoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LUpperArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LLowerArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LIndexBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LIndexTip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LHand.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LThumbBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LThumbTip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.L3rdFingerTip.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.L3rdFingerBase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lspikes1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rspikes1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lspike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rspike2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lspike3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rspike3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lspike4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rspike4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Lspike5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Rspike5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Spike6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Spikes7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
