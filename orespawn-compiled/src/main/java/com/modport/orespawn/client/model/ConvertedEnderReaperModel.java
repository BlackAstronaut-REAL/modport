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

public class ConvertedEnderReaperModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("orespawn", "converted_ender_reaper_model"), "main");
	private final ModelPart rwing1;
	private final ModelPart lwing1;
	private final ModelPart Shape3;
	private final ModelPart Shape4;
	private final ModelPart Shape5;
	private final ModelPart Shape6;
	private final ModelPart Shape7;
	private final ModelPart Shape8;
	private final ModelPart Shape9;
	private final ModelPart Shape10;
	private final ModelPart Shape11;
	private final ModelPart Shape12;
	private final ModelPart Shape13;
	private final ModelPart Shape14;
	private final ModelPart Shape15;
	private final ModelPart Shape16;
	private final ModelPart Shape17;
	private final ModelPart Shape18;
	private final ModelPart Shape19;
	private final ModelPart Shape20;
	private final ModelPart Shape21;
	private final ModelPart Shape22;
	private final ModelPart Shape23;
	private final ModelPart Shape24;
	private final ModelPart Shape25;
	private final ModelPart Shape26;
	private final ModelPart Shape27;
	private final ModelPart Shape28;
	private final ModelPart Shape29;
	private final ModelPart Shape30;
	private final ModelPart Shape31;
	private final ModelPart Shape32;
	private final ModelPart Shape33;
	private final ModelPart Shape34;
	private final ModelPart Shape35;
	private final ModelPart Shape36;
	private final ModelPart Shape37;
	private final ModelPart Shape38;
	private final ModelPart Shape39;
	private final ModelPart Shape40;
	private final ModelPart Shape41;
	private final ModelPart Shape42;
	private final ModelPart Shape43;
	private final ModelPart Shape44;
	private final ModelPart Shape45;
	private final ModelPart Shape46;
	private final ModelPart Shape47;
	private final ModelPart Shape48;
	private final ModelPart Shape49;
	private final ModelPart rarm2;
	private final ModelPart rarm3;
	private final ModelPart relbow;
	private final ModelPart rarm1;
	private final ModelPart Shape54;
	private final ModelPart larm3;
	private final ModelPart larm2;
	private final ModelPart lelbow;
	private final ModelPart larm1;
	private final ModelPart scythe1;
	private final ModelPart scythe2;
	private final ModelPart scythe3;
	private final ModelPart head;
	private final ModelPart lwing3;
	private final ModelPart lwing2;
	private final ModelPart rwing3;
	private final ModelPart rwing2;

	public ConvertedEnderReaperModel(ModelPart root) {
		this.root = root;
		this.rwing1 = root.getChild("rwing1");
		this.lwing1 = root.getChild("lwing1");
		this.Shape3 = root.getChild("Shape3");
		this.Shape4 = root.getChild("Shape4");
		this.Shape5 = root.getChild("Shape5");
		this.Shape6 = root.getChild("Shape6");
		this.Shape7 = root.getChild("Shape7");
		this.Shape8 = root.getChild("Shape8");
		this.Shape9 = root.getChild("Shape9");
		this.Shape10 = root.getChild("Shape10");
		this.Shape11 = root.getChild("Shape11");
		this.Shape12 = root.getChild("Shape12");
		this.Shape13 = root.getChild("Shape13");
		this.Shape14 = root.getChild("Shape14");
		this.Shape15 = root.getChild("Shape15");
		this.Shape16 = root.getChild("Shape16");
		this.Shape17 = root.getChild("Shape17");
		this.Shape18 = root.getChild("Shape18");
		this.Shape19 = root.getChild("Shape19");
		this.Shape20 = root.getChild("Shape20");
		this.Shape21 = root.getChild("Shape21");
		this.Shape22 = root.getChild("Shape22");
		this.Shape23 = root.getChild("Shape23");
		this.Shape24 = root.getChild("Shape24");
		this.Shape25 = root.getChild("Shape25");
		this.Shape26 = root.getChild("Shape26");
		this.Shape27 = root.getChild("Shape27");
		this.Shape28 = root.getChild("Shape28");
		this.Shape29 = root.getChild("Shape29");
		this.Shape30 = root.getChild("Shape30");
		this.Shape31 = root.getChild("Shape31");
		this.Shape32 = root.getChild("Shape32");
		this.Shape33 = root.getChild("Shape33");
		this.Shape34 = root.getChild("Shape34");
		this.Shape35 = root.getChild("Shape35");
		this.Shape36 = root.getChild("Shape36");
		this.Shape37 = root.getChild("Shape37");
		this.Shape38 = root.getChild("Shape38");
		this.Shape39 = root.getChild("Shape39");
		this.Shape40 = root.getChild("Shape40");
		this.Shape41 = root.getChild("Shape41");
		this.Shape42 = root.getChild("Shape42");
		this.Shape43 = root.getChild("Shape43");
		this.Shape44 = root.getChild("Shape44");
		this.Shape45 = root.getChild("Shape45");
		this.Shape46 = root.getChild("Shape46");
		this.Shape47 = root.getChild("Shape47");
		this.Shape48 = root.getChild("Shape48");
		this.Shape49 = root.getChild("Shape49");
		this.rarm2 = root.getChild("rarm2");
		this.rarm3 = root.getChild("rarm3");
		this.relbow = root.getChild("relbow");
		this.rarm1 = root.getChild("rarm1");
		this.Shape54 = root.getChild("Shape54");
		this.larm3 = root.getChild("larm3");
		this.larm2 = root.getChild("larm2");
		this.lelbow = root.getChild("lelbow");
		this.larm1 = root.getChild("larm1");
		this.scythe1 = root.getChild("scythe1");
		this.scythe2 = root.getChild("scythe2");
		this.scythe3 = root.getChild("scythe3");
		this.head = root.getChild("head");
		this.lwing3 = root.getChild("lwing3");
		this.lwing2 = root.getChild("lwing2");
		this.rwing3 = root.getChild("rwing3");
		this.rwing2 = root.getChild("rwing2");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition rwing1 = partdefinition.addOrReplaceChild("rwing1",
				CubeListBuilder.create().texOffs(20, 430).addBox(0.0F, 0.0F, 0.0F, 0.0F, 50.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -6.9000001F, 8.5F, 1.745F, -0.785F, 0.0F));

		PartDefinition lwing1 = partdefinition.addOrReplaceChild("lwing1",
				CubeListBuilder.create().texOffs(20, 350).addBox(0.0F, 0.0F, 0.0F, 0.0F, 50.0F, 17.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, -6.9000001F, 8.5F, 1.745F, 0.785F, 0.0F));

		PartDefinition Shape3 = partdefinition.addOrReplaceChild("Shape3",
				CubeListBuilder.create().texOffs(20, 320).addBox(-4.0F, 0.0F, -2.0F, 2.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(3.0F, -14.0F, 10.0F));

		PartDefinition Shape4 = partdefinition.addOrReplaceChild("Shape4",
				CubeListBuilder.create().texOffs(40, 320).addBox(-4.0F, 0.0F, -2.0F, 2.0F, 6.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -2.0F, 10.0F, -0.247F, 0.0F, 0.0F));

		PartDefinition Shape5 = partdefinition.addOrReplaceChild("Shape5",
				CubeListBuilder.create().texOffs(20, 310).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.5F, 4.0F, 8.0F, -0.768F, 0.0F, 0.0F));

		PartDefinition Shape6 = partdefinition.addOrReplaceChild("Shape6",
				CubeListBuilder.create().texOffs(20, 292).addBox(-4.0F, 0.0F, -2.0F, 2.0F, 6.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(3.0F, -12.0F, 7.5F, -2.3559999F, 0.0F, 0.0F));

		PartDefinition Shape7 = partdefinition.addOrReplaceChild("Shape7",
				CubeListBuilder.create().texOffs(20, 280).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -14.0F, 10.0F));

		PartDefinition Shape8 = partdefinition.addOrReplaceChild("Shape8",
				CubeListBuilder.create().texOffs(20, 269).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -14.0F, 10.0F));

		PartDefinition Shape9 = partdefinition.addOrReplaceChild("Shape9",
				CubeListBuilder.create().texOffs(20, 257).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -12.0F, 10.0F));

		PartDefinition Shape10 = partdefinition.addOrReplaceChild("Shape10",
				CubeListBuilder.create().texOffs(20, 246).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -10.0F, 10.0F));

		PartDefinition Shape11 = partdefinition.addOrReplaceChild("Shape11",
				CubeListBuilder.create().texOffs(20, 237).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -8.0F, 10.0F));

		PartDefinition Shape12 = partdefinition.addOrReplaceChild("Shape12",
				CubeListBuilder.create().texOffs(20, 228).addBox(-4.0F, 0.0F, -2.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, -6.0F, 10.0F));

		PartDefinition Shape13 = partdefinition.addOrReplaceChild("Shape13",
				CubeListBuilder.create().texOffs(20, 219).addBox(-4.0F, 0.0F, -2.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, -4.0F, 10.0F));

		PartDefinition Shape14 = partdefinition.addOrReplaceChild("Shape14",
				CubeListBuilder.create().texOffs(20, 209).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(3.5F, -14.0F, 11.0F));

		PartDefinition Shape15 = partdefinition.addOrReplaceChild("Shape15",
				CubeListBuilder.create().texOffs(20, 201).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(3.5F, -12.0F, 11.0F));

		PartDefinition Shape16 = partdefinition.addOrReplaceChild("Shape16",
				CubeListBuilder.create().texOffs(20, 194).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(3.5F, -10.0F, 11.0F));

		PartDefinition Shape17 = partdefinition.addOrReplaceChild("Shape17",
				CubeListBuilder.create().texOffs(20, 185).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(3.5F, -8.0F, 11.0F));

		PartDefinition Shape18 = partdefinition.addOrReplaceChild("Shape18",
				CubeListBuilder.create().texOffs(20, 175).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(3.5F, -6.0F, 11.0F));

		PartDefinition Shape19 = partdefinition.addOrReplaceChild("Shape19",
				CubeListBuilder.create().texOffs(20, 165).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(3.5F, -4.0F, 11.0F));

		PartDefinition Shape20 = partdefinition.addOrReplaceChild("Shape20",
				CubeListBuilder.create().texOffs(20, 155).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -12.0F, 10.0F));

		PartDefinition Shape21 = partdefinition.addOrReplaceChild("Shape21",
				CubeListBuilder.create().texOffs(20, 146).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -10.0F, 10.0F));

		PartDefinition Shape22 = partdefinition.addOrReplaceChild("Shape22",
				CubeListBuilder.create().texOffs(20, 139).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -8.0F, 10.0F));

		PartDefinition Shape23 = partdefinition.addOrReplaceChild("Shape23",
				CubeListBuilder.create().texOffs(20, 132).addBox(-4.0F, 0.0F, -2.0F, 3.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -6.0F, 10.0F));

		PartDefinition Shape24 = partdefinition.addOrReplaceChild("Shape24",
				CubeListBuilder.create().texOffs(20, 124).addBox(-4.0F, 0.0F, -2.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -4.0F, 10.0F));

		PartDefinition Shape25 = partdefinition.addOrReplaceChild("Shape25",
				CubeListBuilder.create().texOffs(20, 114).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, -4.0F, 8.0F));

		PartDefinition Shape26 = partdefinition.addOrReplaceChild("Shape26",
				CubeListBuilder.create().texOffs(20, 106).addBox(-4.0F, 0.0F, -2.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -4.0F, 8.0F));

		PartDefinition Shape27 = partdefinition.addOrReplaceChild("Shape27",
				CubeListBuilder.create().texOffs(20, 94).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(7.0F, -6.0F, 6.0F));

		PartDefinition Shape28 = partdefinition.addOrReplaceChild("Shape28",
				CubeListBuilder.create().texOffs(20, 83).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, -8.0F, 5.0F));

		PartDefinition Shape29 = partdefinition.addOrReplaceChild("Shape29",
				CubeListBuilder.create().texOffs(20, 70).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, -10.0F, 4.0F));

		PartDefinition Shape30 = partdefinition.addOrReplaceChild("Shape30",
				CubeListBuilder.create().texOffs(20, 59).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, -12.0F, 4.0F));

		PartDefinition Shape31 = partdefinition.addOrReplaceChild("Shape31",
				CubeListBuilder.create().texOffs(20, 47).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(8.0F, -14.0F, 4.0F));

		PartDefinition Shape32 = partdefinition.addOrReplaceChild("Shape32",
				CubeListBuilder.create().texOffs(20, 37).addBox(-4.0F, 0.0F, -2.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(6.0F, -6.0F, 6.0F));

		PartDefinition Shape33 = partdefinition.addOrReplaceChild("Shape33",
				CubeListBuilder.create().texOffs(20, 29).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -8.0F, 5.0F));

		PartDefinition Shape34 = partdefinition.addOrReplaceChild("Shape34",
				CubeListBuilder.create().texOffs(40, 312).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -10.0F, 4.0F));

		PartDefinition Shape35 = partdefinition.addOrReplaceChild("Shape35",
				CubeListBuilder.create().texOffs(40, 301).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -12.0F, 4.0F));

		PartDefinition Shape36 = partdefinition.addOrReplaceChild("Shape36",
				CubeListBuilder.create().texOffs(40, 291).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(5.0F, -14.0F, 4.0F));

		PartDefinition Shape37 = partdefinition.addOrReplaceChild("Shape37",
				CubeListBuilder.create().texOffs(40, 278).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, -4.0F, 8.0F));

		PartDefinition Shape38 = partdefinition.addOrReplaceChild("Shape38",
				CubeListBuilder.create().texOffs(40, 265).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -6.0F, 6.0F));

		PartDefinition Shape39 = partdefinition.addOrReplaceChild("Shape39",
				CubeListBuilder.create().texOffs(40, 251).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -8.0F, 5.0F));

		PartDefinition Shape40 = partdefinition.addOrReplaceChild("Shape40",
				CubeListBuilder.create().texOffs(40, 235).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -10.0F, 4.0F));

		PartDefinition Shape41 = partdefinition.addOrReplaceChild("Shape41",
				CubeListBuilder.create().texOffs(40, 222).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -12.0F, 4.0F));

		PartDefinition Shape42 = partdefinition.addOrReplaceChild("Shape42",
				CubeListBuilder.create().texOffs(40, 209).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 1.0F, 6.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -14.0F, 4.0F));

		PartDefinition Shape43 = partdefinition.addOrReplaceChild("Shape43",
				CubeListBuilder.create().texOffs(40, 200).addBox(-4.0F, 0.0F, -2.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(1.0F, -4.0F, 8.0F));

		PartDefinition Shape44 = partdefinition.addOrReplaceChild("Shape44",
				CubeListBuilder.create().texOffs(40, 189).addBox(-4.0F, 0.0F, -2.0F, 2.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -6.0F, 6.0F));

		PartDefinition Shape45 = partdefinition.addOrReplaceChild("Shape45",
				CubeListBuilder.create().texOffs(40, 180).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -8.0F, 5.0F));

		PartDefinition Shape46 = partdefinition.addOrReplaceChild("Shape46",
				CubeListBuilder.create().texOffs(40, 170).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -10.0F, 4.0F));

		PartDefinition Shape47 = partdefinition.addOrReplaceChild("Shape47",
				CubeListBuilder.create().texOffs(40, 161).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -12.0F, 4.0F));

		PartDefinition Shape48 = partdefinition.addOrReplaceChild("Shape48",
				CubeListBuilder.create().texOffs(40, 151).addBox(-4.0F, 0.0F, -2.0F, 4.0F, 1.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(-1.0F, -14.0F, 4.0F));

		PartDefinition Shape49 = partdefinition.addOrReplaceChild("Shape49",
				CubeListBuilder.create().texOffs(40, 140).addBox(0.0F, 0.0F, 0.0F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-7.5F, -15.5F, 3.0F, 0.0F, 0.0F, 0.524F));

		PartDefinition rarm2 = partdefinition.addOrReplaceChild("rarm2",
				CubeListBuilder.create().texOffs(40, 122).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-5.0F, -11.5F, 8.0F, 0.0F, -0.5F, 0.524F));

		PartDefinition rarm3 = partdefinition.addOrReplaceChild("rarm3",
				CubeListBuilder.create().texOffs(49, 122).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -11.5F, 6.0F, 0.0F, -0.5F, 0.524F));

		PartDefinition relbow = partdefinition.addOrReplaceChild("relbow",
				CubeListBuilder.create().texOffs(40, 111).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-11.0F, -3.5F, 3.0F, 0.0F, -0.5F, 0.524F));

		PartDefinition rarm1 = partdefinition.addOrReplaceChild("rarm1",
				CubeListBuilder.create().texOffs(40, 91).addBox(-2.0F, -1.0F, -1.0F, 1.0F, 11.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-10.5F, -2.0F, 2.5F, -0.76F, 0.0F, 0.3F));

		PartDefinition Shape54 = partdefinition.addOrReplaceChild("Shape54",
				CubeListBuilder.create().texOffs(40, 78).addBox(0.0F, 0.0F, 0.0F, 3.0F, 2.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(5.0F, -14.0F, 3.0F, 0.0F, 0.0F, -0.524F));

		PartDefinition larm3 = partdefinition.addOrReplaceChild("larm3",
				CubeListBuilder.create().texOffs(40, 58).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(9.5F, -15.0F, 3.0F, 0.0F, 0.5F, -0.524F));

		PartDefinition larm2 = partdefinition.addOrReplaceChild("larm2",
				CubeListBuilder.create().texOffs(40, 35).addBox(-4.0F, 0.0F, -2.0F, 1.0F, 12.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.5F, -15.0F, 5.0F, 0.0F, 0.5F, -0.524F));

		PartDefinition lelbow = partdefinition.addOrReplaceChild("lelbow",
				CubeListBuilder.create().texOffs(55, 38).addBox(0.0F, 0.0F, 0.0F, 2.0F, 2.0F, 4.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(10.0F, -3.0F, 3.0F, 0.0F, 0.5F, -0.524F));

		PartDefinition larm1 = partdefinition.addOrReplaceChild("larm1",
				CubeListBuilder.create().texOffs(56, 53).addBox(0.0F, 0.0F, -1.0F, 1.0F, 9.0F, 2.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(12.0F, -3.0F, 2.5F, 0.0F, -0.6F, -0.3F));

		PartDefinition scythe1 = partdefinition.addOrReplaceChild("scythe1",
				CubeListBuilder.create().texOffs(57, 70).addBox(0.0F, -39.0F, 1.0F, 1.0F, 39.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, 6.0F, -2.0F, 0.0F, 0.0F, 1.0F));

		PartDefinition scythe2 = partdefinition.addOrReplaceChild("scythe2",
				CubeListBuilder.create().texOffs(58, 118).addBox(0.0F, -39.0F, 1.0F, 16.0F, 6.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, 6.0F, -2.0F, 0.0F, 0.0F, 1.0F));

		PartDefinition scythe3 = partdefinition.addOrReplaceChild("scythe3",
				CubeListBuilder.create().texOffs(61, 133).addBox(9.0F, -34.0F, 1.0F, 7.0F, 5.0F, 0.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-17.0F, 6.0F, -2.0F, 0.0F, 0.0F, 1.0F));

		PartDefinition head = partdefinition.addOrReplaceChild("head",
				CubeListBuilder.create().texOffs(58, 145).addBox(-3.0F, -6.0F, -3.0F, 6.0F, 6.0F, 5.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, -16.0F, 4.0F));

		PartDefinition lwing3 = partdefinition.addOrReplaceChild("lwing3",
				CubeListBuilder.create().texOffs(71, 58).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 19.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, -11.6999998F, 8.5F, 2.3559999F, 0.785F, 0.0F));

		PartDefinition lwing2 = partdefinition.addOrReplaceChild("lwing2",
				CubeListBuilder.create().texOffs(58, 168).addBox(-0.5F, 11.0F, -2.0F, 1.0F, 19.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(4.0F, -23.8999996F, 8.5F, 1.745F, 0.785F, 0.0F));

		PartDefinition rwing3 = partdefinition.addOrReplaceChild("rwing3",
				CubeListBuilder.create().texOffs(71, 88).addBox(-0.5F, 0.0F, 0.0F, 1.0F, 19.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -11.6999998F, 8.5F, 2.3559999F, -0.785F, 0.0F));

		PartDefinition rwing2 = partdefinition.addOrReplaceChild("rwing2",
				CubeListBuilder.create().texOffs(73, 168).addBox(-0.5F, 12.0F, -2.0F, 1.0F, 19.0F, 3.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(-4.0F, -23.8999996F, 8.5F, 1.745F, -0.785F, 0.0F));

		return LayerDefinition.create(meshdefinition, 512, 512);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		if (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, ConvertedEnderReaperModelAnimation.ConvertedEnderReaperModelWalk, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());
		KeyframeAnimations.animate(this, ConvertedEnderReaperModelAnimation.ConvertedEnderReaperModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
		// Generic legacy motion (no renderer clip recovered for these parts).
		this.getAnyDescendantWithName("head").ifPresent(part -> { part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); });
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.rwing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lwing1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape13.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape14.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape15.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape16.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape17.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape18.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape19.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape20.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape21.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape22.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape23.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape24.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape25.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape26.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape27.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape28.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape29.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape30.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape31.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape32.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape33.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape34.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape35.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape36.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape37.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape38.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape39.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape40.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape41.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape42.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape43.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape44.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape45.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape46.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape47.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape48.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape49.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.relbow.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rarm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.Shape54.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lelbow.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.larm1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.scythe1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.scythe2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.scythe3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.head.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lwing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rwing2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
