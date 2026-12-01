package com.modport.lostinfinity.client.model;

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
import com.modport.lostinfinity.client.model.animation.*;
import org.joml.Vector3f;

public class ConvertedEntityVycelliaModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_vycellia_model"), "main");
	private final ModelPart Body;
	private final ModelPart Claw1;
	private final ModelPart Body_r1;
	private final ModelPart Body_r2;
	private final ModelPart Body_r3;
	private final ModelPart Claw3;
	private final ModelPart Body_r4;
	private final ModelPart Body_r5;
	private final ModelPart Body_r6;
	private final ModelPart Claw2;
	private final ModelPart Body_r7;
	private final ModelPart Body_r8;
	private final ModelPart Body_r9;
	private final ModelPart Claw4;
	private final ModelPart Body_r10;
	private final ModelPart Body_r11;
	private final ModelPart Body_r12;
	private final ModelPart Head;
	private final ModelPart RightArm;
	private final ModelPart RightArm_r1;
	private final ModelPart WebBall;
	private final ModelPart RightArm_r2;
	private final ModelPart LeftArm;
	private final ModelPart RightArm_r3;
	private final ModelPart LeftLeg;
	private final ModelPart RightLeg;
	private final ModelPart Body2;
	private final ModelPart Claw5;
	private final ModelPart Body_r13;
	private final ModelPart Body_r14;
	private final ModelPart Body_r15;
	private final ModelPart Claw9;
	private final ModelPart Body_r16;
	private final ModelPart Body_r17;
	private final ModelPart Body_r18;
	private final ModelPart Claw11;
	private final ModelPart Body_r19;
	private final ModelPart Body_r20;
	private final ModelPart Body_r21;
	private final ModelPart Claw10;
	private final ModelPart Body_r22;
	private final ModelPart Body_r23;
	private final ModelPart Body_r24;
	private final ModelPart Claw12;
	private final ModelPart Body_r25;
	private final ModelPart Body_r26;
	private final ModelPart Body_r27;
	private final ModelPart Claw6;
	private final ModelPart Body_r28;
	private final ModelPart Body_r29;
	private final ModelPart Body_r30;
	private final ModelPart Claw7;
	private final ModelPart Body_r31;
	private final ModelPart Body_r32;
	private final ModelPart Body_r33;
	private final ModelPart Claw8;
	private final ModelPart Body_r34;
	private final ModelPart Body_r35;
	private final ModelPart Body_r36;
	private final ModelPart Head2;
	private final ModelPart RightArm2;
	private final ModelPart RightArm_r4;
	private final ModelPart WebBall2;
	private final ModelPart RightArm_r5;
	private final ModelPart LeftArm2;
	private final ModelPart RightArm_r6;
	private final ModelPart SpidLeg1;
	private final ModelPart Body_r37;
	private final ModelPart SpidLeg5;
	private final ModelPart Body_r38;
	private final ModelPart SpidLeg3;
	private final ModelPart Body_r39;
	private final ModelPart SpidLeg7;
	private final ModelPart Body_r40;
	private final ModelPart SpidLeg4;
	private final ModelPart Body_r41;
	private final ModelPart SpidLeg8;
	private final ModelPart Body_r42;
	private final ModelPart SpidLeg2;
	private final ModelPart Body_r43;
	private final ModelPart SpidLeg6;
	private final ModelPart Body_r44;

	public ConvertedEntityVycelliaModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Claw1 = this.Body.getChild("Claw1");
		this.Body_r1 = this.Claw1.getChild("Body_r1");
		this.Body_r2 = this.Claw1.getChild("Body_r2");
		this.Body_r3 = this.Claw1.getChild("Body_r3");
		this.Claw3 = this.Body.getChild("Claw3");
		this.Body_r4 = this.Claw3.getChild("Body_r4");
		this.Body_r5 = this.Claw3.getChild("Body_r5");
		this.Body_r6 = this.Claw3.getChild("Body_r6");
		this.Claw2 = this.Body.getChild("Claw2");
		this.Body_r7 = this.Claw2.getChild("Body_r7");
		this.Body_r8 = this.Claw2.getChild("Body_r8");
		this.Body_r9 = this.Claw2.getChild("Body_r9");
		this.Claw4 = this.Body.getChild("Claw4");
		this.Body_r10 = this.Claw4.getChild("Body_r10");
		this.Body_r11 = this.Claw4.getChild("Body_r11");
		this.Body_r12 = this.Claw4.getChild("Body_r12");
		this.Head = root.getChild("Head");
		this.RightArm = root.getChild("RightArm");
		this.RightArm_r1 = this.RightArm.getChild("RightArm_r1");
		this.WebBall = this.RightArm.getChild("WebBall");
		this.RightArm_r2 = this.WebBall.getChild("RightArm_r2");
		this.LeftArm = root.getChild("LeftArm");
		this.RightArm_r3 = this.LeftArm.getChild("RightArm_r3");
		this.LeftLeg = root.getChild("LeftLeg");
		this.RightLeg = root.getChild("RightLeg");
		this.Body2 = root.getChild("Body2");
		this.Claw5 = this.Body2.getChild("Claw5");
		this.Body_r13 = this.Claw5.getChild("Body_r13");
		this.Body_r14 = this.Claw5.getChild("Body_r14");
		this.Body_r15 = this.Claw5.getChild("Body_r15");
		this.Claw9 = this.Body2.getChild("Claw9");
		this.Body_r16 = this.Claw9.getChild("Body_r16");
		this.Body_r17 = this.Claw9.getChild("Body_r17");
		this.Body_r18 = this.Claw9.getChild("Body_r18");
		this.Claw11 = this.Body2.getChild("Claw11");
		this.Body_r19 = this.Claw11.getChild("Body_r19");
		this.Body_r20 = this.Claw11.getChild("Body_r20");
		this.Body_r21 = this.Claw11.getChild("Body_r21");
		this.Claw10 = this.Body2.getChild("Claw10");
		this.Body_r22 = this.Claw10.getChild("Body_r22");
		this.Body_r23 = this.Claw10.getChild("Body_r23");
		this.Body_r24 = this.Claw10.getChild("Body_r24");
		this.Claw12 = this.Body2.getChild("Claw12");
		this.Body_r25 = this.Claw12.getChild("Body_r25");
		this.Body_r26 = this.Claw12.getChild("Body_r26");
		this.Body_r27 = this.Claw12.getChild("Body_r27");
		this.Claw6 = this.Body2.getChild("Claw6");
		this.Body_r28 = this.Claw6.getChild("Body_r28");
		this.Body_r29 = this.Claw6.getChild("Body_r29");
		this.Body_r30 = this.Claw6.getChild("Body_r30");
		this.Claw7 = this.Body2.getChild("Claw7");
		this.Body_r31 = this.Claw7.getChild("Body_r31");
		this.Body_r32 = this.Claw7.getChild("Body_r32");
		this.Body_r33 = this.Claw7.getChild("Body_r33");
		this.Claw8 = this.Body2.getChild("Claw8");
		this.Body_r34 = this.Claw8.getChild("Body_r34");
		this.Body_r35 = this.Claw8.getChild("Body_r35");
		this.Body_r36 = this.Claw8.getChild("Body_r36");
		this.Head2 = root.getChild("Head2");
		this.RightArm2 = root.getChild("RightArm2");
		this.RightArm_r4 = this.RightArm2.getChild("RightArm_r4");
		this.WebBall2 = this.RightArm2.getChild("WebBall2");
		this.RightArm_r5 = this.WebBall2.getChild("RightArm_r5");
		this.LeftArm2 = root.getChild("LeftArm2");
		this.RightArm_r6 = this.LeftArm2.getChild("RightArm_r6");
		this.SpidLeg1 = root.getChild("SpidLeg1");
		this.Body_r37 = this.SpidLeg1.getChild("Body_r37");
		this.SpidLeg5 = root.getChild("SpidLeg5");
		this.Body_r38 = this.SpidLeg5.getChild("Body_r38");
		this.SpidLeg3 = root.getChild("SpidLeg3");
		this.Body_r39 = this.SpidLeg3.getChild("Body_r39");
		this.SpidLeg7 = root.getChild("SpidLeg7");
		this.Body_r40 = this.SpidLeg7.getChild("Body_r40");
		this.SpidLeg4 = root.getChild("SpidLeg4");
		this.Body_r41 = this.SpidLeg4.getChild("Body_r41");
		this.SpidLeg8 = root.getChild("SpidLeg8");
		this.Body_r42 = this.SpidLeg8.getChild("Body_r42");
		this.SpidLeg2 = root.getChild("SpidLeg2");
		this.Body_r43 = this.SpidLeg2.getChild("Body_r43");
		this.SpidLeg6 = root.getChild("SpidLeg6");
		this.Body_r44 = this.SpidLeg6.getChild("Body_r44");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, -4.0F, -1.0F, 8.0F, 12.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(1, 37).addBox(-4.5F, -3.0F, -3.5F, 9.0F, 18.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(39, 18).addBox(-1.0F, -4.0F, -2.0F, 2.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(17, 32).addBox(-3.0F, 5.0F, -1.5F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(17, 32).addBox(-3.0F, 2.0F, -1.5F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(17, 32).addBox(-3.0F, -1.0F, -1.5F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(17, 32).addBox(-3.0F, -4.0F, -1.5F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -24.0F, 0.0F));

		PartDefinition Claw1 = Body.addOrReplaceChild("Claw1",
				CubeListBuilder.create(), PartPose.offsetAndRotation(1.5F, 3.0F, 3.5F, -0.4363F, 0.0F, 0.0F));

		PartDefinition Body_r1 = Claw1.addOrReplaceChild("Body_r1",
				CubeListBuilder.create().texOffs(43, 53).addBox(-1.0F, -3.0F, -1.5906F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(13.4427004F, -14.8285999F, -4.4094F, 0.6109F, 0.0F, 0.6981F));

		PartDefinition Body_r2 = Claw1.addOrReplaceChild("Body_r2",
				CubeListBuilder.create().texOffs(34, 51).addBox(-1.0F, -2.0F, -4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(11.9273996F, -13.0228004F, 0.0F, 0.4363F, 0.0F, 0.6981F));

		PartDefinition Body_r3 = Claw1.addOrReplaceChild("Body_r3",
				CubeListBuilder.create().texOffs(34, 36).addBox(-1.0F, -11.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.6981F));

		PartDefinition Claw3 = Body.addOrReplaceChild("Claw3",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-1.5F, 3.0F, 3.5F, -0.4363F, 0.0F, 0.0F));

		PartDefinition Body_r4 = Claw3.addOrReplaceChild("Body_r4",
				CubeListBuilder.create().texOffs(43, 53).mirror().addBox(-1.0F, -3.0F, -1.5906F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(-13.4427004F, -14.8285999F, -4.4094F, 0.6109F, 0.0F, -0.6981F));

		PartDefinition Body_r5 = Claw3.addOrReplaceChild("Body_r5",
				CubeListBuilder.create().texOffs(34, 51).mirror().addBox(-1.0F, -2.0F, -4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(-11.9273996F, -13.0228004F, 0.0F, 0.4363F, 0.0F, -0.6981F));

		PartDefinition Body_r6 = Claw3.addOrReplaceChild("Body_r6",
				CubeListBuilder.create().texOffs(34, 36).mirror().addBox(-1.0F, -11.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-1.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.6981F));

		PartDefinition Claw2 = Body.addOrReplaceChild("Claw2",
				CubeListBuilder.create(), PartPose.offsetAndRotation(1.5F, 6.0F, 3.5F, -0.4363F, 0.0F, 1.4835F));

		PartDefinition Body_r7 = Claw2.addOrReplaceChild("Body_r7",
				CubeListBuilder.create().texOffs(43, 53).addBox(-1.0F, -3.0F, -1.5906F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(13.4427004F, -14.8285999F, -4.4094F, 0.6109F, 0.0F, 0.6981F));

		PartDefinition Body_r8 = Claw2.addOrReplaceChild("Body_r8",
				CubeListBuilder.create().texOffs(34, 51).addBox(-1.0F, -2.0F, -4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(11.9273996F, -13.0228004F, 0.0F, 0.4363F, 0.0F, 0.6981F));

		PartDefinition Body_r9 = Claw2.addOrReplaceChild("Body_r9",
				CubeListBuilder.create().texOffs(34, 36).addBox(-1.0F, -11.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.6981F));

		PartDefinition Claw4 = Body.addOrReplaceChild("Claw4",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-1.5F, 6.0F, 3.5F, -0.4363F, 0.0F, -1.4835F));

		PartDefinition Body_r10 = Claw4.addOrReplaceChild("Body_r10",
				CubeListBuilder.create().texOffs(43, 53).mirror().addBox(-1.0F, -3.0F, -1.5906F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(-13.4427004F, -14.8285999F, -4.4094F, 0.6109F, 0.0F, -0.6981F));

		PartDefinition Body_r11 = Claw4.addOrReplaceChild("Body_r11",
				CubeListBuilder.create().texOffs(34, 51).mirror().addBox(-1.0F, -2.0F, -4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(-11.9273996F, -13.0228004F, 0.0F, 0.4363F, 0.0F, -0.6981F));

		PartDefinition Body_r12 = Claw4.addOrReplaceChild("Body_r12",
				CubeListBuilder.create().texOffs(34, 36).mirror().addBox(-1.0F, -11.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-1.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.6981F));

		PartDefinition Head = partdefinition.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -12.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.05F)).texOffs(64, 0).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 4.0F, 8.0F, new CubeDeformation(0.05F)).texOffs(32, 0).addBox(-4.0F, -12.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.1F)), PartPose.offset(0.0F, -24.0F, 0.0F));

		PartDefinition RightArm = partdefinition.addOrReplaceChild("RightArm",
				CubeListBuilder.create(), PartPose.offset(-4.0F, -25.0F, 1.0F));

		PartDefinition RightArm_r1 = RightArm.addOrReplaceChild("RightArm_r1",
				CubeListBuilder.create().texOffs(32, 33).addBox(2.0F, -2.0F, 1.0F, 7.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(32, 33).addBox(2.0F, -5.0F, 1.0F, 7.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(52, 34).addBox(2.0F, -2.0F, -1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(52, 34).addBox(2.0F, -5.0F, -1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(47, 36).addBox(1.0F, 6.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(47, 36).addBox(-2.0F, 6.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(47, 36).addBox(-2.0F, 6.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(47, 36).addBox(1.0F, 6.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(48, 38).addBox(-2.0F, 10.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(48, 17).addBox(-2.0F, -6.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 3.0F, 0.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition WebBall = RightArm.addOrReplaceChild("WebBall",
				CubeListBuilder.create(), PartPose.offset(-7.6338F, 11.2446003F, -6.0F));

		PartDefinition RightArm_r2 = WebBall.addOrReplaceChild("RightArm_r2",
				CubeListBuilder.create().texOffs(52, 39).addBox(-10.0F, -2.0F, -7.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(-4.0F)), PartPose.offsetAndRotation(4.6338F, -3.2446001F, 1.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition LeftArm = partdefinition.addOrReplaceChild("LeftArm",
				CubeListBuilder.create(), PartPose.offset(4.0F, -25.0F, 1.0F));

		PartDefinition RightArm_r3 = LeftArm.addOrReplaceChild("RightArm_r3",
				CubeListBuilder.create().texOffs(32, 33).mirror().addBox(-9.0F, -2.0F, 1.0F, 7.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(32, 33).mirror().addBox(-9.0F, -5.0F, 1.0F, 7.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(52, 34).mirror().addBox(-7.0F, -2.0F, -1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(52, 34).mirror().addBox(-7.0F, -5.0F, -1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(47, 36).mirror().addBox(-2.0F, 6.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(47, 36).mirror().addBox(1.0F, 6.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(47, 36).mirror().addBox(1.0F, 6.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(47, 36).mirror().addBox(-2.0F, 6.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(48, 38).mirror().addBox(-2.0F, 10.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(48, 17).mirror().addBox(-2.0F, -6.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(6.0F, 3.0F, 0.0F, 0.0F, 0.0F, -0.1745F));

		PartDefinition LeftLeg = partdefinition.addOrReplaceChild("LeftLeg",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-1.8F, -4.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(1.9F, -12.0F, 0.0F));

		PartDefinition RightLeg = partdefinition.addOrReplaceChild("RightLeg",
				CubeListBuilder.create().texOffs(0, 16).addBox(-2.2F, -4.0F, -2.0F, 4.0F, 16.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.9F, -12.0F, 0.0F));

		PartDefinition Body2 = partdefinition.addOrReplaceChild("Body2",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, -4.0F, -1.0F, 8.0F, 12.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(1, 37).addBox(-4.5F, -3.0F, -3.5F, 9.0F, 18.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(68, 16).addBox(-5.5F, 15.0F, -5.5F, 11.0F, 5.0F, 18.0F, new CubeDeformation(0.0F)).texOffs(108, 24).addBox(1.5F, 13.0F, 4.5F, 3.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(108, 24).addBox(-4.5F, 13.0F, 4.5F, 3.0F, 2.0F, 7.0F, new CubeDeformation(0.0F)).texOffs(39, 18).addBox(-1.0F, -4.0F, -2.0F, 2.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(39, 18).addBox(-1.0F, 4.0F, -1.0F, 2.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(17, 32).addBox(-3.0F, 5.0F, -1.5F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(17, 32).addBox(-3.0F, 9.0F, -0.5F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(17, 32).addBox(-3.0F, 12.0F, -0.5F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(17, 32).addBox(-3.0F, 2.0F, -1.5F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(17, 32).addBox(-3.0F, -1.0F, -1.5F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(17, 32).addBox(-3.0F, -4.0F, -1.5F, 6.0F, 2.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -24.0F, 0.0F));

		PartDefinition Claw5 = Body2.addOrReplaceChild("Claw5",
				CubeListBuilder.create(), PartPose.offsetAndRotation(1.5F, 3.0F, 3.5F, -0.4363F, 0.0F, 0.0F));

		PartDefinition Body_r13 = Claw5.addOrReplaceChild("Body_r13",
				CubeListBuilder.create().texOffs(43, 53).addBox(-1.0F, -3.0F, -1.5906F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(13.4427004F, -14.8285999F, -4.4094F, 0.6109F, 0.0F, 0.6981F));

		PartDefinition Body_r14 = Claw5.addOrReplaceChild("Body_r14",
				CubeListBuilder.create().texOffs(34, 51).addBox(-1.0F, -2.0F, -4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(11.9273996F, -13.0228004F, 0.0F, 0.4363F, 0.0F, 0.6981F));

		PartDefinition Body_r15 = Claw5.addOrReplaceChild("Body_r15",
				CubeListBuilder.create().texOffs(34, 36).addBox(-1.0F, -11.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.6981F));

		PartDefinition Claw9 = Body2.addOrReplaceChild("Claw9",
				CubeListBuilder.create(), PartPose.offsetAndRotation(1.5F, 3.0F, 3.5F, -0.4363F, 0.0F, 0.48F));

		PartDefinition Body_r16 = Claw9.addOrReplaceChild("Body_r16",
				CubeListBuilder.create().texOffs(43, 53).addBox(0.0F, -3.0F, -1.5906F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(13.4427004F, -14.8285999F, -4.4094F, 0.6109F, 0.0F, 0.6981F));

		PartDefinition Body_r17 = Claw9.addOrReplaceChild("Body_r17",
				CubeListBuilder.create().texOffs(34, 51).addBox(0.0F, -2.0F, -4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(11.9273996F, -13.0228004F, 0.0F, 0.4363F, 0.0F, 0.6981F));

		PartDefinition Body_r18 = Claw9.addOrReplaceChild("Body_r18",
				CubeListBuilder.create().texOffs(34, 36).addBox(0.0F, -11.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.6981F));

		PartDefinition Claw11 = Body2.addOrReplaceChild("Claw11",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-1.5F, 3.0F, 3.5F, -0.4363F, 0.0F, -0.48F));

		PartDefinition Body_r19 = Claw11.addOrReplaceChild("Body_r19",
				CubeListBuilder.create().texOffs(43, 53).mirror().addBox(-2.0F, -3.0F, -1.5906F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(-13.4427004F, -14.8285999F, -4.4094F, 0.6109F, 0.0F, -0.6981F));

		PartDefinition Body_r20 = Claw11.addOrReplaceChild("Body_r20",
				CubeListBuilder.create().texOffs(34, 51).mirror().addBox(-2.0F, -2.0F, -4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(-11.9273996F, -13.0228004F, 0.0F, 0.4363F, 0.0F, -0.6981F));

		PartDefinition Body_r21 = Claw11.addOrReplaceChild("Body_r21",
				CubeListBuilder.create().texOffs(34, 36).mirror().addBox(-2.0F, -11.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-1.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.6981F));

		PartDefinition Claw10 = Body2.addOrReplaceChild("Claw10",
				CubeListBuilder.create(), PartPose.offsetAndRotation(1.5F, 3.0F, 3.5F, -0.4363F, 0.0F, 1.0036F));

		PartDefinition Body_r22 = Claw10.addOrReplaceChild("Body_r22",
				CubeListBuilder.create().texOffs(43, 53).addBox(0.0F, -3.0F, -1.5906F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(13.4427004F, -14.8285999F, -4.4094F, 0.6109F, 0.0F, 0.6981F));

		PartDefinition Body_r23 = Claw10.addOrReplaceChild("Body_r23",
				CubeListBuilder.create().texOffs(34, 51).addBox(0.0F, -2.0F, -4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(11.9273996F, -13.0228004F, 0.0F, 0.4363F, 0.0F, 0.6981F));

		PartDefinition Body_r24 = Claw10.addOrReplaceChild("Body_r24",
				CubeListBuilder.create().texOffs(34, 36).addBox(0.0F, -11.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.6981F));

		PartDefinition Claw12 = Body2.addOrReplaceChild("Claw12",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-1.5F, 3.0F, 3.5F, -0.4363F, 0.0F, -1.0036F));

		PartDefinition Body_r25 = Claw12.addOrReplaceChild("Body_r25",
				CubeListBuilder.create().texOffs(43, 53).mirror().addBox(-2.0F, -3.0F, -1.5906F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(-13.4427004F, -14.8285999F, -4.4094F, 0.6109F, 0.0F, -0.6981F));

		PartDefinition Body_r26 = Claw12.addOrReplaceChild("Body_r26",
				CubeListBuilder.create().texOffs(34, 51).mirror().addBox(-2.0F, -2.0F, -4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(-11.9273996F, -13.0228004F, 0.0F, 0.4363F, 0.0F, -0.6981F));

		PartDefinition Body_r27 = Claw12.addOrReplaceChild("Body_r27",
				CubeListBuilder.create().texOffs(34, 36).mirror().addBox(-2.0F, -11.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-1.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.6981F));

		PartDefinition Claw6 = Body2.addOrReplaceChild("Claw6",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-1.5F, 3.0F, 3.5F, -0.4363F, 0.0F, 0.0F));

		PartDefinition Body_r28 = Claw6.addOrReplaceChild("Body_r28",
				CubeListBuilder.create().texOffs(43, 53).mirror().addBox(-1.0F, -3.0F, -1.5906F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(-13.4427004F, -14.8285999F, -4.4094F, 0.6109F, 0.0F, -0.6981F));

		PartDefinition Body_r29 = Claw6.addOrReplaceChild("Body_r29",
				CubeListBuilder.create().texOffs(34, 51).mirror().addBox(-1.0F, -2.0F, -4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(-11.9273996F, -13.0228004F, 0.0F, 0.4363F, 0.0F, -0.6981F));

		PartDefinition Body_r30 = Claw6.addOrReplaceChild("Body_r30",
				CubeListBuilder.create().texOffs(34, 36).mirror().addBox(-1.0F, -11.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-1.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.6981F));

		PartDefinition Claw7 = Body2.addOrReplaceChild("Claw7",
				CubeListBuilder.create(), PartPose.offsetAndRotation(1.5F, 6.0F, 3.5F, -0.4363F, 0.0F, 1.2217F));

		PartDefinition Body_r31 = Claw7.addOrReplaceChild("Body_r31",
				CubeListBuilder.create().texOffs(43, 53).addBox(-1.0F, -3.0F, -1.5906F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(13.4427004F, -14.8285999F, -4.4094F, 0.6109F, 0.0F, 0.6981F));

		PartDefinition Body_r32 = Claw7.addOrReplaceChild("Body_r32",
				CubeListBuilder.create().texOffs(34, 51).addBox(-1.0F, -2.0F, -4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(11.9273996F, -13.0228004F, 0.0F, 0.4363F, 0.0F, 0.6981F));

		PartDefinition Body_r33 = Claw7.addOrReplaceChild("Body_r33",
				CubeListBuilder.create().texOffs(34, 36).addBox(-1.0F, -11.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(1.0F, 0.0F, 0.0F, 0.0F, 0.0F, 0.6981F));

		PartDefinition Claw8 = Body2.addOrReplaceChild("Claw8",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-1.5F, 6.0F, 3.5F, -0.4363F, 0.0F, -1.2217F));

		PartDefinition Body_r34 = Claw8.addOrReplaceChild("Body_r34",
				CubeListBuilder.create().texOffs(43, 53).mirror().addBox(-1.0F, -3.0F, -1.5906F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(-13.4427004F, -14.8285999F, -4.4094F, 0.6109F, 0.0F, -0.6981F));

		PartDefinition Body_r35 = Claw8.addOrReplaceChild("Body_r35",
				CubeListBuilder.create().texOffs(34, 51).mirror().addBox(-1.0F, -2.0F, -4.0F, 2.0F, 8.0F, 2.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(-11.9273996F, -13.0228004F, 0.0F, 0.4363F, 0.0F, -0.6981F));

		PartDefinition Body_r36 = Claw8.addOrReplaceChild("Body_r36",
				CubeListBuilder.create().texOffs(34, 36).mirror().addBox(-1.0F, -11.0F, -1.0F, 2.0F, 12.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-1.0F, 0.0F, 0.0F, 0.0F, 0.0F, -0.6981F));

		PartDefinition Head2 = partdefinition.addOrReplaceChild("Head2",
				CubeListBuilder.create().texOffs(96, 0).addBox(-4.0F, -12.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.05F)).texOffs(64, 0).addBox(-4.0F, -4.0F, -4.0F, 8.0F, 4.0F, 8.0F, new CubeDeformation(0.05F)).texOffs(32, 0).addBox(-4.0F, -12.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.1F)), PartPose.offset(0.0F, -24.0F, 0.0F));

		PartDefinition RightArm2 = partdefinition.addOrReplaceChild("RightArm2",
				CubeListBuilder.create(), PartPose.offset(-4.0F, -25.0F, 1.0F));

		PartDefinition RightArm_r4 = RightArm2.addOrReplaceChild("RightArm_r4",
				CubeListBuilder.create().texOffs(32, 33).addBox(2.0F, -2.0F, 1.0F, 7.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(32, 33).addBox(2.0F, -5.0F, 1.0F, 7.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(52, 34).addBox(2.0F, -2.0F, -1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(52, 34).addBox(2.0F, -5.0F, -1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(47, 36).addBox(1.0F, 6.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(47, 36).addBox(-2.0F, 6.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(47, 36).addBox(-2.0F, 6.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(47, 36).addBox(1.0F, 6.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(48, 38).addBox(-2.0F, 10.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(48, 17).addBox(-2.0F, -6.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-6.0F, 3.0F, 0.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition WebBall2 = RightArm2.addOrReplaceChild("WebBall2",
				CubeListBuilder.create(), PartPose.offset(-6.7940998F, 9.3618002F, -6.0F));

		PartDefinition RightArm_r5 = WebBall2.addOrReplaceChild("RightArm_r5",
				CubeListBuilder.create().texOffs(89, 40).addBox(-9.0F, -0.5F, -3.5F, 11.0F, 5.0F, 5.0F, new CubeDeformation(-2.0F)).texOffs(52, 39).addBox(-4.0F, -4.0F, -7.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(-4.0F)).texOffs(52, 39).addBox(-15.0F, -4.0F, -7.0F, 12.0F, 12.0F, 12.0F, new CubeDeformation(-4.0F)), PartPose.offsetAndRotation(3.7941F, -1.3618F, 1.0F, 0.0F, 0.0F, 0.1745F));

		PartDefinition LeftArm2 = partdefinition.addOrReplaceChild("LeftArm2",
				CubeListBuilder.create(), PartPose.offset(4.0F, -25.0F, 1.0F));

		PartDefinition RightArm_r6 = LeftArm2.addOrReplaceChild("RightArm_r6",
				CubeListBuilder.create().texOffs(32, 33).mirror().addBox(-9.0F, -2.0F, 1.0F, 7.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(32, 33).mirror().addBox(-9.0F, -5.0F, 1.0F, 7.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(52, 34).mirror().addBox(-7.0F, -2.0F, -1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(52, 34).mirror().addBox(-7.0F, -5.0F, -1.0F, 5.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(47, 36).mirror().addBox(-2.0F, 6.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(47, 36).mirror().addBox(1.0F, 6.0F, 1.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(47, 36).mirror().addBox(1.0F, 6.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(47, 36).mirror().addBox(-2.0F, 6.0F, -2.0F, 1.0F, 4.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(48, 38).mirror().addBox(-2.0F, 10.0F, -2.0F, 4.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(48, 17).mirror().addBox(-2.0F, -6.0F, -2.0F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(6.0F, 3.0F, 0.0F, 0.0F, 0.0F, -0.1745F));

		PartDefinition SpidLeg1 = partdefinition.addOrReplaceChild("SpidLeg1",
				CubeListBuilder.create(), PartPose.offset(5.5F, -5.5F, 2.0F));

		PartDefinition Body_r37 = SpidLeg1.addOrReplaceChild("Body_r37",
				CubeListBuilder.create().texOffs(74, 27).addBox(7.5F, 5.5F, -1.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(65, 27).addBox(6.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(62, 14).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(65, 20).addBox(5.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition SpidLeg5 = partdefinition.addOrReplaceChild("SpidLeg5",
				CubeListBuilder.create(), PartPose.offset(-5.5F, -5.5F, 2.0F));

		PartDefinition Body_r38 = SpidLeg5.addOrReplaceChild("Body_r38",
				CubeListBuilder.create().texOffs(74, 27).mirror().addBox(-8.5F, 5.5F, -1.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(65, 27).mirror().addBox(-8.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(62, 14).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(65, 20).mirror().addBox(-9.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition SpidLeg3 = partdefinition.addOrReplaceChild("SpidLeg3",
				CubeListBuilder.create(), PartPose.offset(5.5F, -5.5F, 7.0F));

		PartDefinition Body_r39 = SpidLeg3.addOrReplaceChild("Body_r39",
				CubeListBuilder.create().texOffs(74, 27).addBox(7.5F, 5.5F, -1.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(65, 27).addBox(6.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(62, 14).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(65, 20).addBox(5.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition SpidLeg7 = partdefinition.addOrReplaceChild("SpidLeg7",
				CubeListBuilder.create(), PartPose.offset(-5.5F, -5.5F, 7.0F));

		PartDefinition Body_r40 = SpidLeg7.addOrReplaceChild("Body_r40",
				CubeListBuilder.create().texOffs(74, 27).mirror().addBox(-8.5F, 5.5F, -1.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(65, 27).mirror().addBox(-8.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(62, 14).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(65, 20).mirror().addBox(-9.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition SpidLeg4 = partdefinition.addOrReplaceChild("SpidLeg4",
				CubeListBuilder.create(), PartPose.offsetAndRotation(5.5F, -5.5F, 10.0F, 0.0F, -0.3491F, 0.0F));

		PartDefinition Body_r41 = SpidLeg4.addOrReplaceChild("Body_r41",
				CubeListBuilder.create().texOffs(74, 27).addBox(7.5F, 5.5F, -1.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(65, 27).addBox(6.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(62, 14).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(65, 20).addBox(5.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition SpidLeg8 = partdefinition.addOrReplaceChild("SpidLeg8",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-5.5F, -5.5F, 10.0F, 0.0F, 0.3491F, 0.0F));

		PartDefinition Body_r42 = SpidLeg8.addOrReplaceChild("Body_r42",
				CubeListBuilder.create().texOffs(74, 27).mirror().addBox(-8.5F, 5.5F, -1.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(65, 27).mirror().addBox(-8.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(62, 14).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(65, 20).mirror().addBox(-9.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		PartDefinition SpidLeg2 = partdefinition.addOrReplaceChild("SpidLeg2",
				CubeListBuilder.create(), PartPose.offsetAndRotation(5.5F, -5.5F, -1.0F, 0.0F, 0.4363F, 0.0F));

		PartDefinition Body_r43 = SpidLeg2.addOrReplaceChild("Body_r43",
				CubeListBuilder.create().texOffs(74, 27).addBox(7.5F, 5.5F, -1.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(65, 27).addBox(6.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(62, 14).addBox(-4.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(65, 20).addBox(5.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -1.0F, 0.0F, 0.0F, 0.0F, -0.2618F));

		PartDefinition SpidLeg6 = partdefinition.addOrReplaceChild("SpidLeg6",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-5.5F, -5.5F, -1.0F, 0.0F, -0.4363F, 0.0F));

		PartDefinition Body_r44 = SpidLeg6.addOrReplaceChild("Body_r44",
				CubeListBuilder.create().texOffs(74, 27).mirror().addBox(-8.5F, 5.5F, -1.0F, 1.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(65, 27).mirror().addBox(-8.5F, 1.5F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(62, 14).mirror().addBox(-5.0F, -1.5F, -1.5F, 9.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(65, 20).mirror().addBox(-9.0F, -1.5F, -1.5F, 4.0F, 3.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-3.0F, -1.0F, 0.0F, 0.0F, 0.0F, 0.2618F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityVycelliaModelAnimation.ConvertedEntityVycelliaModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityVycelliaModelAnimation.ConvertedEntityVycelliaModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightLeg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Body2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Head2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.RightArm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.LeftArm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.SpidLeg1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.SpidLeg5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.SpidLeg3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.SpidLeg7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.SpidLeg4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.SpidLeg8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.SpidLeg2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.SpidLeg6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
