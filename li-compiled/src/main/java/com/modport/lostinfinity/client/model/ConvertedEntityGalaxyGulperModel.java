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

public class ConvertedEntityGalaxyGulperModel<T extends Entity> extends HierarchicalModel<T> {
	private final ModelPart root;
	private float bridgeAgeInTicks;
	public static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(
			ResourceLocation.fromNamespaceAndPath("lostinfinity", "converted_entity_galaxy_gulper_model"), "main");
	private final ModelPart mouth_middle;
	private final ModelPart mouth_left;
	private final ModelPart mouth_right;
	private final ModelPart mainbody;
	private final ModelPart spine1;
	private final ModelPart cube_r1;
	private final ModelPart spine2;
	private final ModelPart cube_r2;
	private final ModelPart spine3;
	private final ModelPart cube_r3;
	private final ModelPart fbone1;
	private final ModelPart fbone2;
	private final ModelPart fbone3;
	private final ModelPart fbone4;
	private final ModelPart fbone5;
	private final ModelPart fbone6;
	private final ModelPart fbone7;
	private final ModelPart fbone8;
	private final ModelPart fbone9;
	private final ModelPart fbone10;
	private final ModelPart fbone11;
	private final ModelPart fbone12;
	private final ModelPart rbone1;
	private final ModelPart rbone2;
	private final ModelPart rbone3;
	private final ModelPart rbone4;
	private final ModelPart rbone5;
	private final ModelPart rbone6;
	private final ModelPart rbone7;
	private final ModelPart rbone8;
	private final ModelPart rbone9;
	private final ModelPart rbone10;
	private final ModelPart rbone11;
	private final ModelPart rbone12;
	private final ModelPart lbone1;
	private final ModelPart lbone2;
	private final ModelPart lbone3;
	private final ModelPart lbone4;
	private final ModelPart lbone5;
	private final ModelPart lbone6;
	private final ModelPart lbone7;
	private final ModelPart lbone8;
	private final ModelPart lbone9;
	private final ModelPart lbone10;
	private final ModelPart lbone11;
	private final ModelPart lbone12;

	public ConvertedEntityGalaxyGulperModel(ModelPart root) {
		this.root = root;
		this.mouth_middle = root.getChild("mouth_middle");
		this.mouth_left = root.getChild("mouth_left");
		this.mouth_right = root.getChild("mouth_right");
		this.mainbody = root.getChild("mainbody");
		this.spine1 = root.getChild("spine1");
		this.cube_r1 = this.spine1.getChild("cube_r1");
		this.spine2 = root.getChild("spine2");
		this.cube_r2 = this.spine2.getChild("cube_r2");
		this.spine3 = root.getChild("spine3");
		this.cube_r3 = this.spine3.getChild("cube_r3");
		this.fbone1 = root.getChild("fbone1");
		this.fbone2 = root.getChild("fbone2");
		this.fbone3 = root.getChild("fbone3");
		this.fbone4 = root.getChild("fbone4");
		this.fbone5 = root.getChild("fbone5");
		this.fbone6 = root.getChild("fbone6");
		this.fbone7 = root.getChild("fbone7");
		this.fbone8 = root.getChild("fbone8");
		this.fbone9 = root.getChild("fbone9");
		this.fbone10 = root.getChild("fbone10");
		this.fbone11 = root.getChild("fbone11");
		this.fbone12 = root.getChild("fbone12");
		this.rbone1 = root.getChild("rbone1");
		this.rbone2 = root.getChild("rbone2");
		this.rbone3 = root.getChild("rbone3");
		this.rbone4 = root.getChild("rbone4");
		this.rbone5 = root.getChild("rbone5");
		this.rbone6 = root.getChild("rbone6");
		this.rbone7 = root.getChild("rbone7");
		this.rbone8 = root.getChild("rbone8");
		this.rbone9 = root.getChild("rbone9");
		this.rbone10 = root.getChild("rbone10");
		this.rbone11 = root.getChild("rbone11");
		this.rbone12 = root.getChild("rbone12");
		this.lbone1 = root.getChild("lbone1");
		this.lbone2 = root.getChild("lbone2");
		this.lbone3 = root.getChild("lbone3");
		this.lbone4 = root.getChild("lbone4");
		this.lbone5 = root.getChild("lbone5");
		this.lbone6 = root.getChild("lbone6");
		this.lbone7 = root.getChild("lbone7");
		this.lbone8 = root.getChild("lbone8");
		this.lbone9 = root.getChild("lbone9");
		this.lbone10 = root.getChild("lbone10");
		this.lbone11 = root.getChild("lbone11");
		this.lbone12 = root.getChild("lbone12");
	}

	@Override
	public ModelPart root() {
		return this.root;
	}

	public static LayerDefinition createBodyLayer() {
		MeshDefinition meshdefinition = new MeshDefinition();
		PartDefinition partdefinition = meshdefinition.getRoot();

		PartDefinition mouth_middle = partdefinition.addOrReplaceChild("mouth_middle",
				CubeListBuilder.create().texOffs(22, 38).addBox(-3.0F, 0.0F, -13.0F, 6.0F, 6.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(0, 53).addBox(-2.0F, -3.0F, -12.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 53).addBox(1.0F, -3.0F, -12.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(0.0F, 13.0F, 7.0F));

		PartDefinition mouth_left = partdefinition.addOrReplaceChild("mouth_left",
				CubeListBuilder.create().texOffs(0, 44).mirror().addBox(-1.0F, 0.0F, -13.0F, 4.0F, 6.0F, 14.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 53).addBox(1.0F, -3.0F, -12.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 53).addBox(-0.5F, -2.0F, -12.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 53).addBox(1.0F, -2.0F, -9.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 53).addBox(1.0F, -2.0F, -6.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).texOffs(0, 53).addBox(1.0F, -2.0F, -3.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)), PartPose.offset(4.0F, 13.0F, 7.0F));

		PartDefinition mouth_right = partdefinition.addOrReplaceChild("mouth_right",
				CubeListBuilder.create().texOffs(0, 44).addBox(-3.0F, 0.0F, -13.0F, 4.0F, 6.0F, 14.0F, new CubeDeformation(0.0F)).texOffs(0, 53).mirror().addBox(-2.0F, -3.0F, -12.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 53).mirror().addBox(-0.5F, -2.0F, -12.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 53).mirror().addBox(-2.0F, -2.0F, -9.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 53).mirror().addBox(-2.0F, -2.0F, -6.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false).texOffs(0, 53).mirror().addBox(-2.0F, -2.0F, -3.0F, 1.0F, 3.0F, 1.0F, new CubeDeformation(0.0F)).mirror(false), PartPose.offset(-4.0F, 13.0F, 7.0F));

		PartDefinition mainbody = partdefinition.addOrReplaceChild("mainbody",
				CubeListBuilder.create().texOffs(0, 0).addBox(-7.0F, -9.0F, -13.0F, 14.0F, 10.0F, 16.0F, new CubeDeformation(-0.1F)).texOffs(0, 26).addBox(-2.0F, -11.5F, -12.0F, 4.0F, 4.0F, 14.0F, new CubeDeformation(-0.1F)).texOffs(49, 23).addBox(-4.0F, -10.5F, -12.5F, 8.0F, 3.0F, 15.0F, new CubeDeformation(-0.1F)), PartPose.offset(0.0F, 12.0F, 7.0F));

		PartDefinition spine1 = partdefinition.addOrReplaceChild("spine1",
				CubeListBuilder.create().texOffs(62, 10).addBox(-1.5F, -1.5F, -1.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 1.5F, -3.0F, 0.6109F, 0.0F, 0.0F));

		PartDefinition cube_r1 = spine1.addOrReplaceChild("cube_r1",
				CubeListBuilder.create().texOffs(85, 10).addBox(-1.5F, -1.0F, -4.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.0F, 10.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition spine2 = partdefinition.addOrReplaceChild("spine2",
				CubeListBuilder.create().texOffs(62, 10).addBox(-1.5F, -1.5F, -1.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 2.5F, 6.0F, 0.4363F, 0.0F, 0.0F));

		PartDefinition cube_r2 = spine2.addOrReplaceChild("cube_r2",
				CubeListBuilder.create().texOffs(85, 10).addBox(-1.5F, -1.0F, -4.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.0F, 10.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition spine3 = partdefinition.addOrReplaceChild("spine3",
				CubeListBuilder.create().texOffs(62, 10).addBox(-1.5F, -1.5F, -1.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(0.0F)), PartPose.offsetAndRotation(0.0F, 7.5F, 9.0F, 0.1745F, 0.0F, 0.0F));

		PartDefinition cube_r3 = spine3.addOrReplaceChild("cube_r3",
				CubeListBuilder.create().texOffs(85, 10).addBox(-1.5F, -1.0F, -4.0F, 3.0F, 3.0F, 8.0F, new CubeDeformation(-0.2F)), PartPose.offsetAndRotation(0.0F, 0.0F, 10.0F, -0.1745F, 0.0F, 0.0F));

		PartDefinition fbone1 = partdefinition.addOrReplaceChild("fbone1",
				CubeListBuilder.create().texOffs(8, 8).addBox(-0.5F, -0.5F, -2.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(5.5F, 12.5F, -5.5F));

		PartDefinition fbone2 = partdefinition.addOrReplaceChild("fbone2",
				CubeListBuilder.create().texOffs(1, 11).addBox(-1.5F, -0.5F, -2.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(5.5F, 12.5F, -5.5F));

		PartDefinition fbone3 = partdefinition.addOrReplaceChild("fbone3",
				CubeListBuilder.create().texOffs(7, 2).addBox(-2.5F, -0.5F, -2.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(5.5F, 12.5F, -5.5F));

		PartDefinition fbone4 = partdefinition.addOrReplaceChild("fbone4",
				CubeListBuilder.create().texOffs(1, 11).addBox(-3.5F, -0.5F, -2.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(5.5F, 12.5F, -5.5F));

		PartDefinition fbone5 = partdefinition.addOrReplaceChild("fbone5",
				CubeListBuilder.create().texOffs(8, 8).addBox(-4.5F, -0.5F, -2.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(5.5F, 12.5F, -5.5F));

		PartDefinition fbone6 = partdefinition.addOrReplaceChild("fbone6",
				CubeListBuilder.create().texOffs(1, 11).addBox(-5.5F, -0.5F, -2.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(5.5F, 12.5F, -5.5F));

		PartDefinition fbone7 = partdefinition.addOrReplaceChild("fbone7",
				CubeListBuilder.create().texOffs(1, 6).addBox(-6.5F, -0.5F, -2.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(5.5F, 12.5F, -5.5F));

		PartDefinition fbone8 = partdefinition.addOrReplaceChild("fbone8",
				CubeListBuilder.create().texOffs(1, 11).addBox(-7.5F, -0.5F, -2.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(5.5F, 12.5F, -5.5F));

		PartDefinition fbone9 = partdefinition.addOrReplaceChild("fbone9",
				CubeListBuilder.create().texOffs(8, 8).addBox(-8.5F, -0.5F, -2.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(5.5F, 12.5F, -5.5F));

		PartDefinition fbone10 = partdefinition.addOrReplaceChild("fbone10",
				CubeListBuilder.create().texOffs(1, 11).addBox(-9.5F, -0.5F, -2.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(5.5F, 12.5F, -5.5F));

		PartDefinition fbone11 = partdefinition.addOrReplaceChild("fbone11",
				CubeListBuilder.create().texOffs(7, 2).addBox(-10.5F, -0.5F, -2.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(5.5F, 12.5F, -5.5F));

		PartDefinition fbone12 = partdefinition.addOrReplaceChild("fbone12",
				CubeListBuilder.create().texOffs(1, 11).addBox(-11.5F, -0.5F, -2.5F, 1.0F, 1.0F, 3.0F, new CubeDeformation(-0.25F)), PartPose.offset(5.5F, 12.5F, -5.5F));

		PartDefinition rbone1 = partdefinition.addOrReplaceChild("rbone1",
				CubeListBuilder.create().texOffs(55, 10).addBox(-2.5F, -0.5F, -0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-6.5F, 12.5F, -4.5F));

		PartDefinition rbone2 = partdefinition.addOrReplaceChild("rbone2",
				CubeListBuilder.create().texOffs(46, 10).addBox(-2.5F, -0.5F, 0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-6.5F, 12.5F, -4.5F));

		PartDefinition rbone3 = partdefinition.addOrReplaceChild("rbone3",
				CubeListBuilder.create().texOffs(46, 13).addBox(-2.5F, -0.5F, 1.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-6.5F, 12.5F, -4.5F));

		PartDefinition rbone4 = partdefinition.addOrReplaceChild("rbone4",
				CubeListBuilder.create().texOffs(46, 13).addBox(-2.5F, -0.5F, 2.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-6.5F, 12.5F, -4.5F));

		PartDefinition rbone5 = partdefinition.addOrReplaceChild("rbone5",
				CubeListBuilder.create().texOffs(55, 13).addBox(-2.5F, -0.5F, 3.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-6.5F, 12.5F, -4.5F));

		PartDefinition rbone6 = partdefinition.addOrReplaceChild("rbone6",
				CubeListBuilder.create().texOffs(46, 13).addBox(-2.5F, -0.5F, 4.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-6.5F, 12.5F, -4.5F));

		PartDefinition rbone7 = partdefinition.addOrReplaceChild("rbone7",
				CubeListBuilder.create().texOffs(46, 10).addBox(-2.5F, -0.5F, 5.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-6.5F, 12.5F, -4.5F));

		PartDefinition rbone8 = partdefinition.addOrReplaceChild("rbone8",
				CubeListBuilder.create().texOffs(55, 10).addBox(-2.5F, -0.5F, 6.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-6.5F, 12.5F, -4.5F));

		PartDefinition rbone9 = partdefinition.addOrReplaceChild("rbone9",
				CubeListBuilder.create().texOffs(55, 13).addBox(-2.5F, -0.5F, 7.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-6.5F, 12.5F, -4.5F));

		PartDefinition rbone10 = partdefinition.addOrReplaceChild("rbone10",
				CubeListBuilder.create().texOffs(46, 13).addBox(-2.5F, -0.5F, 8.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-6.5F, 12.5F, -4.5F));

		PartDefinition rbone11 = partdefinition.addOrReplaceChild("rbone11",
				CubeListBuilder.create().texOffs(46, 10).addBox(-2.5F, -0.5F, 9.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-6.5F, 12.5F, -4.5F));

		PartDefinition rbone12 = partdefinition.addOrReplaceChild("rbone12",
				CubeListBuilder.create().texOffs(55, 10).addBox(-2.5F, -0.5F, 10.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)), PartPose.offset(-6.5F, 12.5F, -4.5F));

		PartDefinition lbone1 = partdefinition.addOrReplaceChild("lbone1",
				CubeListBuilder.create().texOffs(46, 10).mirror().addBox(-0.5F, -0.5F, 9.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(6.5F, 12.5F, -4.5F));

		PartDefinition lbone2 = partdefinition.addOrReplaceChild("lbone2",
				CubeListBuilder.create().texOffs(46, 13).mirror().addBox(-0.5F, -0.5F, 8.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(6.5F, 12.5F, -4.5F));

		PartDefinition lbone3 = partdefinition.addOrReplaceChild("lbone3",
				CubeListBuilder.create().texOffs(55, 10).mirror().addBox(-0.5F, -0.5F, 6.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(6.5F, 12.5F, -4.5F));

		PartDefinition lbone4 = partdefinition.addOrReplaceChild("lbone4",
				CubeListBuilder.create().texOffs(55, 13).mirror().addBox(-0.5F, -0.5F, 7.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(6.5F, 12.5F, -4.5F));

		PartDefinition lbone5 = partdefinition.addOrReplaceChild("lbone5",
				CubeListBuilder.create().texOffs(46, 10).mirror().addBox(-0.5F, -0.5F, 5.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(6.5F, 12.5F, -4.5F));

		PartDefinition lbone6 = partdefinition.addOrReplaceChild("lbone6",
				CubeListBuilder.create().texOffs(46, 13).mirror().addBox(-0.5F, -0.5F, 4.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(6.5F, 12.5F, -4.5F));

		PartDefinition lbone7 = partdefinition.addOrReplaceChild("lbone7",
				CubeListBuilder.create().texOffs(55, 13).mirror().addBox(-0.5F, -0.5F, 3.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(6.5F, 12.5F, -4.5F));

		PartDefinition lbone8 = partdefinition.addOrReplaceChild("lbone8",
				CubeListBuilder.create().texOffs(46, 13).mirror().addBox(-0.5F, -0.5F, 2.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(6.5F, 12.5F, -4.5F));

		PartDefinition lbone9 = partdefinition.addOrReplaceChild("lbone9",
				CubeListBuilder.create().texOffs(46, 13).mirror().addBox(-0.5F, -0.5F, 1.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(6.5F, 12.5F, -4.5F));

		PartDefinition lbone10 = partdefinition.addOrReplaceChild("lbone10",
				CubeListBuilder.create().texOffs(46, 10).mirror().addBox(-0.5F, -0.5F, 0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(6.5F, 12.5F, -4.5F));

		PartDefinition lbone11 = partdefinition.addOrReplaceChild("lbone11",
				CubeListBuilder.create().texOffs(55, 10).mirror().addBox(-0.5F, -0.5F, -0.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(6.5F, 12.5F, -4.5F));

		PartDefinition lbone12 = partdefinition.addOrReplaceChild("lbone12",
				CubeListBuilder.create().texOffs(55, 10).mirror().addBox(-0.5F, -0.5F, 10.5F, 3.0F, 1.0F, 1.0F, new CubeDeformation(-0.25F)).mirror(false), PartPose.offset(6.5F, 12.5F, -4.5F));

		return LayerDefinition.create(meshdefinition, 128, 64);
	}

	@Override
	public void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {
		this.bridgeAgeInTicks = ageInTicks;
		this.root.getAllParts().forEach(ModelPart::resetPose);
		KeyframeAnimations.animate(this, ConvertedEntityGalaxyGulperModelAnimation.ConvertedEntityGalaxyGulperModelIdle, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());
	}

	@Override
	public void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {
		this.mouth_middle.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouth_left.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mouth_right.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.mainbody.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.spine3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbone1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbone2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbone3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbone4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbone5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbone6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbone7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbone8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbone9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbone10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbone11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.fbone12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rbone1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rbone2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rbone3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rbone4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rbone5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rbone6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rbone7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rbone8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rbone9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rbone10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rbone11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.rbone12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbone1.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbone2.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbone3.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbone4.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbone5.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbone6.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbone7.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbone8.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbone9.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbone10.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbone11.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
		this.lbone12.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor);
	}
}
