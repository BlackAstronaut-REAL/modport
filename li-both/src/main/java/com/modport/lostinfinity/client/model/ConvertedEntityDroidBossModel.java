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

public class ConvertedEntityDroidBossModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_droid_boss_model"), "main");
	private final ModelPart head;
	private final ModelPart body;
	private final ModelPart right_arm;
	private final ModelPart left_arm;
	private final ModelPart right_leg;
	private final ModelPart left_leg;
	private final ModelPart left_arm_mk1;
	private final ModelPart right_arm_mk1;
	private final ModelPart left_arm_mk2;
	private final ModelPart left_leg_mk2;
	private final ModelPart right_leg_mk2;
	private final ModelPart body_mk2;
	private final ModelPart body_mk2_rot;
	private final ModelPart right_arm_mk3;
	private final ModelPart right_arm_gravity;
	private final ModelPart left_arm_mk3;
	private final ModelPart claw;
	private final ModelPart cube_r1;
	private final ModelPart head_mk3;
	private final ModelPart right_pipe1;
	private final ModelPart cube_r2;
	private final ModelPart cube_r3;
	private final ModelPart cube_r4;
	private final ModelPart cube_r5;
	private final ModelPart cube_r6;
	private final ModelPart cube_r7;
	private final ModelPart cube_r8;
	private final ModelPart cube_r9;
	private final ModelPart right_pipe2;
	private final ModelPart cube_r10;
	private final ModelPart cube_r11;
	private final ModelPart cube_r12;
	private final ModelPart cube_r13;
	private final ModelPart cube_r14;
	private final ModelPart cube_r15;
	private final ModelPart cube_r16;
	private final ModelPart cube_r17;
	private final ModelPart left_pipe2;
	private final ModelPart cube_r18;
	private final ModelPart cube_r19;
	private final ModelPart cube_r20;
	private final ModelPart cube_r21;
	private final ModelPart cube_r22;
	private final ModelPart cube_r23;
	private final ModelPart cube_r24;
	private final ModelPart cube_r25;
	private final ModelPart left_pipe1;
	private final ModelPart cube_r26;
	private final ModelPart cube_r27;
	private final ModelPart cube_r28;
	private final ModelPart cube_r29;
	private final ModelPart cube_r30;
	private final ModelPart cube_r31;
	private final ModelPart cube_r32;
	private final ModelPart cube_r33;
	private final ModelPart left_arm_mk3_blade;

	public ConvertedEntityDroidBossModel(ModelPart root) {
		this.root = root;
		this.head = root.getChild("head");
		this.body = root.getChild("body");
		this.right_arm = root.getChild("right_arm");
		this.left_arm = root.getChild("left_arm");
		this.right_leg = root.getChild("right_leg");
		this.left_leg = root.getChild("left_leg");
		this.left_arm_mk1 = root.getChild("left_arm_mk1");
		this.right_arm_mk1 = root.getChild("right_arm_mk1");
		this.left_arm_mk2 = root.getChild("left_arm_mk2");
		this.left_leg_mk2 = root.getChild("left_leg_mk2");
		this.right_leg_mk2 = root.getChild("right_leg_mk2");
		this.body_mk2 = root.getChild("body_mk2");
		this.body_mk2_rot = this.body_mk2.getChild("body_mk2_rot");
		this.right_arm_mk3 = root.getChild("right_arm_mk3");
		this.right_arm_gravity = this.right_arm_mk3.getChild("right_arm_gravity");
		this.left_arm_mk3 = root.getChild("left_arm_mk3");
		this.claw = this.left_arm_mk3.getChild("claw");
		this.cube_r1 = this.claw.getChild("cube_r1");
		this.head_mk3 = root.getChild("head_mk3");
		this.right_pipe1 = this.head_mk3.getChild("right_pipe1");
		this.cube_r2 = this.right_pipe1.getChild("cube_r2");
		this.cube_r3 = this.right_pipe1.getChild("cube_r3");
		this.cube_r4 = this.right_pipe1.getChild("cube_r4");
		this.cube_r5 = this.right_pipe1.getChild("cube_r5");
		this.cube_r6 = this.right_pipe1.getChild("cube_r6");
		this.cube_r7 = this.right_pipe1.getChild("cube_r7");
		this.cube_r8 = this.right_pipe1.getChild("cube_r8");
		this.cube_r9 = this.right_pipe1.getChild("cube_r9");
		this.right_pipe2 = this.head_mk3.getChild("right_pipe2");
		this.cube_r10 = this.right_pipe2.getChild("cube_r10");
		this.cube_r11 = this.right_pipe2.getChild("cube_r11");
		this.cube_r12 = this.right_pipe2.getChild("cube_r12");
		this.cube_r13 = this.right_pipe2.getChild("cube_r13");
		this.cube_r14 = this.right_pipe2.getChild("cube_r14");
		this.cube_r15 = this.right_pipe2.getChild("cube_r15");
		this.cube_r16 = this.right_pipe2.getChild("cube_r16");
		this.cube_r17 = this.right_pipe2.getChild("cube_r17");
		this.left_pipe2 = this.head_mk3.getChild("left_pipe2");
		this.cube_r18 = this.left_pipe2.getChild("cube_r18");
		this.cube_r19 = this.left_pipe2.getChild("cube_r19");
		this.cube_r20 = this.left_pipe2.getChild("cube_r20");
		this.cube_r21 = this.left_pipe2.getChild("cube_r21");
		this.cube_r22 = this.left_pipe2.getChild("cube_r22");
		this.cube_r23 = this.left_pipe2.getChild("cube_r23");
		this.cube_r24 = this.left_pipe2.getChild("cube_r24");
		this.cube_r25 = this.left_pipe2.getChild("cube_r25");
		this.left_pipe1 = this.head_mk3.getChild("left_pipe1");
		this.cube_r26 = this.left_pipe1.getChild("cube_r26");
		this.cube_r27 = this.left_pipe1.getChild("cube_r27");
		this.cube_r28 = this.left_pipe1.getChild("cube_r28");
		this.cube_r29 = this.left_pipe1.getChild("cube_r29");
		this.cube_r30 = this.left_pipe1.getChild("cube_r30");
		this.cube_r31 = this.left_pipe1.getChild("cube_r31");
		this.cube_r32 = this.left_pipe1.getChild("cube_r32");
		this.cube_r33 = this.left_pipe1.getChild("cube_r33");
		this.left_arm_mk3_blade = root.getChild("left_arm_mk3_blade");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(0, 0).addBox(-4.0F, -6.0F, -4.0F, 8.0F, 8.0F, 8.0F, new CubeDeformation(0.0F)).texOffs(6, 45).addBox(-4.5F, -6.9F, -4.5F, 9.0F, 9.0F, 9.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -6.0F, 0.0F));

		PartDefinition body = partdefinition.addOrReplaceChild("body",
				CubeListBuilder.create().texOffs(16, 16).addBox(-4.0F, 7.0F, -2.0F, 8.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(34, 0).addBox(-3.0F, -2.0F, -3.0F, 6.0F, 2.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(16, 28).addBox(-5.0F, 0.0F, -3.0F, 10.0F, 7.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -2.0F, 0.0F));

		PartDefinition right_arm = partdefinition.addOrReplaceChild("right_arm",
				CubeListBuilder.create().texOffs(46, 16).addBox(-4.5F, 3.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(44, 53).addBox(-5.0F, -2.0F, -2.5F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(-5.0F, 0.0F, 0.0F));

		PartDefinition left_arm = partdefinition.addOrReplaceChild("left_arm",
				CubeListBuilder.create().texOffs(46, 16).mirror().addBox(0.5F, 3.0F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(44, 53).mirror().addBox(0.0F, -2.0F, -2.5F, 5.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(5.0F, 0.0F, 0.0F));

		PartDefinition right_leg = partdefinition.addOrReplaceChild("right_leg",
				CubeListBuilder.create().texOffs(0, 35).addBox(-1.0F, -1.0F, -2.4F, 2.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)).texOffs(0, 16).addBox(-2.0F, 1.0F, -1.9F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.5F, 11.0F, 0.0F));

		PartDefinition left_leg = partdefinition.addOrReplaceChild("left_leg",
				CubeListBuilder.create().texOffs(0, 16).mirror().addBox(-2.0F, 1.0F, -1.9F, 4.0F, 12.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 35).addBox(-1.0F, -1.0F, -2.4F, 2.0F, 5.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(2.5F, 11.0F, 0.0F));

		PartDefinition left_arm_mk1 = partdefinition.addOrReplaceChild("left_arm_mk1",
				CubeListBuilder.create().texOffs(46, 41).mirror().addBox(0.5F, 9.5F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(38, 10).addBox(1.5F, 8.5F, -1.5F, 2.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 0.0F, 0.0F));

		PartDefinition right_arm_mk1 = partdefinition.addOrReplaceChild("right_arm_mk1",
				CubeListBuilder.create().texOffs(46, 41).addBox(-4.5F, 9.5F, -2.0F, 4.0F, 6.0F, 4.0F, new CubeDeformation(0.0F)).texOffs(38, 10).mirror().addBox(-3.5F, 8.5F, -1.5F, 2.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-5.0F, 0.0F, 0.0F));

		PartDefinition left_arm_mk2 = partdefinition.addOrReplaceChild("left_arm_mk2",
				CubeListBuilder.create().texOffs(61, 0).addBox(3.3F, 8.0F, -3.0F, 1.0F, 13.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 0.0F, 0.0F));

		PartDefinition left_leg_mk2 = partdefinition.addOrReplaceChild("left_leg_mk2",
				CubeListBuilder.create().texOffs(64, 21).addBox(-1.5F, 6.0F, -2.9F, 3.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(2.5F, 11.0F, 0.0F));

		PartDefinition right_leg_mk2 = partdefinition.addOrReplaceChild("right_leg_mk2",
				CubeListBuilder.create().texOffs(64, 21).addBox(-1.5F, 6.0F, -2.9F, 3.0F, 7.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-2.5F, 11.0F, 0.0F));

		PartDefinition body_mk2 = partdefinition.addOrReplaceChild("body_mk2",
				CubeListBuilder.create().texOffs(64, 32).addBox(3.5F, -27.3F, -4.3F, 1.0F, 7.0F, 6.0F, new CubeDeformation(0.0F)).texOffs(64, 32).mirror().addBox(-4.5F, -27.3F, -4.3F, 1.0F, 7.0F, 6.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(0.0F, 24.0F, 0.0F));

		PartDefinition body_mk2_rot = body_mk2.addOrReplaceChild("body_mk2_rot",
				CubeListBuilder.create().texOffs(52, 31).addBox(-5.0F, -1.5F, -0.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(52, 31).addBox(-1.5F, -5.0F, -0.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(52, 31).addBox(2.0F, -1.5F, -0.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(52, 31).addBox(-1.5F, 2.0F, -0.5F, 3.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -23.5F, 3.75F));

		PartDefinition right_arm_mk3 = partdefinition.addOrReplaceChild("right_arm_mk3",
				CubeListBuilder.create().texOffs(67, 53).addBox(-7.0F, 4.0F, -2.0F, 3.0F, 6.0F, 4.0F, new CubeDeformation(-0.5F)).texOffs(87, 52).addBox(-4.0F, 8.0F, -1.5F, 3.0F, 8.0F, 3.0F, new CubeDeformation(-0.5F)).texOffs(82, 56).addBox(-7.0F, 1.0F, -1.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(-0.35F)).texOffs(82, 56).addBox(-7.0F, 1.0F, 0.5F, 1.0F, 6.0F, 1.0F, new CubeDeformation(-0.35F)).texOffs(78, 53).addBox(-7.0F, 1.0F, 0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.3F)).texOffs(78, 53).addBox(-7.0F, 1.0F, -1.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.3F)), PartPose.offset(-5.0F, 0.0F, 0.0F));

		PartDefinition right_arm_gravity = right_arm_mk3.addOrReplaceChild("right_arm_gravity",
				CubeListBuilder.create().texOffs(99, 53).addBox(-1.5F, 1.5F, -1.5F, 3.0F, 1.0F, 3.0F, new CubeDeformation(-0.1F)).texOffs(99, 53).addBox(-1.5F, -0.5F, -1.5F, 3.0F, 1.0F, 3.0F, new CubeDeformation(-0.1F)).texOffs(99, 53).addBox(-1.5F, -2.5F, -1.5F, 3.0F, 1.0F, 3.0F, new CubeDeformation(-0.1F)), PartPose.offset(-2.5F, 12.5F, 0.0F));

		PartDefinition left_arm_mk3 = partdefinition.addOrReplaceChild("left_arm_mk3",
				CubeListBuilder.create(), PartPose.offset(5.0F, 0.0F, 0.0F));

		PartDefinition claw = left_arm_mk3.addOrReplaceChild("claw",
				CubeListBuilder.create().texOffs(79, 43).addBox(4.0F, -1.0F, -1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)).texOffs(79, 43).addBox(4.0F, -1.0F, 1.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(-0.2F)), PartPose.offset(-1.0F, 8.0F, -1.0F));

		PartDefinition cube_r1 = claw.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(88, 45).addBox(-1.5F, -2.0F, -1.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(-0.4F)).texOffs(88, 45).addBox(-1.5F, -2.0F, -3.0F, 2.0F, 4.0F, 2.0F, new CubeDeformation(-0.4F)), PartPose.offsetAndRotation(5.0F, 6.0F, 2.0F, 0.0F, 0.0F, 0.4363F));

		PartDefinition head_mk3 = partdefinition.addOrReplaceChild("head_mk3",
				CubeListBuilder.create(), PartPose.offset(0.0F, -6.0F, 0.0F));

		PartDefinition right_pipe1 = head_mk3.addOrReplaceChild("right_pipe1",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-5.0F, -3.5F, 3.5F, -0.1309F, 0.0F, 0.0F));

		PartDefinition cube_r2 = right_pipe1.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(100, 57).addBox(-7.95F, -1.5F, -6.1F, 7.0F, 3.0F, 3.0F, new CubeDeformation(-1.2F)), PartPose.offsetAndRotation(-3.25F, 0.0F, 2.5F, 0.0F, -1.9199F, 0.0F));

		PartDefinition cube_r3 = right_pipe1.addOrReplaceChild("cube_r3",
				CubeListBuilder.create().texOffs(87, 38).addBox(-5.75F, -1.5F, -4.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.15F)), PartPose.offsetAndRotation(-3.25F, 0.0F, 2.5F, 0.0F, -2.5307F, 0.0F));

		PartDefinition cube_r4 = right_pipe1.addOrReplaceChild("cube_r4",
				CubeListBuilder.create().texOffs(87, 38).addBox(-5.25F, -1.5F, -1.8F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.1F)), PartPose.offsetAndRotation(-3.25F, 0.0F, 2.5F, 0.0F, 3.1416F, 0.0F));

		PartDefinition cube_r5 = right_pipe1.addOrReplaceChild("cube_r5",
				CubeListBuilder.create().texOffs(87, 38).addBox(-3.55F, -1.5F, -1.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.05F)), PartPose.offsetAndRotation(-3.25F, 0.0F, 2.5F, 0.0F, 2.7925F, 0.0F));

		PartDefinition cube_r6 = right_pipe1.addOrReplaceChild("cube_r6",
				CubeListBuilder.create().texOffs(87, 38).addBox(-1.45F, -1.5F, -0.55F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(-3.25F, 0.0F, 2.5F, 0.0F, 2.1817F, 0.0F));

		PartDefinition cube_r7 = right_pipe1.addOrReplaceChild("cube_r7",
				CubeListBuilder.create().texOffs(87, 38).addBox(-9.5F, -1.0F, -3.25F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-0.95F)), PartPose.offsetAndRotation(-1.5F, -0.5F, -7.5F, 0.0F, 1.5708F, 0.0F));

		PartDefinition cube_r8 = right_pipe1.addOrReplaceChild("cube_r8",
				CubeListBuilder.create().texOffs(102, 38).addBox(-7.7F, -1.0F, -0.3F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.85F)), PartPose.offsetAndRotation(-1.5F, -0.5F, -7.5F, 0.0F, 1.1345F, 0.0F));

		PartDefinition cube_r9 = right_pipe1.addOrReplaceChild("cube_r9",
				CubeListBuilder.create().texOffs(102, 46).addBox(-3.0F, -1.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offsetAndRotation(-1.5F, -0.5F, -7.5F, 0.0F, 0.6109F, 0.0F));

		PartDefinition right_pipe2 = head_mk3.addOrReplaceChild("right_pipe2",
				CubeListBuilder.create(), PartPose.offsetAndRotation(-5.0F, -0.5F, 3.5F, -0.3054F, 0.0F, 0.0F));

		PartDefinition cube_r10 = right_pipe2.addOrReplaceChild("cube_r10",
				CubeListBuilder.create().texOffs(100, 57).addBox(-7.95F, -1.5F, -6.1F, 7.0F, 3.0F, 3.0F, new CubeDeformation(-1.2F)), PartPose.offsetAndRotation(-3.25F, 0.0F, 2.5F, 0.0F, -1.9199F, 0.0F));

		PartDefinition cube_r11 = right_pipe2.addOrReplaceChild("cube_r11",
				CubeListBuilder.create().texOffs(87, 38).addBox(-5.75F, -1.5F, -4.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.15F)), PartPose.offsetAndRotation(-3.25F, 0.0F, 2.5F, 0.0F, -2.5307F, 0.0F));

		PartDefinition cube_r12 = right_pipe2.addOrReplaceChild("cube_r12",
				CubeListBuilder.create().texOffs(87, 38).addBox(-5.25F, -1.5F, -1.8F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.1F)), PartPose.offsetAndRotation(-3.25F, 0.0F, 2.5F, 0.0F, 3.1416F, 0.0F));

		PartDefinition cube_r13 = right_pipe2.addOrReplaceChild("cube_r13",
				CubeListBuilder.create().texOffs(87, 38).addBox(-3.55F, -1.5F, -1.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.05F)), PartPose.offsetAndRotation(-3.25F, 0.0F, 2.5F, 0.0F, 2.7925F, 0.0F));

		PartDefinition cube_r14 = right_pipe2.addOrReplaceChild("cube_r14",
				CubeListBuilder.create().texOffs(87, 38).addBox(-1.45F, -1.5F, -0.55F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.0F)), PartPose.offsetAndRotation(-3.25F, 0.0F, 2.5F, 0.0F, 2.1817F, 0.0F));

		PartDefinition cube_r15 = right_pipe2.addOrReplaceChild("cube_r15",
				CubeListBuilder.create().texOffs(87, 38).addBox(-9.5F, -1.0F, -3.25F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-0.95F)), PartPose.offsetAndRotation(-1.5F, -0.5F, -7.5F, 0.0F, 1.5708F, 0.0F));

		PartDefinition cube_r16 = right_pipe2.addOrReplaceChild("cube_r16",
				CubeListBuilder.create().texOffs(102, 38).addBox(-7.7F, -1.0F, -0.3F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.85F)), PartPose.offsetAndRotation(-1.5F, -0.5F, -7.5F, 0.0F, 1.1345F, 0.0F));

		PartDefinition cube_r17 = right_pipe2.addOrReplaceChild("cube_r17",
				CubeListBuilder.create().texOffs(102, 46).addBox(-3.0F, -1.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)), PartPose.offsetAndRotation(-1.5F, -0.5F, -7.5F, 0.0F, 0.6109F, 0.0F));

		PartDefinition left_pipe2 = head_mk3.addOrReplaceChild("left_pipe2",
				CubeListBuilder.create(), PartPose.offsetAndRotation(5.0F, -0.5F, 3.5F, -0.3054F, 0.0F, 0.0F));

		PartDefinition cube_r18 = left_pipe2.addOrReplaceChild("cube_r18",
				CubeListBuilder.create().texOffs(100, 57).mirror().addBox(0.95F, -1.5F, -6.1F, 7.0F, 3.0F, 3.0F, new CubeDeformation(-1.2F)).mirror(false), PartPose.offsetAndRotation(3.25F, 0.0F, 2.5F, 0.0F, 1.9199F, 0.0F));

		PartDefinition cube_r19 = left_pipe2.addOrReplaceChild("cube_r19",
				CubeListBuilder.create().texOffs(87, 38).mirror().addBox(1.75F, -1.5F, -4.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.15F)).mirror(false), PartPose.offsetAndRotation(3.25F, 0.0F, 2.5F, 0.0F, 2.5307F, 0.0F));

		PartDefinition cube_r20 = left_pipe2.addOrReplaceChild("cube_r20",
				CubeListBuilder.create().texOffs(87, 38).mirror().addBox(1.25F, -1.5F, -1.8F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.1F)).mirror(false), PartPose.offsetAndRotation(3.25F, 0.0F, 2.5F, 0.0F, -3.1416F, 0.0F));

		PartDefinition cube_r21 = left_pipe2.addOrReplaceChild("cube_r21",
				CubeListBuilder.create().texOffs(87, 38).mirror().addBox(-0.45F, -1.5F, -1.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.05F)).mirror(false), PartPose.offsetAndRotation(3.25F, 0.0F, 2.5F, 0.0F, -2.7925F, 0.0F));

		PartDefinition cube_r22 = left_pipe2.addOrReplaceChild("cube_r22",
				CubeListBuilder.create().texOffs(87, 38).mirror().addBox(-2.55F, -1.5F, -0.55F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.0F)).mirror(false), PartPose.offsetAndRotation(3.25F, 0.0F, 2.5F, 0.0F, -2.1817F, 0.0F));

		PartDefinition cube_r23 = left_pipe2.addOrReplaceChild("cube_r23",
				CubeListBuilder.create().texOffs(87, 38).mirror().addBox(5.5F, -1.0F, -3.25F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-0.95F)).mirror(false), PartPose.offsetAndRotation(1.5F, -0.5F, -7.5F, 0.0F, -1.5708F, 0.0F));

		PartDefinition cube_r24 = left_pipe2.addOrReplaceChild("cube_r24",
				CubeListBuilder.create().texOffs(102, 38).mirror().addBox(1.7F, -1.0F, -0.3F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.85F)).mirror(false), PartPose.offsetAndRotation(1.5F, -0.5F, -7.5F, 0.0F, -1.1345F, 0.0F));

		PartDefinition cube_r25 = left_pipe2.addOrReplaceChild("cube_r25",
				CubeListBuilder.create().texOffs(102, 46).mirror().addBox(-3.0F, -1.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false), PartPose.offsetAndRotation(1.5F, -0.5F, -7.5F, 0.0F, -0.6109F, 0.0F));

		PartDefinition left_pipe1 = head_mk3.addOrReplaceChild("left_pipe1",
				CubeListBuilder.create(), PartPose.offsetAndRotation(5.0F, -3.5F, 3.5F, -0.1309F, 0.0F, 0.0F));

		PartDefinition cube_r26 = left_pipe1.addOrReplaceChild("cube_r26",
				CubeListBuilder.create().texOffs(100, 57).mirror().addBox(0.95F, -1.5F, -6.1F, 7.0F, 3.0F, 3.0F, new CubeDeformation(-1.2F)).mirror(false), PartPose.offsetAndRotation(3.25F, 0.0F, 2.5F, 0.0F, 1.9199F, 0.0F));

		PartDefinition cube_r27 = left_pipe1.addOrReplaceChild("cube_r27",
				CubeListBuilder.create().texOffs(87, 38).mirror().addBox(1.75F, -1.5F, -4.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.15F)).mirror(false), PartPose.offsetAndRotation(3.25F, 0.0F, 2.5F, 0.0F, 2.5307F, 0.0F));

		PartDefinition cube_r28 = left_pipe1.addOrReplaceChild("cube_r28",
				CubeListBuilder.create().texOffs(87, 38).mirror().addBox(1.25F, -1.5F, -1.8F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.1F)).mirror(false), PartPose.offsetAndRotation(3.25F, 0.0F, 2.5F, 0.0F, -3.1416F, 0.0F));

		PartDefinition cube_r29 = left_pipe1.addOrReplaceChild("cube_r29",
				CubeListBuilder.create().texOffs(87, 38).mirror().addBox(-0.45F, -1.5F, -1.0F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.05F)).mirror(false), PartPose.offsetAndRotation(3.25F, 0.0F, 2.5F, 0.0F, -2.7925F, 0.0F));

		PartDefinition cube_r30 = left_pipe1.addOrReplaceChild("cube_r30",
				CubeListBuilder.create().texOffs(87, 38).mirror().addBox(-2.55F, -1.5F, -0.55F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-1.0F)).mirror(false), PartPose.offsetAndRotation(3.25F, 0.0F, 2.5F, 0.0F, -2.1817F, 0.0F));

		PartDefinition cube_r31 = left_pipe1.addOrReplaceChild("cube_r31",
				CubeListBuilder.create().texOffs(87, 38).mirror().addBox(5.5F, -1.0F, -3.25F, 4.0F, 3.0F, 3.0F, new CubeDeformation(-0.95F)).mirror(false), PartPose.offsetAndRotation(1.5F, -0.5F, -7.5F, 0.0F, -1.5708F, 0.0F));

		PartDefinition cube_r32 = left_pipe1.addOrReplaceChild("cube_r32",
				CubeListBuilder.create().texOffs(102, 38).mirror().addBox(1.7F, -1.0F, -0.3F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.85F)).mirror(false), PartPose.offsetAndRotation(1.5F, -0.5F, -7.5F, 0.0F, -1.1345F, 0.0F));

		PartDefinition cube_r33 = left_pipe1.addOrReplaceChild("cube_r33",
				CubeListBuilder.create().texOffs(102, 46).mirror().addBox(-3.0F, -1.0F, 1.0F, 6.0F, 3.0F, 3.0F, new CubeDeformation(-0.75F)).mirror(false), PartPose.offsetAndRotation(1.5F, -0.5F, -7.5F, 0.0F, -0.6109F, 0.0F));

		PartDefinition left_arm_mk3_blade = partdefinition.addOrReplaceChild("left_arm_mk3_blade",
				CubeListBuilder.create().texOffs(61, 0).addBox(1.3F, 8.0F, -3.0F, 1.0F, 13.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, 0.0F, 0.0F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEntityDroidBossModelAnimation.ConvertedEntityDroidBossModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEntityDroidBossModelAnimation.ConvertedEntityDroidBossModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.right_arm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.left_arm.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.right_leg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.left_leg.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.left_arm_mk1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.right_arm_mk1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.left_arm_mk2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.left_leg_mk2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.right_leg_mk2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.body_mk2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.right_arm_mk3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.left_arm_mk3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head_mk3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.left_arm_mk3_blade.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
