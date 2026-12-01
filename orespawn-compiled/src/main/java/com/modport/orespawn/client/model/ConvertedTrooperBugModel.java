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

public class ConvertedTrooperBugModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_trooper_bug_model"), "main");
	private final ModelPart legintersection;
	private final ModelPart legintersectionb;
	private final ModelPart leg1start;
	private final ModelPart leg1shoulder;
	private final ModelPart leg1shoulderpart2;
	private final ModelPart leg1part1;
	private final ModelPart leg1part1b;
	private final ModelPart leg1elbow;
	private final ModelPart leg1part2;
	private final ModelPart leg1part2b;
	private final ModelPart leg1part2c;
	private final ModelPart leg1part3;
	private final ModelPart leg1part3b;
	private final ModelPart leg1part3c;
	private final ModelPart leg1part3d;
	private final ModelPart leg2start;
	private final ModelPart leg2shoulder;
	private final ModelPart leg2shoulderpart2;
	private final ModelPart leg2part1;
	private final ModelPart leg2part1b;
	private final ModelPart leg2elbow;
	private final ModelPart leg2part2;
	private final ModelPart leg2part2b;
	private final ModelPart leg2part2c;
	private final ModelPart leg2part3;
	private final ModelPart leg2part3b;
	private final ModelPart leg2part3c;
	private final ModelPart leg2part3d;
	private final ModelPart leg3start;
	private final ModelPart leg3shoulder;
	private final ModelPart leg3shoulderpart2;
	private final ModelPart leg3part1;
	private final ModelPart leg3part1b;
	private final ModelPart leg3elbow;
	private final ModelPart leg3part2;
	private final ModelPart leg3part2b;
	private final ModelPart leg3part2c;
	private final ModelPart leg3part3;
	private final ModelPart leg3part3b;
	private final ModelPart leg3part3c;
	private final ModelPart leg3part3d;
	private final ModelPart leg4start;
	private final ModelPart leg4shoulder;
	private final ModelPart leg4shoulderpart2;
	private final ModelPart leg4part1;
	private final ModelPart leg4part1b;
	private final ModelPart leg4elbow;
	private final ModelPart leg4part2;
	private final ModelPart leg4part2b;
	private final ModelPart leg4part2c;
	private final ModelPart leg4part3;
	private final ModelPart leg4part3b;
	private final ModelPart leg4part3c;
	private final ModelPart leg4part3d;
	private final ModelPart jawbase;
	private final ModelPart jawbase2;
	private final ModelPart jawbase3;
	private final ModelPart jawbase4;
	private final ModelPart jawbase5;
	private final ModelPart jawbase6;
	private final ModelPart jawbase7;
	private final ModelPart jawbase8;
	private final ModelPart jawbase9;
	private final ModelPart jawleft;
	private final ModelPart jawright;
	private final ModelPart jawend;
	private final ModelPart headstart;
	private final ModelPart headbase;
	private final ModelPart headbase2;
	private final ModelPart headbase3;
	private final ModelPart headbase4;
	private final ModelPart headbase5;
	private final ModelPart headbase6;
	private final ModelPart headbase7;
	private final ModelPart headbase8;
	private final ModelPart headbase9;
	private final ModelPart headbase10;
	private final ModelPart headleftridge;
	private final ModelPart headrightridge;
	private final ModelPart antenna1;
	private final ModelPart antenna1part2;
	private final ModelPart antenna2;
	private final ModelPart antenna2part2;
	private final ModelPart eyebase1;
	private final ModelPart eye1;
	private final ModelPart eyebase2;
	private final ModelPart eye2;
	private final ModelPart arm1start;
	private final ModelPart arm1part1;
	private final ModelPart arm1part2;
	private final ModelPart arm1part2b;
	private final ModelPart arm1part2c;
	private final ModelPart arm1part3;
	private final ModelPart arm1part3b;
	private final ModelPart arm2start;
	private final ModelPart arm2part1;
	private final ModelPart arm2part2;
	private final ModelPart arm2part2b;
	private final ModelPart arm2part2c;
	private final ModelPart arm2part3;
	private final ModelPart arm2part3b;
	private final ModelPart innermouth;
	private final ModelPart innermouth2;
	private final ModelPart tooth1;
	private final ModelPart tooth2;
	private final ModelPart tooth3;
	private final ModelPart tooth4;
	private final ModelPart tooth5;
	private final ModelPart tooth6;
	private final ModelPart mouthedge1;
	private final ModelPart mouthedge2;
	private final ModelPart mouthedge3;
	private final ModelPart mouthedge4;
	private final ModelPart arm3start;
	private final ModelPart arm3part1;
	private final ModelPart arm3part1b;
	private final ModelPart arm3part1c;
	private final ModelPart arm4start;
	private final ModelPart arm4part1;
	private final ModelPart arm4part1b;
	private final ModelPart arm4part1c;
	private final ModelPart tongue;
	private final ModelPart tonguepart2;
	private final ModelPart upperjawridgeleft;
	private final ModelPart upperjawridgeright;
	private final ModelPart upperjawbaseleft;
	private final ModelPart upperjawbaseright;
	private final ModelPart upperjawbase;
	private final ModelPart upperjawbase2;
	private final ModelPart upperjawbase3;
	private final ModelPart upperjawbase4;
	private final ModelPart upperjawend;
	private final ModelPart upperjawleftend;
	private final ModelPart upperjawrightend;

	public ConvertedTrooperBugModel(ModelPart root) {
		this.root = root;
		this.legintersection = root.getChild("legintersection");
		this.legintersectionb = root.getChild("legintersectionb");
		this.leg1start = root.getChild("leg1start");
		this.leg1shoulder = root.getChild("leg1shoulder");
		this.leg1shoulderpart2 = root.getChild("leg1shoulderpart2");
		this.leg1part1 = root.getChild("leg1part1");
		this.leg1part1b = root.getChild("leg1part1b");
		this.leg1elbow = root.getChild("leg1elbow");
		this.leg1part2 = root.getChild("leg1part2");
		this.leg1part2b = root.getChild("leg1part2b");
		this.leg1part2c = root.getChild("leg1part2c");
		this.leg1part3 = root.getChild("leg1part3");
		this.leg1part3b = root.getChild("leg1part3b");
		this.leg1part3c = root.getChild("leg1part3c");
		this.leg1part3d = root.getChild("leg1part3d");
		this.leg2start = root.getChild("leg2start");
		this.leg2shoulder = root.getChild("leg2shoulder");
		this.leg2shoulderpart2 = root.getChild("leg2shoulderpart2");
		this.leg2part1 = root.getChild("leg2part1");
		this.leg2part1b = root.getChild("leg2part1b");
		this.leg2elbow = root.getChild("leg2elbow");
		this.leg2part2 = root.getChild("leg2part2");
		this.leg2part2b = root.getChild("leg2part2b");
		this.leg2part2c = root.getChild("leg2part2c");
		this.leg2part3 = root.getChild("leg2part3");
		this.leg2part3b = root.getChild("leg2part3b");
		this.leg2part3c = root.getChild("leg2part3c");
		this.leg2part3d = root.getChild("leg2part3d");
		this.leg3start = root.getChild("leg3start");
		this.leg3shoulder = root.getChild("leg3shoulder");
		this.leg3shoulderpart2 = root.getChild("leg3shoulderpart2");
		this.leg3part1 = root.getChild("leg3part1");
		this.leg3part1b = root.getChild("leg3part1b");
		this.leg3elbow = root.getChild("leg3elbow");
		this.leg3part2 = root.getChild("leg3part2");
		this.leg3part2b = root.getChild("leg3part2b");
		this.leg3part2c = root.getChild("leg3part2c");
		this.leg3part3 = root.getChild("leg3part3");
		this.leg3part3b = root.getChild("leg3part3b");
		this.leg3part3c = root.getChild("leg3part3c");
		this.leg3part3d = root.getChild("leg3part3d");
		this.leg4start = root.getChild("leg4start");
		this.leg4shoulder = root.getChild("leg4shoulder");
		this.leg4shoulderpart2 = root.getChild("leg4shoulderpart2");
		this.leg4part1 = root.getChild("leg4part1");
		this.leg4part1b = root.getChild("leg4part1b");
		this.leg4elbow = root.getChild("leg4elbow");
		this.leg4part2 = root.getChild("leg4part2");
		this.leg4part2b = root.getChild("leg4part2b");
		this.leg4part2c = root.getChild("leg4part2c");
		this.leg4part3 = root.getChild("leg4part3");
		this.leg4part3b = root.getChild("leg4part3b");
		this.leg4part3c = root.getChild("leg4part3c");
		this.leg4part3d = root.getChild("leg4part3d");
		this.jawbase = root.getChild("jawbase");
		this.jawbase2 = root.getChild("jawbase2");
		this.jawbase3 = root.getChild("jawbase3");
		this.jawbase4 = root.getChild("jawbase4");
		this.jawbase5 = root.getChild("jawbase5");
		this.jawbase6 = root.getChild("jawbase6");
		this.jawbase7 = root.getChild("jawbase7");
		this.jawbase8 = root.getChild("jawbase8");
		this.jawbase9 = root.getChild("jawbase9");
		this.jawleft = root.getChild("jawleft");
		this.jawright = root.getChild("jawright");
		this.jawend = root.getChild("jawend");
		this.headstart = root.getChild("headstart");
		this.headbase = root.getChild("headbase");
		this.headbase2 = root.getChild("headbase2");
		this.headbase3 = root.getChild("headbase3");
		this.headbase4 = root.getChild("headbase4");
		this.headbase5 = root.getChild("headbase5");
		this.headbase6 = root.getChild("headbase6");
		this.headbase7 = root.getChild("headbase7");
		this.headbase8 = root.getChild("headbase8");
		this.headbase9 = root.getChild("headbase9");
		this.headbase10 = root.getChild("headbase10");
		this.headleftridge = root.getChild("headleftridge");
		this.headrightridge = root.getChild("headrightridge");
		this.antenna1 = root.getChild("antenna1");
		this.antenna1part2 = root.getChild("antenna1part2");
		this.antenna2 = root.getChild("antenna2");
		this.antenna2part2 = root.getChild("antenna2part2");
		this.eyebase1 = root.getChild("eyebase1");
		this.eye1 = root.getChild("eye1");
		this.eyebase2 = root.getChild("eyebase2");
		this.eye2 = root.getChild("eye2");
		this.arm1start = root.getChild("arm1start");
		this.arm1part1 = root.getChild("arm1part1");
		this.arm1part2 = root.getChild("arm1part2");
		this.arm1part2b = root.getChild("arm1part2b");
		this.arm1part2c = root.getChild("arm1part2c");
		this.arm1part3 = root.getChild("arm1part3");
		this.arm1part3b = root.getChild("arm1part3b");
		this.arm2start = root.getChild("arm2start");
		this.arm2part1 = root.getChild("arm2part1");
		this.arm2part2 = root.getChild("arm2part2");
		this.arm2part2b = root.getChild("arm2part2b");
		this.arm2part2c = root.getChild("arm2part2c");
		this.arm2part3 = root.getChild("arm2part3");
		this.arm2part3b = root.getChild("arm2part3b");
		this.innermouth = root.getChild("innermouth");
		this.innermouth2 = root.getChild("innermouth2");
		this.tooth1 = root.getChild("tooth1");
		this.tooth2 = root.getChild("tooth2");
		this.tooth3 = root.getChild("tooth3");
		this.tooth4 = root.getChild("tooth4");
		this.tooth5 = root.getChild("tooth5");
		this.tooth6 = root.getChild("tooth6");
		this.mouthedge1 = root.getChild("mouthedge1");
		this.mouthedge2 = root.getChild("mouthedge2");
		this.mouthedge3 = root.getChild("mouthedge3");
		this.mouthedge4 = root.getChild("mouthedge4");
		this.arm3start = root.getChild("arm3start");
		this.arm3part1 = root.getChild("arm3part1");
		this.arm3part1b = root.getChild("arm3part1b");
		this.arm3part1c = root.getChild("arm3part1c");
		this.arm4start = root.getChild("arm4start");
		this.arm4part1 = root.getChild("arm4part1");
		this.arm4part1b = root.getChild("arm4part1b");
		this.arm4part1c = root.getChild("arm4part1c");
		this.tongue = root.getChild("tongue");
		this.tonguepart2 = root.getChild("tonguepart2");
		this.upperjawridgeleft = root.getChild("upperjawridgeleft");
		this.upperjawridgeright = root.getChild("upperjawridgeright");
		this.upperjawbaseleft = root.getChild("upperjawbaseleft");
		this.upperjawbaseright = root.getChild("upperjawbaseright");
		this.upperjawbase = root.getChild("upperjawbase");
		this.upperjawbase2 = root.getChild("upperjawbase2");
		this.upperjawbase3 = root.getChild("upperjawbase3");
		this.upperjawbase4 = root.getChild("upperjawbase4");
		this.upperjawend = root.getChild("upperjawend");
		this.upperjawleftend = root.getChild("upperjawleftend");
		this.upperjawrightend = root.getChild("upperjawrightend");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition legintersection = partdefinition.addOrReplaceChild("legintersection",
				CubeListBuilder.create().texOffs(0, 0).addBox(-9.0F, -2.0F, -9.0F, 18.0F, 4.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, 0.0F));

		PartDefinition legintersectionb = partdefinition.addOrReplaceChild("legintersectionb",
				CubeListBuilder.create().texOffs(0, 156).addBox(-9.0F, -2.0F, -16.0F, 18.0F, 4.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, 7.0F, 0.2230717F, 0.0F, 0.0F));

		PartDefinition leg1start = partdefinition.addOrReplaceChild("leg1start",
				CubeListBuilder.create().texOffs(55, 0).addBox(-3.0F, -2.5F, -4.0F, 6.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 0.0F, -7.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition leg1shoulder = partdefinition.addOrReplaceChild("leg1shoulder",
				CubeListBuilder.create().texOffs(77, 0).addBox(-2.5F, -4.5F, -6.0F, 5.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 0.0F, -10.0F, -0.5576792F, 0.7853982F, 0.0F));

		PartDefinition leg1shoulderpart2 = partdefinition.addOrReplaceChild("leg1shoulderpart2",
				CubeListBuilder.create().texOffs(70, 18).addBox(-1.5F, -2.5F, -11.0F, 3.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 0.0F, -10.0F, -0.4089647F, 0.7853982F, 0.0F));

		PartDefinition leg1part1 = partdefinition.addOrReplaceChild("leg1part1",
				CubeListBuilder.create().texOffs(68, 17).addBox(-2.0F, -2.5F, -23.0F, 4.0F, 3.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, -5.0F, -17.0F, 1.115358F, 0.7853982F, 0.0F));

		PartDefinition leg1part1b = partdefinition.addOrReplaceChild("leg1part1b",
				CubeListBuilder.create().texOffs(19, 23).addBox(-1.5F, 0.5F, -23.0F, 3.0F, 3.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, -5.0F, -17.0F, 1.07818F, 0.7853982F, 0.0F));

		PartDefinition leg1elbow = partdefinition.addOrReplaceChild("leg1elbow",
				CubeListBuilder.create().texOffs(68, 28).addBox(-1.5F, -5.5F, -22.0F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, -5.0F, -17.0F, 1.115358F, 0.7853982F, 0.0F));

		PartDefinition leg1part2 = partdefinition.addOrReplaceChild("leg1part2",
				CubeListBuilder.create().texOffs(48, 47).addBox(-3.0F, -2.5F, -2.0F, 6.0F, 4.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-27.0F, 12.0F, -27.0F, 1.784573F, 0.7853982F, 0.0F));

		PartDefinition leg1part2b = partdefinition.addOrReplaceChild("leg1part2b",
				CubeListBuilder.create().texOffs(3, 53).addBox(-2.5F, -2.5F, -2.0F, 5.0F, 4.0F, 33.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-27.0F, 12.0F, -27.0F, 1.747395F, 0.7853982F, 0.0F));

		PartDefinition leg1part2c = partdefinition.addOrReplaceChild("leg1part2c",
				CubeListBuilder.create().texOffs(48, 86).addBox(-2.0F, -2.5F, -2.0F, 4.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-27.0F, 12.0F, -27.0F, 1.710216F, 0.7853982F, 0.0F));

		PartDefinition leg1part3 = partdefinition.addOrReplaceChild("leg1part3",
				CubeListBuilder.create().texOffs(0, 91).addBox(-1.5F, -2.5F, -17.0F, 3.0F, 4.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-32.0F, -17.0F, -32.0F, 1.189716F, 0.7853982F, 0.0F));

		PartDefinition leg1part3b = partdefinition.addOrReplaceChild("leg1part3b",
				CubeListBuilder.create().texOffs(15, 30).addBox(-1.0F, -1.5F, -27.0F, 2.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-32.0F, -17.0F, -32.0F, 1.189716F, 0.7853982F, 0.0F));

		PartDefinition leg1part3c = partdefinition.addOrReplaceChild("leg1part3c",
				CubeListBuilder.create().texOffs(47, 23).addBox(-0.5F, -0.5F, -34.0F, 1.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-32.0F, -17.0F, -32.0F, 1.189716F, 0.7853982F, 0.0F));

		PartDefinition leg1part3d = partdefinition.addOrReplaceChild("leg1part3d",
				CubeListBuilder.create().texOffs(0, 23).addBox(-0.5F, 0.5F, -44.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-32.0F, -17.0F, -32.0F, 1.189716F, 0.7853982F, 0.0F));

		PartDefinition leg2start = partdefinition.addOrReplaceChild("leg2start",
				CubeListBuilder.create().texOffs(55, 0).addBox(-3.0F, -2.5F, -4.0F, 6.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 0.0F, -7.0F, 0.0F, -0.7853982F, 0.0F));

		PartDefinition leg2shoulder = partdefinition.addOrReplaceChild("leg2shoulder",
				CubeListBuilder.create().texOffs(77, 0).addBox(-2.5F, -4.5F, -6.0F, 5.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 0.0F, -10.0F, -0.5576792F, -0.7853982F, 0.0F));

		PartDefinition leg2shoulderpart2 = partdefinition.addOrReplaceChild("leg2shoulderpart2",
				CubeListBuilder.create().texOffs(70, 18).addBox(-1.5F, -2.5F, -11.0F, 3.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 0.0F, -10.0F, -0.4089647F, -0.7853982F, 0.0F));

		PartDefinition leg2part1 = partdefinition.addOrReplaceChild("leg2part1",
				CubeListBuilder.create().texOffs(68, 17).addBox(-2.0F, -2.5F, -23.0F, 4.0F, 3.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(17.0F, -5.0F, -17.0F, 1.115358F, -0.7853982F, 0.0F));

		PartDefinition leg2part1b = partdefinition.addOrReplaceChild("leg2part1b",
				CubeListBuilder.create().texOffs(19, 23).addBox(-1.5F, 0.5F, -23.0F, 3.0F, 3.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(17.0F, -5.0F, -17.0F, 1.07818F, -0.7853982F, 0.0F));

		PartDefinition leg2elbow = partdefinition.addOrReplaceChild("leg2elbow",
				CubeListBuilder.create().texOffs(68, 28).addBox(-1.5F, -5.5F, -22.0F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(17.0F, -5.0F, -17.0F, 1.115358F, -0.7853982F, 0.0F));

		PartDefinition leg2part2 = partdefinition.addOrReplaceChild("leg2part2",
				CubeListBuilder.create().texOffs(48, 47).addBox(-3.0F, -2.5F, -2.0F, 6.0F, 4.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(27.0F, 12.0F, -27.0F, 1.784573F, -0.7853982F, 0.0F));

		PartDefinition leg2part2b = partdefinition.addOrReplaceChild("leg2part2b",
				CubeListBuilder.create().texOffs(3, 53).addBox(-2.5F, -2.5F, -2.0F, 5.0F, 4.0F, 33.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(27.0F, 12.0F, -27.0F, 1.747395F, -0.7853982F, 0.0F));

		PartDefinition leg2part2c = partdefinition.addOrReplaceChild("leg2part2c",
				CubeListBuilder.create().texOffs(48, 86).addBox(-2.0F, -2.5F, -2.0F, 4.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(27.0F, 12.0F, -27.0F, 1.710216F, -0.7853982F, 0.0F));

		PartDefinition leg2part3 = partdefinition.addOrReplaceChild("leg2part3",
				CubeListBuilder.create().texOffs(0, 91).addBox(-1.5F, -2.5F, -17.0F, 3.0F, 4.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, -17.0F, -32.0F, 1.189716F, -0.7853982F, 0.0F));

		PartDefinition leg2part3b = partdefinition.addOrReplaceChild("leg2part3b",
				CubeListBuilder.create().texOffs(15, 30).addBox(-1.0F, -1.5F, -27.0F, 2.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, -17.0F, -32.0F, 1.189716F, -0.7853982F, 0.0F));

		PartDefinition leg2part3c = partdefinition.addOrReplaceChild("leg2part3c",
				CubeListBuilder.create().texOffs(47, 23).addBox(-0.5F, -0.5F, -34.0F, 1.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, -17.0F, -32.0F, 1.189716F, -0.7853982F, 0.0F));

		PartDefinition leg2part3d = partdefinition.addOrReplaceChild("leg2part3d",
				CubeListBuilder.create().texOffs(0, 23).addBox(-0.5F, 0.5F, -44.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, -17.0F, -32.0F, 1.189716F, -0.7853982F, 0.0F));

		PartDefinition leg3start = partdefinition.addOrReplaceChild("leg3start",
				CubeListBuilder.create().texOffs(55, 0).addBox(-3.0F, -2.5F, -1.0F, 6.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, 0.0F, 7.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition leg3shoulder = partdefinition.addOrReplaceChild("leg3shoulder",
				CubeListBuilder.create().texOffs(114, 0).addBox(-2.5F, -4.5F, -4.0F, 5.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 0.0F, 10.0F, 0.5576851F, 0.7853982F, 0.0F));

		PartDefinition leg3shoulderpart2 = partdefinition.addOrReplaceChild("leg3shoulderpart2",
				CubeListBuilder.create().texOffs(70, 18).addBox(-1.5F, -2.5F, 5.0F, 3.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, 0.0F, 10.0F, 0.4089656F, 0.7853982F, 0.0F));

		PartDefinition leg3part1 = partdefinition.addOrReplaceChild("leg3part1",
				CubeListBuilder.create().texOffs(68, 17).addBox(-2.0F, -2.5F, -3.0F, 4.0F, 3.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(17.0F, -5.0F, 17.0F, -1.115353F, 0.7853982F, 0.0F));

		PartDefinition leg3part1b = partdefinition.addOrReplaceChild("leg3part1b",
				CubeListBuilder.create().texOffs(117, 55).addBox(-1.5F, 0.5F, 2.0F, 3.0F, 3.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(17.0F, -5.0F, 17.0F, -1.078177F, 0.7853982F, 0.0F));

		PartDefinition leg3elbow = partdefinition.addOrReplaceChild("leg3elbow",
				CubeListBuilder.create().texOffs(68, 28).addBox(-1.5F, -5.5F, 19.0F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(17.0F, -5.0F, 17.0F, -1.115353F, 0.7853982F, 0.0F));

		PartDefinition leg3part2 = partdefinition.addOrReplaceChild("leg3part2",
				CubeListBuilder.create().texOffs(0, 206).addBox(-3.0F, -2.5F, -32.0F, 6.0F, 4.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(27.0F, 12.0F, 27.0F, -1.784582F, 0.7853982F, 0.0F));

		PartDefinition leg3part2b = partdefinition.addOrReplaceChild("leg3part2b",
				CubeListBuilder.create().texOffs(3, 53).addBox(-2.5F, -2.5F, -31.0F, 5.0F, 4.0F, 33.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(27.0F, 12.0F, 27.0F, -1.747389F, 0.7853982F, 0.0F));

		PartDefinition leg3part2c = partdefinition.addOrReplaceChild("leg3part2c",
				CubeListBuilder.create().texOffs(48, 86).addBox(-2.0F, -2.5F, -30.0F, 4.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(27.0F, 12.0F, 27.0F, -1.7102129F, 0.7853982F, 0.0F));

		PartDefinition leg3part3 = partdefinition.addOrReplaceChild("leg3part3",
				CubeListBuilder.create().texOffs(0, 178).addBox(-1.5F, -2.5F, -1.0F, 3.0F, 4.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, -17.0F, 32.0F, -1.189721F, 0.7853982F, 0.0F));

		PartDefinition leg3part3b = partdefinition.addOrReplaceChild("leg3part3b",
				CubeListBuilder.create().texOffs(12, 62).addBox(-1.0F, -1.5F, 17.0F, 2.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, -17.0F, 32.0F, -1.189721F, 0.7853982F, 0.0F));

		PartDefinition leg3part3c = partdefinition.addOrReplaceChild("leg3part3c",
				CubeListBuilder.create().texOffs(47, 32).addBox(-0.5F, -0.5F, 27.0F, 1.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, -17.0F, 32.0F, -1.189721F, 0.7853982F, 0.0F));

		PartDefinition leg3part3d = partdefinition.addOrReplaceChild("leg3part3d",
				CubeListBuilder.create().texOffs(0, 23).addBox(-0.5F, 0.5F, 34.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(32.0F, -17.0F, 32.0F, -1.189721F, 0.7853982F, 0.0F));

		PartDefinition leg4start = partdefinition.addOrReplaceChild("leg4start",
				CubeListBuilder.create().texOffs(55, 0).addBox(-3.0F, -2.5F, -1.0F, 6.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, 0.0F, 7.0F, 0.0F, -0.7853982F, 0.0F));

		PartDefinition leg4shoulder = partdefinition.addOrReplaceChild("leg4shoulder",
				CubeListBuilder.create().texOffs(114, 0).addBox(-2.5F, -4.5F, -4.0F, 5.0F, 6.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 0.0F, 10.0F, 0.5576851F, -0.7853982F, 0.0F));

		PartDefinition leg4shoulderpart2 = partdefinition.addOrReplaceChild("leg4shoulderpart2",
				CubeListBuilder.create().texOffs(70, 18).addBox(-1.5F, -2.5F, 5.0F, 3.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, 0.0F, 10.0F, 0.4089656F, -0.7853982F, 0.0F));

		PartDefinition leg4part1 = partdefinition.addOrReplaceChild("leg4part1",
				CubeListBuilder.create().texOffs(68, 17).addBox(-2.0F, -2.5F, -3.0F, 4.0F, 3.0F, 26.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, -5.0F, 17.0F, -1.115353F, -0.7853982F, 0.0F));

		PartDefinition leg4part1b = partdefinition.addOrReplaceChild("leg4part1b",
				CubeListBuilder.create().texOffs(117, 55).addBox(-1.5F, 0.5F, 2.0F, 3.0F, 3.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, -5.0F, 17.0F, -1.078177F, -0.7853982F, 0.0F));

		PartDefinition leg4elbow = partdefinition.addOrReplaceChild("leg4elbow",
				CubeListBuilder.create().texOffs(68, 28).addBox(-1.5F, -5.5F, 19.0F, 3.0F, 6.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, -5.0F, 17.0F, -1.115353F, -0.7853982F, 0.0F));

		PartDefinition leg4part2 = partdefinition.addOrReplaceChild("leg4part2",
				CubeListBuilder.create().texOffs(0, 206).addBox(-3.0F, -2.5F, -32.0F, 6.0F, 4.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-27.0F, 12.0F, 27.0F, -1.784582F, -0.7853982F, 0.0F));

		PartDefinition leg4part2b = partdefinition.addOrReplaceChild("leg4part2b",
				CubeListBuilder.create().texOffs(3, 53).addBox(-2.5F, -2.5F, -31.0F, 5.0F, 4.0F, 33.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-27.0F, 12.0F, 27.0F, -1.747389F, -0.7853982F, 0.0F));

		PartDefinition leg4part2c = partdefinition.addOrReplaceChild("leg4part2c",
				CubeListBuilder.create().texOffs(48, 86).addBox(-2.0F, -2.5F, -30.0F, 4.0F, 4.0F, 32.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-27.0F, 12.0F, 27.0F, -1.7102129F, -0.7853982F, 0.0F));

		PartDefinition leg4part3 = partdefinition.addOrReplaceChild("leg4part3",
				CubeListBuilder.create().texOffs(0, 178).addBox(-1.5F, -2.5F, -1.0F, 3.0F, 4.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-32.0F, -17.0F, 32.0F, -1.189721F, -0.7853982F, 0.0F));

		PartDefinition leg4part3b = partdefinition.addOrReplaceChild("leg4part3b",
				CubeListBuilder.create().texOffs(12, 62).addBox(-1.0F, -1.5F, 17.0F, 2.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-32.0F, -17.0F, 32.0F, -1.189721F, -0.7853982F, 0.0F));

		PartDefinition leg4part3c = partdefinition.addOrReplaceChild("leg4part3c",
				CubeListBuilder.create().texOffs(47, 32).addBox(-0.5F, -0.5F, 27.0F, 1.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-32.0F, -17.0F, 32.0F, -1.189721F, -0.7853982F, 0.0F));

		PartDefinition leg4part3d = partdefinition.addOrReplaceChild("leg4part3d",
				CubeListBuilder.create().texOffs(0, 23).addBox(-0.5F, 0.5F, 34.0F, 1.0F, 1.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-32.0F, -17.0F, 32.0F, -1.189721F, -0.7853982F, 0.0F));

		PartDefinition jawbase = partdefinition.addOrReplaceChild("jawbase",
				CubeListBuilder.create().texOffs(104, 0).addBox(-2.0F, -2.0F, -40.0F, 4.0F, 3.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 0.2230717F, 0.0F, 0.0F));

		PartDefinition jawbase2 = partdefinition.addOrReplaceChild("jawbase2",
				CubeListBuilder.create().texOffs(133, 44).addBox(-6.0F, -2.0F, -8.0F, 12.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 0.2230705F, 0.0F, 0.0F));

		PartDefinition jawbase3 = partdefinition.addOrReplaceChild("jawbase3",
				CubeListBuilder.create().texOffs(96, 55).addBox(-7.0F, -2.0F, -15.0F, 14.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 0.2230705F, 0.0F, 0.0F));

		PartDefinition jawbase4 = partdefinition.addOrReplaceChild("jawbase4",
				CubeListBuilder.create().texOffs(96, 47).addBox(-6.0F, -2.0F, -19.0F, 12.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 0.2230705F, 0.0F, 0.0F));

		PartDefinition jawbase5 = partdefinition.addOrReplaceChild("jawbase5",
				CubeListBuilder.create().texOffs(104, 32).addBox(-5.0F, -2.0F, -23.0F, 10.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 0.2230705F, 0.0F, 0.0F));

		PartDefinition jawbase6 = partdefinition.addOrReplaceChild("jawbase6",
				CubeListBuilder.create().texOffs(104, 25).addBox(-4.0F, -2.0F, -26.0F, 8.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 0.2230705F, 0.0F, 0.0F));

		PartDefinition jawbase7 = partdefinition.addOrReplaceChild("jawbase7",
				CubeListBuilder.create().texOffs(104, 19).addBox(-3.0F, -2.0F, -28.0F, 6.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 0.2230705F, 0.0F, 0.0F));

		PartDefinition jawbase8 = partdefinition.addOrReplaceChild("jawbase8",
				CubeListBuilder.create().texOffs(104, 150).addBox(-2.0F, -2.0F, -40.0F, 4.0F, 4.0F, 40.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 0.2146755F, 0.1487144F, -0.7679449F));

		PartDefinition jawbase9 = partdefinition.addOrReplaceChild("jawbase9",
				CubeListBuilder.create().texOffs(104, 112).addBox(-3.0F, -3.0F, -21.0F, 6.0F, 6.0F, 29.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 0.1031397F, 0.0743623F, -0.837758F));

		PartDefinition jawleft = partdefinition.addOrReplaceChild("jawleft",
				CubeListBuilder.create().texOffs(76, 61).addBox(-14.0F, -10.0F, -37.0F, 1.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 0.2230717F, -0.3346075F, 0.0F));

		PartDefinition jawright = partdefinition.addOrReplaceChild("jawright",
				CubeListBuilder.create().texOffs(71, 61).addBox(13.0F, -10.0F, -37.0F, 1.0F, 11.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 0.2230717F, 0.3346145F, 0.0F));

		PartDefinition jawend = partdefinition.addOrReplaceChild("jawend",
				CubeListBuilder.create().texOffs(76, 47).addBox(-0.5F, -11.0F, -39.5F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -8.0F, 0.2230717F, 0.0F, 0.0F));

		PartDefinition headstart = partdefinition.addOrReplaceChild("headstart",
				CubeListBuilder.create().texOffs(92, 87).addBox(-6.5F, -2.0F, -7.0F, 13.0F, 9.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -9.0F, 2.0F));

		PartDefinition headbase = partdefinition.addOrReplaceChild("headbase",
				CubeListBuilder.create().texOffs(206, 0).addBox(-8.0F, -2.0F, -6.0F, 16.0F, 13.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -17.0F, -2.0F));

		PartDefinition headbase2 = partdefinition.addOrReplaceChild("headbase2",
				CubeListBuilder.create().texOffs(300, 136).addBox(-8.5F, -2.0F, -6.0F, 17.0F, 1.0F, 34.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -17.0F, -3.0F));

		PartDefinition headbase3 = partdefinition.addOrReplaceChild("headbase3",
				CubeListBuilder.create().texOffs(300, 129).addBox(-9.0F, -2.0F, -6.0F, 18.0F, 1.0F, 39.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -18.0F, -4.0F));

		PartDefinition headbase4 = partdefinition.addOrReplaceChild("headbase4",
				CubeListBuilder.create().texOffs(300, 121).addBox(-9.5F, -2.0F, -6.0F, 19.0F, 1.0F, 45.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -19.0F, -5.0F));

		PartDefinition headbase5 = partdefinition.addOrReplaceChild("headbase5",
				CubeListBuilder.create().texOffs(300, 117).addBox(-10.0F, -2.0F, -6.0F, 20.0F, 1.0F, 47.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -20.0F, -6.0F));

		PartDefinition headbase6 = partdefinition.addOrReplaceChild("headbase6",
				CubeListBuilder.create().texOffs(300, 112).addBox(-11.0F, -2.0F, -6.0F, 22.0F, 1.0F, 50.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -21.0F, -9.0F));

		PartDefinition headbase7 = partdefinition.addOrReplaceChild("headbase7",
				CubeListBuilder.create().texOffs(0, 123).addBox(-8.0F, -7.0F, 0.0F, 16.0F, 8.0F, 24.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -8.0F, 13.0F, 0.5576792F, 0.0F, 0.0F));

		PartDefinition headbase8 = partdefinition.addOrReplaceChild("headbase8",
				CubeListBuilder.create().texOffs(300, 109).addBox(-11.0F, -1.0F, -6.0F, 22.0F, 1.0F, 51.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -23.0F, -9.0F));

		PartDefinition headbase9 = partdefinition.addOrReplaceChild("headbase9",
				CubeListBuilder.create().texOffs(300, 50).addBox(-11.0F, -1.0F, -6.0F, 22.0F, 1.0F, 51.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -24.0F, -9.0F));

		PartDefinition headbase10 = partdefinition.addOrReplaceChild("headbase10",
				CubeListBuilder.create().texOffs(185, 107).addBox(-7.0F, -1.5F, -20.0F, 14.0F, 1.0F, 42.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, 7.0F, 0.0261799F, 0.0F, 0.0F));

		PartDefinition headleftridge = partdefinition.addOrReplaceChild("headleftridge",
				CubeListBuilder.create().texOffs(180, 153).addBox(-12.0F, -1.0F, -1.0F, 13.0F, 1.0F, 46.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -22.0F, -9.0F, 0.0743572F, -0.2230717F, 0.1487144F));

		PartDefinition headrightridge = partdefinition.addOrReplaceChild("headrightridge",
				CubeListBuilder.create().texOffs(300, 174).addBox(-1.0F, -1.0F, -1.0F, 13.0F, 1.0F, 46.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -22.0F, -9.0F, 0.0743572F, 0.2230705F, -0.1487195F));

		PartDefinition antenna1 = partdefinition.addOrReplaceChild("antenna1",
				CubeListBuilder.create().texOffs(332, 72).addBox(-3.0F, -1.0F, -1.0F, 5.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-10.0F, -20.0F, 19.0F));

		PartDefinition antenna1part2 = partdefinition.addOrReplaceChild("antenna1part2",
				CubeListBuilder.create().texOffs(300, 81).addBox(-3.0F, -1.0F, 1.0F, 2.0F, 2.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.0F, -20.0F, 19.0F, 0.0F, -0.7807508F, 0.0F));

		PartDefinition antenna2 = partdefinition.addOrReplaceChild("antenna2",
				CubeListBuilder.create().texOffs(325, 79).addBox(-2.0F, -1.0F, -1.0F, 5.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(10.0F, -20.0F, 19.0F));

		PartDefinition antenna2part2 = partdefinition.addOrReplaceChild("antenna2part2",
				CubeListBuilder.create().texOffs(300, 81).addBox(1.0F, -1.0F, 1.0F, 2.0F, 2.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, -20.0F, 19.0F, 0.0F, 0.7807556F, 0.0F));

		PartDefinition eyebase1 = partdefinition.addOrReplaceChild("eyebase1",
				CubeListBuilder.create().texOffs(300, 121).addBox(-2.5F, -2.5F, -1.5F, 5.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, -14.0F, -8.0F, 0.0F, 0.7807556F, -0.37179F));

		PartDefinition eye1 = partdefinition.addOrReplaceChild("eye1",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -1.0F, -2.5F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, -14.0F, -8.0F, 0.0F, 0.7807556F, -0.37179F));

		PartDefinition eyebase2 = partdefinition.addOrReplaceChild("eyebase2",
				CubeListBuilder.create().texOffs(300, 121).addBox(-2.5F, -2.5F, -1.5F, 5.0F, 5.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -14.0F, -8.0F, 0.0F, -0.7807508F, 0.3717861F));

		PartDefinition eye2 = partdefinition.addOrReplaceChild("eye2",
				CubeListBuilder.create().texOffs(0, 0).addBox(-1.0F, -1.0F, -2.5F, 2.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -14.0F, -8.0F, 0.0F, -0.7807508F, 0.3717861F));

		PartDefinition arm1start = partdefinition.addOrReplaceChild("arm1start",
				CubeListBuilder.create().texOffs(300, 93).addBox(-3.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-9.0F, -20.0F, -3.0F));

		PartDefinition arm1part1 = partdefinition.addOrReplaceChild("arm1part1",
				CubeListBuilder.create().texOffs(250, 83).addBox(-2.0F, -1.5F, -16.5F, 3.0F, 3.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, -20.0F, -4.0F, 0.0F, 0.2777036F, 0.0F));

		PartDefinition arm1part2 = partdefinition.addOrReplaceChild("arm1part2",
				CubeListBuilder.create().texOffs(250, 83).addBox(-2.0F, -9.5F, -1.5F, 3.0F, 11.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.3000002F, -20.0F, -20.0F, -0.7807508F, 0.0F, 0.0F));

		PartDefinition arm1part2b = partdefinition.addOrReplaceChild("arm1part2b",
				CubeListBuilder.create().texOffs(250, 69).addBox(-2.0F, -15.5F, -3.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.3000002F, -20.0F, -20.0F, -1.041001F, 0.0F, 0.0F));

		PartDefinition arm1part2c = partdefinition.addOrReplaceChild("arm1part2c",
				CubeListBuilder.create().texOffs(300, 66).addBox(-2.0F, -17.5F, 8.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.3000002F, -20.0F, -19.0F, -0.0743572F, 0.0F, 0.0F));

		PartDefinition arm1part3 = partdefinition.addOrReplaceChild("arm1part3",
				CubeListBuilder.create().texOffs(278, 60).addBox(-1.0F, -19.5F, -1.0F, 2.0F, 21.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.8000002F, -36.0F, -8.0F, 1.561502F, 0.0F, 0.0F));

		PartDefinition arm1part3b = partdefinition.addOrReplaceChild("arm1part3b",
				CubeListBuilder.create().texOffs(279, 84).addBox(-0.5F, -10.5F, -1.0F, 1.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-15.8000002F, -36.0F, -8.0F, 1.710216F, 0.0F, 0.0F));

		PartDefinition arm2start = partdefinition.addOrReplaceChild("arm2start",
				CubeListBuilder.create().texOffs(300, 105).addBox(-1.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(9.0F, -20.0F, -3.0F));

		PartDefinition arm2part1 = partdefinition.addOrReplaceChild("arm2part1",
				CubeListBuilder.create().texOffs(250, 83).addBox(-2.0F, -1.5F, -16.5F, 3.0F, 3.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(11.0F, -20.0F, -4.0F, 0.0F, -0.2776993F, 0.0F));

		PartDefinition arm2part2 = partdefinition.addOrReplaceChild("arm2part2",
				CubeListBuilder.create().texOffs(250, 83).addBox(-2.0F, -9.5F, -1.5F, 3.0F, 11.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(15.3000002F, -20.0F, -20.0F, -0.7807508F, 0.0F, 0.0F));

		PartDefinition arm2part2b = partdefinition.addOrReplaceChild("arm2part2b",
				CubeListBuilder.create().texOffs(250, 69).addBox(-2.0F, -15.5F, -3.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(15.3000002F, -20.0F, -20.0F, -1.041001F, 0.0F, 0.0F));

		PartDefinition arm2part2c = partdefinition.addOrReplaceChild("arm2part2c",
				CubeListBuilder.create().texOffs(300, 66).addBox(-2.0F, -17.5F, 8.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(15.3000002F, -20.0F, -19.0F, -0.0743572F, 0.0F, 0.0F));

		PartDefinition arm2part3 = partdefinition.addOrReplaceChild("arm2part3",
				CubeListBuilder.create().texOffs(287, 60).addBox(-1.0F, -19.5F, -1.0F, 2.0F, 21.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.8000002F, -36.0F, -8.0F, 1.561502F, 0.0F, 0.0F));

		PartDefinition arm2part3b = partdefinition.addOrReplaceChild("arm2part3b",
				CubeListBuilder.create().texOffs(279, 84).addBox(-0.5F, -10.5F, -1.0F, 1.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(14.8000002F, -36.0F, -8.0F, 1.710216F, 0.0F, 0.0F));

		PartDefinition innermouth = partdefinition.addOrReplaceChild("innermouth",
				CubeListBuilder.create().texOffs(176, 44).addBox(-6.0F, -2.0F, -8.0F, 12.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -12.0F, -1.9332891F, 0.0F, 0.0F));

		PartDefinition innermouth2 = partdefinition.addOrReplaceChild("innermouth2",
				CubeListBuilder.create().texOffs(159, 4).addBox(-6.0F, -2.0F, -8.0F, 12.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, -12.0F, 1.933284F, 0.0F, 0.0F));

		PartDefinition tooth1 = partdefinition.addOrReplaceChild("tooth1",
				CubeListBuilder.create().texOffs(0, 6).addBox(-5.0F, 0.0F, -10.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 0.0F, -12.0F, -1.9332891F, 0.0F, 0.0F));

		PartDefinition tooth2 = partdefinition.addOrReplaceChild("tooth2",
				CubeListBuilder.create().texOffs(0, 6).addBox(1.0F, 0.0F, -10.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 0.0F, -12.0F, -1.9332891F, 0.0F, 0.0F));

		PartDefinition tooth3 = partdefinition.addOrReplaceChild("tooth3",
				CubeListBuilder.create().texOffs(0, 6).addBox(1.0F, 0.0F, -10.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-2.0F, 0.0F, -12.0F, -1.9332891F, 0.0F, 0.0F));

		PartDefinition tooth4 = partdefinition.addOrReplaceChild("tooth4",
				CubeListBuilder.create().texOffs(0, 6).addBox(-4.0F, -2.0F, -10.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, -12.0F, 1.933284F, 0.0F, 0.0F));

		PartDefinition tooth5 = partdefinition.addOrReplaceChild("tooth5",
				CubeListBuilder.create().texOffs(0, 6).addBox(2.0F, -2.0F, -10.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, -12.0F, 1.933284F, 0.0F, 0.0F));

		PartDefinition tooth6 = partdefinition.addOrReplaceChild("tooth6",
				CubeListBuilder.create().texOffs(0, 6).addBox(-1.0F, -2.0F, -10.0F, 2.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -24.0F, -12.0F, 1.933284F, 0.0F, 0.0F));

		PartDefinition mouthedge1 = partdefinition.addOrReplaceChild("mouthedge1",
				CubeListBuilder.create().texOffs(400, 77).addBox(-1.0F, -4.5F, -1.5F, 3.0F, 9.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.0F, -12.0F, -6.0F, 0.0F, -0.2230717F, 0.0F));

		PartDefinition mouthedge2 = partdefinition.addOrReplaceChild("mouthedge2",
				CubeListBuilder.create().texOffs(400, 52).addBox(-2.0F, -4.5F, -1.5F, 3.0F, 9.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-9.0F, -12.0F, -6.0F, 0.0F, 0.2230717F, 0.0F));

		PartDefinition mouthedge3 = partdefinition.addOrReplaceChild("mouthedge3",
				CubeListBuilder.create().texOffs(450, 69).addBox(-1.0F, -4.5F, -1.5F, 3.0F, 9.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(8.0F, -6.0F, -7.0F, 0.5576792F, -0.2230717F, 0.0F));

		PartDefinition mouthedge4 = partdefinition.addOrReplaceChild("mouthedge4",
				CubeListBuilder.create().texOffs(450, 93).addBox(-2.0F, -4.5F, -1.5F, 3.0F, 9.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-8.0F, -6.0F, -7.0F, 0.5576792F, 0.2230705F, 0.0F));

		PartDefinition arm3start = partdefinition.addOrReplaceChild("arm3start",
				CubeListBuilder.create().texOffs(335, 85).addBox(-1.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(10.0F, -9.0F, -3.0F));

		PartDefinition arm3part1 = partdefinition.addOrReplaceChild("arm3part1",
				CubeListBuilder.create().texOffs(264, 108).addBox(-1.0F, -1.5F, -9.5F, 3.0F, 3.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, -9.0F, -3.0F, -0.2602503F, 0.0F, 0.0F));

		PartDefinition arm3part1b = partdefinition.addOrReplaceChild("arm3part1b",
				CubeListBuilder.create().texOffs(317, 67).addBox(0.0F, -2.5F, -12.5F, 3.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, -9.0F, -3.0F, -0.2602503F, 0.0F, 0.0F));

		PartDefinition arm3part1c = partdefinition.addOrReplaceChild("arm3part1c",
				CubeListBuilder.create().texOffs(300, 81).addBox(-2.0F, -2.5F, -12.5100002F, 3.0F, 5.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(13.0F, -9.0F, -3.0F, -0.2602503F, 0.0F, 0.0F));

		PartDefinition arm4start = partdefinition.addOrReplaceChild("arm4start",
				CubeListBuilder.create().texOffs(335, 93).addBox(-3.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(-10.0F, -9.0F, -3.0F));

		PartDefinition arm4part1 = partdefinition.addOrReplaceChild("arm4part1",
				CubeListBuilder.create().texOffs(300, 51).addBox(-2.0F, -1.5F, -9.5F, 3.0F, 3.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -9.0F, -3.0F, -0.2602503F, 0.0F, 0.0F));

		PartDefinition arm4part1b = partdefinition.addOrReplaceChild("arm4part1b",
				CubeListBuilder.create().texOffs(322, 106).addBox(-3.0F, -2.5F, -12.5F, 3.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -9.0F, -3.0F, -0.2602503F, 0.0F, 0.0F));

		PartDefinition arm4part1c = partdefinition.addOrReplaceChild("arm4part1c",
				CubeListBuilder.create().texOffs(316, 81).addBox(-1.0F, -2.5F, -12.5100002F, 3.0F, 5.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-13.0F, -9.0F, -3.0F, -0.2602503F, 0.0F, 0.0F));

		PartDefinition tongue = partdefinition.addOrReplaceChild("tongue",
				CubeListBuilder.create().texOffs(0, 49).addBox(-1.0F, -1.0F, -10.0F, 2.0F, 2.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -12.0F, -8.0F));

		PartDefinition tonguepart2 = partdefinition.addOrReplaceChild("tonguepart2",
				CubeListBuilder.create().texOffs(0, 12).addBox(-1.0F, -1.5F, -8.0F, 2.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -12.0F, -8.0F));

		PartDefinition upperjawridgeleft = partdefinition.addOrReplaceChild("upperjawridgeleft",
				CubeListBuilder.create().texOffs(350, 27).addBox(-3.0F, -4.0F, -2.0F, 5.0F, 1.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -22.0F, -33.0F, 0.2602503F, -0.3717861F, 0.0F));

		PartDefinition upperjawridgeright = partdefinition.addOrReplaceChild("upperjawridgeright",
				CubeListBuilder.create().texOffs(350, 27).addBox(-2.0F, -4.0F, -2.0F, 5.0F, 1.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -22.0F, -33.0F, 0.260246F, 0.37179F, 0.0F));

		PartDefinition upperjawbaseleft = partdefinition.addOrReplaceChild("upperjawbaseleft",
				CubeListBuilder.create().texOffs(235, 44).addBox(-5.0F, -3.0F, -16.0F, 3.0F, 4.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -22.0F, -35.0F, 0.0F, -0.2230717F, 0.0F));

		PartDefinition upperjawbaseright = partdefinition.addOrReplaceChild("upperjawbaseright",
				CubeListBuilder.create().texOffs(210, 68).addBox(2.0F, -3.0F, -16.0F, 3.0F, 4.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -22.0F, -35.0F, 0.0F, 0.2230767F, 0.0F));

		PartDefinition upperjawbase = partdefinition.addOrReplaceChild("upperjawbase",
				CubeListBuilder.create().texOffs(146, 76).addBox(-5.0F, -3.0F, -29.0F, 10.0F, 4.0F, 29.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -22.0F, -10.0F));

		PartDefinition upperjawbase2 = partdefinition.addOrReplaceChild("upperjawbase2",
				CubeListBuilder.create().texOffs(168, 111).addBox(-5.0F, -4.0F, -2.0F, 10.0F, 5.0F, 18.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -22.0F, -33.0F, 0.2602503F, 0.0F, 0.0F));

		PartDefinition upperjawbase3 = partdefinition.addOrReplaceChild("upperjawbase3",
				CubeListBuilder.create().texOffs(300, 0).addBox(-1.5F, -3.01F, -16.0F, 3.0F, 3.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -22.0F, -35.0F, 0.0F, 0.0000051F, 0.0F));

		PartDefinition upperjawbase4 = partdefinition.addOrReplaceChild("upperjawbase4",
				CubeListBuilder.create().texOffs(45, 161).addBox(-2.0F, -2.0F, -29.0F, 4.0F, 4.0F, 41.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -22.0F, -22.0F, 0.0698132F, -0.0488692F, 0.7807508F));

		PartDefinition upperjawend = partdefinition.addOrReplaceChild("upperjawend",
				CubeListBuilder.create().texOffs(160, 57).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 10.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -20.0F, -50.0F, 0.0F, 0.0000051F, 0.0F));

		PartDefinition upperjawleftend = partdefinition.addOrReplaceChild("upperjawleftend",
				CubeListBuilder.create().texOffs(171, 58).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-1.0F, -20.0F, -50.0F, -0.1115358F, -1.52433F, 0.0F));

		PartDefinition upperjawrightend = partdefinition.addOrReplaceChild("upperjawrightend",
				CubeListBuilder.create().texOffs(165, 58).addBox(-0.5F, 0.0F, -0.5F, 1.0F, 9.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, -20.0F, -50.0F, -0.1115358F, 1.52433F, 0.0F));

		return LayerDefinition.create(meshdefinition, 512, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedTrooperBugModelAnimation.ConvertedTrooperBugModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedTrooperBugModelAnimation.ConvertedTrooperBugModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.legintersection.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legintersectionb.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1shoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1shoulderpart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part1b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1elbow.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part2b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part2c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part3b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part3c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part3d.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2shoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2shoulderpart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part1b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2elbow.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part2b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part2c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part3b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part3c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part3d.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3shoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3shoulderpart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part1b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3elbow.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part2b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part2c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part3b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part3c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part3d.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4shoulder.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4shoulderpart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part1b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4elbow.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part2b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part2c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part3b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part3c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part3d.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawbase2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawbase3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawbase4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawbase5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawbase6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawbase7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawbase8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawbase9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawleft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawright.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.jawend.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headstart.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbase2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbase3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbase4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbase5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbase6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbase7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbase8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbase9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headbase10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headleftridge.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.headrightridge.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.antenna1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.antenna1part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.antenna2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.antenna2part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eyebase1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eyebase2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm1start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm1part1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm1part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm1part2b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm1part2c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm1part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm1part3b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm2start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm2part1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm2part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm2part2b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm2part2c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm2part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm2part3b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.innermouth.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.innermouth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouthedge1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouthedge2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouthedge3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouthedge4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm3start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm3part1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm3part1b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm3part1c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm4start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm4part1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm4part1b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm4part1c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tongue.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tonguepart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawridgeleft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawridgeright.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawbaseleft.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawbaseright.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawbase2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawbase3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawbase4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawend.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawleftend.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawrightend.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
