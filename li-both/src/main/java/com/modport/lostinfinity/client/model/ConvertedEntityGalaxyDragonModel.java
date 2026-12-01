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
import org.joml.Vector3f;

public class ConvertedEntityGalaxyDragonModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_galaxy_dragon_model"), "main");
	private final ModelPart Body;
	private final ModelPart Neck;
	private final ModelPart Head;
	private final ModelPart JawTop;
	private final ModelPart cube_r1;
	private final ModelPart cube_r2;
	private final ModelPart JawBottom;
	private final ModelPart LegFL;
	private final ModelPart cube_r3;
	private final ModelPart LegFLSeg;
	private final ModelPart cube_r4;
	private final ModelPart cube_r5;
	private final ModelPart cube_r6;
	private final ModelPart cube_r7;
	private final ModelPart cube_r8;
	private final ModelPart cube_r9;
	private final ModelPart cube_r10;
	private final ModelPart LegFR;
	private final ModelPart cube_r11;
	private final ModelPart LegFRSeg;
	private final ModelPart cube_r12;
	private final ModelPart cube_r13;
	private final ModelPart cube_r14;
	private final ModelPart cube_r15;
	private final ModelPart cube_r16;
	private final ModelPart cube_r17;
	private final ModelPart cube_r18;
	private final ModelPart LegBL;
	private final ModelPart cube_r19;
	private final ModelPart LegFLSeg2;
	private final ModelPart cube_r20;
	private final ModelPart cube_r21;
	private final ModelPart cube_r22;
	private final ModelPart cube_r23;
	private final ModelPart cube_r24;
	private final ModelPart cube_r25;
	private final ModelPart cube_r26;
	private final ModelPart LegBR;
	private final ModelPart cube_r27;
	private final ModelPart LegBRSeg;
	private final ModelPart cube_r28;
	private final ModelPart cube_r29;
	private final ModelPart cube_r30;
	private final ModelPart cube_r31;
	private final ModelPart cube_r32;
	private final ModelPart cube_r33;
	private final ModelPart cube_r34;
	private final ModelPart WingL;
	private final ModelPart cube_r35;
	private final ModelPart cube_r36;
	private final ModelPart cube_r37;
	private final ModelPart cube_r38;
	private final ModelPart cube_r39;
	private final ModelPart cube_r40;
	private final ModelPart WingR;
	private final ModelPart cube_r41;
	private final ModelPart cube_r42;
	private final ModelPart cube_r43;
	private final ModelPart cube_r44;
	private final ModelPart cube_r45;
	private final ModelPart cube_r46;
	private final ModelPart Tail_1;
	private final ModelPart Tail_2;
	private final ModelPart Tail_3;

	public ConvertedEntityGalaxyDragonModel(ModelPart root) {
		this.root = root;
		this.Body = root.getChild("Body");
		this.Neck = this.Body.getChild("Neck");
		this.Head = this.Neck.getChild("Head");
		this.JawTop = this.Head.getChild("JawTop");
		this.cube_r1 = this.JawTop.getChild("cube_r1");
		this.cube_r2 = this.JawTop.getChild("cube_r2");
		this.JawBottom = this.Head.getChild("JawBottom");
		this.LegFL = this.Body.getChild("LegFL");
		this.cube_r3 = this.LegFL.getChild("cube_r3");
		this.LegFLSeg = this.LegFL.getChild("LegFLSeg");
		this.cube_r4 = this.LegFLSeg.getChild("cube_r4");
		this.cube_r5 = this.LegFLSeg.getChild("cube_r5");
		this.cube_r6 = this.LegFLSeg.getChild("cube_r6");
		this.cube_r7 = this.LegFLSeg.getChild("cube_r7");
		this.cube_r8 = this.LegFLSeg.getChild("cube_r8");
		this.cube_r9 = this.LegFLSeg.getChild("cube_r9");
		this.cube_r10 = this.LegFLSeg.getChild("cube_r10");
		this.LegFR = this.Body.getChild("LegFR");
		this.cube_r11 = this.LegFR.getChild("cube_r11");
		this.LegFRSeg = this.LegFR.getChild("LegFRSeg");
		this.cube_r12 = this.LegFRSeg.getChild("cube_r12");
		this.cube_r13 = this.LegFRSeg.getChild("cube_r13");
		this.cube_r14 = this.LegFRSeg.getChild("cube_r14");
		this.cube_r15 = this.LegFRSeg.getChild("cube_r15");
		this.cube_r16 = this.LegFRSeg.getChild("cube_r16");
		this.cube_r17 = this.LegFRSeg.getChild("cube_r17");
		this.cube_r18 = this.LegFRSeg.getChild("cube_r18");
		this.LegBL = this.Body.getChild("LegBL");
		this.cube_r19 = this.LegBL.getChild("cube_r19");
		this.LegFLSeg2 = this.LegBL.getChild("LegFLSeg2");
		this.cube_r20 = this.LegFLSeg2.getChild("cube_r20");
		this.cube_r21 = this.LegFLSeg2.getChild("cube_r21");
		this.cube_r22 = this.LegFLSeg2.getChild("cube_r22");
		this.cube_r23 = this.LegFLSeg2.getChild("cube_r23");
		this.cube_r24 = this.LegFLSeg2.getChild("cube_r24");
		this.cube_r25 = this.LegFLSeg2.getChild("cube_r25");
		this.cube_r26 = this.LegFLSeg2.getChild("cube_r26");
		this.LegBR = this.Body.getChild("LegBR");
		this.cube_r27 = this.LegBR.getChild("cube_r27");
		this.LegBRSeg = this.LegBR.getChild("LegBRSeg");
		this.cube_r28 = this.LegBRSeg.getChild("cube_r28");
		this.cube_r29 = this.LegBRSeg.getChild("cube_r29");
		this.cube_r30 = this.LegBRSeg.getChild("cube_r30");
		this.cube_r31 = this.LegBRSeg.getChild("cube_r31");
		this.cube_r32 = this.LegBRSeg.getChild("cube_r32");
		this.cube_r33 = this.LegBRSeg.getChild("cube_r33");
		this.cube_r34 = this.LegBRSeg.getChild("cube_r34");
		this.WingL = this.Body.getChild("WingL");
		this.cube_r35 = this.WingL.getChild("cube_r35");
		this.cube_r36 = this.WingL.getChild("cube_r36");
		this.cube_r37 = this.WingL.getChild("cube_r37");
		this.cube_r38 = this.WingL.getChild("cube_r38");
		this.cube_r39 = this.WingL.getChild("cube_r39");
		this.cube_r40 = this.WingL.getChild("cube_r40");
		this.WingR = this.Body.getChild("WingR");
		this.cube_r41 = this.WingR.getChild("cube_r41");
		this.cube_r42 = this.WingR.getChild("cube_r42");
		this.cube_r43 = this.WingR.getChild("cube_r43");
		this.cube_r44 = this.WingR.getChild("cube_r44");
		this.cube_r45 = this.WingR.getChild("cube_r45");
		this.cube_r46 = this.WingR.getChild("cube_r46");
		this.Tail_1 = this.Body.getChild("Tail_1");
		this.Tail_2 = this.Tail_1.getChild("Tail_2");
		this.Tail_3 = this.Tail_2.getChild("Tail_3");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition Body = partdefinition.addOrReplaceChild("Body",
				CubeListBuilder.create().texOffs(0, 0).addBox(-6.0F, -16.0F, -5.0F, 12.0F, 6.0F, 20.0F, new CubeDeformation(0.0F)).texOffs(59, 20).addBox(-5.0F, -16.0F, 14.0F, 10.0F, 6.0F, 8.0F, new CubeDeformation(-0.2F)), PartPose.offset(0.0F, 23.0F, 0.0F));

		PartDefinition Neck = Body.addOrReplaceChild("Neck",
				CubeListBuilder.create().texOffs(4, 26).addBox(-4.0F, -11.0F, -3.0F, 8.0F, 8.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(91, 1).addBox(-1.0F, -15.0F, -3.0F, 1.0F, 12.0F, 10.0F, new CubeDeformation(0.0F)).texOffs(0, 40).addBox(-5.0F, -4.0F, -4.0F, 10.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, -13.0F, -2.0F, 0.6981F, 0.0F, 0.0F));

		PartDefinition Head = Neck.addOrReplaceChild("Head",
				CubeListBuilder.create().texOffs(0, 57).addBox(-5.0F, -4.5F, -1.0F, 10.0F, 9.0F, 2.0F, new CubeDeformation(0.1F)), PartPose.offsetAndRotation(0.0F, -11.5F, -1.0F, -0.5236F, 0.0F, 0.0F));

		PartDefinition JawTop = Head.addOrReplaceChild("JawTop",
				CubeListBuilder.create().texOffs(83, 43).addBox(-5.0F, -5.0F, -12.0F, 10.0F, 5.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(102, 11).addBox(-1.0F, -9.0F, -12.0F, 1.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(77, 78).addBox(2.0F, -6.0F, -7.0F, 4.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(77, 78).addBox(-6.0F, -6.0F, -7.0F, 4.0F, 3.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(84, 61).addBox(-5.0F, 0.0F, -12.0F, 10.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 0.5F, -1.0F));

		PartDefinition cube_r1 = JawTop.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(112, 0).mirror().addBox(-1.0F, -1.0F, 3.5F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.25F)).mirror(false).texOffs(112, 0).addBox(7.0F, -1.0F, 3.5F, 3.0F, 3.0F, 5.0F, new CubeDeformation(-0.25F)), PartPose.offsetAndRotation(-4.5F, -8.5F, -3.0F, 0.2618F, 0.0F, 0.0F));

		PartDefinition cube_r2 = JawTop.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(44, 8).mirror().addBox(-1.0F, 0.5F, -4.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(44, 8).addBox(7.0F, 0.5F, -4.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.5F, -8.5F, -3.0F, 0.6109F, 0.0F, 0.0F));

		PartDefinition JawBottom = Head.addOrReplaceChild("JawBottom",
				CubeListBuilder.create().texOffs(2, 76).addBox(-4.5F, 0.0F, -12.0F, 9.0F, 4.0F, 12.0F, new CubeDeformation(0.0F)).texOffs(86, 77).addBox(-4.5F, -2.0F, -12.0F, 9.0F, 2.0F, 12.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 0.5F, -1.0F, 0.5672F, 0.0F, 0.0F));

		PartDefinition LegFL = Body.addOrReplaceChild("LegFL",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.0F, 0.0F, -3.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.25F)), PartPose.offset(6.0F, -14.0F, 0.0F));

		PartDefinition cube_r3 = LegFL.addOrReplaceChild("cube_r3",
				CubeListBuilder.create().texOffs(0, 0).addBox(-2.0F, -4.0F, -2.5F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 5.0F, 0.0F, 0.1745F, 0.0F, 0.0F));

		PartDefinition LegFLSeg = LegFL.addOrReplaceChild("LegFLSeg",
				CubeListBuilder.create().texOffs(78, 48).addBox(0.0F, -1.0F, 1.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -6.0F));

		PartDefinition cube_r4 = LegFLSeg.addOrReplaceChild("cube_r4",
				CubeListBuilder.create().texOffs(70, 36).addBox(-1.0F, -3.8794F, -2.684F, 2.0F, 2.0F, 4.0F, new CubeDeformation(-0.55F)), PartPose.offsetAndRotation(0.0F, 0.0F, 2.0F, 1.2217F, 0.1745F, 0.0F));

		PartDefinition cube_r5 = LegFLSeg.addOrReplaceChild("cube_r5",
				CubeListBuilder.create().texOffs(81, 65).addBox(-1.0F, -1.316F, -3.8794F, 2.0F, 2.0F, 5.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 2.0F, -0.3491F, 0.1745F, 0.0F));

		PartDefinition cube_r6 = LegFLSeg.addOrReplaceChild("cube_r6",
				CubeListBuilder.create().texOffs(33, 78).addBox(-3.0F, -2.0F, -3.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(4.0F, 0.0F, 0.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition cube_r7 = LegFLSeg.addOrReplaceChild("cube_r7",
				CubeListBuilder.create().texOffs(70, 36).addBox(-3.0F, -3.0F, -4.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(-0.55F)), PartPose.offsetAndRotation(4.0F, 0.0F, 0.0F, 0.6981F, 0.0F, 0.0F));

		PartDefinition cube_r8 = LegFLSeg.addOrReplaceChild("cube_r8",
				CubeListBuilder.create().texOffs(70, 36).addBox(-1.0F, -3.8794F, -2.684F, 2.0F, 2.0F, 4.0F, new CubeDeformation(-0.55F)), PartPose.offsetAndRotation(4.0F, 0.0F, 2.0F, 1.2217F, -0.1745F, 0.0F));

		PartDefinition cube_r9 = LegFLSeg.addOrReplaceChild("cube_r9",
				CubeListBuilder.create().texOffs(81, 65).addBox(-1.0F, -1.316F, -3.8794F, 2.0F, 2.0F, 5.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(4.0F, 0.0F, 2.0F, -0.3491F, -0.1745F, 0.0F));

		PartDefinition cube_r10 = LegFLSeg.addOrReplaceChild("cube_r10",
				CubeListBuilder.create().texOffs(58, 1).addBox(-2.0F, -3.0F, -3.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(2.0F, -4.0F, 6.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition LegFR = Body.addOrReplaceChild("LegFR",
				CubeListBuilder.create().texOffs(0, 12).mirror().addBox(-4.0F, 0.0F, -3.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.25F)).mirror(false), PartPose.offset(-6.0F, -14.0F, 0.0F));

		PartDefinition cube_r11 = LegFR.addOrReplaceChild("cube_r11",
				CubeListBuilder.create().texOffs(0, 0).mirror().addBox(-2.0F, -4.0F, -2.5F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-2.0F, 5.0F, 0.0F, 0.1745F, 0.0F, 0.0F));

		PartDefinition LegFRSeg = LegFR.addOrReplaceChild("LegFRSeg",
				CubeListBuilder.create().texOffs(78, 48).mirror().addBox(-4.0F, -1.0F, 1.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 14.0F, -6.0F));

		PartDefinition cube_r12 = LegFRSeg.addOrReplaceChild("cube_r12",
				CubeListBuilder.create().texOffs(70, 36).mirror().addBox(-1.0F, -3.8794F, -2.684F, 2.0F, 2.0F, 4.0F, new CubeDeformation(-0.55F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 2.0F, 1.2217F, -0.1745F, 0.0F));

		PartDefinition cube_r13 = LegFRSeg.addOrReplaceChild("cube_r13",
				CubeListBuilder.create().texOffs(81, 65).mirror().addBox(-1.0F, -1.316F, -3.8794F, 2.0F, 2.0F, 5.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 2.0F, -0.3491F, -0.1745F, 0.0F));

		PartDefinition cube_r14 = LegFRSeg.addOrReplaceChild("cube_r14",
				CubeListBuilder.create().texOffs(33, 78).mirror().addBox(1.0F, -2.0F, -3.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(-4.0F, 0.0F, 0.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition cube_r15 = LegFRSeg.addOrReplaceChild("cube_r15",
				CubeListBuilder.create().texOffs(70, 36).mirror().addBox(1.0F, -3.0F, -4.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(-0.55F)).mirror(false), PartPose.offsetAndRotation(-4.0F, 0.0F, 0.0F, 0.6981F, 0.0F, 0.0F));

		PartDefinition cube_r16 = LegFRSeg.addOrReplaceChild("cube_r16",
				CubeListBuilder.create().texOffs(70, 36).mirror().addBox(-1.0F, -3.8794F, -2.684F, 2.0F, 2.0F, 4.0F, new CubeDeformation(-0.55F)).mirror(false), PartPose.offsetAndRotation(-4.0F, 0.0F, 2.0F, 1.2217F, 0.1745F, 0.0F));

		PartDefinition cube_r17 = LegFRSeg.addOrReplaceChild("cube_r17",
				CubeListBuilder.create().texOffs(81, 65).mirror().addBox(-1.0F, -1.316F, -3.8794F, 2.0F, 2.0F, 5.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(-4.0F, 0.0F, 2.0F, -0.3491F, 0.1745F, 0.0F));

		PartDefinition cube_r18 = LegFRSeg.addOrReplaceChild("cube_r18",
				CubeListBuilder.create().texOffs(58, 1).mirror().addBox(-2.0F, -3.0F, -3.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(-2.0F, -4.0F, 6.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition LegBL = Body.addOrReplaceChild("LegBL",
				CubeListBuilder.create().texOffs(0, 12).addBox(0.0F, 0.0F, -3.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.25F)), PartPose.offset(6.0F, -14.0F, 14.0F));

		PartDefinition cube_r19 = LegBL.addOrReplaceChild("cube_r19",
				CubeListBuilder.create().texOffs(67, 7).addBox(-2.0F, -1.0F, -0.5F, 4.0F, 4.0F, 8.0F, new CubeDeformation(-0.1F)).texOffs(84, 0).addBox(-2.0F, -4.0F, -3.5F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, 5.0F, 0.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition LegFLSeg2 = LegBL.addOrReplaceChild("LegFLSeg2",
				CubeListBuilder.create().texOffs(78, 48).addBox(0.0F, -1.0F, 1.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 14.0F, -1.0F));

		PartDefinition cube_r20 = LegFLSeg2.addOrReplaceChild("cube_r20",
				CubeListBuilder.create().texOffs(70, 36).addBox(-1.0F, -3.8794F, -2.684F, 2.0F, 2.0F, 4.0F, new CubeDeformation(-0.55F)), PartPose.offsetAndRotation(0.0F, 0.0F, 2.0F, 1.2217F, 0.3491F, 0.0F));

		PartDefinition cube_r21 = LegFLSeg2.addOrReplaceChild("cube_r21",
				CubeListBuilder.create().texOffs(81, 65).addBox(-1.0F, -1.316F, -3.8794F, 2.0F, 2.0F, 5.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(0.0F, 0.0F, 2.0F, -0.3491F, 0.3491F, 0.0F));

		PartDefinition cube_r22 = LegFLSeg2.addOrReplaceChild("cube_r22",
				CubeListBuilder.create().texOffs(33, 78).addBox(-3.0F, -2.0F, -3.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(4.0F, 0.0F, 0.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition cube_r23 = LegFLSeg2.addOrReplaceChild("cube_r23",
				CubeListBuilder.create().texOffs(70, 36).addBox(-3.0F, -3.0F, -4.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(-0.55F)), PartPose.offsetAndRotation(4.0F, 0.0F, 0.0F, 0.6981F, 0.0F, 0.0F));

		PartDefinition cube_r24 = LegFLSeg2.addOrReplaceChild("cube_r24",
				CubeListBuilder.create().texOffs(70, 36).addBox(-1.0F, -3.8794F, -2.684F, 2.0F, 2.0F, 4.0F, new CubeDeformation(-0.55F)), PartPose.offsetAndRotation(4.0F, 0.0F, 2.0F, 1.2217F, -0.3491F, 0.0F));

		PartDefinition cube_r25 = LegFLSeg2.addOrReplaceChild("cube_r25",
				CubeListBuilder.create().texOffs(81, 65).addBox(-1.0F, -1.316F, -3.8794F, 2.0F, 2.0F, 5.0F, new CubeDeformation(-0.5F)), PartPose.offsetAndRotation(4.0F, 0.0F, 2.0F, -0.3491F, -0.3491F, 0.0F));

		PartDefinition cube_r26 = LegFLSeg2.addOrReplaceChild("cube_r26",
				CubeListBuilder.create().texOffs(58, 1).addBox(-2.0F, -3.0F, -3.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(2.0F, -4.0F, 6.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition LegBR = Body.addOrReplaceChild("LegBR",
				CubeListBuilder.create().texOffs(0, 12).mirror().addBox(-4.0F, 0.0F, -3.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.25F)).mirror(false), PartPose.offset(-6.0F, -14.0F, 14.0F));

		PartDefinition cube_r27 = LegBR.addOrReplaceChild("cube_r27",
				CubeListBuilder.create().texOffs(67, 7).mirror().addBox(-2.0F, -1.0F, -0.5F, 4.0F, 4.0F, 8.0F, new CubeDeformation(-0.1F)).mirror(false).texOffs(84, 0).mirror().addBox(-2.0F, -4.0F, -3.5F, 4.0F, 7.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-2.0F, 5.0F, 0.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition LegBRSeg = LegBR.addOrReplaceChild("LegBRSeg",
				CubeListBuilder.create().texOffs(78, 48).mirror().addBox(-4.0F, -1.0F, 1.0F, 4.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 14.0F, -1.0F));

		PartDefinition cube_r28 = LegBRSeg.addOrReplaceChild("cube_r28",
				CubeListBuilder.create().texOffs(70, 36).mirror().addBox(-1.0F, -3.8794F, -2.684F, 2.0F, 2.0F, 4.0F, new CubeDeformation(-0.55F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 2.0F, 1.2217F, -0.3491F, 0.0F));

		PartDefinition cube_r29 = LegBRSeg.addOrReplaceChild("cube_r29",
				CubeListBuilder.create().texOffs(81, 65).mirror().addBox(-1.0F, -1.316F, -3.8794F, 2.0F, 2.0F, 5.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(0.0F, 0.0F, 2.0F, -0.3491F, -0.3491F, 0.0F));

		PartDefinition cube_r30 = LegBRSeg.addOrReplaceChild("cube_r30",
				CubeListBuilder.create().texOffs(33, 78).mirror().addBox(1.0F, -2.0F, -3.0F, 2.0F, 2.0F, 6.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(-4.0F, 0.0F, 0.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition cube_r31 = LegBRSeg.addOrReplaceChild("cube_r31",
				CubeListBuilder.create().texOffs(70, 36).mirror().addBox(1.0F, -3.0F, -4.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(-0.55F)).mirror(false), PartPose.offsetAndRotation(-4.0F, 0.0F, 0.0F, 0.6981F, 0.0F, 0.0F));

		PartDefinition cube_r32 = LegBRSeg.addOrReplaceChild("cube_r32",
				CubeListBuilder.create().texOffs(70, 36).mirror().addBox(-1.0F, -3.8794F, -2.684F, 2.0F, 2.0F, 4.0F, new CubeDeformation(-0.55F)).mirror(false), PartPose.offsetAndRotation(-4.0F, 0.0F, 2.0F, 1.2217F, 0.3491F, 0.0F));

		PartDefinition cube_r33 = LegBRSeg.addOrReplaceChild("cube_r33",
				CubeListBuilder.create().texOffs(81, 65).mirror().addBox(-1.0F, -1.316F, -3.8794F, 2.0F, 2.0F, 5.0F, new CubeDeformation(-0.5F)).mirror(false), PartPose.offsetAndRotation(-4.0F, 0.0F, 2.0F, -0.3491F, 0.3491F, 0.0F));

		PartDefinition cube_r34 = LegBRSeg.addOrReplaceChild("cube_r34",
				CubeListBuilder.create().texOffs(58, 1).mirror().addBox(-2.0F, -3.0F, -3.0F, 4.0F, 8.0F, 4.0F, new CubeDeformation(-0.2F)).mirror(false), PartPose.offsetAndRotation(-2.0F, -4.0F, 6.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition WingL = Body.addOrReplaceChild("WingL",
				CubeListBuilder.create().texOffs(116, 44).addBox(0.5F, -6.0F, -2.5F, 3.0F, 7.0F, 3.0F, new CubeDeformation(0.0F)).texOffs(0, 43).addBox(-5.0F, -32.0F, -6.0F, 13.0F, 35.0F, 50.0F, new CubeDeformation(-6.0F)).texOffs(0, 75).addBox(1.5F, -21.0F, 4.0F, 1.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)).texOffs(36, 44).addBox(1.5F, -15.0F, 15.0F, 1.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)).texOffs(78, 36).addBox(1.5F, -16.0F, 27.0F, 1.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(3.5F, -16.0F, 4.5F, 0.0F, 0.3491F, 0.5236F));

		PartDefinition cube_r35 = WingL.addOrReplaceChild("cube_r35",
				CubeListBuilder.create().texOffs(118, 82).addBox(-0.5F, -6.5F, -0.5F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -18.5F, -2.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition cube_r36 = WingL.addOrReplaceChild("cube_r36",
				CubeListBuilder.create().texOffs(120, 64).addBox(-1.0F, -7.0F, 1.5F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(2.0F, -18.0F, -1.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition cube_r37 = WingL.addOrReplaceChild("cube_r37",
				CubeListBuilder.create().texOffs(120, 29).addBox(-1.0F, -9.0F, -3.0F, 2.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).texOffs(120, 64).addBox(-1.0F, -3.0F, 0.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -18.0F, -1.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition cube_r38 = WingL.addOrReplaceChild("cube_r38",
				CubeListBuilder.create().texOffs(120, 64).addBox(-1.0F, -7.0F, 1.5F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.1F)), PartPose.offsetAndRotation(2.0F, -8.0F, -1.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition cube_r39 = WingL.addOrReplaceChild("cube_r39",
				CubeListBuilder.create().texOffs(120, 64).addBox(-1.0F, -3.0F, 0.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -8.0F, -1.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition cube_r40 = WingL.addOrReplaceChild("cube_r40",
				CubeListBuilder.create().texOffs(118, 82).addBox(-0.5F, -6.5F, -0.5F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(2.0F, -8.5F, -2.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition WingR = Body.addOrReplaceChild("WingR",
				CubeListBuilder.create().texOffs(116, 44).mirror().addBox(-3.5F, -6.0F, -2.5F, 3.0F, 7.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 43).mirror().addBox(-8.0F, -32.0F, -6.0F, 13.0F, 35.0F, 50.0F, new CubeDeformation(-6.0F)).mirror(false).texOffs(0, 75).mirror().addBox(-2.5F, -21.0F, 4.0F, 1.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)).mirror(false).texOffs(36, 44).mirror().addBox(-2.5F, -15.0F, 15.0F, 1.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)).mirror(false).texOffs(78, 36).mirror().addBox(-2.5F, -16.0F, 27.0F, 1.0F, 6.0F, 6.0F, new CubeDeformation(-1.0F)).mirror(false), PartPose.offsetAndRotation(-3.5F, -16.0F, 4.5F, 0.0F, -0.3491F, -0.5236F));

		PartDefinition cube_r41 = WingR.addOrReplaceChild("cube_r41",
				CubeListBuilder.create().texOffs(118, 82).mirror().addBox(-0.5F, -6.5F, -0.5F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-2.0F, -18.5F, -2.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition cube_r42 = WingR.addOrReplaceChild("cube_r42",
				CubeListBuilder.create().texOffs(120, 64).mirror().addBox(-1.0F, -7.0F, 1.5F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(-2.0F, -18.0F, -1.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition cube_r43 = WingR.addOrReplaceChild("cube_r43",
				CubeListBuilder.create().texOffs(120, 29).mirror().addBox(-1.0F, -9.0F, -3.0F, 2.0F, 3.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(120, 64).mirror().addBox(-1.0F, -3.0F, 0.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-2.0F, -18.0F, -1.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition cube_r44 = WingR.addOrReplaceChild("cube_r44",
				CubeListBuilder.create().texOffs(120, 64).mirror().addBox(-1.0F, -7.0F, 1.5F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.1F)).mirror(false), PartPose.offsetAndRotation(-2.0F, -8.0F, -1.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition cube_r45 = WingR.addOrReplaceChild("cube_r45",
				CubeListBuilder.create().texOffs(120, 64).mirror().addBox(-1.0F, -3.0F, 0.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-2.0F, -8.0F, -1.0F, -0.3491F, 0.0F, 0.0F));

		PartDefinition cube_r46 = WingR.addOrReplaceChild("cube_r46",
				CubeListBuilder.create().texOffs(118, 82).mirror().addBox(-0.5F, -6.5F, -0.5F, 1.0F, 1.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offsetAndRotation(-2.0F, -8.5F, -2.0F, 0.3491F, 0.0F, 0.0F));

		PartDefinition Tail_1 = Body.addOrReplaceChild("Tail_1",
				CubeListBuilder.create().texOffs(88, 28).addBox(-4.0F, -3.0F, -0.4F, 8.0F, 6.0F, 8.0F, new CubeDeformation(-0.4F)), PartPose.offsetAndRotation(0.0F, -13.0F, 21.8F, -0.1745F, 0.0F, 0.0F));

		PartDefinition Tail_2 = Tail_1.addOrReplaceChild("Tail_2",
				CubeListBuilder.create().texOffs(36, 27).addBox(-3.0F, -3.0F, -0.4F, 6.0F, 6.0F, 10.0F, new CubeDeformation(-0.4F)), PartPose.offsetAndRotation(0.0F, 0.0F, 7.2F, -0.1745F, 0.0F, 0.0F));

		PartDefinition Tail_3 = Tail_2.addOrReplaceChild("Tail_3",
				CubeListBuilder.create().texOffs(15, 59).addBox(-3.0F, -3.0F, -0.6F, 6.0F, 6.0F, 10.0F, new CubeDeformation(-0.6F)), PartPose.offsetAndRotation(0.0F, 0.0F, 9.2F, 0.1745F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 128);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("Head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
		this.getAnyDescendantWithName("LegFL").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("LegFR").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("LegBL").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("LegBR").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F) * 1.4F * limbSwingAmount);
		this.getAnyDescendantWithName("WingL").ifPresent(part -> part.zRot += Mth.sin(ageInTicks * 0.3F) * 0.35F);
		this.getAnyDescendantWithName("WingR").ifPresent(part -> part.zRot += -Mth.sin(ageInTicks * 0.3F) * 0.35F);
		this.getAnyDescendantWithName("Tail_1").ifPresent(part -> { part.yRot += Mth.sin(ageInTicks * 0.1F - 0.0F * 0.5F) * 0.12F; part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; });
		this.getAnyDescendantWithName("Tail_2").ifPresent(part -> { part.yRot += Mth.sin(ageInTicks * 0.1F - 1.0F * 0.5F) * 0.12F; });
		this.getAnyDescendantWithName("Tail_3").ifPresent(part -> { part.yRot += Mth.sin(ageInTicks * 0.1F - 2.0F * 0.5F) * 0.12F; });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.Body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
