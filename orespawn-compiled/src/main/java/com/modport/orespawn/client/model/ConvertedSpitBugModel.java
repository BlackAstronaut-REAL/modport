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

public class ConvertedSpitBugModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_spit_bug_model"), "main");
	private final ModelPart legintersection;
	private final ModelPart legintersectionpart2;
	private final ModelPart legintersectionpart3;
	private final ModelPart leg1start;
	private final ModelPart leg1startpart2;
	private final ModelPart leg1startpart3;
	private final ModelPart leg1;
	private final ModelPart leg1part2;
	private final ModelPart leg1part2b;
	private final ModelPart leg1part2c;
	private final ModelPart leg1part2d;
	private final ModelPart leg1part3;
	private final ModelPart leg1part3b;
	private final ModelPart leg1part3c;
	private final ModelPart leg2start;
	private final ModelPart leg2startpart2;
	private final ModelPart leg2startpart3;
	private final ModelPart leg2;
	private final ModelPart leg2part2;
	private final ModelPart leg2part2b;
	private final ModelPart leg2part2c;
	private final ModelPart leg2part2d;
	private final ModelPart leg2part3;
	private final ModelPart leg2part3b;
	private final ModelPart leg2part3c;
	private final ModelPart leg3start;
	private final ModelPart leg3startpart2;
	private final ModelPart leg3startpart3;
	private final ModelPart leg3;
	private final ModelPart leg3part2;
	private final ModelPart leg3part2b;
	private final ModelPart leg3part2c;
	private final ModelPart leg3part2d;
	private final ModelPart leg3part3;
	private final ModelPart leg3part3b;
	private final ModelPart leg3part3c;
	private final ModelPart leg4start;
	private final ModelPart leg4startpart2;
	private final ModelPart leg4startpart3;
	private final ModelPart leg4;
	private final ModelPart leg4part2;
	private final ModelPart leg4part2b;
	private final ModelPart leg4part2c;
	private final ModelPart leg4part2d;
	private final ModelPart leg4part3;
	private final ModelPart leg4part3b;
	private final ModelPart leg4part3c;
	private final ModelPart bodybase;
	private final ModelPart bodybasepart2;
	private final ModelPart bodybasepart3;
	private final ModelPart bodybasepart4;
	private final ModelPart bodybasepart5;
	private final ModelPart bodybasepart6;
	private final ModelPart bodybasepart7;
	private final ModelPart bodybasepart8;
	private final ModelPart bodybasepart9;
	private final ModelPart bodybasepart10;
	private final ModelPart bodybasepart11;
	private final ModelPart bodybasepart12;
	private final ModelPart bodybasepart13;
	private final ModelPart bodybasepart14;
	private final ModelPart bodybasepart15;
	private final ModelPart upperjawbase;
	private final ModelPart upperjawbasepart1;
	private final ModelPart upperjawbasepart2;
	private final ModelPart upperjawbasepart3;
	private final ModelPart tooth1;
	private final ModelPart tooth2;
	private final ModelPart tooth3;
	private final ModelPart tooth4;
	private final ModelPart tooth5;
	private final ModelPart lowerjawbase;
	private final ModelPart lowerjawbasepart1;
	private final ModelPart lowerjawbasepart2;
	private final ModelPart lowerjawbasepart3;
	private final ModelPart lowerjawbasepart4;
	private final ModelPart lowerjawbasepart5;
	private final ModelPart lowerjawbasepart6;
	private final ModelPart lowerjawbasepart7;
	private final ModelPart lowerjawbasepart8;
	private final ModelPart lowerjawbasepart9;
	private final ModelPart lowerjawbasepart10;
	private final ModelPart lowerjawbasepart11;
	private final ModelPart arm1start;
	private final ModelPart arm1;
	private final ModelPart arm1part2;
	private final ModelPart arm1end;
	private final ModelPart arm2start;
	private final ModelPart arm2;
	private final ModelPart arm2part2;
	private final ModelPart arm2end;
	private final ModelPart eye1;
	private final ModelPart eye2;

	public ConvertedSpitBugModel(ModelPart root) {
		this.root = root;
		this.legintersection = root.getChild("legintersection");
		this.legintersectionpart2 = root.getChild("legintersectionpart2");
		this.legintersectionpart3 = root.getChild("legintersectionpart3");
		this.leg1start = root.getChild("leg1start");
		this.leg1startpart2 = root.getChild("leg1startpart2");
		this.leg1startpart3 = root.getChild("leg1startpart3");
		this.leg1 = root.getChild("leg1");
		this.leg1part2 = root.getChild("leg1part2");
		this.leg1part2b = root.getChild("leg1part2b");
		this.leg1part2c = root.getChild("leg1part2c");
		this.leg1part2d = root.getChild("leg1part2d");
		this.leg1part3 = root.getChild("leg1part3");
		this.leg1part3b = root.getChild("leg1part3b");
		this.leg1part3c = root.getChild("leg1part3c");
		this.leg2start = root.getChild("leg2start");
		this.leg2startpart2 = root.getChild("leg2startpart2");
		this.leg2startpart3 = root.getChild("leg2startpart3");
		this.leg2 = root.getChild("leg2");
		this.leg2part2 = root.getChild("leg2part2");
		this.leg2part2b = root.getChild("leg2part2b");
		this.leg2part2c = root.getChild("leg2part2c");
		this.leg2part2d = root.getChild("leg2part2d");
		this.leg2part3 = root.getChild("leg2part3");
		this.leg2part3b = root.getChild("leg2part3b");
		this.leg2part3c = root.getChild("leg2part3c");
		this.leg3start = root.getChild("leg3start");
		this.leg3startpart2 = root.getChild("leg3startpart2");
		this.leg3startpart3 = root.getChild("leg3startpart3");
		this.leg3 = root.getChild("leg3");
		this.leg3part2 = root.getChild("leg3part2");
		this.leg3part2b = root.getChild("leg3part2b");
		this.leg3part2c = root.getChild("leg3part2c");
		this.leg3part2d = root.getChild("leg3part2d");
		this.leg3part3 = root.getChild("leg3part3");
		this.leg3part3b = root.getChild("leg3part3b");
		this.leg3part3c = root.getChild("leg3part3c");
		this.leg4start = root.getChild("leg4start");
		this.leg4startpart2 = root.getChild("leg4startpart2");
		this.leg4startpart3 = root.getChild("leg4startpart3");
		this.leg4 = root.getChild("leg4");
		this.leg4part2 = root.getChild("leg4part2");
		this.leg4part2b = root.getChild("leg4part2b");
		this.leg4part2c = root.getChild("leg4part2c");
		this.leg4part2d = root.getChild("leg4part2d");
		this.leg4part3 = root.getChild("leg4part3");
		this.leg4part3b = root.getChild("leg4part3b");
		this.leg4part3c = root.getChild("leg4part3c");
		this.bodybase = root.getChild("bodybase");
		this.bodybasepart2 = root.getChild("bodybasepart2");
		this.bodybasepart3 = root.getChild("bodybasepart3");
		this.bodybasepart4 = root.getChild("bodybasepart4");
		this.bodybasepart5 = root.getChild("bodybasepart5");
		this.bodybasepart6 = root.getChild("bodybasepart6");
		this.bodybasepart7 = root.getChild("bodybasepart7");
		this.bodybasepart8 = root.getChild("bodybasepart8");
		this.bodybasepart9 = root.getChild("bodybasepart9");
		this.bodybasepart10 = root.getChild("bodybasepart10");
		this.bodybasepart11 = root.getChild("bodybasepart11");
		this.bodybasepart12 = root.getChild("bodybasepart12");
		this.bodybasepart13 = root.getChild("bodybasepart13");
		this.bodybasepart14 = root.getChild("bodybasepart14");
		this.bodybasepart15 = root.getChild("bodybasepart15");
		this.upperjawbase = root.getChild("upperjawbase");
		this.upperjawbasepart1 = root.getChild("upperjawbasepart1");
		this.upperjawbasepart2 = root.getChild("upperjawbasepart2");
		this.upperjawbasepart3 = root.getChild("upperjawbasepart3");
		this.tooth1 = root.getChild("tooth1");
		this.tooth2 = root.getChild("tooth2");
		this.tooth3 = root.getChild("tooth3");
		this.tooth4 = root.getChild("tooth4");
		this.tooth5 = root.getChild("tooth5");
		this.lowerjawbase = root.getChild("lowerjawbase");
		this.lowerjawbasepart1 = root.getChild("lowerjawbasepart1");
		this.lowerjawbasepart2 = root.getChild("lowerjawbasepart2");
		this.lowerjawbasepart3 = root.getChild("lowerjawbasepart3");
		this.lowerjawbasepart4 = root.getChild("lowerjawbasepart4");
		this.lowerjawbasepart5 = root.getChild("lowerjawbasepart5");
		this.lowerjawbasepart6 = root.getChild("lowerjawbasepart6");
		this.lowerjawbasepart7 = root.getChild("lowerjawbasepart7");
		this.lowerjawbasepart8 = root.getChild("lowerjawbasepart8");
		this.lowerjawbasepart9 = root.getChild("lowerjawbasepart9");
		this.lowerjawbasepart10 = root.getChild("lowerjawbasepart10");
		this.lowerjawbasepart11 = root.getChild("lowerjawbasepart11");
		this.arm1start = root.getChild("arm1start");
		this.arm1 = root.getChild("arm1");
		this.arm1part2 = root.getChild("arm1part2");
		this.arm1end = root.getChild("arm1end");
		this.arm2start = root.getChild("arm2start");
		this.arm2 = root.getChild("arm2");
		this.arm2part2 = root.getChild("arm2part2");
		this.arm2end = root.getChild("arm2end");
		this.eye1 = root.getChild("eye1");
		this.eye2 = root.getChild("eye2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition legintersection = partdefinition.addOrReplaceChild("legintersection",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -2.0F, -7.0F, 12.0F, 6.0F, 14.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.0F, 1.0F));

		PartDefinition legintersectionpart2 = partdefinition.addOrReplaceChild("legintersectionpart2",
				CubeListBuilder.create().texOffs(0, 21).addBox(-8.0F, -2.0F, 0.0F, 8.0F, 6.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 3.0F, 2.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition legintersectionpart3 = partdefinition.addOrReplaceChild("legintersectionpart3",
				CubeListBuilder.create().texOffs(282, 18).addBox(-7.0F, 3.0F, -6.0F, 14.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 3.0F, 1.0F));

		PartDefinition leg1start = partdefinition.addOrReplaceChild("leg1start",
				CubeListBuilder.create().texOffs(53, 0).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 3.0F, -4.0F, 0.0F, -0.7853982F, 0.0F));

		PartDefinition leg1startpart2 = partdefinition.addOrReplaceChild("leg1startpart2",
				CubeListBuilder.create().texOffs(53, 19).addBox(-2.5F, -2.0F, -3.0F, 5.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 3.0F, -6.0F, 0.3717861F, -0.7853982F, 0.0F));

		PartDefinition leg1startpart3 = partdefinition.addOrReplaceChild("leg1startpart3",
				CubeListBuilder.create().texOffs(53, 29).addBox(-2.0F, -2.0F, -4.0F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 3.0F, -6.0F, 0.669215F, -0.7853982F, 0.0F));

		PartDefinition leg1 = partdefinition.addOrReplaceChild("leg1",
				CubeListBuilder.create().texOffs(45, 36).addBox(-1.5F, -3.0F, -13.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 3.0F, -6.0F, 1.041001F, -0.7853982F, 0.0F));

		PartDefinition leg1part2 = partdefinition.addOrReplaceChild("leg1part2",
				CubeListBuilder.create().texOffs(33, 50).addBox(-2.0F, -1.5F, -13.0F, 4.0F, 3.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 13.0F, -12.0F, -1.152537F, -0.7853982F, 0.0F));

		PartDefinition leg1part2b = partdefinition.addOrReplaceChild("leg1part2b",
				CubeListBuilder.create().texOffs(33, 50).addBox(-2.0F, 0.5F, 1.0F, 4.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 13.0F, -12.0F, -0.7435722F, -0.7853982F, 0.0F));

		PartDefinition leg1part2c = partdefinition.addOrReplaceChild("leg1part2c",
				CubeListBuilder.create().texOffs(33, 50).addBox(-2.0F, -7.5F, -13.0F, 4.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 13.0F, -12.0F, -0.6320451F, -0.7853982F, 0.0F));

		PartDefinition leg1part2d = partdefinition.addOrReplaceChild("leg1part2d",
				CubeListBuilder.create().texOffs(2, 50).addBox(-1.5F, -1.5F, -10.0F, 3.0F, 3.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 13.0F, -12.0F, -1.041001F, -0.7853982F, 0.0F));

		PartDefinition leg1part3 = partdefinition.addOrReplaceChild("leg1part3",
				CubeListBuilder.create().texOffs(51, 69).addBox(-1.5F, -1.5F, -7.0F, 3.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(16.0F, 3.0F, -16.0F, 0.669215F, -0.7853982F, 0.0F));

		PartDefinition leg1part3b = partdefinition.addOrReplaceChild("leg1part3b",
				CubeListBuilder.create().texOffs(55, 80).addBox(-2.0F, -2.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(20.0F, 8.0F, -20.0F, -0.4833219F, -0.7853982F, -0.0349066F));

		PartDefinition leg1part3c = partdefinition.addOrReplaceChild("leg1part3c",
				CubeListBuilder.create().texOffs(42, 80).addBox(-2.0F, 14.0F, 0.0F, 4.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(20.0F, 8.0F, -20.0F, -0.4833219F, -0.7853982F, -0.0349066F));

		PartDefinition leg2start = partdefinition.addOrReplaceChild("leg2start",
				CubeListBuilder.create().texOffs(52, 0).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 3.0F, -4.0F, 0.0F, 0.7853982F, 0.0F));

		PartDefinition leg2startpart2 = partdefinition.addOrReplaceChild("leg2startpart2",
				CubeListBuilder.create().texOffs(53, 19).addBox(-2.5F, -2.0F, -3.0F, 5.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 3.0F, -6.0F, 0.3717861F, 0.7853982F, 0.0F));

		PartDefinition leg2startpart3 = partdefinition.addOrReplaceChild("leg2startpart3",
				CubeListBuilder.create().texOffs(53, 29).addBox(-2.0F, -2.0F, -4.0F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 3.0F, -6.0F, 0.669215F, 0.7853982F, 0.0F));

		PartDefinition leg2 = partdefinition.addOrReplaceChild("leg2",
				CubeListBuilder.create().texOffs(45, 36).addBox(-1.5F, -3.0F, -13.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 3.0F, -6.0F, 1.041001F, 0.7853982F, 0.0F));

		PartDefinition leg2part2 = partdefinition.addOrReplaceChild("leg2part2",
				CubeListBuilder.create().texOffs(72, 50).addBox(-2.0F, -1.5F, -13.0F, 4.0F, 3.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 13.0F, -12.0F, -1.152537F, 0.7853982F, 0.0F));

		PartDefinition leg2part2b = partdefinition.addOrReplaceChild("leg2part2b",
				CubeListBuilder.create().texOffs(33, 50).addBox(-2.0F, 0.5F, 1.0F, 4.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 13.0F, -12.0F, -0.7435722F, 0.7853982F, 0.0F));

		PartDefinition leg2part2c = partdefinition.addOrReplaceChild("leg2part2c",
				CubeListBuilder.create().texOffs(33, 50).addBox(-2.0F, -7.5F, -13.0F, 4.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 13.0F, -12.0F, -0.6320451F, 0.7853982F, 0.0F));

		PartDefinition leg2part2d = partdefinition.addOrReplaceChild("leg2part2d",
				CubeListBuilder.create().texOffs(2, 50).addBox(-1.5F, -1.5F, -10.0F, 3.0F, 3.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 13.0F, -12.0F, -1.041001F, 0.7853982F, 0.0F));

		PartDefinition leg2part3 = partdefinition.addOrReplaceChild("leg2part3",
				CubeListBuilder.create().texOffs(51, 69).addBox(-1.5F, -1.5F, -7.0F, 3.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-16.0F, 3.0F, -16.0F, 0.669215F, 0.7853982F, 0.0F));

		PartDefinition leg2part3b = partdefinition.addOrReplaceChild("leg2part3b",
				CubeListBuilder.create().texOffs(55, 80).addBox(-2.0F, -2.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-20.0F, 8.0F, -20.0F, -0.4833219F, 0.7853982F, -0.0349066F));

		PartDefinition leg2part3c = partdefinition.addOrReplaceChild("leg2part3c",
				CubeListBuilder.create().texOffs(42, 80).addBox(-2.0F, 14.0F, 0.0F, 4.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-20.0F, 8.0F, -20.0F, -0.4833219F, 0.7853982F, -0.0349066F));

		PartDefinition leg3start = partdefinition.addOrReplaceChild("leg3start",
				CubeListBuilder.create().texOffs(52, 0).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, 3.0F, 6.0F, 0.0F, -2.356194F, 0.0F));

		PartDefinition leg3startpart2 = partdefinition.addOrReplaceChild("leg3startpart2",
				CubeListBuilder.create().texOffs(72, 19).addBox(-2.5F, -2.0F, -3.0F, 5.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 3.0F, 8.0F, 0.3717861F, -2.356194F, 0.0F));

		PartDefinition leg3startpart3 = partdefinition.addOrReplaceChild("leg3startpart3",
				CubeListBuilder.create().texOffs(72, 29).addBox(-2.0F, -2.0F, -4.0F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 3.0F, 8.0F, 0.669215F, -2.356194F, 0.0F));

		PartDefinition leg3 = partdefinition.addOrReplaceChild("leg3",
				CubeListBuilder.create().texOffs(72, 36).addBox(-1.5F, -3.0F, -13.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, 3.0F, 8.0F, 1.041001F, -2.356194F, 0.0F));

		PartDefinition leg3part2 = partdefinition.addOrReplaceChild("leg3part2",
				CubeListBuilder.create().texOffs(33, 50).addBox(-2.0F, -1.5F, -13.0F, 4.0F, 3.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 13.0F, 14.0F, -1.152537F, -2.356194F, 0.0F));

		PartDefinition leg3part2b = partdefinition.addOrReplaceChild("leg3part2b",
				CubeListBuilder.create().texOffs(33, 50).addBox(-2.0F, 0.5F, 1.0F, 4.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 13.0F, 14.0F, -0.7435722F, -2.356194F, 0.0F));

		PartDefinition leg3part2c = partdefinition.addOrReplaceChild("leg3part2c",
				CubeListBuilder.create().texOffs(33, 50).addBox(-2.0F, -7.5F, -13.0F, 4.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 13.0F, 14.0F, -0.6320451F, -2.356194F, 0.0F));

		PartDefinition leg3part2d = partdefinition.addOrReplaceChild("leg3part2d",
				CubeListBuilder.create().texOffs(111, 50).addBox(-1.5F, -1.5F, -10.0F, 3.0F, 3.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, 13.0F, 14.0F, -1.041001F, -2.356194F, 0.0F));

		PartDefinition leg3part3 = partdefinition.addOrReplaceChild("leg3part3",
				CubeListBuilder.create().texOffs(72, 69).addBox(-1.5F, -1.5F, -7.0F, 3.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(16.0F, 3.0F, 18.0F, 0.669215F, -2.356194F, 0.0F));

		PartDefinition leg3part3b = partdefinition.addOrReplaceChild("leg3part3b",
				CubeListBuilder.create().texOffs(72, 80).addBox(-2.0F, -2.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(20.0F, 8.0F, 22.0F, -0.4833219F, -2.356194F, -0.0349066F));

		PartDefinition leg3part3c = partdefinition.addOrReplaceChild("leg3part3c",
				CubeListBuilder.create().texOffs(89, 80).addBox(-2.0F, 14.0F, 0.0F, 4.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(20.0F, 8.0F, 22.0F, -0.4833219F, -2.356194F, -0.0349066F));

		PartDefinition leg4start = partdefinition.addOrReplaceChild("leg4start",
				CubeListBuilder.create().texOffs(52, 0).addBox(-3.0F, -3.0F, -3.0F, 6.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, 3.0F, 6.0F, 0.0F, 2.356194F, 0.0F));

		PartDefinition leg4startpart2 = partdefinition.addOrReplaceChild("leg4startpart2",
				CubeListBuilder.create().texOffs(72, 19).addBox(-2.5F, -2.0F, -3.0F, 5.0F, 5.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 3.0F, 8.0F, 0.3717861F, 2.356194F, 0.0F));

		PartDefinition leg4startpart3 = partdefinition.addOrReplaceChild("leg4startpart3",
				CubeListBuilder.create().texOffs(72, 29).addBox(-2.0F, -2.0F, -4.0F, 4.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 3.0F, 8.0F, 0.669215F, 2.356194F, 0.0F));

		PartDefinition leg4 = partdefinition.addOrReplaceChild("leg4",
				CubeListBuilder.create().texOffs(72, 36).addBox(-1.5F, -3.0F, -13.0F, 3.0F, 3.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 3.0F, 8.0F, 1.041001F, 2.356194F, 0.0F));

		PartDefinition leg4part2 = partdefinition.addOrReplaceChild("leg4part2",
				CubeListBuilder.create().texOffs(72, 50).addBox(-2.0F, -1.5F, -13.0F, 4.0F, 3.0F, 15.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 13.0F, 14.0F, -1.152537F, 2.356194F, 0.0F));

		PartDefinition leg4part2b = partdefinition.addOrReplaceChild("leg4part2b",
				CubeListBuilder.create().texOffs(33, 50).addBox(-2.0F, 0.5F, 1.0F, 4.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 13.0F, 14.0F, -0.7435722F, 2.3631761F, 0.0F));

		PartDefinition leg4part2c = partdefinition.addOrReplaceChild("leg4part2c",
				CubeListBuilder.create().texOffs(33, 50).addBox(-2.0F, -7.5F, -13.0F, 4.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 13.0F, 14.0F, -0.6320451F, 2.356194F, 0.0F));

		PartDefinition leg4part2d = partdefinition.addOrReplaceChild("leg4part2d",
				CubeListBuilder.create().texOffs(111, 50).addBox(-1.5F, -1.5F, -10.0F, 3.0F, 3.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-12.0F, 13.0F, 14.0F, -1.041001F, 2.356194F, 0.0F));

		PartDefinition leg4part3 = partdefinition.addOrReplaceChild("leg4part3",
				CubeListBuilder.create().texOffs(72, 69).addBox(-1.5F, -1.5F, -7.0F, 3.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-16.0F, 3.0F, 18.0F, 0.669215F, 2.356194F, 0.0F));

		PartDefinition leg4part3b = partdefinition.addOrReplaceChild("leg4part3b",
				CubeListBuilder.create().texOffs(72, 80).addBox(-2.0F, -2.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-20.0F, 8.0F, 22.0F, -0.4833219F, 2.356194F, -0.0349066F));

		PartDefinition leg4part3c = partdefinition.addOrReplaceChild("leg4part3c",
				CubeListBuilder.create().texOffs(42, 80).addBox(-2.0F, 14.0F, 0.0F, 4.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-20.0F, 8.0F, 22.0F, -0.4833219F, 2.356194F, -0.0349066F));

		PartDefinition bodybase = partdefinition.addOrReplaceChild("bodybase",
				CubeListBuilder.create().texOffs(98, 0).addBox(-5.0F, -20.0F, -6.5F, 10.0F, 20.0F, 13.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 1.0F));

		PartDefinition bodybasepart2 = partdefinition.addOrReplaceChild("bodybasepart2",
				CubeListBuilder.create().texOffs(146, 0).addBox(-6.0F, -20.0F, -7.5F, 12.0F, 12.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 1.0F));

		PartDefinition bodybasepart3 = partdefinition.addOrReplaceChild("bodybasepart3",
				CubeListBuilder.create().texOffs(213, 0).addBox(-6.5F, -20.0F, -7.5F, 13.0F, 12.0F, 21.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 1.0F));

		PartDefinition bodybasepart4 = partdefinition.addOrReplaceChild("bodybasepart4",
				CubeListBuilder.create().texOffs(132, 34).addBox(-5.0F, -18.0F, -16.5F, 10.0F, 8.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 1.0F));

		PartDefinition bodybasepart5 = partdefinition.addOrReplaceChild("bodybasepart5",
				CubeListBuilder.create().texOffs(172, 36).addBox(-5.0F, -19.0F, 13.5F, 10.0F, 10.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 1.0F));

		PartDefinition bodybasepart6 = partdefinition.addOrReplaceChild("bodybasepart6",
				CubeListBuilder.create().texOffs(142, 53).addBox(-4.5F, -18.0F, 18.5F, 9.0F, 4.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 1.0F));

		PartDefinition bodybasepart7 = partdefinition.addOrReplaceChild("bodybasepart7",
				CubeListBuilder.create().texOffs(167, 53).addBox(-2.5F, -26.0F, -10.5F, 5.0F, 2.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.0F, 1.0F, -1.264073F, 0.0F, 0.0F));

		PartDefinition bodybasepart8 = partdefinition.addOrReplaceChild("bodybasepart8",
				CubeListBuilder.create().texOffs(111, 68).addBox(-6.0F, -13.0F, -18.5F, 12.0F, 10.0F, 11.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.0F, 1.0F, -0.4089647F, 0.0F, 0.0F));

		PartDefinition bodybasepart9 = partdefinition.addOrReplaceChild("bodybasepart9",
				CubeListBuilder.create().texOffs(157, 66).addBox(-7.5F, -14.0F, -11.5F, 15.0F, 16.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.0F, 1.0F, -1.412787F, 0.0F, 0.0F));

		PartDefinition bodybasepart10 = partdefinition.addOrReplaceChild("bodybasepart10",
				CubeListBuilder.create().texOffs(204, 35).addBox(-7.5F, -22.0F, -9.5F, 15.0F, 5.0F, 22.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 1.0F));

		PartDefinition bodybasepart11 = partdefinition.addOrReplaceChild("bodybasepart11",
				CubeListBuilder.create().texOffs(204, 63).addBox(-6.5F, -21.0F, -14.5F, 13.0F, 4.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 1.0F, 1.0F));

		PartDefinition bodybasepart12 = partdefinition.addOrReplaceChild("bodybasepart12",
				CubeListBuilder.create().texOffs(282, 0).addBox(-5.0F, -3.0F, 2.5F, 10.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.0F, 1.0F, 0.4833219F, 0.0F, 0.0F));

		PartDefinition bodybasepart13 = partdefinition.addOrReplaceChild("bodybasepart13",
				CubeListBuilder.create().texOffs(327, 0).addBox(4.0F, 1.0F, -3.5F, 4.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.0F, 1.0F, 0.1858931F, 0.0F, -1.003822F));

		PartDefinition bodybasepart14 = partdefinition.addOrReplaceChild("bodybasepart14",
				CubeListBuilder.create().texOffs(327, 0).addBox(-8.0F, 1.0F, -3.5F, 4.0F, 2.0F, 10.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.0F, 1.0F, 0.185895F, 0.0F, 1.003826F));

		PartDefinition bodybasepart15 = partdefinition.addOrReplaceChild("bodybasepart15",
				CubeListBuilder.create().texOffs(144, 91).addBox(-2.5F, -25.0F, 1.5F, 5.0F, 3.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.0F, 1.0F, -0.7504916F, 0.0F, 0.0F));

		PartDefinition upperjawbase = partdefinition.addOrReplaceChild("upperjawbase",
				CubeListBuilder.create().texOffs(0, 37).addBox(-3.5F, -2.0F, -6.0F, 7.0F, 5.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -13.0F, -15.0F));

		PartDefinition upperjawbasepart1 = partdefinition.addOrReplaceChild("upperjawbasepart1",
				CubeListBuilder.create().texOffs(35, 28).addBox(-4.5F, -1.0F, -7.0F, 3.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -13.0F, -15.0F));

		PartDefinition upperjawbasepart2 = partdefinition.addOrReplaceChild("upperjawbasepart2",
				CubeListBuilder.create().texOffs(35, 28).addBox(1.5F, -1.0F, -7.0F, 3.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -13.0F, -15.0F));

		PartDefinition upperjawbasepart3 = partdefinition.addOrReplaceChild("upperjawbasepart3",
				CubeListBuilder.create().texOffs(27, 37).addBox(-1.0F, -1.0F, -7.0F, 2.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -13.0F, -15.0F));

		PartDefinition tooth1 = partdefinition.addOrReplaceChild("tooth1",
				CubeListBuilder.create().texOffs(116, 34).addBox(-1.5F, -2.0F, -14.0F, 2.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -13.0F, -15.0F, 0.2602503F, 0.3717861F, 0.0F));

		PartDefinition tooth2 = partdefinition.addOrReplaceChild("tooth2",
				CubeListBuilder.create().texOffs(116, 34).addBox(-0.5F, -2.0F, -14.0F, 2.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -13.0F, -15.0F, 0.2602503F, -0.3717861F, 0.0F));

		PartDefinition tooth3 = partdefinition.addOrReplaceChild("tooth3",
				CubeListBuilder.create().texOffs(116, 34).addBox(-1.0F, -2.0F, -14.0F, 2.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -13.0F, -15.0F, 0.2602503F, 0.0F, 0.0F));

		PartDefinition tooth4 = partdefinition.addOrReplaceChild("tooth4",
				CubeListBuilder.create().texOffs(90, 111).addBox(-5.5F, 1.5F, -23.5F, 3.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -6.0F, -0.2230717F, 0.0F, 0.0F));

		PartDefinition tooth5 = partdefinition.addOrReplaceChild("tooth5",
				CubeListBuilder.create().texOffs(90, 111).addBox(2.5F, 1.5F, -23.5F, 3.0F, 2.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.0F, -6.0F, -0.2230717F, 0.0F, 0.0F));

		PartDefinition lowerjawbase = partdefinition.addOrReplaceChild("lowerjawbase",
				CubeListBuilder.create().texOffs(90, 91).addBox(-5.0F, -1.0F, -15.5F, 10.0F, 2.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -6.0F));

		PartDefinition lowerjawbasepart1 = partdefinition.addOrReplaceChild("lowerjawbasepart1",
				CubeListBuilder.create().texOffs(0, 69).addBox(-5.0F, -3.0F, -15.5F, 1.0F, 2.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -6.0F));

		PartDefinition lowerjawbasepart2 = partdefinition.addOrReplaceChild("lowerjawbasepart2",
				CubeListBuilder.create().texOffs(0, 69).addBox(4.0F, -3.0F, -15.5F, 1.0F, 2.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -6.0F));

		PartDefinition lowerjawbasepart3 = partdefinition.addOrReplaceChild("lowerjawbasepart3",
				CubeListBuilder.create().texOffs(0, 88).addBox(-4.0F, -2.0F, -15.5F, 1.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -6.0F));

		PartDefinition lowerjawbasepart4 = partdefinition.addOrReplaceChild("lowerjawbasepart4",
				CubeListBuilder.create().texOffs(0, 88).addBox(3.0F, -2.0F, -15.5F, 1.0F, 1.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -6.0F));

		PartDefinition lowerjawbasepart5 = partdefinition.addOrReplaceChild("lowerjawbasepart5",
				CubeListBuilder.create().texOffs(35, 134).addBox(5.0F, -5.0F, -16.5F, 2.0F, 4.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -6.0F));

		PartDefinition lowerjawbasepart6 = partdefinition.addOrReplaceChild("lowerjawbasepart6",
				CubeListBuilder.create().texOffs(35, 109).addBox(-7.0F, -5.0F, -16.5F, 2.0F, 4.0F, 20.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -6.0F));

		PartDefinition lowerjawbasepart7 = partdefinition.addOrReplaceChild("lowerjawbasepart7",
				CubeListBuilder.create().texOffs(73, 101).addBox(-6.0F, -3.0F, -19.5F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -6.0F));

		PartDefinition lowerjawbasepart8 = partdefinition.addOrReplaceChild("lowerjawbasepart8",
				CubeListBuilder.create().texOffs(73, 101).addBox(2.0F, -3.0F, -19.5F, 4.0F, 3.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -6.0F));

		PartDefinition lowerjawbasepart9 = partdefinition.addOrReplaceChild("lowerjawbasepart9",
				CubeListBuilder.create().texOffs(95, 72).addBox(-2.0F, -2.0F, -18.5F, 4.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -6.0F));

		PartDefinition lowerjawbasepart10 = partdefinition.addOrReplaceChild("lowerjawbasepart10",
				CubeListBuilder.create().texOffs(0, 106).addBox(-8.0F, -3.0F, -12.5F, 1.0F, 2.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -6.0F));

		PartDefinition lowerjawbasepart11 = partdefinition.addOrReplaceChild("lowerjawbasepart11",
				CubeListBuilder.create().texOffs(0, 106).addBox(7.0F, -3.0F, -12.5F, 1.0F, 2.0F, 16.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.0F, -6.0F));

		PartDefinition arm1start = partdefinition.addOrReplaceChild("arm1start",
				CubeListBuilder.create().texOffs(0, 50).addBox(-0.5F, -1.0F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -11.0F, -14.0F));

		PartDefinition arm1 = partdefinition.addOrReplaceChild("arm1",
				CubeListBuilder.create().texOffs(9, 125).addBox(-0.5F, -1.0F, -1.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -11.0F, -14.0F, -0.8922867F, 0.0F, 0.0F));

		PartDefinition arm1part2 = partdefinition.addOrReplaceChild("arm1part2",
				CubeListBuilder.create().texOffs(9, 133).addBox(-0.5F, -1.0F, -1.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(7.0F, -9.0F, -16.5F, 0.7435722F, 0.0F, 0.0F));

		PartDefinition arm1end = partdefinition.addOrReplaceChild("arm1end",
				CubeListBuilder.create().texOffs(9, 141).addBox(1.0F, 3.0F, 1.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(6.0F, -9.0F, -16.5F, 0.7435722F, 0.0F, 0.0F));

		PartDefinition arm2start = partdefinition.addOrReplaceChild("arm2start",
				CubeListBuilder.create().texOffs(0, 50).addBox(-2.5F, -1.0F, -1.0F, 3.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, -11.0F, -14.0F));

		PartDefinition arm2 = partdefinition.addOrReplaceChild("arm2",
				CubeListBuilder.create().texOffs(0, 125).addBox(-1.5F, -1.0F, -1.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -11.0F, -14.0F, -0.8922867F, 0.0F, 0.0F));

		PartDefinition arm2part2 = partdefinition.addOrReplaceChild("arm2part2",
				CubeListBuilder.create().texOffs(0, 133).addBox(-1.5F, -1.0F, -1.0F, 2.0F, 5.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -9.0F, -16.5F, 0.7435722F, 0.0F, 0.0F));

		PartDefinition arm2end = partdefinition.addOrReplaceChild("arm2end",
				CubeListBuilder.create().texOffs(0, 141).addBox(-1.0F, 3.0F, 1.0F, 1.0F, 1.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.0F, -9.0F, -16.5F, 0.7435722F, 0.0F, 0.0F));

		PartDefinition eye1 = partdefinition.addOrReplaceChild("eye1",
				CubeListBuilder.create().texOffs(36, 37).addBox(-0.5F, -1.0F, -1.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(6.5F, -10.0F, -11.0F));

		PartDefinition eye2 = partdefinition.addOrReplaceChild("eye2",
				CubeListBuilder.create().texOffs(36, 37).addBox(-0.5F, -1.0F, -1.0F, 1.0F, 2.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offset(-6.5F, -10.0F, -11.0F));

		return LayerDefinition.create(meshdefinition, 512, 256);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedSpitBugModelAnimation.ConvertedSpitBugModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedSpitBugModelAnimation.ConvertedSpitBugModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.legintersection.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legintersectionpart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.legintersectionpart3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1startpart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1startpart3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part2b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part2c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part2d.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part3b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg1part3c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2startpart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2startpart3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part2b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part2c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part2d.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part3b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg2part3c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3startpart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3startpart3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part2b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part2c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part2d.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part3b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg3part3c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4startpart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4startpart3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part2b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part2c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part2d.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part3b.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.leg4part3c.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.bodybasepart15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawbasepart1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawbasepart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.upperjawbasepart3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.tooth5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerjawbase.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerjawbasepart1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerjawbasepart2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerjawbasepart3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerjawbasepart4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerjawbasepart5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerjawbasepart6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerjawbasepart7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerjawbasepart8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerjawbasepart9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerjawbasepart10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lowerjawbasepart11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm1start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm1part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm1end.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm2start.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm2part2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.arm2end.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.eye2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
