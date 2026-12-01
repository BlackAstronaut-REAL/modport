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

public class ConvertedLeonModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_leon_model"), "main");
	private final ModelPart chest;
	private final ModelPart neck_1;
	private final ModelPart neck_2;
	private final ModelPart neck_3;
	private final ModelPart abdomen;
	private final ModelPart head;
	private final ModelPart upper_jaw;
	private final ModelPart bottom_jaw;
	private final ModelPart chest_ridge;
	private final ModelPart upper_sail_1;
	private final ModelPart upper_sail2_;
	private final ModelPart upper_sail3;
	private final ModelPart lower_sail1;
	private final ModelPart lower_sail2;
	private final ModelPart lower_sail_3;
	private final ModelPart eye_ridge_L;
	private final ModelPart eye_ridge_R;
	private final ModelPart anntena_1_L;
	private final ModelPart anntena_1_R;
	private final ModelPart anntena_2_L;
	private final ModelPart anntena_2_R;
	private final ModelPart arm_1_L;
	private final ModelPart arm_2_L;
	private final ModelPart wing_1_L;
	private final ModelPart wing_2_L;
	private final ModelPart arm_1_R;
	private final ModelPart arm_2_R;
	private final ModelPart wing_1_R;
	private final ModelPart wing_2_R;
	private final ModelPart leg_1_L;
	private final ModelPart leg_1_R;
	private final ModelPart leg_2_L;
	private final ModelPart leg_2_R;
	private final ModelPart footL;
	private final ModelPart footR;
	private final ModelPart wing_3_L;
	private final ModelPart wing_3_R;
	private final ModelPart wing_4_L;
	private final ModelPart wing_4_R;
	private final ModelPart claw_L;
	private final ModelPart claw_R;
	private final ModelPart claw_L2;
	private final ModelPart claw_R_2;
	private final ModelPart wing_5_L;
	private final ModelPart wing_6_L;
	private final ModelPart wing_7_L;
	private final ModelPart wing_5_R;
	private final ModelPart wing_6_R;
	private final ModelPart wing_7_R;
	private final ModelPart fchest;
	private final ModelPart fneck_1;
	private final ModelPart fneck_2;
	private final ModelPart fneck_3;
	private final ModelPart fabdomen;
	private final ModelPart fhead;
	private final ModelPart fupper_jaw;
	private final ModelPart fbottom_jaw;
	private final ModelPart fchest_ridge;
	private final ModelPart fupper_sail_1;
	private final ModelPart fupper_sail2_;
	private final ModelPart fupper_sail3;
	private final ModelPart flower_sail1;
	private final ModelPart flower_sail2;
	private final ModelPart flower_sail_3;
	private final ModelPart feye_ridge_L;
	private final ModelPart feye_ridge_R;
	private final ModelPart fanntena_1_L;
	private final ModelPart fanntena_1_R;
	private final ModelPart fanntena_2_L;
	private final ModelPart fanntena_2_R;
	private final ModelPart farm_1_L;
	private final ModelPart farm_2_L;
	private final ModelPart fwing_1_L;
	private final ModelPart fwing_2_L;
	private final ModelPart farm_1_R;
	private final ModelPart farm_2_R;
	private final ModelPart fwing_1_R;
	private final ModelPart fwing_2_R;
	private final ModelPart fleg_1_L;
	private final ModelPart fleg_1_R;
	private final ModelPart fleg_2_L;
	private final ModelPart fleg_2_R;
	private final ModelPart ffootL;
	private final ModelPart ffootR;
	private final ModelPart fwing_3_L;
	private final ModelPart fwing_3_R;
	private final ModelPart fwing_4_L;
	private final ModelPart fwing_4_R;
	private final ModelPart fclaw_L;
	private final ModelPart fclaw_R;
	private final ModelPart fclaw_L2;
	private final ModelPart fclaw_R_2;
	private final ModelPart fwing_5_L;
	private final ModelPart fwing_6_L;
	private final ModelPart fwing_7_L;
	private final ModelPart fwing_5_R;
	private final ModelPart fwing_6_R;
	private final ModelPart fwing_7_R;

	public ConvertedLeonModel(ModelPart root) {
		this.root = root;
		this.chest = root.getChild("chest");
		this.neck_1 = root.getChild("neck_1");
		this.neck_2 = root.getChild("neck_2");
		this.neck_3 = root.getChild("neck_3");
		this.abdomen = root.getChild("abdomen");
		this.head = root.getChild("head");
		this.upper_jaw = root.getChild("upper_jaw");
		this.bottom_jaw = root.getChild("bottom_jaw");
		this.chest_ridge = root.getChild("chest_ridge");
		this.upper_sail_1 = root.getChild("upper_sail_1");
		this.upper_sail2_ = root.getChild("upper_sail2_");
		this.upper_sail3 = root.getChild("upper_sail3");
		this.lower_sail1 = root.getChild("lower_sail1");
		this.lower_sail2 = root.getChild("lower_sail2");
		this.lower_sail_3 = root.getChild("lower_sail_3");
		this.eye_ridge_L = root.getChild("eye_ridge_L");
		this.eye_ridge_R = root.getChild("eye_ridge_R");
		this.anntena_1_L = root.getChild("anntena_1_L");
		this.anntena_1_R = root.getChild("anntena_1_R");
		this.anntena_2_L = root.getChild("anntena_2_L");
		this.anntena_2_R = root.getChild("anntena_2_R");
		this.arm_1_L = root.getChild("arm_1_L");
		this.arm_2_L = root.getChild("arm_2_L");
		this.wing_1_L = root.getChild("wing_1_L");
		this.wing_2_L = root.getChild("wing_2_L");
		this.arm_1_R = root.getChild("arm_1_R");
		this.arm_2_R = root.getChild("arm_2_R");
		this.wing_1_R = root.getChild("wing_1_R");
		this.wing_2_R = root.getChild("wing_2_R");
		this.leg_1_L = root.getChild("leg_1_L");
		this.leg_1_R = root.getChild("leg_1_R");
		this.leg_2_L = root.getChild("leg_2_L");
		this.leg_2_R = root.getChild("leg_2_R");
		this.footL = root.getChild("footL");
		this.footR = root.getChild("footR");
		this.wing_3_L = root.getChild("wing_3_L");
		this.wing_3_R = root.getChild("wing_3_R");
		this.wing_4_L = root.getChild("wing_4_L");
		this.wing_4_R = root.getChild("wing_4_R");
		this.claw_L = root.getChild("claw_L");
		this.claw_R = root.getChild("claw_R");
		this.claw_L2 = root.getChild("claw_L2");
		this.claw_R_2 = root.getChild("claw_R_2");
		this.wing_5_L = root.getChild("wing_5_L");
		this.wing_6_L = root.getChild("wing_6_L");
		this.wing_7_L = root.getChild("wing_7_L");
		this.wing_5_R = root.getChild("wing_5_R");
		this.wing_6_R = root.getChild("wing_6_R");
		this.wing_7_R = root.getChild("wing_7_R");
		this.fchest = root.getChild("fchest");
		this.fneck_1 = root.getChild("fneck_1");
		this.fneck_2 = root.getChild("fneck_2");
		this.fneck_3 = root.getChild("fneck_3");
		this.fabdomen = root.getChild("fabdomen");
		this.fhead = root.getChild("fhead");
		this.fupper_jaw = root.getChild("fupper_jaw");
		this.fbottom_jaw = root.getChild("fbottom_jaw");
		this.fchest_ridge = root.getChild("fchest_ridge");
		this.fupper_sail_1 = root.getChild("fupper_sail_1");
		this.fupper_sail2_ = root.getChild("fupper_sail2_");
		this.fupper_sail3 = root.getChild("fupper_sail3");
		this.flower_sail1 = root.getChild("flower_sail1");
		this.flower_sail2 = root.getChild("flower_sail2");
		this.flower_sail_3 = root.getChild("flower_sail_3");
		this.feye_ridge_L = root.getChild("feye_ridge_L");
		this.feye_ridge_R = root.getChild("feye_ridge_R");
		this.fanntena_1_L = root.getChild("fanntena_1_L");
		this.fanntena_1_R = root.getChild("fanntena_1_R");
		this.fanntena_2_L = root.getChild("fanntena_2_L");
		this.fanntena_2_R = root.getChild("fanntena_2_R");
		this.farm_1_L = root.getChild("farm_1_L");
		this.farm_2_L = root.getChild("farm_2_L");
		this.fwing_1_L = root.getChild("fwing_1_L");
		this.fwing_2_L = root.getChild("fwing_2_L");
		this.farm_1_R = root.getChild("farm_1_R");
		this.farm_2_R = root.getChild("farm_2_R");
		this.fwing_1_R = root.getChild("fwing_1_R");
		this.fwing_2_R = root.getChild("fwing_2_R");
		this.fleg_1_L = root.getChild("fleg_1_L");
		this.fleg_1_R = root.getChild("fleg_1_R");
		this.fleg_2_L = root.getChild("fleg_2_L");
		this.fleg_2_R = root.getChild("fleg_2_R");
		this.ffootL = root.getChild("ffootL");
		this.ffootR = root.getChild("ffootR");
		this.fwing_3_L = root.getChild("fwing_3_L");
		this.fwing_3_R = root.getChild("fwing_3_R");
		this.fwing_4_L = root.getChild("fwing_4_L");
		this.fwing_4_R = root.getChild("fwing_4_R");
		this.fclaw_L = root.getChild("fclaw_L");
		this.fclaw_R = root.getChild("fclaw_R");
		this.fclaw_L2 = root.getChild("fclaw_L2");
		this.fclaw_R_2 = root.getChild("fclaw_R_2");
		this.fwing_5_L = root.getChild("fwing_5_L");
		this.fwing_6_L = root.getChild("fwing_6_L");
		this.fwing_7_L = root.getChild("fwing_7_L");
		this.fwing_5_R = root.getChild("fwing_5_R");
		this.fwing_6_R = root.getChild("fwing_6_R");
		this.fwing_7_R = root.getChild("fwing_7_R");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition chest = partdefinition.addOrReplaceChild("chest",
				CubeListBuilder.create().texOffs(80, 0).addBox(-8.0F, -9.5F, -9.5F, 16.0F, 19.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, -7.0F, -0.4363323F, 0.0F, 0.0F));

		PartDefinition neck_1 = partdefinition.addOrReplaceChild("neck_1",
				CubeListBuilder.create().texOffs(106, 68).addBox(-5.5F, -7.0F, -9.0F, 11.0F, 14.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -13.0F, -0.8726646F, 0.0F, 0.0F));

		PartDefinition neck_2 = partdefinition.addOrReplaceChild("neck_2",
				CubeListBuilder.create().texOffs(71, 69).addBox(-4.0F, -5.0F, -8.0F, 8.0F, 10.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -12.0F, -17.0F, -1.064651F, 0.0F, 0.0F));

		PartDefinition neck_3 = partdefinition.addOrReplaceChild("neck_3",
				CubeListBuilder.create().texOffs(102, 94).addBox(-3.0F, -4.0F, -17.0F, 6.0F, 8.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -19.0F, -21.0F, -1.029744F, 0.0F, 0.0F));

		PartDefinition abdomen = partdefinition.addOrReplaceChild("abdomen",
				CubeListBuilder.create().texOffs(96, 39).addBox(-5.0F, -2.0F, 1.0F, 10.0F, 11.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -5.0F, 4.0F, -0.6457718F, 0.0F, 0.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(61, 49).addBox(-4.0F, -2.0F, -4.0F, 8.0F, 8.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, -1.413717F, 0.0F, 0.0F));

		PartDefinition upper_jaw = partdefinition.addOrReplaceChild("upper_jaw",
				CubeListBuilder.create().texOffs(83, 89).addBox(-3.0F, 4.0F, -4.0F, 6.0F, 13.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, -1.37881F, 0.0F, 0.0F));

		PartDefinition bottom_jaw = partdefinition.addOrReplaceChild("bottom_jaw",
				CubeListBuilder.create().texOffs(85, 108).addBox(-2.5F, -1.0F, -1.5F, 5.0F, 12.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -28.0F, -34.0F, -1.413717F, 0.0F, 0.0F));

		PartDefinition chest_ridge = partdefinition.addOrReplaceChild("chest_ridge",
				CubeListBuilder.create().texOffs(113, 129).addBox(-2.0F, 7.0F, -3.0F, 4.0F, 3.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, -7.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition upper_sail_1 = partdefinition.addOrReplaceChild("upper_sail_1",
				CubeListBuilder.create().texOffs(76, 110).addBox(-1.0F, -17.0F, -16.0F, 2.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.2443461F, 0.0F, 0.0F));

		PartDefinition upper_sail2_ = partdefinition.addOrReplaceChild("upper_sail2_",
				CubeListBuilder.create().texOffs(63, 110).addBox(-0.5F, -15.0F, -16.0F, 1.0F, 12.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition upper_sail3 = partdefinition.addOrReplaceChild("upper_sail3",
				CubeListBuilder.create().texOffs(0, 82).addBox(0.0F, -1.5F, -18.0F, 0.0F, 9.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, -0.7504916F, 0.0F, 0.0F));

		PartDefinition lower_sail1 = partdefinition.addOrReplaceChild("lower_sail1",
				CubeListBuilder.create().texOffs(0, 2).addBox(-1.0F, 0.0F, -10.0F, 2.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -28.0F, -34.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition lower_sail2 = partdefinition.addOrReplaceChild("lower_sail2",
				CubeListBuilder.create().texOffs(52, 94).addBox(-0.5F, 0.5F, -9.0F, 1.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -28.0F, -34.0F, 0.296706F, 0.0F, 0.0F));

		PartDefinition lower_sail_3 = partdefinition.addOrReplaceChild("lower_sail_3",
				CubeListBuilder.create().texOffs(66, 90).addBox(0.0F, 1.5F, -4.0F, 0.0F, 9.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -28.0F, -34.0F, -0.4886922F, 0.0F, 0.0F));

		PartDefinition eye_ridge_L = partdefinition.addOrReplaceChild("eye_ridge_L",
				CubeListBuilder.create().texOffs(0, 68).addBox(0.0F, -4.0F, -5.0F, 5.0F, 2.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.2094395F, 0.5585054F, 0.2268928F));

		PartDefinition eye_ridge_R = partdefinition.addOrReplaceChild("eye_ridge_R",
				CubeListBuilder.create().texOffs(0, 68).addBox(-5.0F, -4.0F, -5.0F, 5.0F, 2.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.2094395F, -0.5585054F, -0.2268928F));

		PartDefinition anntena_1_L = partdefinition.addOrReplaceChild("anntena_1_L",
				CubeListBuilder.create().texOffs(0, 40).addBox(3.0F, -4.1999998F, 5.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.2443461F, 0.3665191F, 0.2268928F));

		PartDefinition anntena_1_R = partdefinition.addOrReplaceChild("anntena_1_R",
				CubeListBuilder.create().texOffs(0, 40).addBox(-5.0F, -4.1999998F, 5.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.2443461F, -0.3665191F, -0.2268928F));

		PartDefinition anntena_2_L = partdefinition.addOrReplaceChild("anntena_2_L",
				CubeListBuilder.create().texOffs(46, 91).addBox(5.0F, -6.0F, 7.0F, 1.0F, 1.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.0698132F, 0.1396263F, 0.2268928F));

		PartDefinition anntena_2_R = partdefinition.addOrReplaceChild("anntena_2_R",
				CubeListBuilder.create().texOffs(46, 91).addBox(-6.0F, -6.0F, 7.0F, 1.0F, 1.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.0698132F, -0.1396263F, -0.2268928F));

		PartDefinition arm_1_L = partdefinition.addOrReplaceChild("arm_1_L",
				CubeListBuilder.create().texOffs(77, 150).addBox(0.0F, -1.0F, -1.0F, 3.0F, 18.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -8.0F, -10.0F, -0.0698132F, 0.0F, -0.7679449F));

		PartDefinition arm_2_L = partdefinition.addOrReplaceChild("arm_2_L",
				CubeListBuilder.create().texOffs(102, 150).addBox(-0.5F, 0.0F, -1.0F, 2.0F, 24.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(20.0F, 3.0F, -10.0F, -0.4712389F, 0.0F, -0.4886922F));

		PartDefinition wing_1_L = partdefinition.addOrReplaceChild("wing_1_L",
				CubeListBuilder.create().texOffs(0, 33).addBox(1.5F, -1.0F, 3.0F, 1.0F, 19.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -8.0F, -10.0F, -0.1745329F, -0.1919862F, -0.7504916F));

		PartDefinition wing_2_L = partdefinition.addOrReplaceChild("wing_2_L",
				CubeListBuilder.create().texOffs(33, 50).addBox(0.0F, -1.0F, 1.0F, 1.0F, 23.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(20.0F, 3.0F, -10.0F, -0.5235988F, -0.0349066F, -0.4712389F));

		PartDefinition arm_1_R = partdefinition.addOrReplaceChild("arm_1_R",
				CubeListBuilder.create().texOffs(77, 127).addBox(-3.0F, -1.0F, -1.0F, 3.0F, 18.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -8.0F, -10.0F, -0.0698132F, 0.0F, 0.7679449F));

		PartDefinition arm_2_R = partdefinition.addOrReplaceChild("arm_2_R",
				CubeListBuilder.create().texOffs(102, 123).addBox(-1.5F, 0.0F, -1.0F, 2.0F, 24.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-20.0F, 3.0F, -10.0F, -0.4712389F, 0.0F, 0.4886922F));

		PartDefinition wing_1_R = partdefinition.addOrReplaceChild("wing_1_R",
				CubeListBuilder.create().texOffs(24, 150).addBox(-2.5F, -1.0F, 3.0F, 1.0F, 19.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -8.0F, -10.0F, -0.1745329F, 0.1919862F, 0.7504916F));

		PartDefinition wing_2_R = partdefinition.addOrReplaceChild("wing_2_R",
				CubeListBuilder.create().texOffs(150, 50).addBox(-1.0F, -1.0F, 0.0F, 1.0F, 23.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-20.0F, 3.0F, -10.0F, -0.5235988F, 0.0349066F, 0.4712389F));

		PartDefinition leg_1_L = partdefinition.addOrReplaceChild("leg_1_L",
				CubeListBuilder.create().texOffs(0, 104).addBox(0.0F, -3.0F, -4.0F, 3.0F, 15.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 5.0F, 10.0F, -0.6108652F, 0.0F, -0.3316126F));

		PartDefinition leg_1_R = partdefinition.addOrReplaceChild("leg_1_R",
				CubeListBuilder.create().texOffs(0, 149).addBox(-3.0F, -3.0F, -4.0F, 3.0F, 15.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 5.0F, 10.0F, -0.6108652F, 0.0F, 0.3316126F));

		PartDefinition leg_2_L = partdefinition.addOrReplaceChild("leg_2_L",
				CubeListBuilder.create().texOffs(21, 108).addBox(1.0F, 0.0F, -3.0F, 2.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 13.0F, 6.0F, 0.6108652F, 0.0F, -0.1745329F));

		PartDefinition leg_2_R = partdefinition.addOrReplaceChild("leg_2_R",
				CubeListBuilder.create().texOffs(21, 108).addBox(-2.0F, 0.0F, -3.0F, 2.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 13.0F, 6.0F, 0.6108652F, 0.0F, 0.1745329F));

		PartDefinition footL = partdefinition.addOrReplaceChild("footL",
				CubeListBuilder.create().texOffs(50, 29).addBox(-2.0F, -1.0F, -8.0F, 4.0F, 2.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(12.0F, 24.0F, 11.0F));

		PartDefinition footR = partdefinition.addOrReplaceChild("footR",
				CubeListBuilder.create().texOffs(50, 29).addBox(-1.0F, 1.0F, -8.0F, 4.0F, 2.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(-14.0F, 22.0F, 11.0F));

		PartDefinition wing_3_L = partdefinition.addOrReplaceChild("wing_3_L",
				CubeListBuilder.create().texOffs(0, 0).addBox(-7.5F, 0.0F, -5.0F, 16.0F, 1.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 0.0F, 12.0F, -0.4886922F, -0.5235988F, 0.4014257F));

		PartDefinition wing_3_R = partdefinition.addOrReplaceChild("wing_3_R",
				CubeListBuilder.create().texOffs(150, 0).addBox(-8.5F, 0.0F, -5.0F, 16.0F, 1.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 0.0F, 12.0F, -0.4886922F, 0.5235988F, -0.4014257F));

		PartDefinition wing_4_L = partdefinition.addOrReplaceChild("wing_4_L",
				CubeListBuilder.create().texOffs(8, 117).addBox(-1.5F, -0.5F, -2.0F, 3.0F, 1.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 6.0F, 24.0F, -0.6283185F, -0.0174533F, 0.0F));

		PartDefinition wing_4_R = partdefinition.addOrReplaceChild("wing_4_R",
				CubeListBuilder.create().texOffs(8, 117).addBox(-1.5F, -0.5F, -2.0F, 3.0F, 1.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 6.0F, 24.0F, -0.6283185F, 0.0174533F, 0.0F));

		PartDefinition claw_L = partdefinition.addOrReplaceChild("claw_L",
				CubeListBuilder.create().texOffs(0, 129).addBox(0.0F, -1.0F, -9.0F, 1.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(30.0F, 23.0F, -20.0F, 0.0F, 0.1570796F, 0.0F));

		PartDefinition claw_R = partdefinition.addOrReplaceChild("claw_R",
				CubeListBuilder.create().texOffs(0, 129).addBox(0.0F, -1.0F, -9.0F, 1.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-31.0F, 23.0F, -20.0F, 0.0F, -0.1570796F, 0.0F));

		PartDefinition claw_L2 = partdefinition.addOrReplaceChild("claw_L2",
				CubeListBuilder.create().texOffs(18, 38).addBox(0.0F, -2.5F, -6.0F, 1.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-30.0F, 23.0F, -28.0F, 0.5061455F, -0.2792527F, 0.0F));

		PartDefinition claw_R_2 = partdefinition.addOrReplaceChild("claw_R_2",
				CubeListBuilder.create().texOffs(18, 38).addBox(-1.0F, -2.5F, -6.0F, 1.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(30.0F, 23.0F, -28.0F, 0.5061455F, 0.2792527F, 0.0F));

		PartDefinition wing_5_L = partdefinition.addOrReplaceChild("wing_5_L",
				CubeListBuilder.create().texOffs(46, 10).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 8.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(31.0F, 21.0F, -19.0F, 0.6806784F, 0.0523599F, -0.2792527F));

		PartDefinition wing_6_L = partdefinition.addOrReplaceChild("wing_6_L",
				CubeListBuilder.create().texOffs(46, 10).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 8.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(31.0F, 21.0F, -19.0F, 0.4537856F, 0.2443461F, -0.3665191F));

		PartDefinition wing_7_L = partdefinition.addOrReplaceChild("wing_7_L",
				CubeListBuilder.create().texOffs(46, 10).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 8.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-30.0F, 21.0F, -19.0F, 0.1396263F, -0.3316126F, 0.4014257F));

		PartDefinition wing_5_R = partdefinition.addOrReplaceChild("wing_5_R",
				CubeListBuilder.create().texOffs(46, 10).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 8.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-30.0F, 21.0F, -19.0F, 0.6806784F, -0.0523599F, 0.2792527F));

		PartDefinition wing_6_R = partdefinition.addOrReplaceChild("wing_6_R",
				CubeListBuilder.create().texOffs(46, 10).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 8.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-30.0F, 21.0F, -19.0F, 0.4537856F, -0.2443461F, 0.3665191F));

		PartDefinition wing_7_R = partdefinition.addOrReplaceChild("wing_7_R",
				CubeListBuilder.create().texOffs(46, 10).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 8.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(31.0F, 21.0F, -19.0F, 0.1396263F, 0.3316126F, -0.4014257F));

		PartDefinition fchest = partdefinition.addOrReplaceChild("fchest",
				CubeListBuilder.create().texOffs(80, 0).addBox(-8.0F, -9.5F, -9.5F, 16.0F, 19.0F, 19.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, -7.0F, -0.4363323F, 0.0F, 0.0F));

		PartDefinition fneck_1 = partdefinition.addOrReplaceChild("fneck_1",
				CubeListBuilder.create().texOffs(106, 68).addBox(-5.5F, -7.0F, -9.0F, 11.0F, 14.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -6.0F, -13.0F, -0.8726646F, 0.0F, 0.0F));

		PartDefinition fneck_2 = partdefinition.addOrReplaceChild("fneck_2",
				CubeListBuilder.create().texOffs(71, 69).addBox(-4.0F, -5.0F, -8.0F, 8.0F, 10.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -12.0F, -17.0F, -1.064651F, 0.0F, 0.0F));

		PartDefinition fneck_3 = partdefinition.addOrReplaceChild("fneck_3",
				CubeListBuilder.create().texOffs(102, 94).addBox(-3.0F, -4.0F, -17.0F, 6.0F, 8.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -19.0F, -21.0F, -1.029744F, 0.0F, 0.0F));

		PartDefinition fabdomen = partdefinition.addOrReplaceChild("fabdomen",
				CubeListBuilder.create().texOffs(96, 39).addBox(-5.0F, -2.0F, 1.0F, 10.0F, 11.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -5.0F, 4.0F, -0.6457718F, 0.0F, 0.0F));

		PartDefinition fhead = partdefinition.addOrReplaceChild("fhead",
				CubeListBuilder.create().texOffs(61, 49).addBox(-4.0F, -2.0F, -4.0F, 8.0F, 8.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, -1.413717F, 0.0F, 0.0F));

		PartDefinition fupper_jaw = partdefinition.addOrReplaceChild("fupper_jaw",
				CubeListBuilder.create().texOffs(83, 89).addBox(-3.0F, 4.0F, -4.0F, 6.0F, 13.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, -1.37881F, 0.0F, 0.0F));

		PartDefinition fbottom_jaw = partdefinition.addOrReplaceChild("fbottom_jaw",
				CubeListBuilder.create().texOffs(85, 108).addBox(-2.5F, -1.0F, -1.5F, 5.0F, 12.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -28.0F, -34.0F, -1.413717F, 0.0F, 0.0F));

		PartDefinition fchest_ridge = partdefinition.addOrReplaceChild("fchest_ridge",
				CubeListBuilder.create().texOffs(113, 129).addBox(-2.0F, 7.0F, -3.0F, 4.0F, 3.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -2.0F, -7.0F, -0.6283185F, 0.0F, 0.0F));

		PartDefinition fupper_sail_1 = partdefinition.addOrReplaceChild("fupper_sail_1",
				CubeListBuilder.create().texOffs(76, 110).addBox(-1.0F, -17.0F, -16.0F, 2.0F, 14.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.2443461F, 0.0F, 0.0F));

		PartDefinition fupper_sail2_ = partdefinition.addOrReplaceChild("fupper_sail2_",
				CubeListBuilder.create().texOffs(63, 110).addBox(-0.5F, -15.0F, -16.0F, 1.0F, 12.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.1396263F, 0.0F, 0.0F));

		PartDefinition fupper_sail3 = partdefinition.addOrReplaceChild("fupper_sail3",
				CubeListBuilder.create().texOffs(0, 82).addBox(0.0F, -1.5F, -18.0F, 0.0F, 9.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, -0.7504916F, 0.0F, 0.0F));

		PartDefinition flower_sail1 = partdefinition.addOrReplaceChild("flower_sail1",
				CubeListBuilder.create().texOffs(0, 2).addBox(-1.0F, 0.0F, -10.0F, 2.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -28.0F, -34.0F, 0.1919862F, 0.0F, 0.0F));

		PartDefinition flower_sail2 = partdefinition.addOrReplaceChild("flower_sail2",
				CubeListBuilder.create().texOffs(52, 94).addBox(-0.5F, 0.5F, -9.0F, 1.0F, 9.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -28.0F, -34.0F, 0.296706F, 0.0F, 0.0F));

		PartDefinition flower_sail_3 = partdefinition.addOrReplaceChild("flower_sail_3",
				CubeListBuilder.create().texOffs(66, 90).addBox(0.0F, 1.5F, -4.0F, 0.0F, 9.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -28.0F, -34.0F, -0.4886922F, 0.0F, 0.0F));

		PartDefinition feye_ridge_L = partdefinition.addOrReplaceChild("feye_ridge_L",
				CubeListBuilder.create().texOffs(0, 68).addBox(0.0F, -4.0F, -5.0F, 5.0F, 2.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.2094395F, 0.5585054F, 0.2268928F));

		PartDefinition feye_ridge_R = partdefinition.addOrReplaceChild("feye_ridge_R",
				CubeListBuilder.create().texOffs(0, 68).addBox(-5.0F, -4.0F, -5.0F, 5.0F, 2.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.2094395F, -0.5585054F, -0.2268928F));

		PartDefinition fanntena_1_L = partdefinition.addOrReplaceChild("fanntena_1_L",
				CubeListBuilder.create().texOffs(0, 40).addBox(3.0F, -4.1999998F, 5.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.2443461F, 0.3665191F, 0.2268928F));

		PartDefinition fanntena_1_R = partdefinition.addOrReplaceChild("fanntena_1_R",
				CubeListBuilder.create().texOffs(0, 40).addBox(-5.0F, -4.1999998F, 5.0F, 2.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.2443461F, -0.3665191F, -0.2268928F));

		PartDefinition fanntena_2_L = partdefinition.addOrReplaceChild("fanntena_2_L",
				CubeListBuilder.create().texOffs(46, 91).addBox(5.0F, -6.0F, 7.0F, 1.0F, 1.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.0698132F, 0.1396263F, 0.2268928F));

		PartDefinition fanntena_2_R = partdefinition.addOrReplaceChild("fanntena_2_R",
				CubeListBuilder.create().texOffs(46, 91).addBox(-6.0F, -6.0F, 7.0F, 1.0F, 1.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -32.0F, -29.0F, 0.0698132F, -0.1396263F, -0.2268928F));

		PartDefinition farm_1_L = partdefinition.addOrReplaceChild("farm_1_L",
				CubeListBuilder.create().texOffs(77, 150).addBox(0.0F, -1.0F, -1.0F, 3.0F, 18.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -8.0F, -10.0F, -0.0698132F, 0.0F, -0.7679449F));

		PartDefinition farm_2_L = partdefinition.addOrReplaceChild("farm_2_L",
				CubeListBuilder.create().texOffs(102, 150).addBox(-0.5F, 0.0F, -1.0F, 2.0F, 24.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(20.0F, 3.0F, -10.0F, -0.4712389F, 0.0F, -0.4886922F));

		PartDefinition fwing_1_L = partdefinition.addOrReplaceChild("fwing_1_L",
				CubeListBuilder.create().texOffs(0, 33).addBox(1.5F, -1.0F, 3.0F, 1.0F, 19.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -8.0F, -10.0F, -0.1745329F, -0.1919862F, -0.7504916F));

		PartDefinition fwing_2_L = partdefinition.addOrReplaceChild("fwing_2_L",
				CubeListBuilder.create().texOffs(33, 50).addBox(0.0F, -1.0F, 1.0F, 1.0F, 23.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(20.0F, 3.0F, -10.0F, -0.5235988F, -0.0349066F, -0.4712389F));

		PartDefinition farm_1_R = partdefinition.addOrReplaceChild("farm_1_R",
				CubeListBuilder.create().texOffs(77, 127).addBox(-3.0F, -1.0F, -1.0F, 3.0F, 18.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -8.0F, -10.0F, -0.0698132F, 0.0F, 0.7679449F));

		PartDefinition farm_2_R = partdefinition.addOrReplaceChild("farm_2_R",
				CubeListBuilder.create().texOffs(102, 123).addBox(-1.5F, 0.0F, -1.0F, 2.0F, 24.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-20.0F, 3.0F, -10.0F, -0.4712389F, 0.0F, 0.4886922F));

		PartDefinition fwing_1_R = partdefinition.addOrReplaceChild("fwing_1_R",
				CubeListBuilder.create().texOffs(24, 150).addBox(-2.5F, -1.0F, 3.0F, 1.0F, 19.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -8.0F, -10.0F, -0.1745329F, 0.1919862F, 0.7504916F));

		PartDefinition fwing_2_R = partdefinition.addOrReplaceChild("fwing_2_R",
				CubeListBuilder.create().texOffs(150, 50).addBox(-1.0F, -1.0F, 0.0F, 1.0F, 23.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-20.0F, 3.0F, -10.0F, -0.5235988F, 0.0349066F, 0.4712389F));

		PartDefinition fleg_1_L = partdefinition.addOrReplaceChild("fleg_1_L",
				CubeListBuilder.create().texOffs(0, 104).addBox(0.0F, -3.0F, -4.0F, 3.0F, 15.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, 5.0F, 10.0F, -0.6108652F, 0.0F, -0.3316126F));

		PartDefinition fleg_1_R = partdefinition.addOrReplaceChild("fleg_1_R",
				CubeListBuilder.create().texOffs(0, 149).addBox(-3.0F, -3.0F, -4.0F, 3.0F, 15.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 5.0F, 10.0F, -0.6108652F, 0.0F, 0.3316126F));

		PartDefinition fleg_2_L = partdefinition.addOrReplaceChild("fleg_2_L",
				CubeListBuilder.create().texOffs(21, 108).addBox(1.0F, 0.0F, -3.0F, 2.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, 13.0F, 6.0F, 0.6108652F, 0.0F, -0.1745329F));

		PartDefinition fleg_2_R = partdefinition.addOrReplaceChild("fleg_2_R",
				CubeListBuilder.create().texOffs(21, 108).addBox(-2.0F, 0.0F, -3.0F, 2.0F, 14.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 13.0F, 6.0F, 0.6108652F, 0.0F, 0.1745329F));

		PartDefinition ffootL = partdefinition.addOrReplaceChild("ffootL",
				CubeListBuilder.create().texOffs(50, 29).addBox(-2.0F, -1.0F, -8.0F, 4.0F, 2.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(12.0F, 24.0F, 11.0F));

		PartDefinition ffootR = partdefinition.addOrReplaceChild("ffootR",
				CubeListBuilder.create().texOffs(50, 29).addBox(-1.0F, 1.0F, -8.0F, 4.0F, 2.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(-14.0F, 22.0F, 11.0F));

		PartDefinition fwing_3_L = partdefinition.addOrReplaceChild("fwing_3_L",
				CubeListBuilder.create().texOffs(0, 0).addBox(-7.5F, 0.0F, -5.0F, 16.0F, 1.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, 0.0F, 12.0F, -0.4886922F, -0.5235988F, 0.4014257F));

		PartDefinition fwing_3_R = partdefinition.addOrReplaceChild("fwing_3_R",
				CubeListBuilder.create().texOffs(150, 0).addBox(-8.5F, 0.0F, -5.0F, 16.0F, 1.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 0.0F, 12.0F, -0.4886922F, 0.5235988F, -0.4014257F));

		PartDefinition fwing_4_L = partdefinition.addOrReplaceChild("fwing_4_L",
				CubeListBuilder.create().texOffs(8, 117).addBox(-1.5F, -0.5F, -2.0F, 3.0F, 1.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 6.0F, 24.0F, -0.6283185F, -0.0174533F, 0.0F));

		PartDefinition fwing_4_R = partdefinition.addOrReplaceChild("fwing_4_R",
				CubeListBuilder.create().texOffs(8, 117).addBox(-1.5F, -0.5F, -2.0F, 3.0F, 1.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 6.0F, 24.0F, -0.6283185F, 0.0174533F, 0.0F));

		PartDefinition fclaw_L = partdefinition.addOrReplaceChild("fclaw_L",
				CubeListBuilder.create().texOffs(0, 129).addBox(0.0F, -1.0F, -9.0F, 1.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(30.0F, 23.0F, -20.0F, 0.0F, 0.1570796F, 0.0F));

		PartDefinition fclaw_R = partdefinition.addOrReplaceChild("fclaw_R",
				CubeListBuilder.create().texOffs(0, 129).addBox(0.0F, -1.0F, -9.0F, 1.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-31.0F, 23.0F, -20.0F, 0.0F, -0.1570796F, 0.0F));

		PartDefinition fclaw_L2 = partdefinition.addOrReplaceChild("fclaw_L2",
				CubeListBuilder.create().texOffs(18, 38).addBox(0.0F, -2.5F, -6.0F, 1.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-30.0F, 23.0F, -28.0F, 0.5061455F, -0.2792527F, 0.0F));

		PartDefinition fclaw_R_2 = partdefinition.addOrReplaceChild("fclaw_R_2",
				CubeListBuilder.create().texOffs(18, 38).addBox(-1.0F, -2.5F, -6.0F, 1.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(30.0F, 23.0F, -28.0F, 0.5061455F, 0.2792527F, 0.0F));

		PartDefinition fwing_5_L = partdefinition.addOrReplaceChild("fwing_5_L",
				CubeListBuilder.create().texOffs(46, 10).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 8.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(31.0F, 21.0F, -19.0F, 0.6806784F, 0.0523599F, -0.2792527F));

		PartDefinition fwing_6_L = partdefinition.addOrReplaceChild("fwing_6_L",
				CubeListBuilder.create().texOffs(46, 10).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 8.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(31.0F, 21.0F, -19.0F, 0.4537856F, 0.2443461F, -0.3665191F));

		PartDefinition fwing_7_L = partdefinition.addOrReplaceChild("fwing_7_L",
				CubeListBuilder.create().texOffs(46, 10).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 8.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-30.0F, 21.0F, -19.0F, 0.1396263F, -0.3316126F, 0.4014257F));

		PartDefinition fwing_5_R = partdefinition.addOrReplaceChild("fwing_5_R",
				CubeListBuilder.create().texOffs(46, 10).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 8.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-30.0F, 21.0F, -19.0F, 0.6806784F, -0.0523599F, 0.2792527F));

		PartDefinition fwing_6_R = partdefinition.addOrReplaceChild("fwing_6_R",
				CubeListBuilder.create().texOffs(46, 10).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 8.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-30.0F, 21.0F, -19.0F, 0.4537856F, -0.2443461F, 0.3665191F));

		PartDefinition fwing_7_R = partdefinition.addOrReplaceChild("fwing_7_R",
				CubeListBuilder.create().texOffs(46, 10).addBox(-1.0F, -3.0F, -1.0F, 1.0F, 8.0F, 31.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(31.0F, 21.0F, -19.0F, 0.1396263F, 0.3316126F, -0.4014257F));

		return LayerDefinition.create(meshdefinition, 256, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedLeonModelAnimation.ConvertedLeonModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedLeonModelAnimation.ConvertedLeonModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.chest.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck_2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.neck_3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.abdomen.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upper_jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bottom_jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.chest_ridge.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upper_sail_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upper_sail2_.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upper_sail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lower_sail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lower_sail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lower_sail_3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye_ridge_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye_ridge_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.anntena_1_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.anntena_1_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.anntena_2_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.anntena_2_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm_1_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm_2_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_1_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_2_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm_1_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm_2_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_1_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_2_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_1_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_1_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_2_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg_2_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.footL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.footR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_3_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_3_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_4_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_4_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.claw_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.claw_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.claw_L2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.claw_R_2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_5_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_6_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_7_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_5_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_6_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.wing_7_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fchest.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fneck_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fneck_2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fneck_3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fabdomen.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fhead.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fupper_jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbottom_jaw.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fchest_ridge.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fupper_sail_1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fupper_sail2_.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fupper_sail3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flower_sail1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flower_sail2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.flower_sail_3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.feye_ridge_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.feye_ridge_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanntena_1_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanntena_1_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanntena_2_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fanntena_2_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.farm_1_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.farm_2_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_1_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_2_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.farm_1_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.farm_2_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_1_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_2_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fleg_1_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fleg_1_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fleg_2_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fleg_2_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ffootL.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.ffootR.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_3_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_3_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_4_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_4_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fclaw_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fclaw_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fclaw_L2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fclaw_R_2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_5_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_6_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_7_L.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_5_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_6_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fwing_7_R.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
